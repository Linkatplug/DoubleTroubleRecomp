//! Agrandissement d'un dossier d'images par Upscayl, **morceau par morceau** (création du pack HD).
//!
//! Upscayl (Real-ESRGAN, Vulkan) n'a ni pause ni bridage : une fois une image commencée, il enchaîne toutes ses
//! tuiles sans rendre la main. Une planche de sprites de 1024×1024 occupe ainsi la carte graphique plusieurs
//! dizaines de secondes d'affilée, et le pilote peut se réinitialiser (écrans noirs, erreur de la carte).
//! Ici, chaque image plus grande qu'un morceau est découpée, avec une marge recouverte que l'on retire au
//! recollage (pas de couture visible). Chaque morceau part seul à Upscayl, en priorité basse, suivi d'une pause :
//! la carte respire, et la progression avance morceau par morceau. Le journal reçoit des lignes
//! « @progression FAIT TOTAL », lues par la barre de progression du launcher. Voir docs/TEXTURES.md.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// pixels d'origine ajoutés autour d'un morceau, retirés au recollage
const MARGE: usize = 16;
/// tailles de tuile Upscayl essayées pour un morceau, de la plus grande à la plus petite
const TUILES: [u32; 3] = [128, 64, 32];
/// images ratées d'affilée avant d'arrêter (la carte graphique est sans doute en difficulté)
const ARRET: usize = 3;

pub struct Reglages {
    pub bin: PathBuf,
    pub modele: String,
    /// facteur final : 2, 3 ou 4
    pub echelle: u32,
    /// côté d'un morceau, en pixels d'origine
    pub morceau: usize,
    /// pause après chaque morceau, en millisecondes
    pub pause_ms: u64,
}

/// facteur d'un modèle Upscayl d'après son nom : « x2 », « 2x », « x2plus »… ; 4 sinon (modèles fournis)
pub fn echelle_modele(nom: &str) -> u32 {
    for mot in nom.to_ascii_lowercase().split(|c: char| !c.is_ascii_alphanumeric()) {
        for s in [2u32, 3, 4] {
            let (a, b) = (format!("x{s}"), format!("{s}x"));
            if mot == a || mot == b || (mot.starts_with(&a) && mot[a.len()..].chars().all(|c| c.is_ascii_alphabetic())) {
                return s;
            }
        }
    }
    4
}

/// découpe [0, n) en parts presque égales d'au plus `morceau` : (début, longueur)
fn coupes(n: usize, morceau: usize) -> Vec<(usize, usize)> {
    let k = n.div_ceil(morceau.max(1)).max(1);
    (0..k).map(|i| (n * i / k, n * (i + 1) / k - n * i / k)).collect()
}

/// taille d'une image PNG sans la décoder
fn taille_png(p: &Path) -> Option<(usize, usize)> {
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(p).ok()?));
    let r = dec.read_info().ok()?;
    let i = r.info();
    Some((i.width as usize, i.height as usize))
}

/// nombre de morceaux d'une image de w×h
fn nb_morceaux(w: usize, h: usize, morceau: usize) -> usize {
    coupes(w, morceau).len() * coupes(h, morceau).len()
}

