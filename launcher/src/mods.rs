//! Mods et pack HD, côté launcher : voir docs/MODS.md.
//! - un mod = un sous-dossier de mods/ (ignoré s'il commence par « _ » ou « . ») ;
//! - mod.ini [mod] name / author / description, lu seulement par le launcher ; game= : version du jeu
//!   dont viennent ses images (fr, en, de, es, pl ; fr si absente) : les images diffèrent d'une version à
//!   l'autre (textes dessinés), un mod ne sert qu'à sa version ;
//! - hd/*.png : décors HD ; hd/SHEETS/*.png, hd/SPRITES/*.png : sprites HD ; files/** : fichiers remplacés.
//! Les mods s'appliquent dans l'ordre alphabétique : pour un même fichier, le dernier l'emporte.

use std::path::{Path, PathBuf};

pub struct Mod {
    pub id: String,
    pub path: PathBuf,
    pub name: String,
    pub author: String,
    pub description: String,
    pub hd_images: usize,
    /// planches et fichiers SPR en HD (hd/SHEETS, hd/SPRITES)
    pub hd_sprites: usize,
    /// tous les fichiers SPR du jeu ont leur planche HD (au moins une page par fichier)
    pub hd_sprites_complete: bool,
    /// modèle Upscayl du pack (mod.ini model=, sinon déduit du nom hd_upscayl[_modèle])
    pub model: Option<String>,
    /// facteur d'agrandissement du pack (mod.ini scale=, 4 si absent : packs faits avant le choix de la taille)
    pub scale: u32,
    /// pack agrandi par le processeur (mod.ini method=cpu : Scale2x, sans Upscayl)
    pub cpu: bool,
    /// barre d'actions en HD (hd/PANEL1.png) : absente des packs créés avant qu'elle soit prise en charge
    pub has_panel: bool,
    pub files: usize,
    /// version du jeu du mod (mod.ini game=, « fr » si absente : mods faits avant les autres versions)
    pub game: String,
}

/// suffixe des dossiers créés par le launcher pour une version autre que la française (« _en »…)
fn suffix(game: &str) -> String {
    if game == "fr" { String::new() } else { format!("_{game}") }
}

/// dossier des mods : clé [mods] dir, sinon mods/ à la racine du projet (comme le jeu lancé depuis build\)
pub fn dir(root: &Path, configured: &str) -> PathBuf {
    let c = configured.trim();
    if c.is_empty() {
        return root.join("mods");
    }
    let p = PathBuf::from(c);
    if p.is_absolute() { p } else { root.join(p) }
}

fn count_files(d: &Path) -> usize {
    std::fs::read_dir(d)
        .map(|rd| {
            rd.flatten()
                .map(|e| if e.path().is_dir() { count_files(&e.path()) } else { 1 })
                .sum()
        })
        .unwrap_or(0)
}

fn count_png(d: &Path) -> usize {
    std::fs::read_dir(d)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
                .count()
        })
        .unwrap_or(0)
}

/// clés [mod] de mod.ini : name, author, description, model, game, scale, method
#[derive(Default)]
struct Ini {
    name: String,
    author: String,
    desc: String,
    model: String,
    game: String,
    scale: String,
    method: String,
}

fn read_ini(path: &Path) -> Ini {
    let mut ini = Ini::default();
    if let Ok(text) = std::fs::read_to_string(path) {
        let mut in_mod = false;
        for line in text.lines() {
            let l = line.trim();
            if l.starts_with('[') {
                in_mod = l.eq_ignore_ascii_case("[mod]");
                continue;
            }
            if !in_mod {
                continue;
            }
            if let Some((k, v)) = l.split_once('=') {
                let v = v.trim();
                match k.trim() {
                    "name" => ini.name = v.to_string(),
                    "author" => ini.author = v.to_string(),
                    "description" => ini.desc = v.to_string(),
                    "model" => ini.model = v.to_string(),
                    "game" => ini.game = v.to_ascii_lowercase(),
                    "scale" => ini.scale = v.to_string(),
                    "method" => ini.method = v.to_ascii_lowercase(),
                    _ => {}
                }
            }
        }
    }
    ini
}

/// modèle d'un pack créé par le launcher, d'après son nom de dossier
fn model_from_id(id: &str) -> Option<String> {
    let id = ["_en", "_de", "_es", "_pl"].iter().find_map(|s| id.strip_suffix(s)).unwrap_or(id);
    let id = ["_x2", "_x3", "_x4"].iter().find_map(|s| id.strip_suffix(s)).unwrap_or(id);
    if id == "hd_upscayl" {
        return Some(DEFAULT_MODEL.into());
    }
    id.strip_prefix("hd_upscayl_").filter(|m| !m.is_empty()).map(str::to_string)
}

