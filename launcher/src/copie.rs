//! Copie du dossier TUCKER du CD du joueur, pour l'étape de préparation de RecompLauncher (recomp.rs) :
//! depuis une image .iso (ISO 9660, sans la monter : le Flatpak de RecompLauncher ne peut rien monter), une
//! archive .zip du CD (versions EN, ES, DE), le dossier du CD ou le dossier TUCKER lui-même.
//!
//! Le dossier copié est celui qui contient TUCKER.EXE (à la casse près), avec tout ce qu'il contient. Rien n'est
//! envoyé nulle part : la copie reste chez le joueur, dans le dossier de données du jeu.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};

/// pourquoi la copie n'a pas pu se faire
#[derive(Debug)]
pub enum Erreur {
    /// la copie donnée n'est pas celle du jeu : message pour le joueur
    PasLeJeu(String),
    /// lecture ou écriture impossible
    Io(String),
}

impl From<io::Error> for Erreur {
    fn from(e: io::Error) -> Self {
        Erreur::Io(e.to_string())
    }
}

/// avancement : fraction de 0 à 1 et nom du fichier en cours
pub type Avance<'a> = &'a mut dyn FnMut(f32, &str);

/// copie le dossier TUCKER de `src` (fichier .iso / .zip, ou dossier) dans `dest`, qui ne doit pas exister
pub fn copier(src: &Path, dest: &Path, avance: Avance) -> Result<(), Erreur> {
    if src.is_dir() {
        let Some(dir) = dossier_tucker(src) else {
            return Err(Erreur::PasLeJeu(format!("No TUCKER.EXE in this folder or in its TUCKER folder: {}", src.display())));
        };
        let total = taille_dossier(&dir);
        let mut fait = 0u64;
        return copier_dossier(&dir, dest, total.max(1), &mut fait, avance);
    }
    let mut f = File::open(src)?;
    let mut tete = [0u8; 4];
    let n = f.read(&mut tete)?;
    if n == 4 && &tete == b"PK\x03\x04" {
        return zip_copier(&mut f, dest, avance);
    }
    match Iso::ouvrir(f)? {
        Some(mut iso) => iso.copier(dest, avance),
        None => Err(Erreur::PasLeJeu(
            "This file is neither a CD image (.iso) nor a .zip. Give the .iso of the CD, a .zip of the CD, or the CD's folder.".into(),
        )),
    }
}

// ------------------------------------------------------------------ dossier

/// le dossier lui-même s'il contient TUCKER.EXE, sinon son sous-dossier TUCKER
pub fn dossier_tucker(d: &Path) -> Option<PathBuf> {
    if crate::plat::find_nocase(d, "TUCKER.EXE").is_some_and(|p| p.is_file()) {
        return Some(d.to_path_buf());
    }
    let sous = crate::plat::find_nocase(d, "TUCKER")?;
    crate::plat::find_nocase(&sous, "TUCKER.EXE").is_some_and(|p| p.is_file()).then_some(sous)
}

fn taille_dossier(d: &Path) -> u64 {
    std::fs::read_dir(d)
        .map(|it| {
            it.flatten()
                .map(|e| match e.file_type() {
                    Ok(t) if t.is_dir() => taille_dossier(&e.path()),
                    Ok(_) => e.metadata().map(|m| m.len()).unwrap_or(0),
                    Err(_) => 0,
                })
                .sum()
        })
        .unwrap_or(0)
}

