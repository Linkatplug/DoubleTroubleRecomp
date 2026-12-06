//! Agrandissement d'un dossier d'images par Upscayl, **par morceaux et par paquets** (création du pack HD).
//!
//! - **Morceaux.** Upscayl (Real-ESRGAN, Vulkan) n'a ni pause ni bridage : une fois une image commencée, il
//!   enchaîne toutes ses tuiles sans rendre la main. Une planche de sprites de 1024×1024 occupait ainsi la
//!   carte graphique de longues secondes d'affilée, et le pilote pouvait se réinitialiser (écrans noirs).
//!   Chaque image plus grande qu'un morceau est donc découpée, avec une marge recouverte que l'on retire au
//!   recollage (pas de couture).
//! - **Paquets.** Chaque lancement d'Upscayl coûte cher au processeur (environ 16 s de temps processeur, une
//!   dizaine de cœurs pendant 1,5 s : compilation de ses programmes pour la carte, chargement du modèle). Les
//!   morceaux partent donc par paquets (un dossier par lancement : `lot` morceaux au plus, de plusieurs images
//!   si elles sont petites), en priorité basse, avec une pause après chaque paquet.
//! - **Arrêt au premier échec.** Sur une RTX 5070, Upscayl a provoqué des erreurs mémoire de la carte
//!   (« MMU Fault », nvlddmkm 13 et 153) ; relancer un morceau raté sur un pilote en défaut a fini en écrans
//!   noirs (redémarrage forcé). Donc : au premier morceau raté (image absente, vide ou de travers), ou dès que
//!   le journal de Windows montre une erreur du pilote graphique depuis le début (nvlddmkm, Display), on
//!   s'arrête, sans rien relancer sur la carte.
//! - **Reprise.** Une image déjà présente dans la destination, à la bonne taille, est sautée : relancer la
//!   création (ou « Compléter les sprites ») reprend à la première image manquante ; un nouvel échec arrête
//!   de nouveau, sans rien perdre.
//! - **Images qui font tomber le pilote.** Sur la RTX 5070 de l'utilisateur, Upscayl fait tomber le pilote
//!   d'un coup (écrans noirs, rien dans le journal) toujours sur les mêmes planches (A35_03, A35_05, A35_06 :
//!   bandes de 1024×~135). Avant chaque lancement, la liste des images du paquet est écrite dans
//!   `DESTINATION/.upscayl_en_cours` ; elle est effacée après le paquet. Si on la retrouve au démarrage, le
//!   passage précédent s'est arrêté net pendant ces images : elles sont agrandies par le processeur (Scale2x,
//!   sans carte graphique), et la suite continue avec Upscayl. Un plantage ne se produit donc qu'une fois par
//!   image.
//!
//! Le journal reçoit des lignes « @progression FAIT TOTAL » (morceaux), lues par la barre de progression du
//! launcher. Voir docs/TEXTURES.md.
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// pixels d'origine ajoutés autour d'un morceau, retirés au recollage
const MARGE: usize = 16;
/// taille des tuiles d'Upscayl
const TUILE: u32 = 128;