pub fn list(mods_dir: &Path) -> Vec<Mod> {
    let mut v: Vec<Mod> = std::fs::read_dir(mods_dir)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_dir())
                .filter_map(|e| {
                    let id = e.file_name().to_string_lossy().to_string();
                    if id.starts_with('_') || id.starts_with('.') {
                        return None;
                    }
                    let path = e.path();
                    let Ini { name, author, desc: description, model, game, scale, method } = read_ini(&path.join("mod.ini"));
                    let cpu = method == "cpu";
                    Some(Mod {
                        name: if name.is_empty() { id.clone() } else { name },
                        author,
                        description,
                        scale: scale.parse().ok().filter(|s| (2..=4).contains(s)).unwrap_or(4),
                        cpu,
                        hd_images: count_png(&path.join("hd")),
                        hd_sprites: count_png(&path.join("hd").join("SHEETS")) + count_png(&path.join("hd").join("SPRITES")),
                        hd_sprites_complete: count_png(&path.join("hd").join("SHEETS")) > 0
                            && count_png(&path.join("hd").join("SPRITES")) >= SPR_FILES,
                        model: if cpu {
                            None
                        } else if model.is_empty() {
                            model_from_id(&id)
                        } else {
                            Some(model)
                        },
                        has_panel: path.join("hd").join("PANEL1.png").is_file(),
                        files: count_files(&path.join("files")),
                        game: if game.is_empty() { "fr".into() } else { game },
                        id,
                        path,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| a.id.cmp(&b.id));
    v
}

/// image HD d'un PCX (nom sans extension) fournie par le dernier mod actif qui l'a
pub fn hd_image(mods: &[Mod], disabled: &[String], game: &str, pcx: &str) -> Option<PathBuf> {
    mods.iter()
        .rev()
        .filter(|m| !disabled.contains(&m.id) && m.game == game)
        .find_map(|m| {
            let hd = m.path.join("hd");
            std::fs::read_dir(&hd).ok()?.flatten().map(|e| e.path()).find(|p| {
                p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png"))
                    && p.file_stem().is_some_and(|s| s.to_string_lossy().eq_ignore_ascii_case(pcx))
            })
        })
}

/// PNG → RGBA 8 bits
pub fn load_png(path: &Path) -> Option<crate::art::Rgba> {
    decode_png(std::io::BufReader::new(std::fs::File::open(path).ok()?))
}

/// PNG (lecteur quelconque) → RGBA 8 bits
pub fn decode_png<R: std::io::BufRead + std::io::Seek>(f: R) -> Option<crate::art::Rgba> {
    let mut dec = png::Decoder::new(f);
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let src = &buf[..info.buffer_size()];
    let px: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => src.to_vec(),
        png::ColorType::Rgb => src.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::Grayscale => src.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => src.chunks(2).flat_map(|c| [c[0], c[0], c[0], 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    (px.len() == w * h * 4).then_some(crate::art::Rgba { w, h, px })
}

// ------------------------------------------------------------------ Upscayl

/// upscayl-bin.exe, aux mêmes endroits que tools/hd_export.py
pub fn find_upscayl() -> Option<PathBuf> {
    let mut bases = Vec::new();
    if let Some(v) = std::env::var_os("UPSCAYL_BIN") {
        let p = PathBuf::from(v);
        if p.is_file() {
            return Some(p);
        }
    }
    for var in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(v) = std::env::var_os(var) {
            bases.push(PathBuf::from(v));
        }
    }
    if let Some(v) = std::env::var_os("LOCALAPPDATA") {
        bases.push(PathBuf::from(v).join("Programs"));
    }
    let found = bases
        .into_iter()
        .map(|b| b.join("Upscayl").join("resources").join("bin").join("upscayl-bin.exe"))
        .find(|p| p.is_file());
    if found.is_some() || cfg!(windows) {
        return found;
    }
    // Linux : paquet .deb (/opt/Upscayl), sinon upscayl-bin dans le PATH (comme tools/hd_export.py)
    let opt = PathBuf::from("/opt/Upscayl/resources/bin/upscayl-bin");
    if opt.is_file() {
        return Some(opt);
    }
    std::env::var_os("PATH")
        .and_then(|p| std::env::split_paths(&p).map(|d| d.join("upscayl-bin")).find(|f| f.is_file()))
}

/// modèles disponibles (fichiers .param du dossier models d'Upscayl)
pub fn upscayl_models(bin: &Path) -> Vec<String> {
    let Some(models) = bin.parent().and_then(Path::parent).map(|p| p.join("models")) else { return Vec::new() };
    let mut v: Vec<String> = std::fs::read_dir(models)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let p = e.path();
                    if p.extension()? != "param" {
                        return None;
                    }
                    Some(p.file_stem()?.to_string_lossy().to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

pub const DEFAULT_MODEL: &str = "digital-art-4x";

/// nombre de fichiers SPRITES\*.SPR du jeu (version française)
pub const SPR_FILES: usize = 654;

/// dossier des décors d'origine exportés en PNG : commence par « _ », donc ignoré par le jeu
/// dossier des images d'origine exportées (ignoré par le jeu) : _decors_originaux[_xx]
pub fn export_dir(game: &str) -> String {
    format!("_decors_originaux{}", suffix(game))
}

/// nom de dossier d'un mod tiré du nom affiché : lettres, chiffres, « - » et « _ »
pub fn id_from_name(name: &str) -> String {
    let mut id = String::new();
    for c in name.trim().chars() {
        let c = match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        };
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
            id.push(c.to_ascii_lowercase());
        } else if !id.ends_with('_') {
            id.push('_');
        }
    }
    id.trim_matches('_').to_string()
}

/// crée mods/<id>/hd/ et son mod.ini ; renvoie le dossier hd
pub fn create_mod(mods_dir: &Path, name: &str, game: &str) -> Result<PathBuf, String> {
    let id = id_from_name(name);
    if id.is_empty() {
        return Err("nom vide / empty name".into());
    }
    let dir = mods_dir.join(&id);
    if dir.exists() {
        return Err(format!("mods\\{id} existe déjà / already exists"));
    }
    let hd = dir.join("hd");
    std::fs::create_dir_all(&hd).map_err(|e| e.to_string())?;
    std::fs::write(
        dir.join("mod.ini"),
        format!("[mod]\nname={}\nauthor=\ngame={game}\ndescription=Décors HD : déposez les PNG dans hd\\ (même nom que le PCX, ratio 16:10)\n\
                 ; png_alpha=1 : la transparence de vos PNG de sprites fait foi (objets détourés à la main, docs/MODS.md)\n",
            name.trim()
        ),
    )
    .map_err(|e| e.to_string())?;
    Ok(hd)
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids() {
        assert_eq!(super::id_from_name("  Décors à la main! "), "decors_a_la_main");
        assert_eq!(super::id_from_name("_x"), "x");
        assert_eq!(super::id_from_name("***"), "");
    }
}

/// dossier du mod créé pour un modèle : hd_upscayl pour le modèle par défaut, hd_upscayl_<modèle> sinon,
/// suivi de _xx pour une version autre que la française (hd_upscayl_en)
#[cfg(test)]
pub fn pack_id(model: &str, game: &str) -> String {
    let base = if model == DEFAULT_MODEL { "hd_upscayl".into() } else { format!("hd_upscayl_{model}") };
    base + &suffix(game)
}

/// « _x2 », « _x3 » : facteur d'agrandissement autre que 4 dans le nom du dossier (×4 : nom d'avant, inchangé)
fn scale_suffix(scale: u32) -> String {
    if scale == 4 { String::new() } else { format!("_x{scale}") }
}

/// dossier d'un pack Upscayl d'un seul modèle, avec sa taille : hd_upscayl[_modèle][_x2][_xx]
pub fn pack_id_scaled(model: &str, scale: u32, game: &str) -> String {
    let base = if model == DEFAULT_MODEL { "hd_upscayl".into() } else { format!("hd_upscayl_{model}") };
    base + &scale_suffix(scale) + &suffix(game)
}

/// dossier du pack composé (un modèle par partie) : hd_perso[_x2][_xx]
#[cfg(test)]
pub fn mixed_pack(game: &str) -> String {
    mixed_pack_scaled(4, game)
}

pub fn mixed_pack_scaled(scale: u32, game: &str) -> String {
    format!("hd_perso{}{}", scale_suffix(scale), suffix(game))
}

/// dossier d'un pack agrandi par le processeur (Scale2x) : hd_processeur_x2[_xx], hd_processeur_x4[_xx]
pub fn cpu_pack(scale: u32, game: &str) -> String {
    format!("hd_processeur_x{scale}{}", suffix(game))
}

/// mod.ini d'un pack composé, réécrit à chaque création : pas de clé model= (Réparer et « + sprites » ne savent
/// pas quel modèle reprendre), les modèles de chaque partie sont dans la description
pub fn write_mod_ini_mixed(mod_dir: &Path, parts: &str, game: &str, scale: u32) {
    let _ = std::fs::create_dir_all(mod_dir);
    let _ = std::fs::write(
        mod_dir.join("mod.ini"),
        format!(
            "[mod]
name=Pack HD composé (Upscayl)
author=créé par le launcher
game={game}
scale={scale}
description=Agrandi ×{scale} avec Upscayl, un modèle par partie : {parts}
"
        ),
    );
}

/// écrit mod.ini s'il n'existe pas encore
pub fn write_mod_ini(mod_dir: &Path, model: &str, game: &str, scale: u32) {
    let p = mod_dir.join("mod.ini");
    if p.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(mod_dir);
    let _ = std::fs::write(
        p,
        format!(
            "[mod]\nname=Pack HD (Upscayl, {model}, ×{scale})\nauthor=créé par le launcher\nmodel={model}\ngame={game}\n\
             scale={scale}\ndescription=Images du jeu agrandies ×{scale} avec Upscayl (Real-ESRGAN, modèle {model})\n"
        ),
    );
}

/// mod.ini d'un pack agrandi par le processeur (Scale2x), s'il n'existe pas encore
pub fn write_mod_ini_cpu(mod_dir: &Path, game: &str, scale: u32) {
    let p = mod_dir.join("mod.ini");
    if p.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(mod_dir);
    let _ = std::fs::write(
        p,
        format!(
            "[mod]\nname=Pack HD (processeur, ×{scale})\nauthor=créé par le launcher\nmethod=cpu\ngame={game}\n\
             scale={scale}\ndescription=Images du jeu agrandies ×{scale} par le processeur (Scale2x), sans carte graphique\n"
        ),
    );
}

#[cfg(test)]
mod version_tests {
    use super::*;

    #[test]
    fn names_by_version() {
        assert_eq!(pack_id(DEFAULT_MODEL, "fr"), "hd_upscayl");
        assert_eq!(pack_id(DEFAULT_MODEL, "en"), "hd_upscayl_en");
        assert_eq!(pack_id("remacri-4x", "de"), "hd_upscayl_remacri-4x_de");
        assert_eq!(model_from_id("hd_upscayl_en").as_deref(), Some(DEFAULT_MODEL));
        assert_eq!(model_from_id("hd_upscayl_remacri-4x_pl").as_deref(), Some("remacri-4x"));
        assert_eq!(mixed_pack("es"), "hd_perso_es");
        assert_eq!(export_dir("fr"), "_decors_originaux");
        // taille choisie : ×4 garde le nom d'avant
        assert_eq!(pack_id_scaled(DEFAULT_MODEL, 4, "fr"), "hd_upscayl");
        assert_eq!(pack_id_scaled(DEFAULT_MODEL, 2, "en"), "hd_upscayl_x2_en");
        assert_eq!(pack_id_scaled("upscayl-lite-4x", 3, "fr"), "hd_upscayl_upscayl-lite-4x_x3");
        assert_eq!(model_from_id("hd_upscayl_x2_en").as_deref(), Some(DEFAULT_MODEL));
        assert_eq!(model_from_id("hd_upscayl_remacri-4x_x2").as_deref(), Some("remacri-4x"));
        assert_eq!(mixed_pack_scaled(2, "fr"), "hd_perso_x2");
        assert_eq!(cpu_pack(2, "pl"), "hd_processeur_x2_pl");
    }

    #[test]
    fn scale_and_method() {
        let d = std::env::temp_dir().join(format!("dtr_mods_scale_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        write_mod_ini(&d.join("hd_upscayl_x2"), DEFAULT_MODEL, "fr", 2);
        write_mod_ini_cpu(&d.join("hd_processeur_x4"), "fr", 4);
        write_mod_ini(&d.join("hd_upscayl"), DEFAULT_MODEL, "fr", 4);
        let l = list(&d);
        let get = |id: &str| l.iter().find(|m| m.id == id).unwrap();
        assert_eq!((get("hd_upscayl_x2").scale, get("hd_upscayl_x2").cpu), (2, false));
        assert_eq!(get("hd_upscayl_x2").model.as_deref(), Some(DEFAULT_MODEL));
        assert_eq!((get("hd_processeur_x4").scale, get("hd_processeur_x4").cpu, get("hd_processeur_x4").model.is_none()), (4, true, true));
        assert_eq!(get("hd_upscayl").scale, 4);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn game_of_mod() {
        let d = std::env::temp_dir().join(format!("dtr_mods_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        write_mod_ini(&d.join("hd_upscayl_en"), DEFAULT_MODEL, "en", 4);
        std::fs::create_dir_all(d.join("ancien")).unwrap();
        std::fs::write(d.join("ancien").join("mod.ini"), "[mod]\nname=Ancien\n").unwrap();
        let l = list(&d);
        assert_eq!(l.iter().map(|m| (m.id.as_str(), m.game.as_str())).collect::<Vec<_>>(), [("ancien", "fr"), ("hd_upscayl_en", "en")]);
        let _ = std::fs::remove_dir_all(&d);
    }
}
