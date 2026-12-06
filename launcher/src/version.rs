//! Version du jeu choisi (FR, EN, DE, ES, PL), reconnue par l'empreinte MD5 de TUCKER.EXE et de
//! INTRO.EXE, comme tools/version.py. Chaque version se compile à part : build\ pour la française,
//! build_xx\ pour les autres (voir build.bat et docs/VERSIONS.md).

use crate::Lang;
use std::path::{Path, PathBuf};

/// TUCKER.EXE -> version (mêmes empreintes que tools/version.py)
const TUCKER: [(&str, Lang); 5] = [
    ("27e2fc60dc9ee161ebeb65ac14b7f145", Lang::Fr), // CD français (26/11/1996)
    ("4fd8130f0416b06eba817cc20f5bc1d2", Lang::En), // version anglaise (07/06/1996)
    ("986be438689b790880be5e0c7012a658", Lang::Es), // version espagnole (28/01/1997)
    ("1a7682b53f4541ac478a96948537be49", Lang::Pl), // réédition polonaise (code espagnol)
    ("5942bae6977bebfd74ee284f3d54bec3", Lang::De), // version allemande (12/01/1997)
];
const INTRO_FR: &str = "056db10c9e41b1eb2ee6e1f7efe96fce";
const INTRO_DE: &str = "a5fc4e800af8a29242ad55b01aa54242";

#[derive(Clone, Debug, PartialEq)]
pub enum Detect {
    Ok(Lang),
    /// TUCKER.EXE inconnu : ses adresses ne sont pas connues (empreinte)
    Unknown(String),
    /// INTRO.EXE ne correspond pas à la version de TUCKER.EXE
    BadIntro(Lang),
}

pub fn detect(game_dir: &Path) -> Detect {
    let Some(Ok(t)) = crate::plat::find_nocase(game_dir, "TUCKER.EXE").map(std::fs::read) else { return Detect::Unknown(String::new()) };
    let sum = hex(&md5(&t));
    let Some(&(_, v)) = TUCKER.iter().find(|(h, _)| *h == sum) else { return Detect::Unknown(sum) };
    if let Some(Ok(i)) = crate::plat::find_nocase(game_dir, "INTRO.EXE").map(std::fs::read) {
        let want = if v == Lang::De { INTRO_DE } else { INTRO_FR };
        if hex(&md5(&i)) != want {
            return Detect::BadIntro(v);
        }
    }
    Detect::Ok(v)
}

/// dossier de compilation de la version : build pour la française, build_xx pour les autres
pub fn build_dir(root: &Path, v: Lang) -> PathBuf {
    root.join(if v == Lang::Fr { "build".to_string() } else { format!("build_{}", v.code()) })
}

/// sauvegardes de la version : saves pour la française (comme avant), saves_xx pour les autres,
/// pour qu'une version n'écrase pas les parties d'une autre
pub fn saves_dir(root: &Path, v: Lang) -> PathBuf {
    root.join(if v == Lang::Fr { "saves".to_string() } else { format!("saves_{}", v.code()) })
}

fn hex(d: &[u8; 16]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// MD5 (RFC 1321), pour reconnaître les exécutables sans dépendance de plus
pub fn md5(data: &[u8]) -> [u8; 16] {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    let k: Vec<u32> = (0..64).map(|i| ((i as f64 + 1.0).sin().abs() * 4294967296.0) as u32).collect();
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64).wrapping_mul(8)).to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) = (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in msg.chunks(64) {
        let m: Vec<u32> = chunk.chunks(4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])).collect();
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let f = f.wrapping_add(a).wrapping_add(k[i]).wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f.rotate_left(S[i]));
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = [0u8; 16];
    for (i, v) in [a0, b0, c0, d0].iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_vectors() {
        assert_eq!(hex(&md5(b"")), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hex(&md5(b"The quick brown fox jumps over the lazy dog")), "9e107d9d372bb6826bd81d3542a419d6");
        assert_eq!(hex(&md5(&[b'a'; 1000])), "cabe45dcc9ae5b66ba86600cca6b8ba8");
    }

    /// avec les jeux extraits à côté du projet (..\extracted\xx\TUCKER), comme dans docs/VERSIONS.md
    #[test]
    fn detects_extracted_games() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("extracted");
        for (dir, want) in [("iso", Lang::Fr), ("en", Lang::En), ("de", Lang::De), ("es", Lang::Es), ("pl", Lang::Pl)] {
            let d = base.join(dir).join("TUCKER");
            if d.join("TUCKER.EXE").is_file() {
                assert_eq!(detect(&d), Detect::Ok(want), "{}", d.display());
            }
        }
    }

    /// même table que le traducteur (recomp/src/version.rs), qui reconnaît la version pour build_zig.bat :
    /// une empreinte ajoutée d'un côté doit l'être de l'autre
    #[test]
    fn same_table_as_translator() {
        let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("recomp").join("src").join("version.rs");
        let Ok(src) = std::fs::read_to_string(&f) else { return }; // launcher compilé hors du projet
        for (h, v) in TUCKER {
            assert!(src.contains(&format!("(\"{h}\", \"{}\")", v.code())), "{h} ({}) absent de {}", v.code(), f.display());
        }
        assert_eq!(src.lines().filter(|l| l.trim_start().starts_with("(\"") && l.contains("\", \"")).count(), TUCKER.len(), "nombre d'empreintes");
        for h in [INTRO_FR, INTRO_DE] {
            assert!(src.contains(h), "{h} absent de {}", f.display());
        }
    }

    #[test]
    fn build_dirs() {
        let r = Path::new("R");
        assert_eq!(build_dir(r, Lang::Fr), Path::new("R").join("build"));
        assert_eq!(build_dir(r, Lang::Pl), Path::new("R").join("build_pl"));
    }
}