fn ecrire_png(p: &Path, w: usize, h: usize, rgba: &[u8], alpha: bool) -> Result<(), String> {
    let f = std::fs::File::create(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    enc.set_color(if alpha { png::ColorType::Rgba } else { png::ColorType::Rgb });
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    if alpha {
        wr.write_image_data(rgba).map_err(|e| e.to_string())
    } else {
        let rgb: Vec<u8> = rgba.chunks(4).flat_map(|c| [c[0], c[1], c[2]]).collect();
        wr.write_image_data(&rgb).map_err(|e| e.to_string())
    }
}

/// images à agrandir, chemin relatif : racine (décors…), SPRITES, SHEETS
fn images(src: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    for sub in ["", "SPRITES", "SHEETS"] {
        let d = if sub.is_empty() { src.to_path_buf() } else { src.join(sub) };
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut f: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
            .filter_map(|p| p.strip_prefix(src).ok().map(Path::to_path_buf))
            .collect();
        f.sort();
        v.extend(f);
    }
    v
}

/// un appel à Upscayl sur un fichier ; vrai si l'image de sortie existe
fn upscayl(r: &Reglages, modeles: &Path, entree: &Path, sortie: &Path, tuile: u32, pid: &AtomicU32) -> Result<bool, String> {
    let _ = std::fs::remove_file(sortie);
    let mut c = Command::new(&r.bin);
    c.arg("-i").arg(entree).arg("-o").arg(sortie).arg("-m").arg(modeles).arg("-n").arg(&r.modele);
    c.args(["-z", &echelle_modele(&r.modele).to_string(), "-s", &r.echelle.to_string(), "-f", "png"]);
    c.args(["-t", &tuile.to_string(), "-j", "1:1:1"]);
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS : pas de console, l'affichage passe avant
        c.creation_flags(0x0800_0000 | 0x0000_4000);
    }
    let mut child = c.spawn().map_err(|e| format!("Upscayl : {e}"))?;
    pid.store(child.id(), Ordering::SeqCst);
    let st = child.wait();
    pid.store(0, Ordering::SeqCst);
    Ok(st.is_ok_and(|s| s.success()) && sortie.is_file())
}

/// agrandit toutes les images de `src` (et SPRITES/, SHEETS/) dans `dst`, puis supprime `src`.
/// `log` reçoit les lignes du journal ; `stop` (bouton Arrêter) est lu entre deux morceaux ; `pid` reçoit le
/// processus Upscayl en cours, pour que le bouton Arrêter le tue. Renvoie le nombre d'images écrites.
pub fn agrandir(src: &Path, dst: &Path, r: &Reglages, log: &dyn Fn(String), stop: &AtomicBool, pid: &AtomicU32) -> Result<usize, String> {
    let res = agrandir_dossier(src, dst, r, log, stop, pid);
    let _ = std::fs::remove_dir_all(src);
    res
}