/// date UTC au format du journal de Windows (2026-12-06T14:09:38.000Z)
#[cfg(windows)]
fn date_utc(t: std::time::SystemTime) -> String {
    let s = t.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let (jours, rem) = (s.div_euclid(86400), s.rem_euclid(86400));
    // jours depuis 1970 → date civile (algorithme de H. Hinnant)
    let z = jours + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.000Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// erreur du pilote graphique dans le journal système de Windows depuis `depuis` (nvlddmkm : réinitialisation,
/// erreur mémoire de la carte ; Display : pilote qui ne répondait plus). None : rien, ou journal illisible.
#[cfg(windows)]
pub fn erreur_pilote(depuis: std::time::SystemTime) -> Option<String> {
    use std::os::windows::process::CommandExt;
    let q = format!(
        "/q:*[System[(Provider[@Name='nvlddmkm'] or Provider[@Name='Display']) and TimeCreated[@SystemTime>='{}']]]",
        date_utc(depuis)
    );
    let out = Command::new("wevtutil")
        .args(["qe", "System", &q, "/c:1", "/rd:true", "/f:text"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    let t = String::from_utf8_lossy(&out.stdout);
    let champ = |k: &str| t.lines().find_map(|l| l.trim().strip_prefix(k).map(|v| v.trim().to_string())).unwrap_or_default();
    (out.status.success() && !t.trim().is_empty()).then(|| format!("{} {}", champ("Source:"), champ("Event ID:")))
}

#[cfg(not(windows))]
pub fn erreur_pilote(_depuis: std::time::SystemTime) -> Option<String> {
    None
}

pub struct Reglages {
    pub bin: PathBuf,
    pub modele: String,
    /// facteur final : 2, 3 ou 4
    pub echelle: u32,
    /// côté d'un morceau, en pixels d'origine
    pub morceau: usize,
    /// pause après chaque lancement d'Upscayl, en millisecondes
    pub pause_ms: u64,
    /// morceaux au plus par lancement d'Upscayl
    pub lot: usize,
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

/// un lancement d'Upscayl sur un dossier (tous ses PNG) ; les images de sortie sont vérifiées ensuite
fn upscayl(r: &Reglages, modeles: &Path, entree: &Path, sortie: &Path, tuile: u32, pid: &AtomicU32) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(sortie);
    std::fs::create_dir_all(sortie).map_err(|e| e.to_string())?;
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
    let _ = child.wait();
    pid.store(0, Ordering::SeqCst);
    Ok(())
}

/// Scale2x (EPX) sur une image RGBA : chaque pixel devient 2×2 selon ses voisins (comme tools/hd_export.py)
fn scale2x(w: usize, h: usize, px: &[u8]) -> Vec<u8> {
    let p = |x: usize, y: usize| -> u32 { u32::from_le_bytes(px[(y * w + x) * 4..(y * w + x) * 4 + 4].try_into().unwrap()) };
    let mut out = vec![0u8; w * h * 16];
    let w2 = 2 * w;
    for y in 0..h {
        for x in 0..w {
            let e = p(x, y);
            let a = p(x, y.saturating_sub(1));
            let b = p((x + 1).min(w - 1), y);
            let c = p(x.saturating_sub(1), y);
            let d = p(x, (y + 1).min(h - 1));
            let mut e0 = e;
            let mut e1 = e;
            let mut e2 = e;
            let mut e3 = e;
            if c == a && c != d && a != b {
                e0 = a;
            }
            if a == b && a != c && b != d {
                e1 = b;
            }
            if d == c && d != b && c != a {
                e2 = c;
            }
            if b == d && b != a && d != c {
                e3 = d;
            }
            for (dx, dy, v) in [(0, 0, e0), (1, 0, e1), (0, 1, e2), (1, 1, e3)] {
                let o = ((2 * y + dy) * w2 + 2 * x + dx) * 4;
                out[o..o + 4].copy_from_slice(&v.to_le_bytes());
            }
        }
    }
    out
}

/// agrandissement sans carte graphique : Scale2x une ou deux fois (×2, ×4), plus proche voisin pour ×3
fn agrandir_processeur(w: usize, h: usize, px: &[u8], s: usize) -> Vec<u8> {
    match s {
        2 => scale2x(w, h, px),
        4 => scale2x(2 * w, 2 * h, &scale2x(w, h, px)),
        _ => {
            let (ow, oh) = (w * s, h * s);
            let mut out = vec![0u8; ow * oh * 4];
            for y in 0..oh {
                for x in 0..ow {
                    let (a, b) = ((y * ow + x) * 4, ((y / s) * w + x / s) * 4);
                    out[a..a + 4].copy_from_slice(&px[b..b + 4]);
                }
            }
            out
        }
    }
}

/// une image en cours : source, toile agrandie, morceaux restants
struct Image {
    rel: PathBuf,
    w: usize,
    px: Vec<u8>,
    alpha: bool,
    toile: Vec<u8>,
    restants: usize,
}

/// un morceau : rectangle utile (x0, y0, ww, hh) et rectangle envoyé, marge comprise (mx0, my0, mw, mh)
#[derive(Clone, Copy)]
struct Morceau {
    image: usize,
    x0: usize,
    y0: usize,
    ww: usize,
    hh: usize,
    mx0: usize,
    my0: usize,
    mw: usize,
    mh: usize,
}

/// agrandit toutes les images de `src` (et SPRITES/, SHEETS/) dans `dst`, puis supprime `src`.
/// `log` reçoit les lignes du journal ; `stop` (bouton Arrêter) est lu entre deux lancements ; `pid` reçoit le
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
    let lot = r.lot.max(1);
    log(format!(
        "Upscayl ({}, ×{}) : {} image(s), {} morceau(x) de {} px au plus, {} par lancement, pause {} ms",
        r.modele,
        r.echelle,
        liste.len(),
        total,
        r.morceau,
        lot,
        r.pause_ms
    ));
    log(format!("@progression 0 {total}"));
    // erreurs du pilote graphique : seulement celles survenues pendant ce travail (une erreur d'avant, déjà
    // passée, ne doit pas empêcher de reprendre)
    let debut = std::time::SystemTime::now();
    let mut deja = 0usize;
    // passage précédent arrêté net (pilote tombé) pendant ces images : elles passeront par le processeur
    let marque = dst.join(".upscayl_en_cours");
    let suspectes: Vec<PathBuf> = std::fs::read_to_string(&marque)
        .map(|t| t.lines().filter(|l| !l.trim().is_empty()).map(PathBuf::from).collect())
        .unwrap_or_default();
    if !suspectes.is_empty() {
        let noms: Vec<String> = suspectes.iter().map(|p| p.display().to_string().replace('\\', "/")).collect();
        log(format!(
            "Le passage précédent s'est arrêté net pendant : {} (pilote graphique tombé ?). Ces images seront agrandies \
             par le processeur (Scale2x), sans carte graphique ; la suite continue avec Upscayl.",
            noms.join(", ")
        ));
    }
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    let tmp = src.join(".morceaux");
    let (d_in, d_out) = (tmp.join("entree"), tmp.join("sortie"));
    let s = r.echelle as usize;
    let mut en_cours: HashMap<usize, Image> = HashMap::new();
    let mut attente: VecDeque<Morceau> = VecDeque::new();
    let mut suivante = 0usize;
    let (mut fait, mut ecrites) = (0usize, 0usize);
    loop {
        // remplir un paquet : morceaux en attente, puis ceux des images suivantes
        while attente.len() < lot && suivante < liste.len() {
            let i = suivante;
            suivante += 1;
            let (w, h) = tailles[i];
            let nom = liste[i].display().to_string().replace('\\', "/");
            // reprise : image déjà agrandie à la bonne taille lors d'un passage précédent
            if w > 0 && taille_png(&dst.join(&liste[i])) == Some((w * s, h * s)) {
                fait += nb_morceaux(w, h, r.morceau);
                deja += 1;
                continue;
            }
            let Some(img) = crate::mods::load_png(&src.join(&liste[i])).filter(|g| (g.w, g.h) == (w, h) && w > 0 && h > 0) else {
                log(format!("{nom} : illisible, ignorée"));
                fait += nb_morceaux(w, h, r.morceau);
                continue;
            };
            if suspectes.contains(&liste[i]) {
                let out = dst.join(&liste[i]);
                if let Some(p) = out.parent() {
                    std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                let alpha = img.px.chunks(4).any(|c| c[3] != 255);
                ecrire_png(&out, w * s, h * s, &agrandir_processeur(w, h, &img.px, s), alpha)?;
                log(format!("{nom} : agrandie par le processeur (Scale2x)"));
                ecrites += 1;
                fait += nb_morceaux(w, h, r.morceau);
                log(format!("@progression {fait} {total}"));
                continue;
            }
            let (cx, cy) = (coupes(w, r.morceau), coupes(h, r.morceau));
            let decoupe = cx.len() * cy.len() > 1;
            if decoupe {
                log(format!("{nom} : {w}×{h}, {} morceaux", cx.len() * cy.len()));
            }
            let m = if decoupe { MARGE } else { 0 };
            for &(y0, hh) in &cy {
                for &(x0, ww) in &cx {
                    let (mx0, my0) = (x0.saturating_sub(m), y0.saturating_sub(m));
                    let (mx1, my1) = ((x0 + ww + m).min(w), (y0 + hh + m).min(h));
                    attente.push_back(Morceau { image: i, x0, y0, ww, hh, mx0, my0, mw: mx1 - mx0, mh: my1 - my0 });
                }
            }
            en_cours.insert(
                i,
                Image {
                    rel: liste[i].clone(),
                    w,
                    alpha: img.px.chunks(4).any(|c| c[3] != 255),
                    toile: vec![0u8; w * s * h * s * 4],
                    restants: cx.len() * cy.len(),
                    px: img.px,
                },
            );
        }
        if attente.is_empty() {
            break;
        }
        let paquet: Vec<Morceau> = attente.drain(..attente.len().min(lot)).collect();
        if stop.load(Ordering::SeqCst) {
            return Err("arrêté".into());
        }
        let _ = std::fs::remove_dir_all(&d_in);
        std::fs::create_dir_all(&d_in).map_err(|e| e.to_string())?;
        for (j, mo) in paquet.iter().enumerate() {
            let img = &en_cours[&mo.image];
            let mut px = Vec::with_capacity(mo.mw * mo.mh * 4);
            for y in mo.my0..mo.my0 + mo.mh {
                px.extend_from_slice(&img.px[(y * img.w + mo.mx0) * 4..(y * img.w + mo.mx0 + mo.mw) * 4]);
            }
            ecrire_png(&d_in.join(format!("{j:04}.png")), mo.mw, mo.mh, &px, true)?;
        }
        let mut dans_paquet: Vec<String> = paquet.iter().map(|mo| en_cours[&mo.image].rel.display().to_string()).collect();
        dans_paquet.dedup();
        std::fs::write(&marque, dans_paquet.join("\n")).map_err(|e| e.to_string())?;
        upscayl(r, &modeles, &d_in, &d_out, TUILE, pid)?;
        std::thread::sleep(std::time::Duration::from_millis(r.pause_ms));
        if stop.load(Ordering::SeqCst) {
            // arrêt demandé : pas un plantage, ces images ne sont pas suspectes
            let _ = std::fs::remove_file(&marque);
            return Err("arrêté".into());
        }
        // le pilote graphique a-t-il signalé une erreur pendant ce travail ? Alors on s'arrête tout de suite :
        // relancer quoi que ce soit sur la carte peut finir en écrans noirs
        if let Some(e) = erreur_pilote(debut) {
            return Err(format!(
                "le pilote de la carte graphique a signalé une erreur ({e}) : arrêt, rien n'est relancé sur la carte. \
                 {ecrites} image(s) faites dans ce passage, gardées. Attendez que l'écran soit normal (ou redémarrez), \
                 fermez les jeux et applis 3D, puis relancez pour reprendre à la première image manquante ; si ça \
                 recommence, essayez « Carte graphique modeste », un autre modèle, ou la méthode Processeur."
            ));
        }
        for (j, mo) in paquet.iter().enumerate() {
            // Upscayl rend parfois une image absente, vide ou de travers sans signaler d'erreur : arrêt aussi
            let bon = crate::mods::load_png(&d_out.join(format!("{j:04}.png"))).filter(|o| {
                let img = &en_cours[&mo.image];
                let vide_source = (mo.my0..mo.my0 + mo.mh)
                    .all(|y| img.px[(y * img.w + mo.mx0) * 4..(y * img.w + mo.mx0 + mo.mw) * 4].chunks(4).all(|c| c[3] == 0));
                o.w == mo.mw * s && o.h == mo.mh * s && (vide_source || o.px.chunks(4).any(|c| c[3] != 0))
            });
            let Some(o) = bon else {
                let nom = en_cours[&mo.image].rel.display().to_string().replace('\\', "/");
                return Err(format!(
                    "Upscayl a raté un morceau de {nom} : arrêt, rien n'est relancé sur la carte. {ecrites} image(s) \
                     faites dans ce passage, gardées. Relancez pour reprendre à {nom} ; si ça recommence, essayez \
                     « Carte graphique modeste », un autre modèle, ou la méthode Processeur."
                ));
            };
            // recollage : partie intérieure du morceau agrandi, sans la marge
            let img = en_cours.get_mut(&mo.image).unwrap();
            let ow = img.w * s;
            let (ix, iy) = ((mo.x0 - mo.mx0) * s, (mo.y0 - mo.my0) * s);
            for y in 0..mo.hh * s {
                let a = ((iy + y) * o.w + ix) * 4;
                let b = ((mo.y0 * s + y) * ow + mo.x0 * s) * 4;
                img.toile[b..b + mo.ww * s * 4].copy_from_slice(&o.px[a..a + mo.ww * s * 4]);
            }
            img.restants -= 1;
        }
        // paquet réussi : ses images ne sont pas suspectes (un échec détecté plus haut garde la marque : la
        // prochaine fois, ces images passeront par le processeur)
        let _ = std::fs::remove_file(&marque);
        fait += paquet.len();
        log(format!("@progression {fait} {total}"));
        // images terminées, dans l'ordre
        let mut finies: Vec<usize> = en_cours.iter().filter(|(_, g)| g.restants == 0).map(|(&i, _)| i).collect();
        finies.sort();
        for i in finies {
            let img = en_cours.remove(&i).unwrap();
            let out = dst.join(&img.rel);
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            let h = img.px.len() / 4 / img.w;
            ecrire_png(&out, img.w * s, h * s, &img.toile, img.alpha)?;
            ecrites += 1;
        }
    }
    if deja > 0 {
        log(format!("{deja} image(s) déjà faites lors d'un passage précédent, gardées"));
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

    /// avec un faux upscayl-bin (plus proche voisin, mode dossier ; DTR_FAUX_UPSCAYL=chemin) : le recollage
    /// des morceaux doit donner exactement l'image agrandie d'un bloc (aucune couture), avec des paquets qui
    /// mélangent plusieurs images ; la progression aller jusqu'au bout ; le dossier de travail disparaître ;
    /// une panne répétée (images vides) arrêter le lot ; un nombre de lancements réduit par les paquets
    #[test]
    fn agrandit_par_morceaux() {
        let Some(bin) = std::env::var_os("DTR_FAUX_UPSCAYL").map(PathBuf::from) else { return };
        let base = std::env::temp_dir().join(format!("dtr_upscale_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (src, dst) = (base.join("src"), base.join("dst"));
        // décor RGB 320×200, planche de sprites 1000×700 avec du transparent, planches 320×200 et 100×80
        let motif = |w: usize, h: usize, transparent: bool| -> Vec<u8> {
            (0..w * h)
                .flat_map(|i| {
                    let (x, y) = (i % w, i / w);
                    let a = if transparent && (x / 50 + y / 30) % 3 == 0 { 0 } else { 255 };
                    [(x * 7 % 256) as u8, (y * 13 % 256) as u8, ((x ^ y) % 256) as u8, a]
                })
                .collect()
        };
        let images = [
            ("LOC01.png", 320, 200, false),
            ("SPRITES/A01_04.png", 1000, 700, true),
            ("SHEETS/BUD_1.png", 320, 200, true),
            ("SHEETS/POINTER.png", 100, 80, true),
        ];
        let ecrire = || {
            for (n, w, h, t) in images {
                let p = src.join(n);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                ecrire_png(&p, w, h, &motif(w, h, t), t).unwrap();
            }
        };
        ecrire();
        let journal = base.join("appels.txt");
        std::env::set_var("FAUX_UPSCAYL_JOURNAL", &journal);
        let r = Reglages { bin, modele: "digital-art-4x".into(), echelle: 2, morceau: 256, pause_ms: 0, lot: 8 };
        let lignes = std::sync::Mutex::new(Vec::new());
        let log = |s: String| lignes.lock().unwrap().push(s);
        let (stop, pid) = (AtomicBool::new(false), AtomicU32::new(0));
        assert_eq!(agrandir(&src, &dst, &r, &log, &stop, &pid), Ok(4));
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
        // morceaux de 256 au plus : 320×200 → 2, 1000×700 → 4 × 3, 320×200 → 2, 100×80 → 1 : 17 morceaux,
        // en paquets de 8 : 3 lancements d'Upscayl (au lieu de 17)
        let l = lignes.lock().unwrap().clone();
        let p: Vec<usize> = l.iter().filter_map(|s| s.strip_prefix("@progression ")?.split(' ').next()?.parse().ok()).collect();
        assert!(l.contains(&"@progression 17 17".to_string()), "{l:?}");
        assert!(p.windows(2).all(|w| w[0] <= w[1]), "{p:?}");
        let appels = || std::fs::read_to_string(&journal).unwrap_or_default().lines().count();
        assert_eq!(appels(), 3);
        // reprise : tout est déjà fait → aucun lancement ; une image supprimée → elle seule est refaite
        ecrire();
        assert_eq!(agrandir(&src, &dst, &r, &log, &stop, &pid), Ok(0));
        assert_eq!(appels(), 3);
        assert!(lignes.lock().unwrap().iter().any(|l| l.starts_with("4 image(s) déjà faites")));
        std::fs::remove_file(dst.join("SPRITES/A01_04.png")).unwrap();
        ecrire();
        assert_eq!(agrandir(&src, &dst, &r, &log, &stop, &pid), Ok(1));
        assert_eq!(appels(), 3 + 2, "12 morceaux de A01_04 en paquets de 8");
        // panne : Upscayl rend des images vides → arrêt dès le premier paquet, rien n'est relancé, rien d'écrit
        ecrire();
        let dst2 = base.join("dst2");
        std::env::set_var("FAUX_UPSCAYL_VIDE", "1");
        let res = agrandir(&src, &dst2, &r, &log, &stop, &pid);
        std::env::remove_var("FAUX_UPSCAYL_VIDE");
        std::env::remove_var("FAUX_UPSCAYL_JOURNAL");
        assert!(res.as_ref().is_err_and(|e| e.contains("a raté un morceau de LOC01.png")), "{res:?}");
        assert_eq!(appels(), 3 + 2 + 1, "un seul lancement avant l'arrêt");
        assert!(!dst2.join("LOC01.png").exists());
        // la marque du paquet est restée (comme après un plantage net) : au passage suivant, ses images passent
        // par le processeur, la suite par Upscayl, et la marque disparaît
        let marque = std::fs::read_to_string(dst2.join(".upscayl_en_cours")).unwrap();
        assert!(marque.lines().any(|l| l == "LOC01.png"), "{marque}");
        ecrire();
        assert_eq!(agrandir(&src, &dst2, &r, &log, &stop, &pid), Ok(4));
        assert!(!dst2.join(".upscayl_en_cours").exists());
        let l = lignes.lock().unwrap().clone();
        assert!(l.iter().any(|s| s == "LOC01.png : agrandie par le processeur (Scale2x)"), "{l:?}");
        let o = crate::mods::load_png(&dst2.join("LOC01.png")).unwrap();
        assert_eq!((o.w, o.h), (640, 400));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(windows)]
    #[test]
    fn journal_du_pilote() {
        use std::time::{Duration, UNIX_EPOCH};
        assert_eq!(date_utc(UNIX_EPOCH), "1970-01-01T00:00:00.000Z");
        assert_eq!(date_utc(UNIX_EPOCH + Duration::from_secs(951_782_400 + 3_723)), "2000-02-29T01:02:03.000Z");
        // rien ne peut venir du futur : la requête au journal marche et ne trouve rien
        assert_eq!(erreur_pilote(std::time::SystemTime::now() + Duration::from_secs(3600)), None);
    }

    #[test]
    fn repli_processeur() {
        // diagonale : Scale2x adoucit l'escalier (EPX), une image unie reste unie
        let (n, b) = ([0u8, 0, 0, 255], [255u8, 255, 255, 255]);
        let px: Vec<u8> = [b, n, n, b].concat();
        let o = scale2x(2, 2, &px);
        assert_eq!(o.len(), 4 * 4 * 4);
        assert_eq!(&o[4..8], &b, "coin du pixel noir (0,0) repris du voisin blanc");
        let uni = vec![7u8; 3 * 2 * 4];
        assert!(agrandir_processeur(3, 2, &uni, 4).iter().all(|&v| v == 7));
        assert_eq!(agrandir_processeur(3, 2, &uni, 3).len(), 9 * 6 * 4);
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
