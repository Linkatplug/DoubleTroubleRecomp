//! Sauvegardes du jeu (dossier saves/ passé au jeu avec --saves) : voir ANALYSE_TUCKER.md §4.6.
//! - SAVEGM.NN : 2 000 octets ; +0x730 n° de lieu, +0x734/+0x738 position de Bud ;
//! - NOFILES.DTA : 10 octets ; octet 0 = plus grand n° de sauvegarde, octet 4 = dernière utilisée.
//! Le menu du jeu propose les n° 1 à « plus grand » : une suppression renumérote les suivantes pour ne pas
//! laisser de trou. Rien n'est jamais effacé : ce qui est retiré part dans saves/backups/.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub struct Save {
    pub slot: u32,
    pub path: PathBuf,
    pub location: u32,
    pub modified: Option<SystemTime>,
}

pub struct Listing {
    pub saves: Vec<Save>,
    pub last_used: u32,
    pub backups: Vec<(String, PathBuf)>,
}

const NOFILES: &str = "NOFILES.DTA";

fn slot_of(name: &str) -> Option<u32> {
    let up = name.to_ascii_uppercase();
    up.strip_prefix("SAVEGM.")?.parse().ok()
}

fn slot_name(slot: u32) -> String {
    format!("SAVEGM.{slot:02}")
}

pub fn backups_dir(dir: &Path) -> PathBuf {
    dir.join("backups")
}

pub fn list(dir: &Path) -> Listing {
    let mut saves = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let Some(slot) = slot_of(&name) else { continue };
            // 99 : sauvegarde d'un rapport de bug, rejouée par le launcher ; pas une partie du joueur
            if slot >= 99 {
                continue;
            }
            let data = std::fs::read(e.path()).unwrap_or_default();
            let location = data
                .get(0x730..0x734)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .unwrap_or(0);
            saves.push(Save {
                slot,
                path: e.path(),
                location,
                modified: e.metadata().and_then(|m| m.modified()).ok(),
            });
        }
    }
    saves.sort_by_key(|s| s.slot);
    let last_used = std::fs::read(dir.join(NOFILES)).ok().and_then(|d| d.get(4).copied()).unwrap_or(0) as u32;
    let mut backups: Vec<(String, PathBuf)> = std::fs::read_dir(backups_dir(dir))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
                .collect()
        })
        .unwrap_or_default();
    backups.sort_by(|a, b| b.0.cmp(&a.0));
    Listing { saves, last_used, backups }
}

/// fichiers du jeu présents dans `dir` (sauvegardes et NOFILES.DTA)
fn game_files(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    let n = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    p.is_file() && (slot_of(&n).is_some() || n.eq_ignore_ascii_case(NOFILES))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// copie toutes les sauvegardes dans saves/backups/<horodatage>[ suffixe]/ ; renvoie le nom du dossier
pub fn backup(dir: &Path, suffix: &str) -> std::io::Result<String> {
    let files = game_files(dir);
    if files.is_empty() {
        return Err(std::io::Error::other("aucune sauvegarde / no save"));
    }
    let mut name = crate::stamp(SystemTime::now(), true);
    if !suffix.is_empty() {
        name = format!("{name} {suffix}");
    }
    let dest = backups_dir(dir).join(&name);
    std::fs::create_dir_all(&dest)?;
    for f in files {
        std::fs::copy(&f, dest.join(f.file_name().unwrap()))?;
    }
    Ok(name)
}

/// remplace les sauvegardes actuelles par celles d'une copie (les actuelles sont d'abord mises de côté)
pub fn restore(dir: &Path, from: &Path) -> std::io::Result<()> {
    if !game_files(dir).is_empty() {
        backup(dir, "avant-restauration")?;
    }
    for f in game_files(dir) {
        std::fs::remove_file(f)?;
    }
    for f in game_files(from) {
        std::fs::copy(&f, dir.join(f.file_name().unwrap()))?;
    }
    Ok(())
}

/// retire une sauvegarde (mise de côté dans backups/), renumérote les suivantes et met NOFILES.DTA à jour
pub fn delete(dir: &Path, slot: u32) -> std::io::Result<()> {
    backup(dir, &format!("avant-suppression-{slot:02}"))?;
    let listing = list(dir);
    let Some(s) = listing.saves.iter().find(|s| s.slot == slot) else { return Ok(()) };
    std::fs::remove_file(&s.path)?;
    // renumérotation : n° suivants décalés d'un cran
    let mut n = slot;
    for later in listing.saves.iter().filter(|s| s.slot > slot) {
        std::fs::rename(&later.path, dir.join(slot_name(n)))?;
        n += 1;
    }
    let count = listing.saves.len() as u32 - 1;
    let nf = dir.join(NOFILES);
    if count == 0 {
        if nf.exists() {
            std::fs::remove_file(nf)?;
        }
        return Ok(());
    }
    let mut data = std::fs::read(&nf).unwrap_or_else(|_| vec![0; 10]);
    data.resize(10.max(data.len()), 0);
    let max = listing.saves.iter().map(|s| s.slot).max().unwrap_or(0);
    data[0] = (max - 1).min(255) as u8;
    let last = listing.last_used;
    data[4] = match last {
        l if l == slot => 1,
        l if l > slot => (l - 1) as u8,
        l => l as u8,
    }
    .min(data[0]);
    std::fs::write(nf, data)
}

pub fn open_folder(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let _ = std::process::Command::new("explorer").arg(dir).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save(loc: u32) -> Vec<u8> {
        let mut d = vec![0u8; 2000];
        d[0x730..0x734].copy_from_slice(&loc.to_le_bytes());
        d
    }

    #[test]
    fn delete_renumbers_and_keeps_copy() {
        let dir = std::env::temp_dir().join(format!("dtr-saves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (n, loc) in [(1, 1), (2, 3), (3, 20)] {
            std::fs::write(dir.join(slot_name(n)), save(loc)).unwrap();
        }
        std::fs::write(dir.join(NOFILES), [3, 0, 0, 0, 3, 0, 0, 0, 1, 0]).unwrap();
        let l = list(&dir);
        assert_eq!(l.saves.iter().map(|s| (s.slot, s.location)).collect::<Vec<_>>(), vec![(1, 1), (2, 3), (3, 20)]);
        assert_eq!(l.last_used, 3);

        delete(&dir, 2).unwrap();
        let l = list(&dir);
        assert_eq!(l.saves.iter().map(|s| (s.slot, s.location)).collect::<Vec<_>>(), vec![(1, 1), (2, 20)]);
        let nf = std::fs::read(dir.join(NOFILES)).unwrap();
        assert_eq!((nf[0], nf[4], nf[8]), (2, 2, 1));
        assert_eq!(l.backups.len(), 1);
        assert_eq!(std::fs::read_dir(&l.backups[0].1).unwrap().count(), 4);

        // restauration : retour aux 3 sauvegardes, l'état actuel est mis de côté
        std::thread::sleep(std::time::Duration::from_millis(1100));
        restore(&dir, &l.backups[0].1).unwrap();
        let l = list(&dir);
        assert_eq!(l.saves.len(), 3);
        assert_eq!(l.backups.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
