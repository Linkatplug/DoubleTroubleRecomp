//! Parties sauvegardées du menu F12 (runtime/saves.c) : %APPDATA%\DoubleTroubleRecomp\parties\partie-AAAAMMJJ-HHMMSS[-N].sav,
//! plus auto.sav (la sauvegarde automatique, déjà montrée par le launcher via SAVEGM.99 : ignorée ici).
//! Un fichier = en-tête de 64 octets (« DTRSAVE1 », taille d'en-tête, lieu, date time_t sur 64 bits, taille de la
//! partie, largeur, hauteur), puis la partie au format SAVEGM.NN (2 000 octets), la palette (768 octets RGB) et
//! l'image du jeu (320×200, un octet par pixel). Pour la jouer, le launcher copie la partie dans SAVEGM.97
//! (emplacement réservé au chargement de ces parties) et lance le jeu avec --charger 97.

use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"DTRSAVE1";
const HDR: usize = 64;
const STATE: usize = 2000;
const W: usize = 320;
const H: usize = 200;
const SIZE: usize = HDR + STATE + 768 + W * H;

pub struct Partie {
    pub path: PathBuf,
    pub location: u32,
    /// secondes depuis 1970
    pub time: i64,
}

/// dossier des parties d'une version du jeu : parties\ (française) ou parties\xx (les autres)
pub fn dir(game: &str) -> Option<PathBuf> {
    let base = crate::settings::path().and_then(|p| p.parent().map(|d| d.join("parties")))?;
    Some(if game == "fr" { base } else { base.join(game) })
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// lit et vérifie l'en-tête (mêmes contrôles que le jeu) ; renvoie (lieu, date)
fn header(path: &Path) -> Option<(u32, i64)> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    if f.metadata().ok()?.len() != SIZE as u64 {
        return None;
    }
    let mut h = [0u8; HDR];
    f.read_exact(&mut h).ok()?;
    let ok = &h[0..8] == MAGIC
        && u32_at(&h, 8) as usize == HDR
        && u32_at(&h, 24) as usize == STATE
        && u32_at(&h, 28) as usize == W
        && u32_at(&h, 32) as usize == H;
    let loc = u32_at(&h, 12);
    let time = (u32_at(&h, 16) as u64 | (u32_at(&h, 20) as u64) << 32) as i64;
    (ok && (1..=98).contains(&loc)).then_some((loc, time))
}

/// parties du joueur, la plus récente d'abord (sans auto.sav)
pub fn list(game: &str) -> Vec<Partie> {
    dir(game).map(|d| list_in(&d)).unwrap_or_default()
}

pub fn list_in(d: &Path) -> Vec<Partie> {
    let mut v: Vec<Partie> = std::fs::read_dir(d)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    if !(name.starts_with("partie-") && name.ends_with(".sav")) {
                        return None;
                    }
                    let path = e.path();
                    let (location, time) = header(&path)?;
                    Some(Partie { path, location, time })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b.time.cmp(&a.time).then_with(|| b.path.cmp(&a.path)));
    v
}

/// l'image du jeu au moment de la sauvegarde
pub fn thumb(path: &Path) -> Option<crate::art::Rgba> {
    let b = std::fs::read(path).ok()?;
    if b.len() != SIZE {
        return None;
    }
    let pal = &b[HDR + STATE..HDR + STATE + 768];
    let pix = &b[HDR + STATE + 768..];
    let mut px = Vec::with_capacity(W * H * 4);
    for &i in pix {
        let c = i as usize * 3;
        px.extend_from_slice(&[pal[c], pal[c + 1], pal[c + 2], 255]);
    }
    Some(crate::art::Rgba { w: W, h: H, px })
}

/// copie la partie au format du jeu dans `dst` (SAVEGM.97)
pub fn export_state(path: &Path, dst: &Path) -> std::io::Result<()> {
    let b = std::fs::read(path)?;
    if b.len() != SIZE {
        return Err(std::io::Error::other("fichier de partie invalide"));
    }
    std::fs::write(dst, &b[HDR..HDR + STATE])
}

/// met le fichier à la corbeille (récupérable)
pub fn trash(path: &Path) -> bool {
    let p = path.display().to_string().replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName Microsoft.VisualBasic; \
         [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile('{p}', 'OnlyErrorDialogs', 'SendToRecycleBin')"
    );
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdin(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
        && !path.exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(loc: u32, time: i64) -> Vec<u8> {
        let mut b = vec![0u8; SIZE];
        b[0..8].copy_from_slice(MAGIC);
        b[8..12].copy_from_slice(&(HDR as u32).to_le_bytes());
        b[12..16].copy_from_slice(&loc.to_le_bytes());
        b[16..24].copy_from_slice(&time.to_le_bytes());
        b[24..28].copy_from_slice(&(STATE as u32).to_le_bytes());
        b[28..32].copy_from_slice(&(W as u32).to_le_bytes());
        b[32..36].copy_from_slice(&(H as u32).to_le_bytes());
        b[HDR] = 7; // premier octet de la partie
        b[HDR + STATE + 3] = 200; // couleur 1 : rouge 200
        b[HDR + STATE + 768] = 1; // premier pixel : couleur 1
        b
    }

    #[test]
    fn reads_parties() {
        let d = std::env::temp_dir().join(format!("dtr-parties-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("partie-20261205-140000.sav"), fake(32, 1_000)).unwrap();
        std::fs::write(d.join("partie-20261205-150000.sav"), fake(5, 2_000)).unwrap();
        std::fs::write(d.join("auto.sav"), fake(9, 3_000)).unwrap();
        std::fs::write(d.join("partie-20261205-160000.sav"), b"court").unwrap();
        let l = list_in(&d);
        assert_eq!(l.iter().map(|p| (p.location, p.time)).collect::<Vec<_>>(), vec![(5, 2_000), (32, 1_000)]);
        let t = thumb(&l[0].path).unwrap();
        assert_eq!((t.w, t.h, &t.px[0..4]), (320, 200, &[200u8, 0, 0, 255][..]));
        export_state(&l[0].path, &d.join("SAVEGM.97")).unwrap();
        let s = std::fs::read(d.join("SAVEGM.97")).unwrap();
        assert_eq!((s.len(), s[0]), (2000, 7));
        let _ = std::fs::remove_dir_all(&d);
    }
}
