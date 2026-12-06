//! Version du jeu reconnue par l'empreinte MD5 de TUCKER.EXE (et de INTRO.EXE) : portage de tools/version.py.
//! Les tables sont aussi dans tools/version.py et launcher/src/version.rs : une version ajoutée ici doit l'être
//! là-bas (le launcher pourra un jour utiliser cette bibliothèque à la place de sa copie).

use std::path::{Path, PathBuf};

/// TUCKER.EXE -> version
const TUCKER: [(&str, &str); 5] = [
    ("27e2fc60dc9ee161ebeb65ac14b7f145", "fr"), // CD français (26/11/1996)
    ("4fd8130f0416b06eba817cc20f5bc1d2", "en"), // version anglaise (07/06/1996)
    ("986be438689b790880be5e0c7012a658", "es"), // version espagnole (28/01/1997)
    ("1a7682b53f4541ac478a96948537be49", "pl"), // réédition polonaise : TUCKER.EXE espagnol, deux tailles de texte changées
    ("5942bae6977bebfd74ee284f3d54bec3", "de"), // version allemande (12/01/1997)
];
const INTRO_FR: &str = "056db10c9e41b1eb2ee6e1f7efe96fce";
const INTRO_DE: &str = "a5fc4e800af8a29242ad55b01aa54242";

/// jeu d'adresses (runtime/addr_<x>.h, listes runtime/*_<x>.txt) : la polonaise a le code de l'espagnole
pub fn addr_set(version: &str) -> &str {
    if version == "pl" { "es" } else { version }
}

/// « fr », « en », « es », « pl » ou « de » ; Err avec le message de version.py sinon
pub fn detect(folder: &Path) -> Result<&'static str, String> {
    let t = find_nocase(folder, "TUCKER.EXE");
    let data = std::fs::read(&t).map_err(|_| format!("TUCKER.EXE introuvable dans {}", folder.display()))?;
    let sum = hex(&md5(&data));
    let Some(&(_, v)) = TUCKER.iter().find(|(h, _)| *h == sum) else {
        return Err(format!("version de TUCKER.EXE non reconnue ({sum}) : ses adresses ne sont pas connues"));
    };
    if let Ok(i) = std::fs::read(find_nocase(folder, "INTRO.EXE")) {
        let got = hex(&md5(&i));
        if got != if v == "de" { INTRO_DE } else { INTRO_FR } {
            return Err(format!("INTRO.EXE inattendu pour la version {v} ({got})"));
        }
    }
    Ok(v)
}

/// `folder/name`, ou le fichier du même nom à la casse près (ISO montée sous Linux : noms souvent en
/// minuscules) ; `folder/name` tel quel si rien ne correspond
pub fn find_nocase(folder: &Path, name: &str) -> PathBuf {
    let p = folder.join(name);
    if p.exists() {
        return p;
    }
    if let Ok(rd) = std::fs::read_dir(folder) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
                return e.path();
            }
        }
    }
    p
}

fn hex(d: &[u8; 16]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// MD5 (RFC 1321), sans dépendance de plus (même code que launcher/src/version.rs)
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

    #[test]
    fn addr() {
        assert_eq!(addr_set("pl"), "es");
        assert_eq!(addr_set("de"), "de");
    }

    #[test]
    fn nocase() {
        let d = std::env::temp_dir().join(format!("dtr_nocase_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("tucker.exe"), b"x").unwrap();
        let lu = std::fs::read(find_nocase(&d, "TUCKER.EXE"));
        let absent = find_nocase(&d, "INTRO.EXE");
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(lu.unwrap(), b"x");
        assert_eq!(absent.file_name().unwrap(), "INTRO.EXE");
    }
}