fn agrandir_dossier(src: &Path, dst: &Path, r: &Reglages, log: &dyn Fn(String), stop: &AtomicBool, pid: &AtomicU32) -> Result<usize, String> {
    let modeles = r.bin.parent().and_then(Path::parent).map(|p| p.join("models")).ok_or("dossier models d'Upscayl introuvable")?;
    let liste = images(src);
    let tailles: Vec<(usize, usize)> = liste.iter().map(|f| taille_png(&src.join(f)).unwrap_or((0, 0))).collect();
    let total: usize = tailles.iter().map(|&(w, h)| nb_morceaux(w, h, r.morceau)).sum();
    log(format!(
        "Upscayl ({}, ×{}) : {} image(s), {} morceau(x) de {} px au plus, pause {} ms",
        r.modele,
        r.echelle,
        liste.len(),
        total,
        r.morceau,
        r.pause_ms
    ));
    log(format!("@progression 0 {total}"));
    let tmp = src.join(".morceaux");
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let (m_in, m_out) = (tmp.join("entree.png"), tmp.join("sortie.png"));
    let s = r.echelle as usize;
    let (mut fait, mut ecrites, mut ratees_suite) = (0usize, 0usize, 0usize);
    let mut ratees: Vec<String> = Vec::new();
    for (rel, &(w, h)) in liste.iter().zip(&tailles) {
        let nom = rel.display().to_string().replace('\\', "/");
        let Some(img) = crate::mods::load_png(&src.join(rel)) else {
            log(format!("{nom} : illisible, ignorée"));
            fait += nb_morceaux(w, h, r.morceau);
            continue;
        };
        let alpha = img.px.chunks(4).any(|c| c[3] != 255);
        let (cx, cy) = (coupes(w, r.morceau), coupes(h, r.morceau));
        let decoupe = cx.len() * cy.len() > 1;
        if decoupe {
            log(format!("{nom} : {w}×{h}, {} morceaux", cx.len() * cy.len()));
        }
        let debut = fait;
        let (ow, oh) = (w * s, h * s);
        let mut toile = vec![0u8; ow * oh * 4];
        let mut ok_image = true;
        'morceaux: for &(y0, hh) in &cy {
            for &(x0, ww) in &cx {
                if stop.load(Ordering::SeqCst) {
                    return Err("arrêté".into());
                }
                // morceau avec sa marge (seulement à l'intérieur de l'image)
                let m = if decoupe { MARGE } else { 0 };
                let (mx0, my0) = (x0.saturating_sub(m), y0.saturating_sub(m));
                let (mx1, my1) = ((x0 + ww + m).min(w), (y0 + hh + m).min(h));
                let (mw, mh) = (mx1 - mx0, my1 - my0);
                let mut px = Vec::with_capacity(mw * mh * 4);
                for y in my0..my1 {
                    px.extend_from_slice(&img.px[(y * w + mx0) * 4..(y * w + mx1) * 4]);
                }
                let vide_source = px.chunks(4).all(|c| c[3] == 0);
                ecrire_png(&m_in, mw, mh, &px, true)?;
                let mut resultat = None;
                for tuile in TUILES {
                    let ok = upscayl(r, &modeles, &m_in, &m_out, tuile, pid)?;
                    std::thread::sleep(std::time::Duration::from_millis(r.pause_ms));
                    if stop.load(Ordering::SeqCst) {
                        return Err("arrêté".into());
                    }
                    // Upscayl rend parfois une image vide sans signaler d'erreur : c'est un échec
                    if let Some(o) = ok.then(|| crate::mods::load_png(&m_out)).flatten() {
                        if o.w == mw * s && o.h == mh * s && (vide_source || o.px.chunks(4).any(|c| c[3] != 0)) {
                            resultat = Some(o);
                            break;
                        }
                    }
                }
                let Some(o) = resultat else {
                    ok_image = false;
                    break 'morceaux;
                };
                // recollage : partie intérieure du morceau agrandi, sans la marge
                let (ix, iy) = ((x0 - mx0) * s, (y0 - my0) * s);
                for y in 0..hh * s {
                    let a = ((iy + y) * o.w + ix) * 4;
                    let b = ((y0 * s + y) * ow + x0 * s) * 4;
                    toile[b..b + ww * s * 4].copy_from_slice(&o.px[a..a + ww * s * 4]);
                }
                fait += 1;
                log(format!("@progression {fait} {total}"));
            }
        }
        if ok_image {
            let out = dst.join(rel);
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            ecrire_png(&out, ow, oh, &toile, alpha)?;
            ecrites += 1;
            ratees_suite = 0;
        } else {
            // pas d'image vide ou partielle dans le pack : le jeu garde l'original ; ses morceaux restants comptent
            fait = debut + cx.len() * cy.len();
            log(format!("@progression {fait} {total}"));
            ratees.push(nom.clone());
            ratees_suite += 1;
            log(format!("{nom} : Upscayl a échoué, image laissée d'origine"));
            if ratees_suite >= ARRET {
                return Err(format!(
                    "{ratees_suite} images ratées d'affilée : arrêt pour ne pas surcharger la carte graphique. \
                     Fermez les jeux et applis 3D, cochez « Carte graphique modeste » ou choisissez Processeur, puis relancez."
                ));
            }
        }
    }
    if !ratees.is_empty() {
        log(format!("Upscayl a échoué pour {} image(s) : {}", ratees.len(), ratees.join(", ")));
    }
    log(format!("@progression {total} {total}"));
    log(format!("{ecrites} image(s) HD dans {}", dst.display()));
    Ok(ecrites)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modeles() {
        assert_eq!(echelle_modele("digital-art-4x"), 4);
        assert_eq!(echelle_modele("upscayl-lite-4x"), 4);
        assert_eq!(echelle_modele("realesrgan-x4plus"), 4);
        assert_eq!(echelle_modele("RealESRGAN_x2plus"), 2);
        assert_eq!(echelle_modele("realesr-animevideov3-x2"), 2);
        assert_eq!(echelle_modele("modele-3x"), 3);
        assert_eq!(echelle_modele("remacri"), 4);
    }

    /// avec un faux upscayl-bin (plus proche voisin, DTR_FAUX_UPSCAYL=chemin) : le recollage des morceaux doit
    /// donner exactement l'image agrandie d'un bloc (aucune couture), la progression aller jusqu'au bout, le
    /// dossier de travail disparaître ; une panne répétée (images vides) doit arrêter le lot
    #[test]
    fn agrandit_par_morceaux() {
        let Some(bin) = std::env::var_os("DTR_FAUX_UPSCAYL").map(PathBuf::from) else { return };
        let base = std::env::temp_dir().join(format!("dtr_upscale_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (src, dst) = (base.join("src"), base.join("dst"));
        // décor RGB 320×200, planche de sprites 1000×700 avec du transparent, planche PCX 320×200
        let motif = |w: usize, h: usize, transparent: bool| -> Vec<u8> {
            (0..w * h)
                .flat_map(|i| {
                    let (x, y) = (i % w, i / w);
                    let a = if transparent && (x / 50 + y / 30) % 3 == 0 { 0 } else { 255 };
                    [(x * 7 % 256) as u8, (y * 13 % 256) as u8, ((x ^ y) % 256) as u8, a]
                })
                .collect()
        };
        let images = [("LOC01.png", 320, 200, false), ("SPRITES/A01_04.png", 1000, 700, true), ("SHEETS/BUD_1.png", 320, 200, true)];
        for (n, w, h, t) in images {
            let p = src.join(n);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            ecrire_png(&p, w, h, &motif(w, h, t), t).unwrap();
        }
        let r = Reglages { bin, modele: "digital-art-4x".into(), echelle: 2, morceau: 256, pause_ms: 0 };
        let lignes = std::sync::Mutex::new(Vec::new());
        let log = |s: String| lignes.lock().unwrap().push(s);
        let (stop, pid) = (AtomicBool::new(false), AtomicU32::new(0));
        assert_eq!(agrandir(&src, &dst, &r, &log, &stop, &pid), Ok(3));
        assert!(!src.exists(), "dossier de travail supprimé");
        for (n, w, h, t) in images {
            let o = crate::mods::load_png(&dst.join(n)).unwrap();
            assert_eq!((o.w, o.h), (w * 2, h * 2), "{n}");
            let m = motif(w, h, t);
            for y in 0..o.h {
                for x in 0..o.w {
                    let (a, b) = ((y * o.w + x) * 4, ((y / 2) * w + x / 2) * 4);
                    assert_eq!(&o.px[a..a + 4], &m[b..b + 4], "{n} ({x},{y})");
                }
            }
        }
        let l = lignes.lock().unwrap().clone();
        // morceaux de 256 au plus : 320×200 → 2, 1000×700 → 4 × 3 ; la progression ne recule jamais
        let p: Vec<usize> = l.iter().filter_map(|s| s.strip_prefix("@progression ")?.split(' ').next()?.parse().ok()).collect();
        assert!(l.contains(&"@progression 16 16".to_string()), "{l:?}");
        assert!(p.windows(2).all(|w| w[0] <= w[1]), "{p:?}");
        assert_eq!(p.iter().filter(|&&v| v > 0 && v < 16).count(), 15);
        // panne : Upscayl rend des images vides ; arrêt après 3 images ratées, rien d'écrit
        for (n, w, h, t) in images {
            let p = src.join(n);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            ecrire_png(&p, w, h, &motif(w, h, t), t).unwrap();
        }
        let dst2 = base.join("dst2");
        std::env::set_var("FAUX_UPSCAYL_VIDE", "1");
        let res = agrandir(&src, &dst2, &r, &log, &stop, &pid);
        std::env::remove_var("FAUX_UPSCAYL_VIDE");
        assert!(res.as_ref().is_err_and(|e| e.contains("images ratées")), "{res:?}");
        assert!(!dst2.join("LOC01.png").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn decoupe() {
        assert_eq!(coupes(320, 384), vec![(0, 320)]);
        assert_eq!(coupes(1024, 384), vec![(0, 341), (341, 341), (682, 342)]);
        assert_eq!(nb_morceaux(1024, 1024, 384), 9);
        assert_eq!(nb_morceaux(320, 200, 384), 1);
        let c = coupes(1000, 256);
        assert_eq!(c.iter().map(|&(_, l)| l).sum::<usize>(), 1000);
        assert!(c.iter().all(|&(_, l)| l <= 256));
    }
}