fn copier_dossier(src: &Path, dest: &Path, total: u64, fait: &mut u64, avance: Avance) -> Result<(), Erreur> {
    std::fs::create_dir_all(dest)?;
    for e in std::fs::read_dir(src)? {
        let e = e?;
        let (de, nom) = (dest.join(e.file_name()), e.file_name().to_string_lossy().to_string());
        if e.file_type()?.is_dir() {
            copier_dossier(&e.path(), &de, total, fait, avance)?;
        } else {
            avance(*fait as f32 / total as f32, &nom);
            *fait += std::fs::copy(e.path(), &de)?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ ISO 9660

/// image ISO 9660 : .iso (secteurs de 2048 octets), ou image brute en secteurs de 2352 octets (.bin, mode 1 ou
/// mode 2 forme 1)
struct Iso {
    f: File,
    taille_secteur: u64,
    decalage: u64,
}

/// entrée d'un répertoire de l'image
struct Entree {
    nom: String,
    lba: u64,
    taille: u64,
    dossier: bool,
}

impl Iso {
    fn ouvrir(mut f: File) -> io::Result<Option<Iso>> {
        // descripteur de volume principal au secteur 16 : type 1, puis « CD001 »
        for (taille_secteur, decalage) in [(2048u64, 0u64), (2352, 16), (2352, 24)] {
            let mut b = [0u8; 6];
            if f.seek(SeekFrom::Start(16 * taille_secteur + decalage)).is_err() || f.read_exact(&mut b).is_err() {
                continue;
            }
            if b[0] == 1 && &b[1..6] == b"CD001" {
                return Ok(Some(Iso { f, taille_secteur, decalage }));
            }
        }
        Ok(None)
    }

    fn secteur(&mut self, lba: u64, out: &mut [u8; 2048]) -> io::Result<()> {
        self.f.seek(SeekFrom::Start(lba * self.taille_secteur + self.decalage))?;
        self.f.read_exact(out)
    }

    fn racine(&mut self) -> io::Result<Entree> {
        let mut s = [0u8; 2048];
        self.secteur(16, &mut s)?;
        lire_entree(&s[156..190]).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "ISO: no root directory"))
    }

    fn lister(&mut self, d: &Entree) -> io::Result<Vec<Entree>> {
        let mut v = Vec::new();
        let secteurs = d.taille.div_ceil(2048).min(4096);
        let mut s = [0u8; 2048];
        for i in 0..secteurs {
            self.secteur(d.lba + i, &mut s)?;
            let mut p = 0usize;
            while p < 2048 {
                let n = s[p] as usize;
                if n == 0 || p + n > 2048 {
                    break; // reste du secteur vide : les entrées continuent au secteur suivant
                }
                if let Some(e) = lire_entree(&s[p..p + n]) {
                    if e.nom != "." && e.nom != ".." {
                        v.push(e);
                    }
                }
                p += n;
            }
        }
        Ok(v)
    }

    /// le dossier qui contient TUCKER.EXE : la racine, ou un dossier jusqu'à deux niveaux plus bas
    fn trouver(&mut self, d: Entree, profondeur: u32) -> io::Result<Option<Entree>> {
        let enfants = self.lister(&d)?;
        if enfants.iter().any(|e| !e.dossier && e.nom.eq_ignore_ascii_case("TUCKER.EXE")) {
            return Ok(Some(d));
        }
        if profondeur == 0 {
            return Ok(None);
        }
        // le dossier TUCKER d'abord : c'est là qu'il est sur tous les CD connus
        let mut dossiers: Vec<Entree> = enfants.into_iter().filter(|e| e.dossier).collect();
        dossiers.sort_by_key(|e| !e.nom.eq_ignore_ascii_case("TUCKER"));
        for e in dossiers {
            if let Some(t) = self.trouver(e, profondeur - 1)? {
                return Ok(Some(t));
            }
        }
        Ok(None)
    }

    fn taille(&mut self, d: &Entree) -> io::Result<u64> {
        let mut t = 0;
        for e in self.lister(d)? {
            t += if e.dossier { self.taille(&e)? } else { e.taille };
        }
        Ok(t)
    }

    fn copier(&mut self, dest: &Path, avance: Avance) -> Result<(), Erreur> {
        let racine = self.racine()?;
        let Some(d) = self.trouver(racine, 2)? else {
            return Err(Erreur::PasLeJeu("This disc image has no TUCKER.EXE: it is not the Bud Tucker in Double Trouble CD.".into()));
        };
        let total = self.taille(&d)?.max(1);
        let mut fait = 0;
        self.copier_dossier(&d, dest, total, &mut fait, avance)
    }

    fn copier_dossier(&mut self, d: &Entree, dest: &Path, total: u64, fait: &mut u64, avance: Avance) -> Result<(), Erreur> {
        std::fs::create_dir_all(dest)?;
        for e in self.lister(d)? {
            let chemin = dest.join(&e.nom);
            if e.dossier {
                self.copier_dossier(&e, &chemin, total, fait, avance)?;
                continue;
            }
            avance(*fait as f32 / total as f32, &e.nom);
            let mut out = io::BufWriter::new(File::create(&chemin)?);
            let mut s = [0u8; 2048];
            let mut reste = e.taille;
            let mut lba = e.lba;
            while reste > 0 {
                self.secteur(lba, &mut s)?;
                let n = reste.min(2048) as usize;
                out.write_all(&s[..n])?;
                reste -= n as u64;
                lba += 1;
            }
            out.flush()?;
            *fait += e.taille;
        }
        Ok(())
    }
}

/// une entrée de répertoire ISO 9660 (enregistrement de longueur variable)
fn lire_entree(r: &[u8]) -> Option<Entree> {
    if r.len() < 34 {
        return None;
    }
    let lba = u32::from_le_bytes(r[2..6].try_into().ok()?) as u64;
    let taille = u32::from_le_bytes(r[10..14].try_into().ok()?) as u64;
    let dossier = r[25] & 2 != 0;
    let n = r[32] as usize;
    let brut = r.get(33..33 + n)?;
    let nom = match brut {
        [0] => ".".to_string(),
        [1] => "..".to_string(),
        _ => {
            // « TUCKER.EXE;1 » → « TUCKER.EXE » ; un nom sans extension garde parfois son point final
            let s = String::from_utf8_lossy(brut).to_string();
            let s = s.split(';').next().unwrap_or("").trim_end_matches('.').to_string();
            nom_sur(&s)?
        }
    };
    Some(Entree { nom, lba, taille, dossier })
}

/// un nom de fichier simple : ni chemin, ni « .. », ni caractère interdit
fn nom_sur(s: &str) -> Option<String> {
    let ok = !s.is_empty() && s != "." && s != ".." && !s.chars().any(|c| matches!(c, '/' | '\\' | ':' | '\0'));
    ok.then(|| s.to_string())
}

// ------------------------------------------------------------------ zip

/// un fichier de l'archive, d'après le répertoire central
struct Membre {
    nom: String,
    methode: u16,
    comp: u64,
    taille: u64,
    local: u64,
}

fn u16_at(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

fn zip_membres(f: &mut File) -> Result<Vec<Membre>, Erreur> {
    let invalide = || Erreur::Io("damaged or unsupported .zip archive".into());
    // fin du répertoire central : dans les 64 Kio + 22 octets de la fin
    let len = f.seek(SeekFrom::End(0))?;
    let debut = len.saturating_sub(65_557);
    let mut fin = vec![0u8; (len - debut) as usize];
    f.seek(SeekFrom::Start(debut))?;
    f.read_exact(&mut fin)?;
    let p = (0..fin.len().saturating_sub(21)).rev().find(|&i| u32_at(&fin, i) == 0x0605_4b50).ok_or_else(invalide)?;
    let nombre = u16_at(&fin, p + 10) as usize;
    let (taille_rc, depart_rc) = (u32_at(&fin, p + 12) as u64, u32_at(&fin, p + 16) as u64);
    if nombre == 0xFFFF || depart_rc == 0xFFFF_FFFF {
        return Err(Erreur::Io("ZIP64 archives are not supported: unpack it and give the folder".into()));
    }
    let mut rc = vec![0u8; taille_rc as usize];
    f.seek(SeekFrom::Start(depart_rc))?;
    f.read_exact(&mut rc)?;
    let mut v = Vec::with_capacity(nombre);
    let mut i = 0usize;
    while i + 46 <= rc.len() && u32_at(&rc, i) == 0x0201_4b50 {
        let (drapeaux, methode) = (u16_at(&rc, i + 8), u16_at(&rc, i + 10));
        let (comp, taille) = (u32_at(&rc, i + 20) as u64, u32_at(&rc, i + 24) as u64);
        let (n, x, c) = (u16_at(&rc, i + 28) as usize, u16_at(&rc, i + 30) as usize, u16_at(&rc, i + 32) as usize);
        let local = u32_at(&rc, i + 42) as u64;
        let nom = String::from_utf8_lossy(rc.get(i + 46..i + 46 + n).ok_or_else(invalide)?).replace('\\', "/");
        if drapeaux & 1 != 0 {
            return Err(Erreur::Io("encrypted .zip archives are not supported".into()));
        }
        v.push(Membre { nom, methode, comp, taille, local });
        i += 46 + n + x + c;
    }
    Ok(v)
}

/// chemin sûr sous `dest` pour le nom `rel` (séparé par des /) : jamais en dehors
fn chemin_sur(dest: &Path, rel: &str) -> Option<PathBuf> {
    let mut p = dest.to_path_buf();
    for part in rel.split('/').filter(|s| !s.is_empty()) {
        let part = nom_sur(part)?;
        if !matches!(Path::new(&part).components().next(), Some(Component::Normal(_))) {
            return None;
        }
        p.push(part);
    }
    Some(p)
}

fn zip_copier(f: &mut File, dest: &Path, avance: Avance) -> Result<(), Erreur> {
    let membres = zip_membres(f)?;
    // préfixe du dossier qui contient TUCKER.EXE (« TUCKER/ », « CD/TUCKER/ »…) : le plus court
    let prefixe = membres
        .iter()
        .filter_map(|m| {
            let (dir, base) = m.nom.rsplit_once('/').unwrap_or(("", m.nom.as_str()));
            base.eq_ignore_ascii_case("TUCKER.EXE").then(|| if dir.is_empty() { String::new() } else { format!("{dir}/") })
        })
        .min_by_key(|p| p.len());
    let Some(prefixe) = prefixe else {
        return Err(Erreur::PasLeJeu("This .zip has no TUCKER.EXE: it is not a copy of the Bud Tucker in Double Trouble CD.".into()));
    };
    let a_copier: Vec<&Membre> = membres
        .iter()
        .filter(|m| m.nom.len() > prefixe.len() && m.nom[..prefixe.len()].eq_ignore_ascii_case(&prefixe))
        .collect();
    let total = a_copier.iter().map(|m| m.taille).sum::<u64>().max(1);
    let mut fait = 0u64;
    std::fs::create_dir_all(dest)?;
    for m in a_copier {
        let rel = &m.nom[prefixe.len()..];
        let Some(chemin) = chemin_sur(dest, rel) else {
            return Err(Erreur::Io(format!("unsafe name in the .zip: {}", m.nom)));
        };
        if rel.ends_with('/') {
            std::fs::create_dir_all(&chemin)?;
            continue;
        }
        if let Some(parent) = chemin.parent() {
            std::fs::create_dir_all(parent)?;
        }
        avance(fait as f32 / total as f32, rel);
        // en-tête local : 30 octets, puis le nom et le champ extra (leurs longueurs peuvent différer du répertoire central)
        let mut h = [0u8; 30];
        f.seek(SeekFrom::Start(m.local))?;
        f.read_exact(&mut h)?;
        if u32_at(&h, 0) != 0x0403_4b50 {
            return Err(Erreur::Io(format!("damaged .zip archive near {}", m.nom)));
        }
        let saut = 30 + u16_at(&h, 26) as u64 + u16_at(&h, 28) as u64;
        f.seek(SeekFrom::Start(m.local + saut))?;
        let brut = (&mut *f).take(m.comp);
        let mut out = io::BufWriter::new(File::create(&chemin)?);
        let ecrit = match m.methode {
            0 => io::copy(&mut io::BufReader::new(brut), &mut out)?,
            8 => io::copy(&mut flate2::read::DeflateDecoder::new(io::BufReader::new(brut)), &mut out)?,
            x => return Err(Erreur::Io(format!("unsupported compression ({x}) in the .zip: unpack it and give the folder"))),
        };
        out.flush()?;
        if ecrit != m.taille {
            return Err(Erreur::Io(format!("damaged .zip archive: {} is incomplete", m.nom)));
        }
        fait += m.taille;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chemins_surs() {
        let d = Path::new("dest");
        assert_eq!(chemin_sur(d, "AUDIO/FX1.WAV"), Some(d.join("AUDIO").join("FX1.WAV")));
        assert_eq!(chemin_sur(d, "../x"), None);
        assert_eq!(chemin_sur(d, "a/../../x"), None);
        assert_eq!(chemin_sur(d, "C:x"), None);
    }

    #[test]
    fn noms_iso() {
        let mut r = vec![0u8; 34 + 12];
        r[0] = r.len() as u8;
        r[32] = 12;
        r[33..45].copy_from_slice(b"TUCKER.EXE;1");
        let e = lire_entree(&r).unwrap();
        assert_eq!(e.nom, "TUCKER.EXE");
        r[32] = 8;
        r[33..41].copy_from_slice(b"AUDIO.;1");
        assert_eq!(lire_entree(&r).unwrap().nom, "AUDIO");
        r[33..41].copy_from_slice(b"..;1\0\0\0\0");
        r[32] = 4;
        assert_eq!(lire_entree(&r).map(|e| e.nom), None); // « .. » comme nom de fichier : refusé
    }
}
