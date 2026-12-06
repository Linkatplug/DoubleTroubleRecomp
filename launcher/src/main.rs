//! Launcher de DoubleTroubleRecomp.
//!
//! - choisir où se trouve le jeu (dossier du CD, lecteur, ou image .iso montée automatiquement) ;
//! - vérifier les prérequis : zig, traducteur (dtr-recomp) et SDL2, livrés dans le zip de release ;
//!   MSVC + Python + capstone restent une voie facultative (build.bat) ;
//! - générer le C et compiler (build_zig.bat, ou build.bat si MSVC est choisi) ;
//! - lancer le jeu avec ses options, et afficher son journal.
//!
//! Aucun fichier du jeu n'est copié : le launcher ne fait que passer des chemins.

#![windows_subsystem = "windows"]

mod art;
mod mods;
mod i18n;
mod music;
mod parties;
mod plat;
mod preview;
mod reports;
mod saves;
mod settings;
mod updates;
mod upscale;
mod version;

use eframe::egui::{self, Color32, CornerRadius, Rect, RichText, Stroke};
use std::io::{BufRead, BufReader, Read};
use plat::{capture, hidden};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;

const SDL_VER: &str = "2.32.10";
const SDL_URL: &str =
    "https://github.com/libsdl-org/SDL/releases/download/release-2.32.10/SDL2-devel-2.32.10-VC.zip";
#[cfg(windows)]
const VSWHERE: &str = r"C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe";
const MAX_LOG: usize = 5000;
/// Python du pack HD (tools/hd_export.py)
const PY: &str = if cfg!(windows) { "python" } else { "python3" };

// ------------------------------------------------------------------ langue

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lang {
    Fr,
    En,
    De,
    Es,
    Pl,
}

impl Lang {
    /// même ordre que les drapeaux (paint_flag) et les musiques (music::TRACKS)
    const ALL: [Lang; 5] = [Lang::Fr, Lang::En, Lang::De, Lang::Es, Lang::Pl];

    fn index(self) -> usize {
        self as usize
    }

    fn code(self) -> &'static str {
        ["fr", "en", "de", "es", "pl"][self.index()]
    }

    fn name(self) -> &'static str {
        ["Français", "English", "Deutsch", "Español", "Polski"][self.index()]
    }

    fn from_code(c: &str) -> Lang {
        Lang::ALL.into_iter().find(|l| l.code() == c).unwrap_or(Lang::Fr)
    }
}

// ------------------------------------------------------------------ configuration

#[derive(Clone, PartialEq)]
struct Config {
    lang: Lang,
    game_path: String,
    install_dir: String,
    sound: bool,
    skip_intro: bool,
    /// démarrer directement sur une sauvegarde (--charger N)
    resume: bool,
    /// sauvegarde choisie ; 0 = la dernière jouée
    resume_slot: u32,
    verbose: bool,
    /// taille de la fenêtre (points), retenue d'une fois sur l'autre ; 0 = taille par défaut
    win_w: u32,
    win_h: u32,
    maximized: bool,
    /// coin haut gauche de la fenêtre, en pixels d'écran (le repère sûr avec plusieurs écrans d'échelles
    /// différentes) ; None = position par défaut
    win_x: Option<i32>,
    win_y: Option<i32>,
    /// aperçu : zoom ×4 (sinon image entière), comparaison avec l'original
    preview_zoom: bool,
    preview_compare: bool,
    /// musique du launcher coupée au démarrage
    music_mute: bool,
    /// volume de la musique, en %
    music_volume: u32,
    /// taille de l'interface en % ; 0 = automatique (suit la taille de la fenêtre)
    ui_scale: u32,
    /// chercher les mises à jour (branche main du dépôt) au démarrage
    check_updates: bool,
    /// compiler avec MSVC (build.bat) plutôt qu'avec zig (build_zig.bat), si MSVC et Python sont là
    use_msvc: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            lang: Lang::Fr,
            game_path: String::new(),
            install_dir: String::new(),
            sound: true,
            skip_intro: false,
            resume: false,
            resume_slot: 0,
            verbose: false,
            win_w: 0,
            win_h: 0,
            maximized: false,
            win_x: None,
            win_y: None,
            preview_zoom: true,
            preview_compare: false,
            music_mute: false,
            music_volume: 25,
            ui_scale: 0,
            check_updates: true,
            use_msvc: false,
        }
    }
}

fn config_file() -> Option<PathBuf> {
    plat::config_dir().map(|d| d.join("launcher.ini"))
}

impl Config {
    fn load() -> Self {
        let mut c = Config::default();
        let Some(text) = config_file().and_then(|f| std::fs::read_to_string(f).ok()) else { return c };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            let b = v == "1";
            match k {
                "lang" => c.lang = Lang::from_code(v),
                "game_path" => c.game_path = v.to_string(),
                "install_dir" => c.install_dir = v.to_string(),
                "sound" => c.sound = b,
                "skip_intro" => c.skip_intro = b,
                "resume" => c.resume = b,
                "resume_slot" => c.resume_slot = v.parse().unwrap_or(0),
                "verbose" => c.verbose = b,
                "window_width" => c.win_w = v.parse().unwrap_or(0),
                "window_height" => c.win_h = v.parse().unwrap_or(0),
                "maximized" => c.maximized = b,
                "window_x" => c.win_x = v.parse().ok(),
                "window_y" => c.win_y = v.parse().ok(),
                "preview_zoom" => c.preview_zoom = b,
                "preview_compare" => c.preview_compare = b,
                "music_mute" => c.music_mute = b,
                "check_updates" => c.check_updates = b,
                "use_msvc" => c.use_msvc = b,
                "ui_scale" => c.ui_scale = v.parse::<u32>().unwrap_or(0).min(300),
                "music_volume" => c.music_volume = v.parse::<u32>().unwrap_or(25).min(100),
                _ => {}
            }
        }
        c
    }

    fn save(&self) {
        let Some(f) = config_file() else { return };
        if let Some(dir) = f.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let b = |x: bool| if x { "1" } else { "0" };
        let text = format!(
            "lang={}\ngame_path={}\ninstall_dir={}\nsound={}\nskip_intro={}\nresume={}\nresume_slot={}\nverbose={}\n\
             window_width={}\nwindow_height={}\nmaximized={}\nwindow_x={}\nwindow_y={}\npreview_zoom={}\npreview_compare={}\nmusic_mute={}\nmusic_volume={}\nui_scale={}\ncheck_updates={}\nuse_msvc={}\n",
            self.lang.code(),
            self.game_path,
            self.install_dir,
            b(self.sound),
            b(self.skip_intro),
            b(self.resume),
            self.resume_slot,
            b(self.verbose),
            self.win_w,
            self.win_h,
            b(self.maximized),
            self.win_x.map(|v| v.to_string()).unwrap_or_default(),
            self.win_y.map(|v| v.to_string()).unwrap_or_default(),
            b(self.preview_zoom),
            b(self.preview_compare),
            b(self.music_mute),
            self.music_volume,
            self.ui_scale,
            b(self.check_updates),
            b(self.use_msvc)
        );
        let _ = std::fs::write(f, text);
    }
}

// ------------------------------------------------------------------ vérifications

#[derive(Clone, Default)]
struct Checks {
    done: bool,
    /// voie zig (build_zig.bat) : zig.exe et le traducteur dtr-recomp.exe
    zig: Option<PathBuf>,
    recomp: Option<PathBuf>,
    /// voie MSVC (build.bat), facultative
    python: Option<String>,
    capstone: Option<String>,
    vcvars: Option<PathBuf>,
    sdl: bool,
    /// Linux : libGL.so.1 présente (Windows : toujours)
    gl: bool,
    /// Linux : commande qui installe SDL2 et libGL avec le gestionnaire de paquets (si l'une manque)
    install_cmd: Option<String>,
    /// dossier qui contient TUCKER.EXE et INTRO.EXE
    game_dir: Option<PathBuf>,
    game_error: Option<String>,
    /// version du jeu choisi (empreinte de TUCKER.EXE et INTRO.EXE)
    version: Option<version::Detect>,
    /// dossier de compilation de cette version : build\ (FR) ou build_xx\
    build_dir: PathBuf,
    built: bool,
    /// version du projet au moment de la compilation (build[_xx]\version.txt, écrit après chaque compilation)
    built_version: Option<String>,
    /// tucker.exe accepte --charger N (moteur assez récent)
    can_load: bool,
}

impl Checks {
    /// zig et le traducteur sont là (zip de release, ou outils installés par un développeur)
    fn zig_ok(&self) -> bool {
        self.zig.is_some() && self.recomp.is_some()
    }

    /// MSVC 2022, Python et capstone sont là : build.bat est possible
    fn msvc_ok(&self) -> bool {
        self.python.is_some() && self.capstone.is_some() && self.vcvars.is_some()
    }

    /// compiler avec build.bat : MSVC choisi (et complet), ou seule voie possible
    fn use_msvc(&self, want_msvc: bool) -> bool {
        self.msvc_ok() && (want_msvc || !self.zig_ok())
    }

    /// de quoi compiler, par l'une ou l'autre voie
    fn prereqs_ok(&self) -> bool {
        self.sdl && self.gl && (self.zig_ok() || self.msvc_ok())
    }

    fn can_build(&self) -> bool {
        self.prereqs_ok() && self.game_version().is_some()
    }

    /// version reconnue du jeu choisi (None : pas de jeu, ou version inconnue)
    fn game_version(&self) -> Option<Lang> {
        match self.version {
            Some(version::Detect::Ok(v)) => Some(v),
            _ => None,
        }
    }

    /// chemin de l'exécutable compilé, relatif au projet (build\tucker.exe, build_en\tucker.exe…)
    fn exe_label(&self) -> String {
        let d = self.build_dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "build".into());
        let exe = format!("{d}{}{}", plat::SEP, plat::exe("tucker"));
        match &self.built_version {
            Some(v) if self.built => format!("{exe} · {v}"),
            _ => exe,
        }
    }
}

#[cfg(not(windows))]
fn find_vcvars() -> Option<PathBuf> {
    None
}

#[cfg(windows)]
fn find_vcvars() -> Option<PathBuf> {
    let rel = r"VC\Auxiliary\Build\vcvars64.bat";
    if Path::new(VSWHERE).exists() {
        let out = capture(hidden(VSWHERE).args([
            "-latest",
            "-products",
            "*",
            "-requires",
            "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
            "-property",
            "installationPath",
        ]));
        if let Some(p) = out.and_then(|s| s.lines().next().map(|l| PathBuf::from(l.trim()).join(rel))) {
            if p.exists() {
                return Some(p);
            }
        }
    }
    for base in [r"C:\Program Files (x86)\Microsoft Visual Studio\2022", r"C:\Program Files\Microsoft Visual Studio\2022"] {
        for ed in ["BuildTools", "Community", "Professional", "Enterprise"] {
            let p = Path::new(base).join(ed).join(rel);
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

fn is_iso(p: &str) -> bool {
    p.to_ascii_lowercase().ends_with(".iso")
}

/// monte l'image (si besoin) et renvoie le dossier où elle est montée
fn mount_iso(iso: &str) -> Result<String, String> {
    plat::mount_iso(iso)
}

/// trouve le dossier qui contient TUCKER.EXE et INTRO.EXE : le dossier lui-même ou son sous-dossier TUCKER
fn find_game_dir(dir: &Path) -> Option<PathBuf> {
    [dir.to_path_buf(), dir.join("TUCKER")]
        .into_iter()
        .filter_map(|d| if d.is_dir() { Some(d) } else { plat::find_nocase(dir, "TUCKER") })
        .find(|d| plat::find_nocase(d, "TUCKER.EXE").is_some() && plat::find_nocase(d, "INTRO.EXE").is_some())
}

fn resolve_game(path: &str) -> Result<PathBuf, String> {
    let path = path.trim();
    if path.is_empty() {
        return Err(String::new());
    }
    let dir = if is_iso(path) {
        if !Path::new(path).is_file() {
            return Err(format!("introuvable / not found : {path}"));
        }
        PathBuf::from(mount_iso(path)?)
    } else {
        PathBuf::from(path)
    };
    find_game_dir(&dir).ok_or_else(|| format!("TUCKER.EXE / INTRO.EXE ? ({})", dir.display()))
}

/// fichier donné par une variable d'environnement (DTR_ZIG, DTR_RECOMP), sinon le premier qui existe dans
/// le projet : même ordre que build_zig.bat
fn find_tool(root: &Path, var: &str, rels: &[&str]) -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    rels.iter().map(|r| root.join(r)).find(|p| p.is_file())
}

/// SDL2 pour compiler : Windows, l'archive -VC dans third_party ; Linux, les en-têtes livrés (ou ceux du
/// système) et la bibliothèque du système
#[cfg(windows)]
fn sdl_ok(root: &Path) -> bool {
    root.join("third_party").join(format!("SDL2-{SDL_VER}")).join("include").join("SDL.h").is_file()
}

#[cfg(not(windows))]
fn sdl_ok(root: &Path) -> bool {
    let headers = root.join("third_party/SDL2-linux/include/SDL2/SDL.h").is_file()
        || Path::new("/usr/include/SDL2/SDL.h").is_file();
    headers && plat::has_lib("libSDL2-2.0.so.0")
}

#[cfg(windows)]
fn gl_ok() -> bool {
    true
}

#[cfg(not(windows))]
fn gl_ok() -> bool {
    plat::has_lib("libGL.so.1")
}

#[cfg(windows)]
fn install_cmd() -> Option<String> {
    None
}

#[cfg(not(windows))]
fn install_cmd() -> Option<String> {
    if plat::has_lib("libSDL2-2.0.so.0") && plat::has_lib("libGL.so.1") {
        None
    } else {
        plat::install_command()
    }
}

fn run_checks(root: &Path, cfg: &Config) -> Checks {
    let py = |args: &[&str]| capture(hidden(PY).args(args));
    let python = py(&["--version"]);
    let capstone = python
        .as_ref()
        .and_then(|_| py(&["-c", "import capstone; print(capstone.__version__)"]));
    let (game_dir, game_error) = match resolve_game(&cfg.game_path) {
        Ok(d) => (Some(d), None),
        Err(e) => (None, Some(e)),
    };
    let version = game_dir.as_deref().map(version::detect);
    let build_dir = version::build_dir(
        root,
        match version {
            Some(version::Detect::Ok(v)) => v,
            _ => Lang::Fr,
        },
    );
    Checks {
        done: true,
        zig: if cfg!(windows) {
            find_tool(root, "DTR_ZIG", &[r"third_party\zig\zig.exe"])
        } else {
            find_tool(root, "DTR_ZIG", &["third_party/zig-linux/zig"])
        },
        recomp: if cfg!(windows) {
            find_tool(root, "DTR_RECOMP", &[r"bin\dtr-recomp.exe", r"recomp\target\release\dtr-recomp.exe"])
        } else {
            find_tool(root, "DTR_RECOMP", &["bin/dtr-recomp", "recomp/target/release/dtr-recomp"])
        },
        python,
        capstone,
        vcvars: find_vcvars(),
        sdl: sdl_ok(root),
        gl: gl_ok(),
        install_cmd: install_cmd(),
        game_dir,
        game_error,
        version,
        built: build_dir.join(plat::exe("tucker")).is_file(),
        built_version: std::fs::read_to_string(build_dir.join(updates::VERSION_STAMP))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        can_load: engine_can_load(&build_dir.join(plat::exe("tucker"))),
        build_dir,
    }
}

/// le moteur lit l'option « --charger » : la chaîne figure alors dans l'exécutable (suivie d'un 0)
fn engine_can_load(exe: &Path) -> bool {
    std::fs::read(exe).is_ok_and(|b| b.windows(10).any(|w| w == b"--charger\0"))
}

// ------------------------------------------------------------------ tâches de fond

enum Msg {
    Log(String),
    Checks(Checks),
    Picked(Pick, String),
    TaskDone { ok: bool },
    GameExited(i32),
    Updates(updates::Info),
}

#[derive(Clone, Copy)]
enum Pick {
    GameFolder,
    GameIso,
    Install,
}

struct Ui {
    tx: Sender<Msg>,
    ctx: egui::Context,
}

impl Ui {
    fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        self.ctx.request_repaint();
    }
    fn log(&self, s: impl Into<String>) {
        self.send(Msg::Log(s.into()));
    }
}

/// processus (cmd.exe) de l'étape en cours d'une tâche, 0 sans tâche ; et demande d'arrêt du bouton Arrêter
static TASK_PID: AtomicU32 = AtomicU32::new(0);
static TASK_STOP: AtomicBool = AtomicBool::new(false);
/// fichiers C de la bibliothèque C que zig compile à la première compilation (mesuré avec zig 0.14.1 :
/// mingw pour Windows, glibc 2.28 pour Linux) ; une estimation suffit, la barre se corrige si on la dépasse
#[cfg(windows)]
const LIBC_FILES: usize = 530;
#[cfg(not(windows))]
const LIBC_FILES: usize = 75;

/// exécute une ligne de commande cmd.exe dans `cwd` en envoyant chaque ligne de sortie au journal
/// une étape de tâche : commande du système, ou étape faite par le launcher lui-même (ligne qui commence par
/// « @ », champs séparés par des tabulations) :
///   @vider DOSSIER                                         supprime un dossier de travail
///   @agrandir SOURCE DESTINATION UPSCAYL MODÈLE ÉCHELLE MORCEAU PAUSE_MS LOT   agrandit SOURCE par morceaux,
///             LOT morceaux par lancement d'Upscayl (upscale.rs)
fn run_step(ui: &Ui, cwd: &Path, line: &str) -> bool {
    let f: Vec<&str> = line.split('\t').collect();
    match f.as_slice() {
        ["@vider", dir] => {
            ui.log("> Préparation du dossier de travail / preparing the work folder");
            let d = cwd.join(dir);
            let _ = std::fs::remove_dir_all(&d);
            true
        }
        ["@agrandir", src, dst, bin, modele, echelle, morceau, pause, lot] => {
            ui.log(format!("> Upscayl : {modele}, ×{echelle}, morceaux de {morceau} px"));
            let r = upscale::Reglages {
                bin: PathBuf::from(bin),
                modele: modele.to_string(),
                echelle: echelle.parse().unwrap_or(4),
                morceau: morceau.parse().unwrap_or(384),
                pause_ms: pause.parse().unwrap_or(500),
                lot: lot.parse().unwrap_or(16),
            };
            let log = |s: String| ui.log(s);
            match upscale::agrandir(&cwd.join(src), &cwd.join(dst), &r, &log, &TASK_STOP, &TASK_PID) {
                Ok(_) => true,
                Err(e) => {
                    ui.log(format!("!! {e}"));
                    false
                }
            }
        }
        _ => run_streamed(ui, cwd, line),
    }
}

fn run_streamed(ui: &Ui, cwd: &Path, line: &str) -> bool {
    ui.log(format!("> {line}"));
    let child = plat::shell_line(line)
        .current_dir(cwd)
        .env("VSLANG", "1033")
        .env("PYTHONUTF8", "1")
        .env("PYTHONIOENCODING", "utf-8")
        // git ne doit jamais attendre un identifiant (fenêtre cachée)
        .env("GIT_TERMINAL_PROMPT", "0")
        // build_zig : un nom de fichier par fichier C compilé (barre de progression de la compilation)
        .env("DTR_PROGRESSION", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            ui.log(format!("!! {e}"));
            return false;
        }
    };
    TASK_PID.store(child.id(), Ordering::SeqCst);
    if let Some(out) = child.stdout.take() {
        stream_lines(ui, out);
    }
    let ok = matches!(child.wait(), Ok(s) if s.success());
    TASK_PID.store(0, Ordering::SeqCst);
    ok
}

fn stream_lines(ui: &Ui, r: impl Read) {
    let mut reader = BufReader::new(r);
    let mut buf = Vec::new();
    while let Ok(n) = reader.read_until(b'\n', &mut buf) {
        if n == 0 {
            break;
        }
        let s = String::from_utf8_lossy(&buf);
        let s = s.trim_end();
        if !s.is_empty() {
            ui.log(s.to_string());
        }
        buf.clear();
    }
}

fn pick_dialog(kind: Pick, title: &str) -> Option<String> {
    plat::pick_dialog(matches!(kind, Pick::GameIso), title)
}

// ------------------------------------------------------------------ thème « labo & pizza »

const BG: Color32 = Color32::from_rgb(0x14, 0x11, 0x24);
const CARD: Color32 = Color32::from_rgb(0x1F, 0x1B, 0x38);
const CARD_DARK: Color32 = Color32::from_rgb(0x0E, 0x0C, 0x1A);
const BORDER: Color32 = Color32::from_rgb(0x4A, 0x3A, 0x8C);
const ACCENT: Color32 = Color32::from_rgb(0xFF, 0xD2, 0x00);
const OK: Color32 = Color32::from_rgb(0x2E, 0xCC, 0x71);
const BAD: Color32 = Color32::from_rgb(0xFF, 0x33, 0x66);
const BTN: Color32 = Color32::from_rgb(0x2C, 0x26, 0x52);
const BTN_HOVER: Color32 = Color32::from_rgb(0x3D, 0x34, 0x70);

/// Bangers (SIL Open Font License 1.1, voir assets/fonts/OFL.txt) : titres et bouton JOUER
const BANGERS: &[u8] = include_bytes!("../assets/fonts/Bangers-Regular.ttf");

fn cartoon(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("bangers".into()))
}

fn setup_theme(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("bangers".into(), Arc::new(egui::FontData::from_static(BANGERS)));
    let mut family = vec!["bangers".to_string()];
    family.extend(fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default());
    fonts.families.insert(egui::FontFamily::Name("bangers".into()), family);
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::ThemePreference::Dark);
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.faint_bg_color = CARD;
    v.extreme_bg_color = CARD_DARK;
    v.selection.bg_fill = Color32::from_rgb(0x6A, 0x3F, 0xD0);
    v.hyperlink_color = Color32::from_rgb(0x7F, 0xD8, 0xFF);
    let r = CornerRadius::same(8);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.weak_bg_fill = BTN;
    v.widgets.inactive.bg_fill = BTN;
    v.widgets.hovered.weak_bg_fill = BTN_HOVER;
    v.widgets.hovered.bg_fill = BTN_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.5, ACCENT);
    v.widgets.hovered.expansion = 1.5;
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0x55, 0x48, 0x9A);
    v.widgets.active.bg_fill = Color32::from_rgb(0x55, 0x48, 0x9A);
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        s.spacing.item_spacing = egui::vec2(8.0, 7.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
    });
}

fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(CARD)
        .stroke(Stroke::new(2.0, BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).font(cartoon(25.0)).color(ACCENT));
}

fn dot(ui: &mut egui::Ui, ok: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 5.5, if ok { OK } else { BAD });
}

/// pourquoi les boutons du pack HD sont grisés : ils passent encore par Python (tools\hd_export.py)
fn python_note(ui: &mut egui::Ui, lang: Lang) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(i18n::tr(
            lang,
            "Créer ou exporter des images demande encore Python 3, absent de ce PC. Le jeu et les packs déjà faits n'en ont pas besoin.",
            "Creating or exporting pictures still needs Python 3, which is not on this PC. The game and ready-made packs don't need it.",
        )).color(ACCENT).small());
        ui.hyperlink_to("python.org", "https://www.python.org/downloads/");
    });
}

fn status(ui: &mut egui::Ui, ok: bool, label: &str, detail: &str) {
    dot(ui, ok);
    ui.label(label);
    ui.label(RichText::new(detail).weak());
}

/// gros bouton jaune façon bande dessinée : ombre portée, contour noir, grossit au survol
fn play_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    let size = egui::vec2(ui.available_width(), 80.0);
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let hover = enabled && resp.hovered();
    let pressed = enabled && resp.is_pointer_button_down_on();
    let t = ui.ctx().animate_bool(resp.id, hover);
    let r = rect.shrink(6.0).expand(6.0 * t);
    let r = if pressed { r.translate(egui::vec2(2.0, 3.0)) } else { r };
    let p = ui.painter();
    let radius = CornerRadius::same(16);
    let (fill, text) = if enabled {
        (ACCENT.lerp_to_gamma(Color32::from_rgb(0xFF, 0xE8, 0x60), t), Color32::BLACK)
    } else {
        (Color32::from_rgb(0x55, 0x4E, 0x2A), Color32::from_rgb(0x2A, 0x25, 0x14))
    };
    if !pressed {
        p.rect_filled(r.translate(egui::vec2(4.0, 5.0)), radius, Color32::BLACK);
    }
    p.rect_filled(r, radius, fill);
    p.rect_stroke(r, radius, Stroke::new(3.0, Color32::BLACK), egui::StrokeKind::Inside);
    let font = cartoon(48.0);
    p.text(r.center() + egui::vec2(2.0, 2.0), egui::Align2::CENTER_CENTER, label, font.clone(), Color32::from_black_alpha(60));
    p.text(r.center(), egui::Align2::CENTER_CENTER, label, font, text);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

const COFFEE_URL: &str = "https://buymeacoffee.com/linkatplug";

/// signature en bas de la fenêtre : tasse dessinée (pas d'image embarquée) et « By LinkAtPlug », en jaune comme
/// les boutons, le tout cliquable vers la page Buy Me a Coffee ; soulignée au survol
fn coffee_link(ui: &mut egui::Ui, lang: Lang) {
    let text = egui::WidgetText::from(RichText::new("By LinkAtPlug").color(ACCENT));
    let galley = text.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body);
    let icon = 20.0;
    let k = icon / 14.0; // tasse dessinée sur une grille de 14 px, agrandie
    let size = egui::vec2(icon + 6.0 + galley.size().x, icon.max(galley.size().y));
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(i18n::tr(lang, "Soutenir le projet : offrez-moi un café (buymeacoffee.com/linkatplug)", "Support the project: buy me a coffee (buymeacoffee.com/linkatplug)"));
    let col = ACCENT;
    let p = ui.painter();
    // tasse : corps, anse, soucoupe et deux volutes de vapeur
    let o = egui::pos2(rect.left(), rect.center().y - icon / 2.0);
    let at = |x: f32, y: f32| o + egui::vec2(x * k, y * k);
    let stroke = Stroke::new(1.6, col);
    p.rect_stroke(
        Rect::from_min_max(at(1.0, 5.0), at(9.5, 12.0)),
        CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 },
        stroke,
        egui::StrokeKind::Middle,
    );
    p.circle_stroke(at(10.5, 8.0), 2.0 * k, stroke);
    p.line_segment([at(0.0, 13.5), at(11.5, 13.5)], stroke);
    for x in [3.5, 7.0] {
        p.line_segment([at(x, 3.5), at(x + 1.0, 1.0)], Stroke::new(1.3, col));
    }
    let tp = egui::pos2(rect.left() + icon + 6.0, rect.center().y - galley.size().y / 2.0);
    let tw = galley.size().x;
    let th = galley.size().y;
    p.galley(tp, galley, col);
    if resp.hovered() {
        p.line_segment([tp + egui::vec2(0.0, th), tp + egui::vec2(tw, th)], Stroke::new(1.0, col));
    }
    if resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(COFFEE_URL));
    }
}

/// résolutions proposées pour la fenêtre : mêmes listes que le menu F12 du jeu (runtime/menu.c)
const RESOLUTIONS: &[(u32, u32)] = &[
    (960, 720), (1280, 960), (1440, 1080), (1600, 1200), (1920, 1440), (2560, 1920), (2880, 2160), // 4:3
    (1280, 800), (1680, 1050), (1920, 1200), (2560, 1600),                                         // 16:10
    (1280, 720), (1600, 900), (1920, 1080), (2560, 1440), (3840, 2160),                            // 16:9
];

/// liste déroulante de la taille de fenêtre en pixels (window_width / window_height) : résolutions courantes
/// qui tiennent à l'écran, celle de l'écran, et la taille actuelle (y compris l'ancien réglage ×N)
fn resolution_combo(ui: &mut egui::Ui, gs: &mut settings::GameSettings, screen: Option<(u32, u32)>, lang: Lang) {
    let cur = if gs.window_width > 0 && gs.window_height > 0 {
        (gs.window_width, gs.window_height)
    } else {
        (320 * gs.window_scale, if gs.aspect_43 { 240 } else { 200 } * gs.window_scale)
    };
    let mut list: Vec<(u32, u32)> =
        RESOLUTIONS.iter().copied().filter(|&(w, h)| screen.map_or(true, |(sw, sh)| w <= sw && h <= sh)).collect();
    if let Some(s) = screen {
        list.push(s);
    }
    list.push(cur);
    list.sort();
    list.dedup();
    let label = |r: (u32, u32)| {
        let note = if Some(r) == screen { i18n::tr(lang, " (écran)", " (screen)") } else { "" };
        format!("{} × {}{note}", r.0, r.1)
    };
    egui::ComboBox::from_id_salt("resolution").selected_text(label(cur)).show_ui(ui, |ui| {
        for r in list {
            if ui.selectable_label(r == cur, label(r)).clicked() {
                gs.window_width = r.0;
                gs.window_height = r.1;
            }
        }
    });
}

/// dessine une texture en « cover » (recadrée pour remplir le rectangle), pixels 1:1,2 comme sur un écran 4:3
fn paint_cover(p: &egui::Painter, rect: Rect, tex: &egui::TextureHandle, alpha: f32, drift: f32) {
    paint_cover_in(p, rect, tex, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), alpha, drift)
}

/// même chose en ne gardant que la partie `frame` de la texture (coordonnées 0..1)
fn paint_cover_in(p: &egui::Painter, rect: Rect, tex: &egui::TextureHandle, frame: Rect, alpha: f32, drift: f32) {
    let s = tex.resolution_vec2() * frame.size();
    let tex_aspect = s.x / (s.y * 1.2);
    let rect_aspect = rect.width() / rect.height();
    let uv = if rect_aspect > tex_aspect {
        let h = tex_aspect / rect_aspect;
        let top = (1.0 - h) * (0.5 + 0.5 * drift);
        Rect::from_min_max(egui::pos2(0.0, top), egui::pos2(1.0, top + h))
    } else {
        let w = rect_aspect / tex_aspect;
        let left = (1.0 - w) * (0.5 + 0.5 * drift);
        Rect::from_min_max(egui::pos2(left, 0.0), egui::pos2(left + w, 1.0))
    };
    let uv = Rect::from_min_max(frame.lerp_inside(uv.min.to_vec2()), frame.lerp_inside(uv.max.to_vec2()));
    p.image(tex.id(), rect, uv, Color32::from_white_alpha((alpha.clamp(0.0, 1.0) * 255.0) as u8));
}

// ------------------------------------------------------------------ application

#[derive(PartialEq)]
enum Busy {
    No,
    Checking,
    Task(&'static str),
}

#[derive(Default)]
struct Art {
    dir: Option<PathBuf>,
    backdrops: Vec<egui::TextureHandle>,
    /// mêmes décors en RGBA, pour l'aperçu des filtres
    raw: Vec<art::Rgba>,
    /// partie utile de chaque décor pour la bannière (sans bandes noires), coordonnées 0..1
    frames: Vec<Rect>,
    names: Vec<&'static str>,
    /// décors HD des mods actifs (même ordre que `raw`), et leur clé de chargement
    hd_raw: Vec<Option<art::Rgba>>,
    hd_tex: Vec<Option<egui::TextureHandle>>,
    hd_key: String,
    logo: Option<egui::TextureHandle>,
    /// miniatures des lieux des sauvegardes, par n° de lieu
    thumbs: std::collections::HashMap<u32, Option<egui::TextureHandle>>,
    preview_key: Option<(usize, usize, bool, usize, usize, bool, bool, bool)>,
    preview: Option<egui::TextureHandle>,
    /// même zone sans filtre ni HD, pour la comparaison
    preview_orig: Option<egui::TextureHandle>,
    /// séparateur de la comparaison : décalage par rapport au milieu (-0,5..0,5)
    split: f32,
}

/// action demandée dans la carte des sauvegardes
enum SaveAct {
    AskDelete(u32),
    CancelAsk,
    Delete(u32),
    Backup,
    AskRestore(PathBuf),
    Restore(PathBuf),
    OpenFolder,
    Play(u32),
    /// sauvegarde d'une autre version : jouée sans être copiée (emplacement 97), ou copiée sous un nouveau n°
    PlayOther(PathBuf),
    CopyOther(PathBuf),
}


/// date locale : « 05/12/2026 14:03 », ou « 2026-12-05_14-03-27 » pour un nom de dossier
pub fn stamp(t: std::time::SystemTime, file: bool) -> String {
    let secs = t.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) - plat::tz_bias_minutes() * 60;
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // jours depuis 1970 → date (algorithme de H. Hinnant)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    let (hh, mm, ss) = (rem / 3600, rem % 3600 / 60, rem % 60);
    if file {
        format!("{y:04}-{m:02}-{d:02}_{hh:02}-{mm:02}-{ss:02}")
    } else {
        format!("{d:02}/{m:02}/{y:04} {hh:02}:{mm:02}")
    }
}

/// avancement d'une tâche, lu dans le journal : « > commande » à chaque étape, puis
/// - « @progression FAIT TOTAL » : agrandissement par morceaux (upscale.rs), export de hd_export.py ;
/// - « @fichiers N » puis une ligne « … zig … clang FICHIER.c … » par fichier C compilé (build_zig avec
///   DTR_PROGRESSION=1) : barre de la compilation, plus `extra` fichiers de la bibliothèque C la première fois ;
/// - ancien format de hd_export.py (Réparer) : « Upscayl (modèle) : N image(s) SOURCE -> DESTINATION » et
///   « i/N » ; entre deux, on compte les images déjà écrites dans DESTINATION depuis le début du lot
struct Progress {
    step: usize,
    steps: usize,
    total: usize,
    done: usize,
    dst: Option<PathBuf>,
    since: std::time::SystemTime,
    started: std::time::Instant,
    scanned: Option<std::time::Instant>,
    /// compilation : fichiers de la bibliothèque C à compiler en plus la première fois (estimation)
    extra: usize,
    compiling: bool,
    /// début de la tâche : temps écoulé affiché tant que rien n'est compté
    begun: std::time::Instant,
}

/// ligne du journal à ne pas afficher : protocole de progression, ou détail de zig --verbose-cc
fn hidden_line(s: &str) -> bool {
    s.starts_with('@') || is_cc_line(s) || s.starts_with("def file: ") || s.starts_with("include dir: ") || s.starts_with("output path: ")
}

/// « …zig(.exe) clang FICHIER.c … » : un fichier C compilé par zig (--verbose-cc)
fn is_cc_line(s: &str) -> bool {
    s.contains(" clang ") && s.split(" clang ").next().is_some_and(|z| z.trim_end().ends_with("zig") || z.trim_end().ends_with("zig.exe"))
}

impl Progress {
    fn new(steps: usize) -> Self {
        Self {
            step: 0,
            steps,
            total: 0,
            done: 0,
            dst: None,
            since: std::time::SystemTime::now(),
            started: std::time::Instant::now(),
            scanned: None,
            extra: 0,
            compiling: false,
            begun: std::time::Instant::now(),
        }
    }

    fn line(&mut self, s: &str) {
        let t = s.trim();
        if let Some(r) = t.strip_prefix("@progression ") {
            let mut it = r.split_whitespace().filter_map(|n| n.parse::<usize>().ok());
            if let (Some(a), Some(b)) = (it.next(), it.next()) {
                if a == 0 || b != self.total {
                    self.started = std::time::Instant::now();
                }
                self.total = b;
                self.done = a.min(b);
                self.dst = None;
            }
            return;
        }
        if let Some(n) = t.strip_prefix("@fichiers ").and_then(|n| n.trim().parse::<usize>().ok()) {
            self.compiling = true;
            self.total = n + self.extra;
            self.done = 0;
            self.started = std::time::Instant::now();
            return;
        }
        if self.compiling {
            if is_cc_line(t) {
                self.done += 1;
                if self.done >= self.total {
                    self.total = self.done + 1;
                }
            } else if t.starts_with("OK : ") {
                self.done = self.total;
            }
            return;
        }
        if s.starts_with("> ") {
            self.step += 1;
            self.total = 0;
            self.done = 0;
            self.dst = None;
        } else if let Some(rest) = t.strip_prefix("Upscayl (") {
            // « modèle) : N image(s) SRC -> DST »
            let n = rest.split_once(") : ").and_then(|(_, r)| r.split_whitespace().next()).and_then(|n| n.parse().ok());
            if let Some(n) = n {
                self.total = n;
                self.done = 0;
                self.dst = rest.rsplit_once(" -> ").map(|(_, d)| PathBuf::from(d.trim()));
                self.since = std::time::SystemTime::now() - std::time::Duration::from_secs(2);
                self.started = std::time::Instant::now();
            }
        } else if let Some((a, b)) = t.split_once('/') {
            if let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>()) {
                if b == self.total {
                    self.done = self.done.max(a);
                }
            }
        }
    }

    /// une fois par seconde : images écrites depuis le début du lot
    fn scan(&mut self) {
        let Some(dst) = &self.dst else { return };
        if self.scanned.is_some_and(|t| t.elapsed().as_millis() < 1000) {
            return;
        }
        self.scanned = Some(std::time::Instant::now());
        let n = std::fs::read_dir(dst)
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
                    .filter(|e| e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t >= self.since))
                    .count()
            })
            .unwrap_or(0);
        self.done = self.done.max(n);
    }
}

struct App {
    root: Option<PathBuf>,
    cfg: Config,
    saved: Config,
    /// réglages du jeu (settings.ini, partagé avec le menu F12)
    gs: settings::GameSettings,
    gs_saved: settings::GameSettings,
    checks: Checks,
    busy: Busy,
    game_running: bool,
    /// horloge egui de la dernière interaction (souris, clavier) : le diaporama se fige après une minute sans rien
    last_input: f64,
    /// instant affiché quand le diaporama est figé
    frozen_t: f32,
    last_ok: Option<bool>,
    last_exit: Option<i32>,
    log: Vec<String>,
    show_log: bool,
    config_open: Option<bool>,
    saves: saves::Listing,
    /// sauvegardes des autres versions du jeu (saves_xx), pour les voir, les jouer ou les copier
    other_saves: Vec<(Lang, saves::Listing)>,
    /// mises à jour : dernier état connu, vérification en cours, lancée au démarrage
    updates: Option<updates::Info>,
    updates_busy: bool,
    updates_started: bool,
    /// launcher en cours de recompilation : l'ancien exécutable, renommé (rendu si la compilation échoue)
    launcher_old: Option<PathBuf>,
    /// nouveau launcher compilé : bouton Redémarrer
    restart_ready: bool,
    update_msg: Option<(bool, String)>,
    save_confirm: Option<u32>,
    restore_confirm: Option<PathBuf>,
    save_msg: Option<(bool, String)>,
    mods: Vec<mods::Mod>,
    upscayl: Option<PathBuf>,
    upscayl_models: Vec<String>,
    upscayl_model: String,
    new_mod_name: String,
    /// contenu du pack HD à créer, partie par partie (voir PACK_PARTS), et modèle de chaque partie quand
    /// « même modèle pour tout » est décoché
    pack_parts: [bool; 4],
    pack_same_model: bool,
    part_models: [String; 4],
    /// méthode du pack : processeur (Scale2x, sans carte graphique) plutôt qu'Upscayl
    pack_cpu: bool,
    /// taille du pack : ×2, ×3 (Upscayl seulement) ou ×4
    pack_scale: u32,
    /// Upscayl plus doux : morceaux plus petits, pauses plus longues
    pack_gentle: bool,
    /// compilation : fichiers de la bibliothèque C attendus (première fois), passé à la barre de progression
    libc_files: usize,
    /// fenêtre de confirmation de « Exporter les images d'origine »
    export_confirm: bool,
    mod_msg: Option<(bool, String)>,
    /// dossier à ouvrir quand la tâche en cours réussit
    open_after: Option<PathBuf>,
    art: Art,
    /// musique du launcher ; `music_resume` : elle jouait quand le jeu a été lancé, elle reprend à sa fermeture
    player: music::Player,
    music_resume: bool,
    progress: Option<Progress>,
    /// rapports de bug du jeu, le plus récent d'abord ; suppression à confirmer ; message du dernier geste
    reports: Vec<reports::Report>,
    /// parties du menu F12 (dossier parties/), la plus récente d'abord, et leurs miniatures
    parties: Vec<parties::Partie>,
    partie_tex: std::collections::HashMap<PathBuf, Option<egui::TextureHandle>>,
    partie_confirm: Option<PathBuf>,
    partie_msg: Option<(bool, String)>,
    parties_all: bool,
    report_confirm: Option<PathBuf>,
    report_msg: Option<(bool, String)>,
    /// taille de la fenêtre (points egui) au moment où le zoom automatique a été changé : tant qu'elle n'a
    /// pas bougé, on ne recalcule pas (egui la remet à jour une image plus tard, sinon le zoom oscille)
    zoom_wait: Option<(i32, i32)>,
    /// position à rétablir au premier affichage (pixels d'écran), corrigée si Windows l'a placée ailleurs
    pos_fix: Option<(i32, i32)>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    ctx: egui::Context,
}

/// drapeaux dessinés (pas d'émoji dans la police) : 0 = France, 1 = États-Unis
fn paint_flag(p: &egui::Painter, r: Rect, which: usize) {
    // bandes horizontales (couleur, hauteur relative)
    let bands: &[(Color32, f32)] = match which {
        2 => &[(Color32::from_rgb(0x00, 0x00, 0x00), 1.0), (Color32::from_rgb(0xDD, 0x00, 0x00), 1.0), (Color32::from_rgb(0xFF, 0xCE, 0x00), 1.0)],
        3 => &[(Color32::from_rgb(0xAA, 0x15, 0x1B), 1.0), (Color32::from_rgb(0xF1, 0xBF, 0x00), 2.0), (Color32::from_rgb(0xAA, 0x15, 0x1B), 1.0)],
        4 => &[(Color32::WHITE, 1.0), (Color32::from_rgb(0xDC, 0x14, 0x3C), 1.0)],
        _ => &[],
    };
    if !bands.is_empty() {
        let total: f32 = bands.iter().map(|b| b.1).sum();
        let mut y = r.top();
        for (c, h) in bands {
            let hh = r.height() * h / total;
            p.rect_filled(Rect::from_min_size(egui::pos2(r.left(), y), egui::vec2(r.width(), hh)), 0.0, *c);
            y += hh;
        }
        return;
    }
    if which == 0 {
        let w = r.width() / 3.0;
        for (i, c) in [Color32::from_rgb(0x00, 0x55, 0xA4), Color32::WHITE, Color32::from_rgb(0xEF, 0x41, 0x35)].into_iter().enumerate() {
            p.rect_filled(Rect::from_min_size(r.min + egui::vec2(w * i as f32, 0.0), egui::vec2(w, r.height())), 0.0, c);
        }
    } else {
        let h = r.height() / 7.0;
        for i in 0..7 {
            let c = if i % 2 == 0 { Color32::from_rgb(0xB2, 0x22, 0x34) } else { Color32::WHITE };
            p.rect_filled(Rect::from_min_size(r.min + egui::vec2(0.0, h * i as f32), egui::vec2(r.width(), h)), 0.0, c);
        }
        let canton = Rect::from_min_size(r.min, egui::vec2(r.width() * 0.45, h * 4.0));
        p.rect_filled(canton, 0.0, Color32::from_rgb(0x3C, 0x3B, 0x6E));
        for y in 0..2 {
            for x in 0..3 {
                let c = canton.min + egui::vec2(canton.width() * (x as f32 + 0.5) / 3.0, canton.height() * (y as f32 + 0.5) / 2.0);
                p.circle_filled(c, 0.8, Color32::WHITE);
            }
        }
    }
}

/// drapeau cliquable, entouré de jaune quand il est choisi, assombri sinon
fn flag_button(ui: &mut egui::Ui, which: usize, selected: bool, tip: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(26.0, 18.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);
    let p = ui.painter();
    let f = r.shrink(2.0);
    paint_flag(p, f, which);
    if !selected {
        p.rect_filled(f, 0.0, Color32::from_black_alpha(if resp.hovered() { 60 } else { 130 }));
    }
    p.rect_stroke(
        r.shrink(1.0),
        CornerRadius::same(2),
        Stroke::new(if selected { 2.0 } else { 1.0 }, if selected { ACCENT } else { BORDER }),
        egui::StrokeKind::Middle,
    );
    resp
}

#[cfg(windows)]
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn MonitorFromPoint(pt: Point, flags: u32) -> isize;
    fn GetDpiForSystem() -> u32;
}

/// position enregistrée encore visible : la barre de titre tombe sur un écran branché (sinon, écran
/// débranché ou changé : position par défaut plutôt qu'une fenêtre hors de vue)
#[cfg(windows)]
fn on_screen(x: i32, y: i32) -> bool {
    // SAFETY : appel Win32 sans pointeur ; 0 = MONITOR_DEFAULTTONULL
    unsafe { MonitorFromPoint(Point { x: x + 60, y: y + 12 }, 0) != 0 }
}

/// hors de Windows, le gestionnaire de fenêtres place la fenêtre lui-même (Wayland ignore la position)
#[cfg(not(windows))]
fn on_screen(_x: i32, _y: i32) -> bool {
    false
}

/// échelle de l'écran principal (Windows) ; 1 ailleurs
fn system_dpi_scale() -> f32 {
    #[cfg(windows)]
    {
        // SAFETY : appel Win32 sans argument
        unsafe { GetDpiForSystem() }.max(96) as f32 / 96.0
    }
    #[cfg(not(windows))]
    {
        1.0
    }
}

/// tailles d'interface proposées, en % (0 = automatique)
const UI_SCALES: [u32; 9] = [0, 80, 90, 100, 110, 125, 150, 175, 200];

/// taille automatique : l'interface est dessinée pour une fenêtre d'environ 1350×720 points ; plus grande
/// (plein écran en 1080p, 1440p…), tout grandit dans la même proportion au lieu de s'étaler en petit
fn auto_zoom(w: f32, h: f32) -> f32 {
    let z = (w / 1350.0).min(h / 720.0).clamp(1.0, 2.0);
    (z * 20.0).round() / 20.0
}

/// parties d'un pack HD : (libellé, motif de hd_export.py --motif, nom court pour mod.ini, libellé anglais).
/// Les cinématiques reprennent la liste CINEMATIQUES de tools/hd_export.py, la barre sa liste PANNEAUX.
const PACK_PARTS: [(&str, &str, &str, &str); 4] = [
    ("Décors (122)", "LOC*", "décors", "Backgrounds (122)"),
    (
        "Cinématiques (24)",
        "CLIO1,CLIO2,DICKDIGS,MAP1,MAP2,MEANW01,MEANW02,MEANW03,SOME01,SOME02,SOME03,NEWS1,NEWS2,\
         PAPER_3,PHOTO,MEMO,POSTIT,PROFNOTE,PARTSCR,PT1BAK,PT2BAK,PT3BAK,CONGRAT,CONGRATS",
        "cinématiques",
        "Cutscenes (24)",
    ),
    ("Barre d'actions", "PANEL1,PANEL2", "barre", "Action bar"),
    ("Personnages et objets", "", "sprites", "Characters and objects"),
];

/// liste déroulante des modèles Upscayl
fn model_combo(ui: &mut egui::Ui, salt: impl std::hash::Hash + std::fmt::Debug, value: &mut String, models: &[String]) {
    egui::ComboBox::from_id_salt(salt).selected_text(value.clone()).show_ui(ui, |ui| {
        for m in models {
            ui.selectable_value(value, m.clone(), m);
        }
    });
}

/// tutoriel des textures HD (wiki du dépôt)
fn textures_guide(lang: Lang) -> &'static str {
    // tutoriel en français ou en anglais seulement (doc technique)
    if lang == Lang::Fr {
        "https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki/Textures-HD"
    } else {
        "https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki/HD-Textures"
    }
}

fn find_root() -> Option<PathBuf> {
    // Windows : build_zig.bat (zip de release, sans Python) ou build.bat avec son traducteur Python ;
    // Linux : build_zig.sh (archive de release, ou dossier préparé par l'AppImage)
    let is_root = |d: &Path| {
        d.join("runtime").is_dir()
            && if cfg!(windows) {
                d.join("build_zig.bat").is_file() || (d.join("build.bat").is_file() && d.join("tools").join("recomp.py").is_file())
            } else {
                d.join("build_zig.sh").is_file()
            }
    };
    // l'AppImage prépare le projet dans ~/.local/share/DoubleTroubleRecomp et le donne par DTR_ROOT
    if let Some(r) = std::env::var_os("DTR_ROOT").map(PathBuf::from).filter(|d| is_root(d)) {
        return Some(r);
    }
    let mut starts = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        starts.push(exe);
    }
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    starts.iter().find_map(|s| s.ancestors().find(|d| is_root(d)).map(Path::to_path_buf))
}

fn to_image(img: &art::Rgba) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([img.w, img.h], &img.px)
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_theme(&cc.egui_ctx);
        // ancien exécutable laissé par une mise à jour du launcher
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::remove_file(exe.with_file_name(plat::exe("DoubleTroubleLauncher.old")));
        }
        let (tx, rx) = channel();
        let cfg = Config::load();
        // la version suit la langue du launcher : VF en français, VUS en anglais
        let mut player = music::Player::new(cfg.lang.index(), cfg.music_volume);
        if !cfg.music_mute {
            player.play();
        }
        let mut app = Self {
            root: find_root(),
            saved: cfg.clone(),
            gs: settings::GameSettings::load(),
            gs_saved: settings::GameSettings::load(),
            cfg,
            checks: Checks::default(),
            busy: Busy::No,
            game_running: false,
            last_input: 0.0,
            frozen_t: 0.0,
            last_ok: None,
            last_exit: None,
            log: Vec::new(),
            show_log: false,
            config_open: None,
            saves: saves::Listing { saves: Vec::new(), auto: None, last_used: 0, backups: Vec::new() },
            other_saves: Vec::new(),
            updates: None,
            updates_busy: false,
            updates_started: false,
            launcher_old: None,
            restart_ready: false,
            update_msg: None,
            save_confirm: None,
            restore_confirm: None,
            save_msg: None,
            mods: Vec::new(),
            upscayl: None,
            upscayl_models: Vec::new(),
            upscayl_model: mods::DEFAULT_MODEL.to_string(),
            new_mod_name: String::new(),
            // sprites HD encore expérimentaux : pas cochés par défaut
            pack_parts: [true, true, true, false],
            pack_same_model: true,
            part_models: std::array::from_fn(|_| mods::DEFAULT_MODEL.to_string()),
            // Raspberry Pi : pas d'Upscayl, et peu de mémoire graphique : processeur ×2
            pack_cpu: cfg!(target_arch = "aarch64"),
            pack_scale: if cfg!(target_arch = "aarch64") { 2 } else { 4 },
            pack_gentle: false,
            libc_files: 0,
            export_confirm: false,
            mod_msg: None,
            open_after: None,
            art: Art::default(),
            player,
            music_resume: false,
            progress: None,
            reports: reports::list(),
            report_confirm: None,
            parties: parties::list("fr"),
            partie_tex: Default::default(),
            partie_confirm: None,
            partie_msg: None,
            parties_all: false,
            report_msg: None,
            zoom_wait: None,
            pos_fix: None,
            tx,
            rx,
            ctx: cc.egui_ctx.clone(),
        };
        if let (Some(x), Some(y)) = (app.cfg.win_x, app.cfg.win_y) {
            if !app.cfg.maximized && on_screen(x, y) {
                app.pos_fix = Some((x, y));
            }
        }
        if app.cfg.game_path.is_empty() {
            // première fois : propose le dossier extrait à côté du projet, s'il existe
            if let Some(r) = &app.root {
                let guess = r.join("..").join("extracted").join("iso");
                if let Some(d) = find_game_dir(&guess) {
                    app.cfg.game_path = dunce(&d);
                }
            }
        }
        app.reload_saves();
        app.reload_mods();
        app.recheck();
        app
    }

    /// zoom de l'interface : réglé (Interface en haut à droite) ou automatique selon la taille de la fenêtre,
    /// mesurée en points Windows (sans le zoom), pour ne pas dépendre du zoom lui-même
    fn apply_zoom(&mut self, ctx: &egui::Context) {
        let z = ctx.zoom_factor();
        if self.cfg.ui_scale != 0 {
            let target = self.cfg.ui_scale as f32 / 100.0;
            if (target - z).abs() > 0.01 {
                ctx.set_zoom_factor(target);
            }
            self.zoom_wait = None;
            return;
        }
        let Some(r) = ctx.input(|i| i.viewport().inner_rect) else { return };
        let key = (r.width().round() as i32, r.height().round() as i32);
        if self.zoom_wait == Some(key) {
            return;
        }
        // écart d'au moins 0,08 : les arrondis de taille ne font pas basculer d'un cran à l'autre
        let raw = (r.width() * z / 1350.0).min(r.height() * z / 720.0).clamp(1.0, 2.0);
        if (raw - z).abs() > 0.08 {
            ctx.set_zoom_factor(auto_zoom(r.width() * z, r.height() * z));
            self.zoom_wait = Some(key);
        } else {
            self.zoom_wait = None;
        }
    }

    fn t(&self, fr: &'static str, en: &'static str) -> &'static str {
        i18n::tr(self.cfg.lang, fr, en)
    }

    fn ui_handle(&self) -> Ui {
        Ui { tx: self.tx.clone(), ctx: self.ctx.clone() }
    }

    fn prereqs_ok(&self) -> bool {
        self.checks.prereqs_ok()
    }

    /// la compilation passe par MSVC (build.bat) plutôt que par zig (build_zig.bat)
    fn build_with_msvc(&self) -> bool {
        self.checks.use_msvc(self.cfg.use_msvc)
    }

    /// résumé des prérequis de la voie de compilation retenue
    fn prereqs_label(&self) -> &'static str {
        if self.build_with_msvc() {
            "MSVC · Python · capstone · SDL2"
        } else {
            self.t("zig · traducteur · SDL2", "zig · translator · SDL2")
        }
    }

    fn ready(&self) -> bool {
        self.checks.game_dir.is_some() && self.prereqs_ok() && self.checks.built
    }

    /// charge les visuels depuis la copie du jeu quand le dossier du jeu change
    fn refresh_art(&mut self) {
        if self.art.dir == self.checks.game_dir {
            return;
        }
        self.art = Art { dir: self.checks.game_dir.clone(), ..Default::default() };
        let Some(dir) = self.art.dir.clone() else { return };
        let opts = egui::TextureOptions::LINEAR;
        let found = art::backdrops(&dir);
        self.art.names = found.iter().map(|(n, _)| *n).collect();
        self.art.raw = found.into_iter().map(|(_, img)| img).collect();
        self.art.frames = self
            .art
            .raw
            .iter()
            .map(|img| {
                let [x0, y0, x1, y1] = img.frame();
                Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1))
            })
            .collect();
        self.art.backdrops = self
            .art
            .raw
            .iter()
            .enumerate()
            .map(|(i, b)| self.ctx.load_texture(format!("backdrop{i}"), to_image(b), opts))
            .collect();
        self.art.logo = art::logo(&dir).map(|l| self.ctx.load_texture("logo", to_image(&l), opts));
    }

    fn mods_dir(&self) -> Option<PathBuf> {
        self.root.as_ref().map(|r| mods::dir(r, &self.gs.mods_dir))
    }

    fn reload_mods(&mut self) {
        self.mods = self.mods_dir().map(|d| mods::list(&d)).unwrap_or_default();
        self.upscayl = mods::find_upscayl();
        self.upscayl_models = self.upscayl.as_ref().map(|b| mods::upscayl_models(b)).unwrap_or_default();
        if !self.upscayl_models.is_empty() && !self.upscayl_models.contains(&self.upscayl_model) {
            self.upscayl_model = self.upscayl_models[0].clone();
        }
        self.art.hd_key.clear();
    }

    /// décors HD à charger : mods actifs, pack HD et décors HD activés
    fn hd_active(&self) -> bool {
        self.gs.mods_enabled && self.gs.hd_pack && self.gs.hd_decors
    }

    /// visibles en jeu : le filtre CRT affiche toujours les décors d'origine
    fn hd_shown(&self) -> bool {
        self.hd_active() && self.gs.filter != 3
    }

    /// (re)charge les décors HD de la bannière et de l'aperçu quand les mods ou les réglages changent
    fn refresh_hd(&mut self) {
        let key = format!(
            "{:?}|{}|{:?}|{}",
            self.art.dir,
            self.hd_active(),
            self.gs.mods_disabled,
            self.mods.iter().map(|m| format!("{}:{}:{}", m.id, m.hd_images, m.game)).collect::<Vec<_>>().join(",")
        ) + self.game_lang().code();
        if key == self.art.hd_key {
            return;
        }
        self.art.hd_key = key;
        self.art.preview_key = None;
        let active = self.hd_active();
        let disabled = self.gs.mods_disabled.clone();
        let game = self.game_lang().code();
        self.art.hd_raw = self
            .art
            .names
            .iter()
            .map(|n| {
                active
                    .then(|| mods::hd_image(&self.mods, &disabled, game, n))
                    .flatten()
                    .and_then(|p| mods::load_png(&p))
                    .map(|img| img.top(140, 200))
            })
            .collect();
        self.art.hd_tex = self
            .art
            .hd_raw
            .iter()
            .enumerate()
            .map(|(i, img)| {
                img.as_ref().map(|img| self.ctx.load_texture(format!("hd{i}"), to_image(img), egui::TextureOptions::LINEAR))
            })
            .collect();
    }

    /// crée ou complète un pack HD, partie par partie : (index dans PACK_PARTS, modèle Upscayl).
    /// - Upscayl : hd_export.py exporte les images d'origine (sans les agrandir) dans un dossier de travail
    ///   (.source du pack), puis le launcher les agrandit morceau par morceau (upscale.rs : pauses, priorité
    ///   basse, progression réelle) ; images fixes d'un même modèle ensemble, sprites à part.
    /// - Processeur : hd_export.py --echelle 2|4 (Scale2x), sans carte graphique.
    /// Dossier : hd_upscayl[_modèle][_x2] (un modèle), hd_perso[_x2] (un modèle par partie), hd_processeur_x2|x4.
    fn create_hd_pack(&mut self, target: Option<PathBuf>, parts: Vec<(usize, String)>, scale: u32, cpu: bool) {
        let (Some(game), Some(mdir)) = (self.checks.game_dir.clone(), self.mods_dir()) else { return };
        if parts.is_empty() {
            return;
        }
        // un pack par version du jeu : ses images (textes dessinés) diffèrent d'une version à l'autre
        let g = self.game_lang().code();
        let sprites = parts.iter().any(|(i, _)| *i == 3);
        let mut steps = Vec::new();
        if cpu {
            // Scale2x double la taille : ×2 ou ×4 seulement
            let scale = if scale >= 4 { 4 } else { 2 };
            let target = target.unwrap_or_else(|| mdir.join(mods::cpu_pack(scale, g)));
            mods::write_mod_ini_cpu(&target, g, scale);
            let base = format!("{PY} -I tools/hd_export.py \"{}\" \"{}\" --echelle {scale}", game.display(), target.join("hd").display());
            let motif: Vec<&str> = parts.iter().filter(|(i, _)| *i < 3).map(|(i, _)| PACK_PARTS[*i].1).collect();
            if !motif.is_empty() {
                steps.push(format!("{base} --motif {}", motif.join(",")));
            }
            if sprites {
                steps.push(format!("{base} --sans-decors --planches --sprites"));
            }
            self.start_task("hd", steps);
            return;
        }
        let Some(bin) = self.upscayl.clone() else { return };
        let first = parts[0].1.clone();
        let same = parts.iter().all(|(_, m)| *m == first);
        let target = target.unwrap_or_else(|| {
            mdir.join(if same { mods::pack_id_scaled(&first, scale, g) } else { mods::mixed_pack_scaled(scale, g) })
        });
        if same {
            mods::write_mod_ini(&target, &first, g, scale);
        } else {
            let desc: Vec<String> = parts.iter().map(|(i, m)| format!("{} {m}", PACK_PARTS[*i].2)).collect();
            mods::write_mod_ini_mixed(&target, &desc.join(", "), g, scale);
        }
        // dossier de travail (images d'origine), commence par « . » : ignoré par le jeu, supprimé après
        let work = target.join(".source");
        // carte modeste : morceaux plus petits, moins par lancement d'Upscayl, pauses plus longues
        let (piece, pause, lot) = if self.pack_gentle { (256, 1500, 8) } else { (384, 500, 16) };
        let vider = format!("@vider\t{}", work.display());
        let export = |extra: &str| format!("{PY} -I tools/hd_export.py \"{}\" \"{}\" {extra}", game.display(), work.display());
        let agrandir = |m: &str| {
            format!("@agrandir\t{}\t{}\t{}\t{m}\t{scale}\t{piece}\t{pause}\t{lot}", work.display(), target.join("hd").display(), bin.display())
        };
        // images fixes, regroupées par modèle
        let mut models: Vec<&String> = parts.iter().filter(|(i, _)| *i < 3).map(|(_, m)| m).collect();
        models.dedup();
        let mut done: Vec<&String> = Vec::new();
        for m in models {
            if done.contains(&m) {
                continue;
            }
            done.push(m);
            let motif: Vec<&str> = parts.iter().filter(|(i, pm)| *i < 3 && pm == m).map(|(i, _)| PACK_PARTS[*i].1).collect();
            steps.push(vider.clone());
            steps.push(export(&format!("--motif {}", motif.join(","))));
            steps.push(agrandir(m));
        }
        if let Some((_, m)) = parts.iter().find(|(i, _)| *i == 3) {
            steps.push(vider.clone());
            steps.push(export("--sans-decors --planches --sprites"));
            steps.push(agrandir(m));
        }
        self.start_task("hd", steps);
    }

    /// refait seulement les images vides d'un pack (hd_export.py --reparer), avec le modèle du pack
    fn repair_hd_pack(&mut self, target: PathBuf, model: String, scale: u32) {
        let Some(game) = self.checks.game_dir.clone() else { return };
        let mut cmd = format!(
            "{PY} -I tools/hd_export.py \"{}\" \"{}\" --reparer --upscayl {model} --upscayl-echelle {scale}",
            game.display(),
            target.join("hd").display()
        );
        if let Some(bin) = &self.upscayl {
            cmd.push_str(&format!(" --upscayl-bin \"{}\"", bin.display()));
        }
        self.start_task("hd", vec![cmd]);
    }

    fn mods_card(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.lang;
        let tr = |fr: &'static str, e: &'static str| i18n::tr(lang, fr, e);
        let running = self.game_running;
        let busy = self.busy != Busy::No;
        let can_create = !busy && self.checks.game_dir.is_some() && self.checks.python.is_some();
        // le pack HD passe encore par tools\hd_export.py : sans Python, ses boutons sont grisés
        let no_python = self.checks.done && self.checks.python.is_none();
        let mut open_dir = false;
        let mut refresh = false;
        let mut create = false;
        let mut add_sprites: Option<(PathBuf, String, u32, bool)> = None;
        let mut add_bar: Option<(PathBuf, String, u32, bool)> = None;
        let mut stop = false;
        let mut repair: Option<(PathBuf, String, u32)> = None;
        let mut export = false;
        let mut new_mod = false;
        card(ui, |ui| {
            title(ui, tr("Mods et décors HD", "Mods & HD backgrounds"));
            ui.add_enabled_ui(!running, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut self.gs.mods_enabled, tr("Activer les mods", "Enable mods"));
                    ui.add_enabled_ui(self.gs.mods_enabled, |ui| {
                        ui.checkbox(&mut self.gs.hd_pack, tr("Pack HD", "HD pack"));
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(24.0);
                    ui.add_enabled_ui(self.gs.mods_enabled && self.gs.hd_pack, |ui| {
                        ui.checkbox(&mut self.gs.hd_decors, tr("Décors", "Backgrounds"));
                        ui.checkbox(&mut self.gs.hd_sprites, tr("Personnages et objets", "Characters and objects")).on_hover_text(tr(
                            "Expérimental, encore bogué (images coupées, personnages absents) : à décocher pour le moment.",
                            "Experimental, still buggy (cut-off pictures, missing characters): untick for now.",
                        ));
                        ui.label(RichText::new(tr("(expérimental)", "(experimental)")).color(ACCENT).small());
                        ui.checkbox(&mut self.gs.hd_panel, tr("Barre d'actions", "Action bar")).on_hover_text(tr(
                            "Verbes, fond de la barre et panneau d'options en HD (PANEL1, PANEL2 du pack).",
                            "Verbs, bar background and options panel in HD (the pack's PANEL1, PANEL2).",
                        ));
                    });
                });
                if self.gs.filter == 3 && self.gs.hd_pack {
                    ui.label(RichText::new(tr("Le filtre CRT affiche les décors d'origine.", "The CRT filter shows the original backgrounds.")).weak());
                }
                if self.mods.is_empty() {
                    ui.label(RichText::new(tr("Aucun mod installé.", "No mod installed.")).weak());
                }
                let cur = self.game_lang().code();
                ui.add_enabled_ui(self.gs.mods_enabled, |ui| {
                    for m in &self.mods {
                        // fait avec une autre version du jeu : ses images montreraient les textes d'une autre langue
                        if m.game != cur {
                            ui.horizontal(|ui| {
                                let mut off = false;
                                ui.add_enabled(false, egui::Checkbox::new(&mut off, RichText::new(&m.name).strong()));
                                ui.label(
                                    RichText::new(tr("autre version du jeu : {v}", "other game version: {v}").replace("{v}", Lang::from_code(&m.game).name()))
                                        .color(BAD)
                                        .small(),
                                )
                                .on_hover_text(tr(
                                    "Les images du jeu diffèrent d'une version à l'autre (textes dessinés dans les décors, journaux, cartes, barre d'actions) : un pack ne sert qu'à la version dont il vient. Créez-en un avec le jeu choisi.",
                                    "The game's pictures differ from one version to another (text drawn in backgrounds, newspapers, maps, action bar): a pack only works with the version it comes from. Create one with the chosen game.",
                                ));
                            });
                            continue;
                        }
                        let mut on = !self.gs.mods_disabled.contains(&m.id);
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut on, RichText::new(&m.name).strong()).changed() {
                                if on {
                                    self.gs.mods_disabled.retain(|d| d != &m.id);
                                } else {
                                    self.gs.mods_disabled.push(m.id.clone());
                                }
                            }
                            if m.hd_images > 0 {
                                ui.label(RichText::new(format!("HD · {} {}", m.hd_images, tr("images", "pictures"))).color(ACCENT).small());
                            }
                            if m.hd_sprites > 0 {
                                ui.label(RichText::new(format!("{} {}", m.hd_sprites, tr("sprites", "sprites"))).color(ACCENT).small());
                            }
                            // méthode du pack, pour le compléter pareil : modèle Upscayl (s'il est installé), ou processeur
                            let method = m.model.clone().filter(|_| self.upscayl.is_some()).or_else(|| m.cpu.then(|| "Scale2x".to_string()));
                            // pack de décors sans sprites (ou incomplet) : les créer avec le même modèle
                            if let (Some(model), true) = (&method, m.hd_images > 0 && !m.hd_sprites_complete) {
                                let label = if m.hd_sprites == 0 {
                                    tr("+ sprites HD", "+ HD sprites")
                                } else {
                                    tr("Compléter les sprites HD", "Complete the HD sprites")
                                };
                                if ui
                                    .add_enabled(can_create, egui::Button::new(label).small())
                                    .on_hover_text(tr(
                                        "Crée les personnages, objets et curseur en HD avec le même modèle que les décors ({model}). Prend du temps.",
                                        "Creates the characters, objects and cursor in HD with the same model as the backgrounds ({model}). Takes a while.",
                                    ).replace("{model}", model))
                                    .clicked()
                                {
                                    add_sprites = Some((m.path.clone(), model.clone(), m.scale, m.cpu));
                                }
                            }
                            // pack créé avant la barre d'actions HD : l'ajouter avec le même modèle (2 images)
                            if let (Some(model), true) = (&method, m.hd_images > 0 && !m.has_panel) {
                                if ui
                                    .add_enabled(can_create, egui::Button::new(tr("+ barre d'actions", "+ action bar")).small())
                                    .on_hover_text(tr(
                                        "Ajoute la barre d'actions en HD (PANEL1, PANEL2) avec le même modèle que le pack ({model}). Quelques secondes.",
                                        "Adds the action bar in HD (PANEL1, PANEL2) with the same model as the pack ({model}). A few seconds.",
                                    ).replace("{model}", model))
                                    .clicked()
                                {
                                    add_bar = Some((m.path.clone(), model.clone(), m.scale, m.cpu));
                                }
                            }
                            // images ratées (vides) après un plantage du pilote ou un export interrompu
                            if let (Some(model), true, true) = (&m.model, m.hd_images + m.hd_sprites > 0, self.upscayl.is_some()) {
                                if ui
                                    .add_enabled(can_create, egui::Button::new(tr("Réparer", "Repair")).small())
                                    .on_hover_text(tr(
                                        "Refait seulement les images vides du pack (après un plantage ou un export interrompu), avec son modèle ({model}). Fermez jeux et applis 3D pendant ce temps.",
                                        "Redoes only the empty pictures of the pack (after a crash or an interrupted export), with its model ({model}). Close games and 3D apps meanwhile.",
                                    ).replace("{model}", model))
                                    .clicked()
                                {
                                    repair = Some((m.path.clone(), model.clone(), m.scale));
                                }
                            }
                            if m.files > 0 {
                                ui.label(RichText::new(format!("{} {}", m.files, tr("fichiers", "files"))).color(OK).small());
                            }
                        });
                        let mut sub = m.description.clone();
                        if !m.author.is_empty() {
                            sub = if sub.is_empty() { m.author.clone() } else { format!("{sub} · {}", m.author) };
                        }
                        if !sub.is_empty() {
                            ui.label(RichText::new(sub).weak().small());
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("Ouvrir le dossier des mods", "Open mods folder")).clicked() {
                        open_dir = true;
                    }
                    if ui.button(tr("Actualiser", "Refresh")).clicked() {
                        refresh = true;
                    }
                });
                ui.separator();
                ui.label(RichText::new(tr("Créer un pack HD", "Create an HD pack")).strong());
                let upscayl_ok = self.upscayl.is_some();
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr("Méthode :", "Method:"));
                    ui.radio_value(&mut self.pack_cpu, false, tr("Upscayl (carte graphique)", "Upscayl (graphics card)")).on_hover_text(tr(
                        "Réseau de neurones (Real-ESRGAN) : le plus beau rendu, mais il fait travailler la carte graphique à fond.",
                        "Neural network (Real-ESRGAN): the nicest result, but it works the graphics card hard.",
                    ));
                    ui.radio_value(&mut self.pack_cpu, true, tr("Processeur (Scale2x)", "Processor (Scale2x)")).on_hover_text(tr(
                        "Sans carte graphique : aucun risque pour le pilote, convient au Raspberry Pi et aux petites machines. Contours adoucis, moins fins qu'avec Upscayl.",
                        "No graphics card: no risk for the driver, suits the Raspberry Pi and small machines. Smoothed edges, less detailed than with Upscayl.",
                    ));
                });
                // Scale2x double la taille : pas de ×3
                if self.pack_cpu && self.pack_scale == 3 {
                    self.pack_scale = 4;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr("Taille :", "Size:"));
                    for sc in [2u32, 3, 4] {
                        if sc == 3 && self.pack_cpu {
                            continue;
                        }
                        ui.radio_value(&mut self.pack_scale, sc, format!("×{sc}"));
                    }
                    ui.label(RichText::new(tr(
                        "×2 : 4 fois moins de mémoire qu'en ×4, conseillé pour un Raspberry Pi ou une petite carte graphique.",
                        "×2: 4 times less memory than ×4, recommended for a Raspberry Pi or a small graphics card.",
                    )).weak().small());
                });
                if !self.pack_cpu && upscayl_ok {
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut self.pack_same_model, tr("Même modèle pour tout", "One model for everything")).on_hover_text(tr(
                            "Décoché : un modèle par partie (par exemple les décors avec un modèle, la barre d'actions avec un autre), dans mods\\hd_perso. Les modèles ne rendent pas les couleurs pareil : le mélange peut se voir.",
                            "Unticked: one model per part (for instance backgrounds with one model, the action bar with another), in mods\\hd_perso. Models don't render colours the same way: the mix may show.",
                        ));
                        if self.pack_same_model {
                            model_combo(ui, "upscayl_model", &mut self.upscayl_model, &self.upscayl_models);
                        }
                    });
                    ui.checkbox(&mut self.pack_gentle, tr("Carte graphique modeste (plus lent, plus doux)", "Modest graphics card (slower, gentler)")).on_hover_text(tr(
                        "Morceaux plus petits (256 px au lieu de 384) et pauses plus longues (1,5 s au lieu de 0,5 s) entre deux morceaux.",
                        "Smaller pieces (256 px instead of 384) and longer pauses (1.5 s instead of 0.5 s) between two pieces.",
                    ));
                }
                for (i, (fr, _, _, e)) in PACK_PARTS.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.add_space(24.0);
                        let cb = ui.checkbox(&mut self.pack_parts[i], tr(fr, e));
                        match i {
                            0 => cb.on_hover_text(tr("Les 122 décors des pièces.", "The 122 room backgrounds.")),
                            1 => cb.on_hover_text(tr(
                                "Les 24 images fixes des cinématiques : pyramide, cartes, journaux, écrans de partie…",
                                "The 24 still cutscene pictures: pyramid, maps, newspapers, part screens…",
                            )),
                            2 => cb.on_hover_text(tr(
                                "Verbes, fond de la barre et panneau d'options (PANEL1, PANEL2).",
                                "Verbs, bar background and options panel (PANEL1, PANEL2).",
                            )),
                            _ => cb.on_hover_text(tr(
                                "Expérimental, encore bogué : plusieurs milliers d'images, nettement plus long.",
                                "Experimental, still buggy: thousands of images, much longer.",
                            )),
                        };
                        if i == 3 {
                            ui.label(RichText::new(tr("(expérimental)", "(experimental)")).color(ACCENT).small());
                        }
                        if !self.pack_same_model && !self.pack_cpu && upscayl_ok {
                            model_combo(ui, ("part_model", i), &mut self.part_models[i], &self.upscayl_models);
                        }
                    });
                }
                if !self.pack_cpu {
                    if upscayl_ok {
                        // prévenir avant de lancer : Upscayl peut faire décrocher le pilote graphique
                        egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(0xFF, 0xD2, 0x00, 24))
                            .stroke(Stroke::new(1.0, ACCENT))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.label(RichText::new(tr("Calcul lourd pour la carte graphique", "Heavy work for the graphics card")).strong().color(ACCENT));
                                ui.label(RichText::new(tr(
                                    "Upscayl fait travailler la carte graphique à fond, surtout pour les personnages et objets (des milliers d'images). Les images partent par petits morceaux, avec une pause entre deux, mais fermez les jeux, vidéos et applis 3D pendant la création, et commencez par les décors. Si l'écran se coupe ou que la carte affiche une erreur : Arrêter, puis cochez « Carte graphique modeste » ou choisissez Processeur.",
                                    "Upscayl works the graphics card hard, especially for characters and objects (thousands of pictures). Pictures go in small pieces, with a pause between two, but close games, videos and 3D apps while it runs, and start with the backgrounds. If the screen goes black or the card shows an error: Stop, then tick \"Modest graphics card\" or choose Processor.",
                                )).small());
                            });
                    } else {
                        // Upscayl absent : prévenir clairement, avec quoi faire (ou passer par le processeur)
                    egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(0xFF, 0xD2, 0x00, 24))
                            .stroke(Stroke::new(1.0, ACCENT))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.label(RichText::new(tr("Upscayl n'est pas installé", "Upscayl is not installed")).strong().color(ACCENT));
                                ui.label(RichText::new(tr(
                                    "Ce logiciel gratuit crée le pack HD (décors, cinématiques, barre d'actions) en un clic (il faut une carte graphique compatible Vulkan). Installez-le, puis cliquez sur Actualiser.",
                                    "This free program creates the HD pack (backgrounds, cutscenes, action bar) in one click (it needs a Vulkan-capable graphics card). Install it, then click Refresh.",
                                )));
                                ui.horizontal_wrapped(|ui| {
                                    ui.hyperlink_to(tr("Télécharger Upscayl", "Download Upscayl"), "https://upscayl.org");
                                    ui.label(RichText::new("·").weak());
                                    ui.hyperlink_to(tr("Guide des textures HD", "HD textures guide"), textures_guide(lang));
                                });
                            });
                        ui.label(RichText::new(tr(
                            "Sans Upscayl, la méthode Processeur crée aussi un pack, sans carte graphique.",
                            "Without Upscayl, the Processor method also creates a pack, without a graphics card.",
                        )).weak().small());
                    }
                }
                if cfg!(target_arch = "aarch64") {
                    ui.label(RichText::new(tr(
                        "Raspberry Pi : Upscayl n'existe pas sur ARM. Choisissez Processeur ×2, ou créez le pack ×2 sur un PC puis copiez son dossier dans mods.",
                        "Raspberry Pi: Upscayl does not exist on ARM. Choose Processor ×2, or create the ×2 pack on a PC and copy its folder into mods.",
                    )).weak().small());
                }
                let some = self.pack_parts.iter().any(|&b| b);
                ui.horizontal(|ui| {
                    if ui.add_enabled(can_create && some && (self.pack_cpu || upscayl_ok), egui::Button::new(tr("Créer le pack", "Create pack"))).clicked() {
                        create = true;
                    }
                    if matches!(self.busy, Busy::Task("hd")) && ui.button(tr("Arrêter", "Stop")).clicked() {
                        stop = true;
                    }
                });
                if no_python {
                    python_note(ui, lang);
                }
                if matches!(self.busy, Busy::Task("hd")) {
                    let w = ui.available_width();
                    self.progress_bar(ui, w);
                }
                let g = self.game_lang().code();
                let folder = if self.pack_cpu {
                    mods::cpu_pack(if self.pack_scale >= 4 { 4 } else { 2 }, g)
                } else if self.pack_same_model {
                    mods::pack_id_scaled(&self.upscayl_model, self.pack_scale, g)
                } else {
                    mods::mixed_pack_scaled(self.pack_scale, g)
                };
                ui.label(RichText::new(format!(
                    "{} mods\\{folder}",
                    tr(
                        "Décors, cinématiques et barre d'actions : 148 images, quelques minutes ; personnages et objets : plusieurs milliers d'images, nettement plus long. Fermez les jeux et applis 3D pendant la création. Dossier :",
                        "Backgrounds, cutscenes and action bar: 148 images, a few minutes; characters and objects: thousands of images, much longer. Close games and 3D apps while it runs. Folder:"
                    ),
                )).weak().small());
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("Faire son propre pack HD", "Make your own HD pack")).strong());
                    ui.hyperlink_to(tr("(tutoriel)", "(tutorial)"), textures_guide(lang));
                });
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(can_create, egui::Button::new(tr("Exporter les images d'origine", "Export original images")))
                        .clicked()
                    {
                        export = true;
                    }
                    if matches!(self.busy, Busy::Task("hd-export")) && ui.button(tr("Arrêter", "Stop")).clicked() {
                        stop = true;
                    }
                });
                if no_python {
                    python_note(ui, lang);
                }
                ui.label(RichText::new(format!(
                    "{} mods\\{}",
                    tr(
                        "Décors, cinématiques et barre d'actions (148 PNG 320×200), puis personnages et objets (sous-dossiers SHEETS et SPRITES, 2 à 3 min), à agrandir avec l'outil de votre choix. Dossier :",
                        "Backgrounds, cutscenes and action bar (148 320×200 PNGs), then characters and objects (SHEETS and SPRITES subfolders, 2-3 min), to upscale with any tool. Folder:",
                    ),
                    mods::export_dir(self.game_lang().code())
                )).weak().small());
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_mod_name).hint_text(tr("Nom du mod", "Mod name")).desired_width(200.0));
                    let ok = !mods::id_from_name(&self.new_mod_name).is_empty();
                    if ui.add_enabled(ok, egui::Button::new(tr("Nouveau mod", "New mod"))).clicked() {
                        new_mod = true;
                    }
                });
                ui.label(RichText::new(tr(
                    "Crée mods\\<nom>\\hd : déposez-y les PNG agrandis sous le même nom et dans le même sous-dossier (LOC01.png, CLIO1.png, PANEL2.png, SHEETS\\BUD_1.png, SPRITES\\A01_04.png), image entière agrandie du même facteur (×4 : 1280×800 pour un décor). Objets détourés à la main : png_alpha=1 dans mod.ini, la transparence de vos PNG décide (voir le tutoriel).",
                    "Creates mods\\<name>\\hd: drop the upscaled PNGs there with the same name and subfolder (LOC01.png, CLIO1.png, PANEL2.png, SHEETS\\BUD_1.png, SPRITES\\A01_04.png), whole image upscaled by the same factor (×4: 1280×800 for a background). Objects cut out by hand: png_alpha=1 in mod.ini lets your PNGs' transparency decide (see the tutorial).",
                )).weak().small());
                if let Some((good, m)) = &self.mod_msg {
                    ui.label(RichText::new(m).color(if *good { OK } else { BAD }));
                }
            });
            if running {
                ui.label(RichText::new(tr("En jeu : le pack HD se règle aussi avec F12.", "In game: the HD pack can also be set with F12.")).weak());
            }
        });
        if open_dir {
            if let Some(d) = self.mods_dir() {
                saves::open_folder(&d);
            }
        }
        if refresh {
            self.reload_mods();
        }
        if create {
            let parts: Vec<(usize, String)> = (0..PACK_PARTS.len())
                .filter(|&i| self.pack_parts[i])
                .map(|i| (i, if self.pack_same_model { self.upscayl_model.clone() } else { self.part_models[i].clone() }))
                .collect();
            self.create_hd_pack(None, parts, self.pack_scale, self.pack_cpu);
        }
        if let Some((path, model, scale, cpu)) = add_sprites {
            self.create_hd_pack(Some(path), vec![(3, model)], scale, cpu);
        }
        if let Some((path, model, scale, cpu)) = add_bar {
            self.create_hd_pack(Some(path), vec![(2, model)], scale, cpu);
        }
        if stop {
            self.stop_task();
        }
        if let Some((path, model, scale)) = repair {
            self.repair_hd_pack(path, model, scale);
        }
        if export {
            self.export_confirm = true;
        }
        if self.export_confirm {
            self.export_dialog(ui, lang);
        }
        if new_mod {
            self.new_mod();
        }
    }

    /// confirmation avant l'export : ce qu'il fait, combien de temps, où ça va
    fn export_dialog(&mut self, ui: &mut egui::Ui, lang: Lang) {
        let tr = |fr: &'static str, e: &'static str| i18n::tr(lang, fr, e);
        let mut go = false;
        let mut cancel = false;
        let modal = egui::Modal::new(ui.scope_id().with("export_confirm")).show(ui.ctx(), |ui| {
            ui.set_max_width(460.0);
            ui.label(RichText::new(tr("Exporter les images d'origine ?", "Export the original pictures?")).heading().color(ACCENT));
            ui.add_space(6.0);
            ui.label(tr(
                "Le launcher va extraire les images du jeu en PNG, à leur taille d'origine :",
                "The launcher will extract the game's pictures as PNG, at their original size:",
            ));
            ui.label(tr(
                "• décors, cinématiques et barre d'actions : 148 images 320×200, quelques secondes ;",
                "• backgrounds, cutscenes and action bar: 148 320×200 pictures, a few seconds;",
            ));
            ui.label(tr(
                "• puis personnages et objets (SHEETS et SPRITES) : plusieurs milliers d'images, 2 à 3 minutes.",
                "• then characters and objects (SHEETS and SPRITES): thousands of pictures, 2-3 minutes.",
            ));
            ui.add_space(4.0);
            ui.label(format!(
                "{} mods\\{}{}",
                tr("Rien n'est agrandi : ce sont les images à retoucher ou agrandir avec l'outil de votre choix. Elles vont dans", "Nothing is upscaled: these are the pictures to retouch or upscale with any tool. They go to"),
                mods::export_dir(self.game_lang().code()),
                tr(
                    " (ignoré par le jeu), qui s'ouvrira à la fin. Le bouton Arrêter interrompt l'export à tout moment.",
                    " (ignored by the game), which opens at the end. The Stop button interrupts the export at any time.",
                ),
            ));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(RichText::new(tr("Lancer l'export", "Start the export")).strong()).clicked() {
                    go = true;
                }
                if ui.button(tr("Annuler", "Cancel")).clicked() {
                    cancel = true;
                }
            });
        });
        if go {
            self.export_confirm = false;
            self.export_originals();
        } else if cancel || modal.should_close() {
            self.export_confirm = false;
        }
    }

    /// images d'origine en PNG dans mods/_decors_originaux (ignoré par le jeu) : décors 320×200, puis
    /// personnages et objets dans SHEETS/ et SPRITES/ ; ouvre le dossier à la fin
    fn export_originals(&mut self) {
        let (Some(game), Some(mdir)) = (self.checks.game_dir.clone(), self.mods_dir()) else { return };
        let out = mdir.join(mods::export_dir(self.game_lang().code()));
        let base = format!("{PY} -I tools/hd_export.py \"{}\" \"{}\"", game.display(), out.display());
        // décors d'abord (quelques secondes), puis planches PCX et fichiers SPR (2 à 3 minutes)
        let steps = vec![base.clone(), format!("{base} --sans-decors --planches --sprites")];
        self.open_after = Some(out);
        self.mod_msg = None;
        self.start_task("hd-export", steps);
    }

    fn new_mod(&mut self) {
        let Some(mdir) = self.mods_dir() else { return };
        let lang = self.cfg.lang;
        self.mod_msg = Some(match mods::create_mod(&mdir, &self.new_mod_name, self.game_lang().code()) {
            Ok(hd) => {
                saves::open_folder(&hd);
                self.new_mod_name.clear();
                self.reload_mods();
                (true, format!("{} {}", i18n::tr(lang, "Créé :", "Created:"), hd.display()))
            }
            Err(e) => (false, e),
        });
    }

    /// version du jeu choisi (française tant qu'elle n'est pas reconnue)
    fn game_lang(&self) -> Lang {
        self.checks.game_version().unwrap_or(Lang::Fr)
    }

    /// sauvegardes de la version du jeu choisi : saves (FR) ou saves_xx
    fn saves_dir(&self) -> Option<PathBuf> {
        self.root.as_ref().map(|r| version::saves_dir(r, self.game_lang()))
    }

    fn reload_saves(&mut self) {
        if let Some(d) = self.saves_dir() {
            self.saves = saves::list(&d);
        }
        let cur = self.game_lang();
        self.other_saves = match &self.root {
            Some(r) => Lang::ALL
                .into_iter()
                .filter(|&v| v != cur)
                .map(|v| (v, saves::list(&version::saves_dir(r, v))))
                .filter(|(_, l)| !l.saves.is_empty() || l.auto.is_some())
                .collect(),
            None => Vec::new(),
        };
        self.parties = parties::list(self.game_lang().code());
    }

    fn partie_thumb(&mut self, path: &Path) -> Option<egui::TextureHandle> {
        if !self.partie_tex.contains_key(path) {
            let name = format!("partie:{}", path.display());
            let t = parties::thumb(path).map(|img| self.ctx.load_texture(name, to_image(&img), egui::TextureOptions::LINEAR));
            self.partie_tex.insert(path.to_path_buf(), t);
        }
        self.partie_tex.get(path).cloned().flatten()
    }

    /// parties enregistrées depuis le menu F12 du jeu (illimitées, avec l'image du jeu au moment de la sauvegarde)
    fn parties_card(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.lang;
        let tr = |fr: &'static str, e: &'static str| i18n::tr(lang, fr, e);
        const SHOWN: usize = 6;
        let total = self.parties.len();
        let shown = if self.parties_all { total } else { total.min(SHOWN) };
        let rows: Vec<(PathBuf, u32, String)> = self.parties[..shown]
            .iter()
            .map(|p| {
                let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(p.time.max(0) as u64);
                (p.path.clone(), p.location, stamp(t, false))
            })
            .collect();
        let thumbs: Vec<Option<egui::TextureHandle>> = rows.iter().map(|r| self.partie_thumb(&r.0)).collect();
        let can_play = self.checks.can_load && self.checks.built && self.checks.game_dir.is_some() && self.busy == Busy::No && !self.game_running;
        let confirm = self.partie_confirm.clone();
        let msg = self.partie_msg.clone();
        enum Act {
            Play(PathBuf),
            Ask(PathBuf),
            Cancel,
            Trash(PathBuf),
            All(bool),
            OpenFolder,
            Refresh,
        }
        let mut act: Option<Act> = None;
        card(ui, |ui| {
            title(ui, tr("Parties du menu F12", "F12 menu saves"));
            ui.label(RichText::new(tr(
                "En jeu : F12, onglet Jeu, « Sauvegarder la partie ». Autant de parties que vous voulez, chacune avec l'image du moment.",
                "In game: F12, Jeu tab, “Sauvegarder la partie”. As many saves as you like, each with a picture of the moment.",
            )).weak());
            if rows.is_empty() {
                ui.label(RichText::new(tr("Aucune partie pour l'instant.", "No save yet.")).weak());
            }
            for ((path, loc, date), tex) in rows.iter().zip(&thumbs) {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(96.0, 60.0), egui::Sense::hover());
                    match tex {
                        Some(t) => paint_cover(ui.painter(), r, t, 1.0, 0.0),
                        None => {
                            ui.painter().rect_filled(r, CornerRadius::ZERO, CARD_DARK);
                        }
                    }
                    ui.painter().rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.5, Color32::BLACK), egui::StrokeKind::Inside);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(date).strong());
                        ui.label(RichText::new(format!("{} {loc}", tr("Lieu", "Location"))).weak());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if confirm.as_ref() == Some(path) {
                            if ui.button(tr("Annuler", "Cancel")).clicked() {
                                act = Some(Act::Cancel);
                            }
                            if ui.button(RichText::new(tr("Mettre à la corbeille", "Move to the bin")).color(BAD)).clicked() {
                                act = Some(Act::Trash(path.clone()));
                            }
                        } else {
                            if ui.small_button(tr("Supprimer", "Delete")).clicked() {
                                act = Some(Act::Ask(path.clone()));
                            }
                            if can_play
                                && ui
                                    .add(egui::Button::new(RichText::new(tr("Jouer", "Play")).strong().color(Color32::BLACK)).fill(ACCENT))
                                    .on_hover_text(tr("Lance le jeu directement sur cette partie.", "Starts the game straight on this save."))
                                    .clicked()
                            {
                                act = Some(Act::Play(path.clone()));
                            }
                        }
                    });
                });
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if total > SHOWN {
                    let label = if shown < total {
                        format!("{} ({total})", tr("Tout afficher", "Show all"))
                    } else {
                        tr("Afficher moins", "Show less").to_string()
                    };
                    if ui.button(label).clicked() {
                        act = Some(Act::All(shown < total));
                    }
                }
                if ui.button(tr("Ouvrir le dossier", "Open folder")).clicked() {
                    act = Some(Act::OpenFolder);
                }
                if ui.button(tr("Actualiser", "Refresh")).clicked() {
                    act = Some(Act::Refresh);
                }
            });
            if let Some((ok, m)) = &msg {
                ui.label(RichText::new(m).color(if *ok { OK } else { BAD }));
            }
        });
        let Some(a) = act else { return };
        match a {
            Act::Play(path) => {
                // la partie passe par l'emplacement 97 des sauvegardes (réservé, caché de la liste), comme dans le jeu
                let Some(dir) = self.saves_dir() else { return };
                let _ = std::fs::create_dir_all(&dir);
                match parties::export_state(&path, &dir.join(format!("SAVEGM.{}", saves::MENU_SLOT))) {
                    Ok(()) => {
                        self.partie_msg = None;
                        self.play_slot(Some(saves::MENU_SLOT));
                    }
                    Err(e) => self.partie_msg = Some((false, format!("{} : {e}", path.display()))),
                }
            }
            Act::Ask(path) => self.partie_confirm = Some(path),
            Act::Cancel => self.partie_confirm = None,
            Act::Trash(path) => {
                self.partie_confirm = None;
                self.partie_msg = if parties::trash(&path) {
                    Some((true, tr("Partie mise à la corbeille.", "Save moved to the bin.").to_string()))
                } else {
                    Some((false, tr("Impossible de supprimer cette partie.", "Couldn't delete this save.").to_string()))
                };
                self.partie_tex.remove(&path);
                self.parties = parties::list(self.game_lang().code());
            }
            Act::All(all) => self.parties_all = all,
            Act::OpenFolder => {
                if let Some(d) = parties::dir(self.game_lang().code()) {
                    saves::open_folder(&d);
                }
            }
            Act::Refresh => {
                self.partie_msg = None;
                self.parties = parties::list(self.game_lang().code());
            }
        }
    }

    fn thumb(&mut self, loc: u32) -> Option<egui::TextureHandle> {
        if !self.art.thumbs.contains_key(&loc) {
            let t = self
                .art
                .dir
                .as_ref()
                .and_then(|d| art::location(d, loc))
                .map(|img| self.ctx.load_texture(format!("loc{loc}"), to_image(&img), egui::TextureOptions::LINEAR));
            self.art.thumbs.insert(loc, t);
        }
        self.art.thumbs.get(&loc).cloned().flatten()
    }

    fn save_action(&mut self, act: SaveAct) {
        let Some(dir) = self.saves_dir() else { return };
        let lang = self.cfg.lang;
        let result = match act {
            SaveAct::AskDelete(s) => {
                self.save_confirm = Some(s);
                return;
            }
            SaveAct::AskRestore(p) => {
                self.restore_confirm = Some(p);
                return;
            }
            SaveAct::CancelAsk => {
                self.save_confirm = None;
                self.restore_confirm = None;
                return;
            }
            SaveAct::OpenFolder => {
                saves::open_folder(&dir);
                return;
            }
            SaveAct::Play(s) => {
                self.play_slot(Some(s));
                return;
            }
            SaveAct::PlayOther(p) => {
                let dst = dir.join(format!("SAVEGM.{}", saves::MENU_SLOT));
                match std::fs::create_dir_all(&dir).and_then(|_| std::fs::copy(&p, &dst)) {
                    Ok(_) => {
                        self.save_msg = None;
                        self.play_slot(Some(saves::MENU_SLOT));
                        return;
                    }
                    Err(e) => Err(e),
                }
            }
            SaveAct::CopyOther(p) => saves::import(&dir, &p).map(|n| {
                i18n::tr(lang, "Copiée ici sous le n° {n}.", "Copied here as save {n}.").replace("{n}", &n.to_string())
            }),
            SaveAct::Delete(s) => saves::delete(&dir, s).map(|_| {
                i18n::tr(lang, "Partie {s} retirée (une copie est gardée dans backups).", "Save {s} removed (a copy was kept in backups).")
                    .replace("{s}", &s.to_string())
            }),
            SaveAct::Backup => saves::backup(&dir, "").map(|n| {
                format!("{} {n}", i18n::tr(lang, "Copie de sécurité créée :", "Backup created:"))
            }),
            SaveAct::Restore(p) => saves::restore(&dir, &p).map(|_| {
                i18n::tr(lang, "Copie restaurée (les sauvegardes d'avant sont gardées dans backups).", "Backup restored (previous saves kept in backups).")
                    .to_string()
            }),
        };
        self.save_confirm = None;
        self.restore_confirm = None;
        self.save_msg = Some(match result {
            Ok(m) => (true, m),
            Err(e) => (false, e.to_string()),
        });
        self.reload_saves();
    }

    /// aperçu d'un décor avec le filtre choisi (même calcul que les shaders du jeu) : zoom ×4 ou image
    /// entière, et comparaison avec l'original par un séparateur qu'on fait glisser
    fn preview_card(&mut self, ui: &mut egui::Ui) {
        let n = self.art.raw.len();
        if n == 0 {
            return;
        }
        let lang = self.cfg.lang;
        let running = self.game_running;
        let names = [i18n::tr(lang, "Net", "Sharp"), i18n::tr(lang, "Lissé", "Smooth"), i18n::tr(lang, "xBR", "xBR"), i18n::tr(lang, "CRT", "CRT")];
        card(ui, |ui| {
            title(ui, i18n::tr(lang, "Aperçu", "Preview"));
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(!running, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(i18n::tr(lang, "Filtre", "Filter"));
                        for (i, nm) in names.iter().enumerate() {
                            ui.selectable_value(&mut self.gs.filter, i, *nm);
                        }
                        ui.checkbox(&mut self.gs.aspect_43, "4:3");
                    });
                });
                ui.separator();
                ui.checkbox(&mut self.cfg.preview_zoom, "Zoom ×4");
                ui.checkbox(&mut self.cfg.preview_compare, i18n::tr(lang, "Comparer", "Compare"))
                    .on_hover_text(i18n::tr(lang, "Original à gauche, image du jeu à droite : faites glisser le séparateur.", "Original on the left, game picture on the right: drag the divider."));
            });
            let w = ui.available_width();
            let h = (w / 1.9).round();
            let compare = self.cfg.preview_compare;
            let sense = if compare { egui::Sense::click_and_drag() } else { egui::Sense::hover() };
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), sense);
            let ppp = ui.ctx().pixels_per_point();
            let (ow, oh) = ((w * ppp) as usize, (h * ppp) as usize);
            let k = ((ui.input(|i| i.time) / 7.0) as usize + n / 2) % n;
            let hd = self.hd_shown() && self.art.hd_raw.get(k).is_some_and(Option::is_some);
            let key = (k, self.gs.filter, self.gs.aspect_43, ow, oh, hd, self.cfg.preview_zoom, compare);
            if self.art.preview_key != Some(key) && ow > 8 && oh > 8 {
                let img = &self.art.raw[k];
                // pixels 1,2 fois plus hauts en 4:3 ; ×4 comme une fenêtre de 1280 pixels de large, sinon
                // la plus grande échelle où toute l'image tient (rognée sur les côtés si besoin)
                let ay = if self.gs.aspect_43 { 1.2 } else { 1.0 };
                let scale = if self.cfg.preview_zoom {
                    4.0
                } else {
                    (ow as f32 / img.w as f32).min(oh as f32 / (img.h as f32 * ay))
                };
                let cw = ((ow as f32 / scale).round() as usize).clamp(8, img.w);
                let ch = ((oh as f32 / (scale * ay)).round() as usize).clamp(8, img.h);
                let (x0, y0) = ((img.w - cw) / 2, (img.h - ch) / 2);
                let src = preview::Src::crop(&img.px, img.w, x0, y0, cw, ch);
                let px = match self.art.hd_raw.get(k).and_then(Option::as_ref).filter(|_| hd) {
                    Some(h) => preview::render_hd(h, x0 as f32, y0 as f32, cw as f32, ch as f32, ow, oh),
                    None => preview::render(&src, self.gs.filter, ow, oh),
                };
                let ci = egui::ColorImage::from_rgba_unmultiplied([ow, oh], &px);
                self.art.preview = Some(ui.ctx().load_texture("preview", ci, egui::TextureOptions::NEAREST));
                // l'original (pixels bruts) n'est calculé qu'en mode comparaison
                self.art.preview_orig = compare.then(|| {
                    let px = preview::render(&src, 0, ow, oh);
                    let ci = egui::ColorImage::from_rgba_unmultiplied([ow, oh], &px);
                    ui.ctx().load_texture("preview_orig", ci, egui::TextureOptions::NEAREST)
                });
                self.art.preview_key = Some(key);
            }
            if compare && (resp.dragged() || resp.clicked()) {
                if let Some(p) = resp.interact_pointer_pos() {
                    self.art.split = ((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0) - 0.5;
                }
            }
            let painter = ui.painter_at(rect);
            if let Some(tex) = &self.art.preview {
                let full = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                painter.image(tex.id(), rect, full, Color32::WHITE);
            }
            let split_x = rect.left() + rect.width() * (0.5 + self.art.split);
            if let (true, Some(orig)) = (compare, &self.art.preview_orig) {
                let s = 0.5 + self.art.split;
                let left = Rect::from_min_max(rect.min, egui::pos2(split_x, rect.bottom()));
                painter.image(orig.id(), left, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(s, 1.0)), Color32::WHITE);
                painter.line_segment([egui::pos2(split_x, rect.top()), egui::pos2(split_x, rect.bottom())], Stroke::new(3.0, ACCENT));
                let knob = Rect::from_center_size(egui::pos2(split_x, rect.center().y), egui::vec2(22.0, 40.0));
                painter.rect_filled(knob, CornerRadius::same(6), ACCENT);
                for dx in [-4.0, 0.0, 4.0] {
                    let x = knob.center().x + dx;
                    painter.line_segment([egui::pos2(x, knob.top() + 10.0), egui::pos2(x, knob.bottom() - 10.0)], Stroke::new(1.5, Color32::BLACK));
                }
                if resp.hovered() || resp.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
            }
            painter.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(2.0, Color32::BLACK), egui::StrokeKind::Inside);
            // étiquettes : à gauche « Original » en comparaison, à droite ce que montre le jeu
            let tag = |pos: egui::Pos2, align: egui::Align2, text: &str, fill: Color32, fg: Color32| {
                let galley = painter.layout_no_wrap(text.to_string(), cartoon(18.0), fg);
                let r = align.anchor_size(pos, galley.size() + egui::vec2(16.0, 6.0));
                painter.rect_filled(r, CornerRadius::same(6), fill);
                painter.galley(r.min + egui::vec2(8.0, 3.0), galley, fg);
            };
            let shown = if hd { "HD".to_string() } else { names[self.gs.filter].to_string() };
            if compare {
                tag(rect.min + egui::vec2(8.0, 8.0), egui::Align2::LEFT_TOP, "Original", Color32::from_gray(20), Color32::WHITE);
                tag(egui::pos2(rect.right() - 8.0, rect.top() + 8.0), egui::Align2::RIGHT_TOP, &shown, ACCENT, Color32::BLACK);
            } else if hd {
                tag(rect.min + egui::vec2(8.0, 8.0), egui::Align2::LEFT_TOP, "HD", ACCENT, Color32::BLACK);
            }
        });
    }

    fn saves_card(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.lang;
        let tr = |fr: &'static str, e: &'static str| i18n::tr(lang, fr, e);
        let running = self.game_running;
        let rows: Vec<(u32, u32, String)> = self
            .saves
            .saves
            .iter()
            .map(|s| (s.slot, s.location, s.modified.map(|m| stamp(m, false)).unwrap_or_default()))
            .collect();
        let thumbs: Vec<Option<egui::TextureHandle>> = rows.iter().map(|r| self.thumb(r.1)).collect();
        let auto = self.saves.auto.as_ref().map(|a| (a.location, a.modified.map(|m| stamp(m, false)).unwrap_or_default()));
        let auto_tex = auto.as_ref().and_then(|a| self.thumb(a.0));
        let last = self.saves.last_used;
        let backups = self.saves.backups.clone();
        let confirm = self.save_confirm;
        let restore_confirm = self.restore_confirm.clone();
        let msg = self.save_msg.clone();
        let can_play = self.checks.can_load && self.checks.built && self.checks.game_dir.is_some() && self.busy == Busy::No;
        // sauvegardes des autres versions : (version, libellé, lieu, date, fichier)
        let others: Vec<(Lang, String, u32, String, PathBuf)> = self
            .other_saves
            .iter()
            .flat_map(|(v, l)| {
                let date = |s: &saves::Save| s.modified.map(|m| stamp(m, false)).unwrap_or_default();
                l.auto
                    .iter()
                    .map(|a| (*v, tr("Sauvegarde automatique", "Automatic save").to_string(), a.location, date(a), a.path.clone()))
                    .chain(l.saves.iter().map(|s| (*v, format!("{} {}", tr("Partie", "Save"), s.slot), s.location, date(s), s.path.clone())))
                    .collect::<Vec<_>>()
            })
            .collect();
        let mut act: Option<SaveAct> = None;
        card(ui, |ui| {
            title(ui, tr("Sauvegardes", "Saved games"));
            if rows.is_empty() && auto.is_none() {
                ui.label(RichText::new(tr("Aucune sauvegarde pour l'instant.", "No saved game yet.")).weak());
            }
            ui.add_enabled_ui(!running, |ui| {
                // sauvegarde automatique du jeu (SAVEGM.99) : à part des parties, ni supprimable ni renumérotée
                if let Some((loc, date)) = &auto {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(96.0, 50.0), egui::Sense::hover());
                        match &auto_tex {
                            Some(t) => paint_cover(ui.painter(), r, t, 1.0, 0.0),
                            None => {
                                ui.painter().rect_filled(r, CornerRadius::ZERO, CARD_DARK);
                            }
                        }
                        ui.painter().rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.5, ACCENT), egui::StrokeKind::Inside);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(tr("Sauvegarde automatique", "Automatic save")).strong().color(ACCENT));
                            ui.label(RichText::new(format!("{} {loc} · {date}", tr("Lieu", "Location"))).weak());
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if can_play
                                && ui
                                    .add(egui::Button::new(RichText::new(tr("Jouer", "Play")).strong().color(Color32::BLACK)).fill(ACCENT))
                                    .on_hover_text(tr(
                                        "Reprend là où le jeu a sauvegardé tout seul, au dernier changement de lieu.",
                                        "Resumes where the game saved by itself, at the last change of location.",
                                    ))
                                    .clicked()
                            {
                                act = Some(SaveAct::Play(saves::AUTO_SLOT));
                            }
                        });
                    });
                }
                for ((slot, loc, date), tex) in rows.iter().zip(&thumbs) {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(96.0, 50.0), egui::Sense::hover());
                        match tex {
                            Some(t) => paint_cover(ui.painter(), r, t, 1.0, 0.0),
                            None => { ui.painter().rect_filled(r, CornerRadius::ZERO, CARD_DARK); }
                        }
                        ui.painter().rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.5, Color32::BLACK), egui::StrokeKind::Inside);
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("{} {slot}", tr("Partie", "Save"))).strong());
                                if *slot == last {
                                    ui.label(RichText::new(tr("dernière jouée", "last played")).color(ACCENT).small());
                                }
                            });
                            ui.label(RichText::new(format!("{} {loc} · {date}", tr("Lieu", "Location"))).weak());
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if confirm == Some(*slot) {
                                if ui.button(tr("Annuler", "Cancel")).clicked() {
                                    act = Some(SaveAct::CancelAsk);
                                }
                                if ui.button(RichText::new(tr("Confirmer", "Confirm")).color(BAD)).clicked() {
                                    act = Some(SaveAct::Delete(*slot));
                                }
                            } else {
                                if ui.small_button(tr("Supprimer", "Delete")).clicked() {
                                    act = Some(SaveAct::AskDelete(*slot));
                                }
                                if can_play
                                    && ui
                                        .add(egui::Button::new(RichText::new(tr("Jouer", "Play")).strong().color(Color32::BLACK)).fill(ACCENT))
                                        .on_hover_text(tr("Lance le jeu directement sur cette sauvegarde.", "Starts the game straight on this save."))
                                        .clicked()
                                {
                                    act = Some(SaveAct::Play(*slot));
                                }
                            }
                        });
                    });
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!rows.is_empty(), egui::Button::new(tr("Copie de sécurité", "Back up"))).clicked() {
                        act = Some(SaveAct::Backup);
                    }
                    if ui.button(tr("Ouvrir le dossier", "Open folder")).clicked() {
                        act = Some(SaveAct::OpenFolder);
                    }
                });
                ui.checkbox(&mut self.gs.autosave, tr("Sauvegarde automatique à chaque changement de lieu", "Automatic save at each change of location"))
                    .on_hover_text(tr(
                        "Le jeu sauvegarde tout seul en quittant chaque lieu, à part de vos parties (il ne les remplace jamais). Aussi dans F12, onglet Jeu.",
                        "The game saves by itself when leaving each location, apart from your saves (it never replaces them). Also in F12, Game tab.",
                    ));
                if !others.is_empty() {
                    egui::CollapsingHeader::new(format!("{} ({})", tr("Sauvegardes des autres versions", "Saves from other versions"), others.len()))
                        .id_salt("other_saves")
                        .show(ui, |ui| {
                            ui.label(RichText::new(tr(
                                "Chaque version du jeu a ses propres sauvegardes, pour ne pas écraser celles d'une autre. Une sauvegarde d'une autre version se charge quand même : le jeu peut d'abord afficher le titre du chapitre.",
                                "Each version of the game has its own saves, so as not to overwrite another's. A save from another version still loads: the game may first show the chapter title.",
                            )).weak().small());
                            for (v, label, loc, date, path) in &others {
                                ui.horizontal(|ui| {
                                    let (r, _) = ui.allocate_exact_size(egui::vec2(22.0, 14.0), egui::Sense::hover());
                                    paint_flag(ui.painter(), r, v.index());
                                    ui.label(RichText::new(label).strong()).on_hover_text(v.name());
                                    ui.label(RichText::new(format!("{} {loc} · {date}", tr("Lieu", "Location"))).weak());
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if can_play
                                            && ui
                                                .button(tr("Jouer", "Play"))
                                                .on_hover_text(tr(
                                                    "Lance le jeu sur cette sauvegarde sans la copier dans vos parties.",
                                                    "Starts the game on this save without copying it to your saves.",
                                                ))
                                                .clicked()
                                        {
                                            act = Some(SaveAct::PlayOther(path.clone()));
                                        }
                                        if ui
                                            .small_button(tr("Copier ici", "Copy here"))
                                            .on_hover_text(tr(
                                                "Ajoute une copie à vos parties de cette version, sous un nouveau numéro : rien n'est écrasé.",
                                                "Adds a copy to this version's saves, under a new number: nothing is overwritten.",
                                            ))
                                            .clicked()
                                        {
                                            act = Some(SaveAct::CopyOther(path.clone()));
                                        }
                                    });
                                });
                            }
                        });
                }
                if !backups.is_empty() {
                    egui::CollapsingHeader::new(format!("{} ({})", tr("Copies de sécurité", "Backups"), backups.len()))
                        .id_salt("backups")
                        .show(ui, |ui| {
                            for (name, path) in &backups {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(name).monospace().size(12.0));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if restore_confirm.as_ref() == Some(path) {
                                            if ui.button(tr("Annuler", "Cancel")).clicked() {
                                                act = Some(SaveAct::CancelAsk);
                                            }
                                            if ui.button(RichText::new(tr("Remplacer mes sauvegardes", "Replace my saves")).color(BAD)).clicked() {
                                                act = Some(SaveAct::Restore(path.clone()));
                                            }
                                        } else if ui.small_button(tr("Restaurer", "Restore")).clicked() {
                                            act = Some(SaveAct::AskRestore(path.clone()));
                                        }
                                    });
                                });
                            }
                        });
                }
            });
            if let Some((ok, m)) = &msg {
                ui.label(RichText::new(m).color(if *ok { OK } else { BAD }));
            }
            if running {
                ui.label(RichText::new(tr("Fermez le jeu pour gérer les sauvegardes.", "Close the game to manage saves.")).weak());
            }
        });
        if let Some(a) = act {
            self.save_action(a);
        }
    }

    /// rapports de bug : les plus récents, avec de quoi les ouvrir, les zipper, rejouer leur partie ou les jeter
    fn reports_card(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.lang;
        let tr = |fr: &'static str, e: &'static str| i18n::tr(lang, fr, e);
        const SHOWN: usize = 5;
        let game = self.checks.game_version().map(|v| v.name()).unwrap_or("?");
        let rows: Vec<(PathBuf, String, String, String, Option<u32>, Option<PathBuf>, String)> = self
            .reports
            .iter()
            .take(SHOWN)
            .map(|r| (r.path.clone(), r.date.clone(), r.kind.clone(), r.comment.clone(), r.location, r.save.clone(), reports::issue_url(r, game)))
            .collect();
        let more = self.reports.len().saturating_sub(SHOWN);
        let thumbs: Vec<Option<egui::TextureHandle>> = rows.iter().map(|r| r.4.and_then(|l| self.thumb(l))).collect();
        let can_play = self.checks.can_load && self.checks.built && self.checks.game_dir.is_some() && self.busy == Busy::No && !self.game_running;
        let confirm = self.report_confirm.clone();
        let msg = self.report_msg.clone();
        enum Act {
            Replay(PathBuf),
            Zip(PathBuf),
            /// zip montré dans l'Explorateur + formulaire d'issue GitHub pré-rempli, dans le navigateur
            Issue(PathBuf, String),
            Open(PathBuf),
            Ask(PathBuf),
            Cancel,
            Trash(PathBuf),
            OpenAll,
            Refresh,
        }
        let mut act: Option<Act> = None;
        card(ui, |ui| {
            title(ui, tr("Rapports de bug", "Bug reports"));
            ui.label(RichText::new(tr(
                "En jeu : F12, puis « Signaler un bug ». Rien n'est envoyé tout seul : « Signaler » ouvre le formulaire de bug du projet sur GitHub, déjà rempli, et prépare le zip à y glisser. Vous relisez et publiez avec votre compte GitHub.",
                "In game: F12, then “Report a bug”. Nothing is sent by itself: “Report” opens the project's bug form on GitHub, already filled in, and prepares the zip to drop into it. You review it and post it with your GitHub account.",
            )).weak());
            ui.checkbox(&mut self.gs.crash_report, tr("Rapport automatique si le jeu plante", "Automatic report if the game crashes"))
                .on_hover_text(tr(
                    "Le jeu écrit un rapport tout seul s'il plante (pas si c'est le pilote de la carte graphique qui plante).",
                    "The game writes a report by itself if it crashes (not if the graphics driver crashes).",
                ));
            if rows.is_empty() {
                ui.label(RichText::new(tr("Aucun rapport.", "No report.")).weak());
            }
            for ((path, date, kind, comment, loc, has_save, issue), tex) in rows.iter().zip(&thumbs) {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(96.0, 50.0), egui::Sense::hover());
                    match tex {
                        Some(t) => paint_cover(ui.painter(), r, t, 1.0, 0.0),
                        None => {
                            ui.painter().rect_filled(r, CornerRadius::ZERO, CARD_DARK);
                        }
                    }
                    ui.painter().rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.5, Color32::BLACK), egui::StrokeKind::Inside);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(kind).strong());
                        let place = loc.map(|l| format!(" · {} {l}", tr("lieu", "location"))).unwrap_or_default();
                        ui.label(RichText::new(format!("{date}{place}")).weak());
                        if !comment.is_empty() {
                            let c: String = comment.chars().take(60).collect();
                            ui.label(RichText::new(if comment.chars().count() > 60 { format!("« {c}… »") } else { format!("« {c} »") }).small());
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if confirm.as_ref() == Some(path) {
                            if ui.button(tr("Annuler", "Cancel")).clicked() {
                                act = Some(Act::Cancel);
                            }
                            if ui
                                .button(RichText::new(tr("Mettre à la corbeille", "Move to the bin")).color(BAD))
                                .clicked()
                            {
                                act = Some(Act::Trash(path.clone()));
                            }
                        } else {
                            if ui.small_button(tr("Supprimer", "Delete")).clicked() {
                                act = Some(Act::Ask(path.clone()));
                            }
                            if ui.small_button(tr("Ouvrir", "Open")).clicked() {
                                act = Some(Act::Open(path.clone()));
                            }
                            if ui
                                .small_button(tr("Signaler", "Report"))
                                .on_hover_text(tr(
                                    "Ouvre le formulaire de bug du projet sur GitHub, pré-rempli avec ce rapport, et montre son zip : glissez-le dans le formulaire, relisez, publiez. Il faut un compte GitHub (gratuit).",
                                    "Opens the project's bug form on GitHub, prefilled with this report, and shows its zip: drop it into the form, review, post. A (free) GitHub account is needed.",
                                ))
                                .clicked()
                            {
                                act = Some(Act::Issue(path.clone(), issue.clone()));
                            }
                            if ui
                                .small_button("Zip")
                                .on_hover_text(tr("Crée un zip du rapport, prêt à joindre à un message.", "Makes a zip of the report, ready to attach to a message."))
                                .clicked()
                            {
                                act = Some(Act::Zip(path.clone()));
                            }
                            if let (Some(save), true) = (has_save, can_play) {
                                if ui
                                    .add(egui::Button::new(RichText::new(tr("Rejouer", "Replay")).strong().color(Color32::BLACK)).fill(ACCENT))
                                    .on_hover_text(tr(
                                        "Lance le jeu sur la partie enregistrée par le rapport, au moment du bug.",
                                        "Starts the game on the save stored by the report, at the moment of the bug.",
                                    ))
                                    .clicked()
                                {
                                    act = Some(Act::Replay(save.clone()));
                                }
                            }
                        }
                    });
                });
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if more > 0 {
                    ui.label(RichText::new(format!("+ {more} {}", tr("autres", "more"))).weak());
                }
                if ui.button(tr("Ouvrir le dossier des rapports", "Open the reports folder")).clicked() {
                    act = Some(Act::OpenAll);
                }
                if ui.button(tr("Actualiser", "Refresh")).clicked() {
                    act = Some(Act::Refresh);
                }
            });
            if let Some((ok, m)) = &msg {
                ui.label(RichText::new(m).color(if *ok { OK } else { BAD }));
            }
        });
        let Some(a) = act else { return };
        match a {
            Act::Replay(path) => {
                // la partie du rapport va dans l'emplacement 98 des sauvegardes (réservé, caché de la liste ; le 99
                // est la sauvegarde automatique du jeu, à ne pas écraser), puis --charger 98
                let Some(dir) = self.saves_dir() else { return };
                let _ = std::fs::create_dir_all(&dir);
                let dst = dir.join(format!("SAVEGM.{}", saves::REPORT_SLOT));
                match std::fs::copy(&path, &dst) {
                    Ok(_) => {
                        self.report_msg = None;
                        self.play_slot(Some(saves::REPORT_SLOT));
                    }
                    Err(e) => self.report_msg = Some((false, format!("{} : {e}", path.display()))),
                }
            }
            Act::Zip(path) => {
                self.report_msg = Some((true, tr("Création du zip…", "Making the zip…").to_string()));
                let ui = self.ui_handle();
                thread::spawn(move || match reports::zip(&path) {
                    Ok(z) => {
                        reports::reveal(&z);
                        ui.log(format!("zip : {}", z.display()));
                    }
                    Err(e) => ui.log(format!("!! zip : {e}")),
                });
            }
            Act::Issue(path, url) => {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                self.report_msg = Some((
                    true,
                    tr(
                        "Formulaire ouvert dans le navigateur. Glissez-y le zip qui s'affiche dans l'Explorateur.",
                        "Form opened in the browser. Drop into it the zip shown in Explorer.",
                    )
                    .to_string(),
                ));
                let ui = self.ui_handle();
                thread::spawn(move || match reports::zip(&path) {
                    Ok(z) => reports::reveal(&z),
                    Err(e) => ui.log(format!("!! zip : {e}")),
                });
            }
            Act::Open(path) => saves::open_folder(&path),
            Act::Ask(path) => self.report_confirm = Some(path),
            Act::Cancel => self.report_confirm = None,
            Act::Trash(path) => {
                self.report_confirm = None;
                self.report_msg = if reports::trash(&path) {
                    Some((true, tr("Rapport mis à la corbeille.", "Report moved to the bin.").to_string()))
                } else {
                    Some((false, tr("Impossible de supprimer ce rapport.", "Couldn't delete this report.").to_string()))
                };
                self.reports = reports::list();
            }
            Act::OpenAll => {
                if let Some(d) = reports::dir() {
                    saves::open_folder(&d);
                }
            }
            Act::Refresh => {
                self.report_msg = None;
                self.reports = reports::list();
            }
        }
    }

    fn recheck(&mut self) {
        let Some(root) = self.root.clone() else { return };
        if self.busy != Busy::No {
            return;
        }
        self.busy = Busy::Checking;
        let cfg = self.cfg.clone();
        let ui = self.ui_handle();
        thread::spawn(move || ui.send(Msg::Checks(run_checks(&root, &cfg))));
    }

    fn pick(&self, kind: Pick) {
        let title = match kind {
            Pick::GameFolder => self.t("Dossier du jeu (CD ou copie)", "Game folder (CD or copy)"),
            Pick::GameIso => self.t("Image ISO du jeu", "Game ISO image"),
            Pick::Install => self.t("Dossier d'installation (TUCKER)", "Install folder (TUCKER)"),
        };
        let ui = self.ui_handle();
        thread::spawn(move || {
            if let Some(p) = pick_dialog(kind, title) {
                ui.send(Msg::Picked(kind, p));
            }
        });
    }

    fn start_task(&mut self, name: &'static str, steps: Vec<String>) {
        let Some(root) = self.root.clone() else { return };
        self.busy = Busy::Task(name);
        self.last_ok = None;
        self.show_log = true;
        let ui = self.ui_handle();
        TASK_STOP.store(false, Ordering::SeqCst);
        self.progress = Some(Progress::new(steps.len()));
        thread::spawn(move || {
            let ok = steps.iter().all(|s| !TASK_STOP.load(Ordering::SeqCst) && run_step(&ui, &root, s));
            let stopped = TASK_STOP.load(Ordering::SeqCst);
            ui.log(if stopped {
                "== ARRÊTÉ / STOPPED =="
            } else if ok {
                "== OK =="
            } else {
                "== ÉCHEC / FAILED =="
            });
            ui.send(Msg::TaskDone { ok: ok && !stopped });
        });
    }

    /// bouton Arrêter : tue l'étape en cours avec tous ses enfants (python, upscayl-bin…) et saute les suivantes
    fn stop_task(&mut self) {
        TASK_STOP.store(true, Ordering::SeqCst);
        let pid = TASK_PID.load(Ordering::SeqCst);
        if pid != 0 {
            plat::kill_tree(pid);
        }
        self.open_after = None;
    }

    /// libellé de la tâche en cours, barre du bas
    fn task_label(&self, name: &str) -> &'static str {
        match name {
            "hd" => self.t("Création du pack HD…", "Creating the HD pack…"),
            "hd-export" => self.t("Export des images…", "Exporting pictures…"),
            "update" => self.t("Mise à jour…", "Updating…"),
            "launcher" => self.t("Compilation du launcher…", "Building the launcher…"),
            _ => self.t("Compilation en cours…", "Working…"),
        }
    }

    fn build(&mut self, regenerate: bool) {
        let Some(dir) = self.checks.game_dir.clone() else { return };
        // build[_zig].bat DOSSIER régénère le C depuis le jeu choisi, nogen recompile seulement
        // (avec nogen, la version est donnée : le script ne relit pas le jeu)
        let Some(v) = self.checks.game_version() else { return };
        #[cfg(windows)]
        let arg = if regenerate { format!("\"{}\"", dir.display()) } else { format!("nogen {}", v.code()) };
        #[cfg(not(windows))]
        let arg = if regenerate { plat::sh_quote(&dir.display().to_string()) } else { format!("nogen {}", v.code()) };
        // .\ : sans lui, cmd ne cherche pas dans le dossier courant si NoDefaultCurrentDirectoryInExePath est réglé
        let step = if self.build_with_msvc() {
            let Some(vc) = self.checks.vcvars.clone() else { return };
            format!("call \"{}\" >nul && .\\build.bat {arg}", vc.display())
        } else {
            // build_zig.bat cherche zig et le traducteur aux mêmes endroits que find_tool (DTR_ZIG et
            // DTR_RECOMP passent par l'environnement hérité) : rien à lui donner
            if !self.checks.zig_ok() {
                return;
            }
            let cache = if cfg!(windows) { "zig-cache" } else { "zig-cache-linux" };
            let first = !self.root.as_ref().is_some_and(|r| r.join("build").join(cache).is_dir());
            self.libc_files = if first { LIBC_FILES } else { 0 };
            if first {
                self.ui_handle().log(self.t(
                    "Première compilation avec zig : environ une minute (bibliothèque C préparée une fois pour toutes), ensuite moins de 10 secondes.",
                    "First build with zig: about one minute (C library prepared once and for all), then under 10 seconds.",
                ));
            }
            if cfg!(windows) { format!(".\\build_zig.bat {arg}") } else { format!("sh build_zig.sh {arg}") }
        };
        self.start_task(if regenerate { "build" } else { "build-nogen" }, vec![step]);
        if let Some(p) = &mut self.progress {
            p.extra = std::mem::take(&mut self.libc_files);
        }
    }

    /// Linux : installe SDL2 et libGL avec le gestionnaire de paquets ; pkexec demande le mot de passe (accord)
    fn install_libs(&mut self) {
        #[cfg(not(windows))]
        if let Some(cmd) = self.checks.install_cmd.clone() {
            self.start_task("install", vec![format!("pkexec sh -c {}", plat::sh_quote(&cmd))]);
        }
    }

    fn download_sdl(&mut self) {
        let zip = format!("third_party\\dl\\SDL2-devel-{SDL_VER}-VC.zip");
        let script = format!(
            "$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'; \
             New-Item -ItemType Directory -Force third_party\\dl | Out-Null; \
             Write-Output 'Téléchargement / Downloading {SDL_URL}'; \
             Invoke-WebRequest -Uri '{SDL_URL}' -OutFile '{zip}'; \
             Expand-Archive -Force '{zip}' third_party; Write-Output 'SDL2 {SDL_VER} OK'"
        );
        self.start_task("sdl", vec![format!("powershell -NoProfile -NonInteractive -Command \"{script}\"")]);
    }

    fn install_dir(&self, game_dir: &Path) -> PathBuf {
        if !self.cfg.install_dir.trim().is_empty() {
            return PathBuf::from(self.cfg.install_dir.trim());
        }
        // ..\Install\C\TUCKER : installation DOS du CD français, sans objet pour les autres versions
        if let (Some(r), Some(Lang::Fr)) = (&self.root, self.checks.game_version()) {
            let d = r.join("..").join("Install").join("C").join("TUCKER");
            if d.is_dir() {
                return d;
            }
        }
        game_dir.to_path_buf()
    }

    /// sauvegarde sur laquelle démarrer : celle choisie si elle existe encore, sinon la dernière
    /// jouée, sinon la plus récente ; None si l'option est coupée ou qu'il n'y a aucune sauvegarde
    fn resume_target(&self) -> Option<u32> {
        if !self.cfg.resume {
            return None;
        }
        let s = &self.saves.saves;
        let auto = self.saves.auto.as_ref();
        let has = |n: u32| n != 0 && s.iter().any(|x| x.slot == n);
        if self.cfg.resume_slot == saves::AUTO_SLOT && auto.is_some() {
            return Some(saves::AUTO_SLOT);
        }
        if has(self.cfg.resume_slot) {
            return Some(self.cfg.resume_slot);
        }
        // « la dernière jouée » : la partie du joueur, sauf si la sauvegarde automatique est plus récente
        // (elle suit la partie lieu après lieu : c'est là qu'on s'est arrêté)
        let player = if has(self.saves.last_used) {
            s.iter().find(|x| x.slot == self.saves.last_used)
        } else {
            s.iter().max_by_key(|x| x.modified)
        };
        match (player, auto) {
            (Some(p), Some(a)) if a.modified > p.modified => Some(saves::AUTO_SLOT),
            (Some(p), _) => Some(p.slot),
            (None, Some(_)) => Some(saves::AUTO_SLOT),
            (None, None) => None,
        }
    }

    /// lieu d'une sauvegarde, emplacement réservé de la sauvegarde automatique compris
    fn save_location(&self, slot: u32) -> u32 {
        if slot == saves::AUTO_SLOT {
            return self.saves.auto.as_ref().map(|a| a.location).unwrap_or(0);
        }
        self.saves.saves.iter().find(|s| s.slot == slot).map(|s| s.location).unwrap_or(0)
    }

    fn play(&mut self) {
        let slot = if self.checks.can_load { self.resume_target() } else { None };
        self.play_slot(slot);
    }

    fn play_slot(&mut self, slot: Option<u32>) {
        let (Some(root), Some(dir)) = (self.root.clone(), self.checks.game_dir.clone()) else { return };
        let hd = self.install_dir(&dir);
        let hd_root = hd.parent().map(Path::to_path_buf).unwrap_or_else(|| hd.clone());
        let saves = version::saves_dir(&root, self.game_lang());
        let _ = std::fs::create_dir_all(&saves);
        let mut cmd = hidden(&self.checks.build_dir.join(plat::exe("tucker")).to_string_lossy());
        cmd.current_dir(&root)
            .arg("--cd").arg(&dir)
            .arg("--exe").arg(plat::find_nocase(&dir, "TUCKER.EXE").unwrap_or_else(|| dir.join("TUCKER.EXE")))
            .arg("--hd").arg(&hd)
            .arg("--root").arg(&hd_root)
            .arg("--saves").arg(&saves);
        if self.cfg.sound { cmd.arg("--son"); }
        // une sauvegarde se charge dans le jeu : l'intro n'a pas lieu d'être
        if self.cfg.skip_intro || slot.is_some() { cmd.arg("--sans-intro"); }
        if let Some(n) = slot { cmd.arg("--charger").arg(n.to_string()); }
        if self.cfg.verbose { cmd.arg("-v"); }
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
        self.log.push(format!("> {:?}", cmd));
        self.last_exit = None;
        match cmd.spawn() {
            Ok(mut child) => {
                self.game_running = true;
                // le jeu a sa propre musique : on coupe celle du launcher
                self.music_resume = self.player.playing;
                self.player.pause();
                let ui = self.ui_handle();
                thread::spawn(move || {
                    if let Some(err) = child.stderr.take() {
                        stream_lines(&ui, err);
                    }
                    let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
                    ui.send(Msg::GameExited(code));
                });
            }
            Err(e) => {
                self.log.push(format!("!! {e}"));
                self.show_log = true;
            }
        }
    }

    fn pump(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Log(s) => {
                    if let Some(p) = &mut self.progress {
                        p.line(&s);
                    }
                    if hidden_line(&s) {
                        continue;
                    }
                    self.log.push(s);
                    if self.log.len() > MAX_LOG {
                        self.log.drain(..self.log.len() - MAX_LOG);
                    }
                }
                Msg::Checks(c) => {
                    // la version du jeu a pu changer : ses sauvegardes et ses packs HD
                    self.checks = c;
                    self.reload_saves();
                    self.art.hd_key.clear();
                    // au démarrage : interroger le dépôt (si l'option est cochée), sinon l'état local seul
                    if !self.updates_started {
                        self.updates_started = true;
                        self.check_updates(self.cfg.check_updates);
                    }
                    if self.busy == Busy::Checking {
                        self.busy = Busy::No;
                    }
                    if self.config_open.is_none() {
                        self.config_open = Some(!self.ready());
                    }
                    self.refresh_art();
                }
                Msg::Picked(kind, p) => {
                    match kind {
                        Pick::GameFolder | Pick::GameIso => self.cfg.game_path = p,
                        Pick::Install => self.cfg.install_dir = p,
                    }
                    self.recheck();
                }
                Msg::TaskDone { ok } => {
                    let task = match self.busy {
                        Busy::Task(t) => t,
                        _ => "",
                    };
                    self.progress = None;
                    self.last_ok = Some(ok);
                    self.busy = Busy::No;
                    self.task_finished(task, ok);
                    if let Some(d) = self.open_after.take().filter(|_| ok) {
                        saves::open_folder(&d);
                    }
                    self.reload_mods();
                    self.recheck();
                }
                Msg::Updates(info) => {
                    self.updates = Some(info);
                    self.updates_busy = false;
                }
                Msg::GameExited(code) => {
                    self.game_running = false;
                    if std::mem::take(&mut self.music_resume) {
                        self.player.play();
                    }
                    self.reload_saves();
                    self.reload_mods();
                    self.reports = reports::list();
                    // le joueur a pu changer ses réglages avec F12 : on relit le fichier
                    self.gs = settings::GameSettings::load();
                    self.gs_saved = self.gs.clone();
                    self.last_exit = Some(code);
                    if code != 0 {
                        self.show_log = true;
                    }
                    self.log.push(format!("== {} {code} ==", self.t("jeu terminé, code", "game exited, code")));
                }
            }
        }
    }

    // ---------------------------------------------------------------- vues

    fn banner(&mut self, ui: &mut egui::Ui) {
        let h = 220.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 0.0, CARD_DARK);
        // sobriété : l'animation (fondu, glissement, logo) ne tourne que fenêtre active, hors partie,
        // et pendant une minute après la dernière interaction ; sinon l'image reste figée et
        // le launcher ne redessine plus rien tant qu'on ne le touche pas (~0 % de CPU)
        let (now, touched, focused) = ui.input(|i| {
            (i.time, !i.events.is_empty() || i.pointer.is_moving(), i.viewport().focused.unwrap_or(true))
        });
        if touched {
            self.last_input = now;
        }
        let animate = focused && !self.game_running && now - self.last_input < 60.0;
        let t = if animate { now as f32 } else { self.frozen_t };
        self.frozen_t = t;
        self.refresh_hd();
        let shown = self.hd_shown();
        let tex = |i: usize| -> &egui::TextureHandle {
            match self.art.hd_tex.get(i) {
                Some(Some(h)) if shown => h,
                _ => &self.art.backdrops[i],
            }
        };
        let n = self.art.backdrops.len();
        if n > 0 {
            // diaporama des décors, fondu enchaîné et lent glissement vertical
            let per = 7.0;
            let k = (t / per) as usize;
            let phase = t % per;
            let fade = ((phase - (per - 1.5)) / 1.5).clamp(0.0, 1.0);
            let drift = |kk: usize, ph: f32| ((ph / per) * 2.0 - 1.0) * if kk % 2 == 0 { 1.0 } else { -1.0 };
            let frame = |i: usize| self.art.frames.get(i).copied().unwrap_or(Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)));
            paint_cover_in(&p, rect, tex(k % n), frame(k % n), 1.0, drift(k, phase));
            if fade > 0.0 {
                paint_cover_in(&p, rect, tex((k + 1) % n), frame((k + 1) % n), fade, drift(k + 1, phase - per));
            }
            // 25 images/s suffisent pour un glissement lent ; figé : aucun redessin programmé
            if animate {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
            }
        }
        p.rect_filled(rect, 0.0, Color32::from_black_alpha(120));
        // dégradé vers le fond de la fenêtre
        let strips = 32;
        let g0 = rect.top() + rect.height() * 0.35;
        for s in 0..strips {
            let f0 = s as f32 / strips as f32;
            let y0 = g0 + (rect.bottom() - g0) * f0;
            let y1 = g0 + (rect.bottom() - g0) * (s + 1) as f32 / strips as f32;
            let a = (f0.powf(1.6) * 255.0) as u8;
            p.rect_filled(
                Rect::from_min_max(egui::pos2(rect.left(), y0), egui::pos2(rect.right(), y1 + 1.0)),
                0.0,
                Color32::from_rgba_unmultiplied(BG.r(), BG.g(), BG.b(), a),
            );
        }
        // logo (de la copie du joueur) ou titre texte
        let logo_bottom = if let Some(logo) = &self.art.logo {
            let s = logo.resolution_vec2();
            let sc = ((h - 70.0) / s.y).min(rect.width() * 0.62 / s.x);
            let bob = (t * 1.3).sin() * 2.0;
            let lr = Rect::from_center_size(
                egui::pos2(rect.center().x, rect.top() + 18.0 + s.y * sc / 2.0 + bob),
                s * sc,
            );
            p.image(logo.id(), lr, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            lr.bottom() - bob
        } else {
            let c = egui::pos2(rect.center().x, rect.top() + 80.0);
            let f = cartoon(58.0);
            p.text(c + egui::vec2(3.0, 3.0), egui::Align2::CENTER_CENTER, "Bud Tucker in Double Trouble", f.clone(), Color32::BLACK);
            p.text(c, egui::Align2::CENTER_CENTER, "Bud Tucker in Double Trouble", f, ACCENT);
            c.y + 30.0
        };
        // badge
        let badge = self.t("DoubleTroubleRecomp  ·  PORTAGE PC NATIF", "DoubleTroubleRecomp  ·  NATIVE PC PORT");
        let galley = p.layout_no_wrap(badge.to_string(), cartoon(19.0), Color32::BLACK);
        let br = Rect::from_center_size(
            egui::pos2(rect.center().x, (logo_bottom + 20.0).min(rect.bottom() - 18.0)),
            galley.size() + egui::vec2(24.0, 10.0),
        );
        p.rect_filled(br, CornerRadius::same(255), ACCENT);
        p.rect_stroke(br, CornerRadius::same(255), Stroke::new(2.0, Color32::BLACK), egui::StrokeKind::Outside);
        p.galley(br.center() - galley.size() / 2.0, galley, Color32::BLACK);
        // langue
        // langue : liste déroulante (d'autres langues viendront), drapeau de la langue choisie à côté
        let lr = Rect::from_min_size(egui::pos2(rect.right() - 260.0, rect.top() + 10.0), egui::vec2(250.0, 28.0));
        let lang_before = self.cfg.lang;
        ui.scope_builder(egui::UiBuilder::new().max_rect(lr).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
            egui::ComboBox::from_id_salt("lang").width(110.0).selected_text(self.cfg.lang.name()).show_ui(ui, |ui| {
                for l in Lang::ALL {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(22.0, 14.0), egui::Sense::hover());
                        paint_flag(ui.painter(), r, l.index());
                        ui.selectable_value(&mut self.cfg.lang, l, l.name());
                    });
                }
            });
            let (r, _) = ui.allocate_exact_size(egui::vec2(24.0, 16.0), egui::Sense::hover());
            paint_flag(ui.painter(), r, self.cfg.lang.index());
            ui.label(RichText::new("Language").strong());
        });
        // taille de l'interface
        let lang = self.cfg.lang;
        let sr = lr.translate(egui::vec2(0.0, 34.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(sr).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
            let name = |v: u32| if v == 0 { "Auto".to_string() } else { format!("{v} %") };
            egui::ComboBox::from_id_salt("ui_scale").width(110.0).selected_text(name(self.cfg.ui_scale)).show_ui(ui, |ui| {
                for v in UI_SCALES {
                    ui.selectable_value(&mut self.cfg.ui_scale, v, name(v));
                }
            });
            ui.label(RichText::new(self.t("Interface", "Interface")).strong()).on_hover_text(i18n::tr(lang, "Taille des textes et des boutons du launcher. Auto : suit la taille de la fenêtre.", "Size of the launcher's text and buttons. Auto: follows the window size."));
        });
        // changer de langue change aussi de version de la musique
        if self.cfg.lang != lang_before {
            self.player.set_track(self.cfg.lang.index());
        }
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        // lecteur de musique : centré dans la barre s'il y a la place entre les deux groupes, sinon sur sa
        // propre ligne au-dessus (largeurs mesurées à l'image précédente)
        let id_w = ui.scope_id().with("music_controls_w");
        let id_fit = ui.scope_id().with("music_controls_fit");
        let w = ui.ctx().data(|d| d.get_temp::<f32>(id_w)).unwrap_or(280.0);
        let fits = ui.ctx().data(|d| d.get_temp::<bool>(id_fit)).unwrap_or(true);
        let mut used = w;
        if !fits {
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                let x0 = ui.cursor().left();
                self.music_controls(ui);
                used = ui.min_rect().right() - x0;
            });
            ui.add_space(2.0);
        }
        let mut left_end = 0.0;
        let mut right_start = 0.0;
        let row = ui.horizontal(|ui| {
            let c = self.checks.clone();
            dot(ui, c.game_dir.is_some());
            ui.label(if c.game_dir.is_some() { self.t("Jeu trouvé", "Game found") } else { self.t("Jeu introuvable", "Game not found") });
            ui.label(RichText::new("•").weak());
            dot(ui, self.prereqs_ok());
            ui.label(self.t("Prérequis", "Requirements"));
            ui.label(RichText::new("•").weak());
            dot(ui, c.built);
            ui.label(if c.built { self.t("Build prêt", "Build ready") } else { self.t("Pas encore compilé", "Not built yet") });
            if self.update_pending() {
                ui.label(RichText::new("•").weak());
                ui.label(RichText::new(self.t("Mise à jour disponible", "Update available")).color(ACCENT).strong());
            }
            if let Busy::Task(name) = self.busy {
                ui.label(RichText::new("•").weak());
                ui.spinner();
                ui.label(RichText::new(self.task_label(name)).color(ACCENT));
                self.progress_bar(ui, 200.0);
                if ui.small_button(self.t("Arrêter", "Stop")).on_hover_text(self.t("Arrête la tâche en cours", "Stops the running task")).clicked() {
                    self.stop_task();
                }
            }
            left_end = ui.min_rect().right();
            right_start = ui
                .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let log_label = if self.show_log { self.t("Masquer le journal", "Hide log") } else { self.t("Journal", "Log") };
                    if ui.button(log_label).clicked() {
                        self.show_log = !self.show_log;
                    }
                    let open = self.config_open.unwrap_or(true);
                    let cfg_label = if open { self.t("Replier la configuration", "Collapse setup") } else { self.t("Configurer", "Setup") };
                    if ui.button(cfg_label).clicked() {
                        self.config_open = Some(!open);
                    }
                    ui.add_space(10.0);
                    coffee_link(ui, self.cfg.lang);
                    ui.min_rect().left()
                })
                .inner;
        });
        let gap = right_start - left_end;
        if fits {
            let full = row.response.rect;
            let lo = left_end + 12.0 + w / 2.0;
            let hi = right_start - 12.0 - w / 2.0;
            let cx = if lo <= hi { full.center().x.clamp(lo, hi) } else { full.center().x };
            let r = Rect::from_center_size(egui::pos2(cx, full.center().y), egui::vec2(w, full.height()));
            used = ui
                .scope_builder(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
                    self.music_controls(ui)
                })
                .response
                .rect
                .width();
        }
        // un peu de marge pour ne pas basculer d'une image à l'autre
        let new_fits = if fits { gap >= used + 24.0 } else { gap >= used + 60.0 };
        if (used - w).abs() > 0.5 || new_fits != fits {
            ui.ctx().data_mut(|d| {
                d.insert_temp(id_w, used);
                d.insert_temp(id_fit, new_fits);
            });
            ui.ctx().request_repaint();
        }
    }

    /// avancement de la tâche en cours (création du pack HD) : barre quand le nombre d'images est connu
    fn progress_bar(&self, ui: &mut egui::Ui, width: f32) {
        let Some(p) = &self.progress else { return };
        let lang = self.cfg.lang;
        let step = if p.steps > 1 { format!("{} {}/{} · ", i18n::tr(lang, "étape", "step"), p.step.max(1), p.steps) } else { String::new() };
        if p.total == 0 {
            let s = p.begun.elapsed().as_secs();
            ui.label(RichText::new(format!("{step}{} {}:{:02}", i18n::tr(lang, "préparation…", "preparing…"), s / 60, s % 60)).weak());
            return;
        }
        let done = p.done.min(p.total);
        let mut text = format!("{step}{done} / {}", p.total);
        if done >= 3 && done < p.total {
            let left = p.started.elapsed().as_secs_f64() / done as f64 * (p.total - done) as f64;
            let m = (left / 60.0).round() as u64;
            let dur = if m < 60 { format!("{m} min") } else { format!("{} h {:02}", m / 60, m % 60) };
            text += &if m == 0 {
                i18n::tr(lang, " · moins d'une minute", " · under a minute").to_string()
            } else {
                i18n::tr(lang, " · encore ≈ {d}", " · ≈ {d} left").replace("{d}", &dur)
            };
        }
        ui.add(egui::ProgressBar::new(done as f32 / p.total as f32).desired_width(width).text(text));
    }

    /// lecture/pause (dessiné : ▶ n'existe pas dans la police), VF / VUS, muet au prochain démarrage
    fn music_controls(&mut self, ui: &mut egui::Ui) {
        if cfg!(not(windows)) {
            return; // pas de lecteur MP3 sans dépendance de plus (music.rs)
        }
        let lang = self.cfg.lang;
        let playing = self.player.playing;
        let (r, resp) = ui.allocate_exact_size(egui::vec2(28.0, 22.0), egui::Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(if playing {
            i18n::tr(lang, "Mettre la musique en pause", "Pause the music")
        } else {
            i18n::tr(lang, "Jouer la musique", "Play the music")
        });
        let p = ui.painter();
        p.rect_filled(r, CornerRadius::same(5), if resp.hovered() { BTN_HOVER } else { BTN });
        let c = r.center();
        if playing {
            for dx in [-3.0, 3.0] {
                p.rect_filled(Rect::from_center_size(c + egui::vec2(dx, 0.0), egui::vec2(3.5, 11.0)), 1.0, ACCENT);
            }
        } else {
            p.add(egui::Shape::convex_polygon(
                vec![c + egui::vec2(-4.0, -6.0), c + egui::vec2(6.0, 0.0), c + egui::vec2(-4.0, 6.0)],
                ACCENT,
                Stroke::NONE,
            ));
        }
        if resp.clicked() {
            self.player.toggle();
        }
        ui.add_space(4.0);
        for i in 0..music::TRACKS.len() {
            let tip = [
                i18n::tr(lang, "Version française", "French version"),
                i18n::tr(lang, "Version anglaise (US)", "English (US) version"),
                i18n::tr(lang, "Version allemande", "German version"),
                i18n::tr(lang, "Version espagnole", "Spanish version"),
                i18n::tr(lang, "Version polonaise", "Polish version"),
            ][i.min(4)];
            if flag_button(ui, i, self.player.track == i, tip).clicked() {
                self.player.set_track(i);
            }
        }
        ui.add_space(6.0);
        // volume, retenu dans launcher.ini
        ui.spacing_mut().slider_width = 90.0;
        let vol = ui
            .add(egui::Slider::new(&mut self.cfg.music_volume, 0..=100).show_value(false))
            .on_hover_text(format!("{} {} %", i18n::tr(lang, "Volume :", "Volume"), self.cfg.music_volume));
        if vol.changed() {
            self.player.set_volume(self.cfg.music_volume);
        }
        ui.add_space(6.0);
        // couper aussi tout de suite, et reprendre si on décoche
        if ui
            .checkbox(&mut self.cfg.music_mute, i18n::tr(lang, "Muet", "Mute"))
            .on_hover_text(i18n::tr(lang, "Coupe la musique maintenant et aux prochains démarrages", "Stops the music now and at the next launches"))
            .changed()
        {
            if self.cfg.music_mute {
                self.player.pause();
            } else {
                self.player.play();
            }
        }
    }

    fn log_view(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.t("Journal", "Log")).strong().color(ACCENT));
            if ui.small_button(self.t("Effacer", "Clear")).clicked() {
                self.log.clear();
            }
            if ui.small_button(self.t("Copier", "Copy")).clicked() {
                ui.ctx().copy_text(self.log.join("\n"));
            }
        });
        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
            for l in &self.log {
                let color = if l.starts_with("> ") {
                    ACCENT
                } else if l.contains("error") || l.contains("erreur") || l.starts_with("!!") || l.contains("ÉCHEC") {
                    BAD
                } else {
                    ui.visuals().text_color()
                };
                ui.label(RichText::new(l).monospace().size(12.0).color(color));
            }
        });
    }

    fn setup_column(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy != Busy::No;
        let c = self.checks.clone();
        if self.config_open == Some(false) {
            card(ui, |ui| {
                title(ui, self.t("Installation", "Setup"));
                ui.add_space(4.0);
                ui.horizontal(|ui| status(ui, c.game_dir.is_some(), self.t("Jeu original", "Original game"),
                    &c.game_dir.as_ref().map(|d| d.display().to_string()).unwrap_or_default()));
                ui.horizontal(|ui| status(ui, self.prereqs_ok(), self.t("Prérequis", "Requirements"), self.prereqs_label()));
                ui.horizontal(|ui| status(ui, c.built, self.t("Jeu compilé", "Game built"), &c.exe_label()));
                ui.add_space(6.0);
                if ui.button(self.t("Configurer / recompiler…", "Setup / rebuild…")).clicked() {
                    self.config_open = Some(true);
                }
            });
            // une mise à jour à faire : la carte monte sous Installation, sinon elle reste en bas
            let pending = self.update_pending();
            if pending {
                ui.add_space(10.0);
                self.updates_card(ui);
            }
            ui.add_space(10.0);
            self.preview_card(ui);
            ui.add_space(10.0);
            self.saves_card(ui);
            ui.add_space(10.0);
            self.parties_card(ui);
            ui.add_space(10.0);
            self.reports_card(ui);
            if !pending {
                ui.add_space(10.0);
                self.updates_card(ui);
            }
            return;
        }

        // ---------------- 1. jeu
        card(ui, |ui| {
            title(ui, self.t("1. Jeu original", "1. Original game"));
            ui.label(RichText::new(self.t(
                "Dossier du CD, lecteur (ex. E:\\) ou image .iso. Les fichiers sont lus, jamais modifiés.",
                "CD folder, drive (e.g. E:\\) or .iso image. Files are read, never modified.",
            )).weak());
            let r = ui.add(egui::TextEdit::singleline(&mut self.cfg.game_path).desired_width(f32::INFINITY));
            if r.lost_focus() {
                self.recheck();
            }
            ui.horizontal(|ui| {
                if ui.button(self.t("Dossier…", "Folder…")).clicked() {
                    self.pick(Pick::GameFolder);
                }
                if ui.button(self.t("Image ISO…", "ISO image…")).clicked() {
                    self.pick(Pick::GameIso);
                }
            });
            ui.horizontal_wrapped(|ui| match (&c.game_dir, &c.game_error) {
                (Some(d), _) => status(ui, true, self.t("Jeu trouvé", "Game found"), &d.display().to_string()),
                (None, Some(e)) if !e.is_empty() => status(ui, false, self.t("Jeu introuvable", "Game not found"), e),
                _ if c.done => status(ui, false, self.t("Choisissez le jeu", "Choose the game"), ""),
                _ => {
                    ui.spinner();
                }
            });
            ui.collapsing(self.t("Avancé : dossier d'installation", "Advanced: install folder"), |ui| {
                ui.label(RichText::new(self.t(
                    "Optionnel : dossier TUCKER créé par l'installation DOS (C:\\TUCKER). Vide = automatique.",
                    "Optional: TUCKER folder created by the DOS install (C:\\TUCKER). Empty = automatic.",
                )).weak());
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.cfg.install_dir).desired_width(ui.available_width() - 40.0));
                    if ui.button("…").clicked() {
                        self.pick(Pick::Install);
                    }
                });
            });
        });
        ui.add_space(10.0);

        // ---------------- 2. prérequis
        let mut action: Option<&'static str> = None;
        card(ui, |ui| {
            ui.horizontal(|ui| {
                title(ui, self.t("2. Prérequis", "2. Requirements"));
                if ui.add_enabled(!busy, egui::Button::new(self.t("Vérifier", "Check"))).clicked() {
                    self.recheck();
                }
                if self.busy == Busy::Checking {
                    ui.spinner();
                }
            });
            let root = self.root.clone().unwrap_or_default();
            // chemin montré relatif au projet quand l'outil y est
            let shown = |p: &Option<PathBuf>, missing: &str| match p {
                Some(p) => p.strip_prefix(&root).unwrap_or(p).display().to_string(),
                None => missing.to_string(),
            };
            let zig_way = c.zig_ok() && !self.build_with_msvc();
            egui::Grid::new("checks").num_columns(4).spacing([8.0, 6.0]).show(ui, |ui| {
                // la voie zig n'est rouge que si elle est la seule possible
                status(ui, c.zig.is_some() || c.msvc_ok(), "zig", &shown(&c.zig, self.t("absent", "missing")));
                ui.end_row();
                status(ui, c.recomp.is_some() || c.msvc_ok(), self.t("Traducteur", "Translator"),
                    &shown(&c.recomp, self.t("absent (cargo build --release dans recomp)", "missing (cargo build --release in recomp)")));
                ui.end_row();
                if cfg!(windows) {
                    status(ui, c.sdl, &format!("SDL2 {SDL_VER}"), if c.sdl { "third_party" } else { self.t("absent", "missing") });
                    if !c.sdl && ui.add_enabled(!busy, egui::Button::new(self.t("Télécharger", "Download"))).clicked() {
                        action = Some("sdl");
                    }
                    ui.end_row();
                } else {
                    status(ui, c.sdl, "SDL2", if c.sdl { "libSDL2-2.0.so.0" } else { self.t("absente du système", "missing from the system") });
                    ui.end_row();
                    status(ui, c.gl, "OpenGL", if c.gl { "libGL.so.1" } else { self.t("absente du système", "missing from the system") });
                    ui.end_row();
                }
            });
            // Linux : SDL2 ou libGL manquent ; installation avec le gestionnaire de paquets, après accord (pkexec
            // demande le mot de passe)
            if let Some(cmd) = c.install_cmd.clone() {
                ui.label(RichText::new(self.t(
                    "Il manque SDL2 ou OpenGL. Le bouton lance cette commande, après votre mot de passe :",
                    "SDL2 or OpenGL is missing. The button runs this command, after your password:",
                )).color(BAD));
                ui.label(RichText::new(&cmd).monospace().small());
                if ui.add_enabled(!busy, egui::Button::new(self.t("Installer…", "Install…"))).clicked() {
                    action = Some("install");
                }
            }
            if !cfg!(windows) && !plat::has_dialogs() {
                ui.label(RichText::new(self.t(
                    "Ni zenity ni kdialog : tapez le chemin du dossier du jeu dans la case ci-dessus.",
                    "Neither zenity nor kdialog: type the game folder's path in the box above.",
                )).weak().small());
            }
            if !c.zig_ok() && !c.msvc_ok() && c.done {
                ui.label(RichText::new(self.t(
                    "zig et le traducteur sont livrés dans le zip de release : décompressez l'archive entière.",
                    "zig and the translator come with the release zip: extract the whole archive.",
                )).color(BAD));
            }
            if cfg!(windows) { ui.collapsing(self.t("Facultatif : compiler avec MSVC (build.bat)", "Optional: build with MSVC (build.bat)"), |ui| {
                ui.label(RichText::new(self.t(
                    "Pour les développeurs. Même résultat que zig ; il faut MSVC 2022, Python 3 et capstone.",
                    "For developers. Same result as zig; needs MSVC 2022, Python 3 and capstone.",
                )).weak());
                egui::Grid::new("checks_msvc").num_columns(3).spacing([8.0, 6.0]).show(ui, |ui| {
                    status(ui, c.vcvars.is_some(), "MSVC 2022", if c.vcvars.is_some() { "vcvars64.bat" } else { self.t("introuvable", "not found") });
                    ui.end_row();
                    status(ui, c.python.is_some(), "Python 3", c.python.as_deref().unwrap_or(self.t("absent de PATH", "not in PATH")));
                    ui.end_row();
                    status(ui, c.capstone.is_some(), "capstone", c.capstone.as_deref().unwrap_or(self.t("non installé", "not installed")));
                    ui.end_row();
                });
                let label = self.t("Compiler avec MSVC plutôt qu'avec zig", "Build with MSVC instead of zig");
                ui.add_enabled_ui(c.msvc_ok() && c.zig_ok() && !busy, |ui| {
                    ui.checkbox(&mut self.cfg.use_msvc, label);
                });
            }); }
            ui.label(RichText::new(if zig_way {
                if cfg!(windows) {
                    self.t("Compilation par zig (build_zig.bat).", "Built with zig (build_zig.bat).")
                } else {
                    self.t("Compilation par zig (build_zig.sh).", "Built with zig (build_zig.sh).")
                }
            } else if self.build_with_msvc() {
                self.t("Compilation par MSVC (build.bat).", "Built with MSVC (build.bat).")
            } else {
                ""
            }).weak().small());
        });
        match action {
            Some("sdl") => self.download_sdl(),
            Some("install") => self.install_libs(),
            _ => {}
        }
        ui.add_space(10.0);

        // ---------------- 3. compilation
        card(ui, |ui| {
            title(ui, self.t("3. Compilation", "3. Build"));
            ui.label(RichText::new(self.t(
                "Traduit TUCKER.EXE et INTRO.EXE en C, puis compile. Environ une minute la première fois.",
                "Translates TUCKER.EXE and INTRO.EXE to C, then compiles. About one minute the first time.",
            )).weak());
            // version du jeu : reconnue d'après ses exécutables, chacune compilée dans son dossier
            self.version_row(ui, &c);
            ui.horizontal_wrapped(|ui| {
                let can = !busy && c.can_build();
                if ui.add_enabled(can, egui::Button::new(RichText::new(self.t("Générer et compiler", "Generate and build")).strong())).clicked() {
                    self.build(true);
                }
                if ui.add_enabled(can && c.build_dir.join("gen_tucker").is_dir(), egui::Button::new(self.t("Recompiler seulement", "Rebuild only"))).clicked() {
                    self.build(false);
                }
                if let Busy::Task(_) = self.busy {
                    ui.spinner();
                } else if let Some(ok) = self.last_ok {
                    ui.label(RichText::new(if ok { self.t("Terminé", "Done") } else { self.t("Échec, voir le journal", "Failed, see the log") })
                        .color(if ok { OK } else { BAD }));
                }
            });
            ui.horizontal(|ui| status(ui, c.built, self.t("Jeu compilé", "Game built"), &c.exe_label()));
        });
        ui.add_space(10.0);
        self.updates_card(ui);
    }

    /// une mise à jour à récupérer, un launcher ou un jeu à recompiler
    fn update_pending(&self) -> bool {
        self.restart_ready
            || self.updates.as_ref().is_some_and(|u| (u.behind > 0 && u.branch == "main") || u.launcher_stale || u.engine_stale)
    }

    /// vérifie les mises à jour en arrière-plan ; `fetch` : interroger le dépôt (réseau)
    fn check_updates(&mut self, fetch: bool) {
        let Some(root) = self.root.clone() else { return };
        if self.updates_busy {
            return;
        }
        self.updates_busy = true;
        let build_dir = self.checks.build_dir.clone();
        let ui = self.ui_handle();
        thread::spawn(move || ui.send(Msg::Updates(updates::check(&root, &build_dir, fetch))));
    }

    /// après une tâche : commit du jeu compilé, launcher recompilé, état des mises à jour
    fn task_finished(&mut self, task: &str, ok: bool) {
        let Some(root) = self.root.clone() else { return };
        match task {
            "build" | "build-nogen" if ok => updates::stamp_build(&root, &self.checks.build_dir),
            "launcher" => {
                if ok {
                    self.restart_ready = true;
                } else if let Some(old) = self.launcher_old.take() {
                    // compilation ratée : on remet l'ancien exécutable s'il n'a pas été remplacé
                    if let Ok(exe) = std::env::current_exe() {
                        if !exe.is_file() {
                            let _ = std::fs::rename(&old, &exe);
                        }
                    }
                }
            }
            _ => {}
        }
        if matches!(task, "build" | "build-nogen" | "update" | "launcher") {
            self.update_msg = None;
            self.check_updates(false);
        }
    }

    /// le launcher qui tourne est celui que cargo compile dans le projet (sinon pas de mise à jour par lui-même)
    fn self_exe(&self) -> Option<PathBuf> {
        let root = self.root.as_ref()?;
        let built = root.join("launcher").join("target").join("release").join(plat::exe("DoubleTroubleLauncher"));
        let exe = std::env::current_exe().ok()?;
        let same = match (std::fs::canonicalize(&exe), std::fs::canonicalize(&built)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        };
        same.then_some(exe)
    }

    /// récupère les nouveautés de main (git pull, seulement en avance rapide)
    fn pull_updates(&mut self) {
        self.start_task("update", vec!["git pull --ff-only -q origin main".into()]);
    }

    /// recompile le launcher : l'exécutable qui tourne est renommé (Windows le permet), cargo écrit le nouveau
    fn rebuild_launcher(&mut self) {
        let lang = self.cfg.lang;
        let Some(exe) = self.self_exe() else { return };
        let old = exe.with_file_name(plat::exe("DoubleTroubleLauncher.old"));
        let _ = std::fs::remove_file(&old);
        if let Err(e) = std::fs::rename(&exe, &old) {
            self.update_msg = Some((false, format!("{} {e}", i18n::tr(lang, "Impossible de remplacer le launcher :", "Can't replace the launcher:"))));
            return;
        }
        self.launcher_old = Some(old);
        self.start_task("launcher", vec!["cd launcher && cargo build --release".into()]);
    }

    /// lance le nouveau launcher et ferme celui-ci
    fn restart_launcher(&mut self) {
        let Some(root) = self.root.clone() else { return };
        let exe = root.join("launcher").join("target").join("release").join(plat::exe("DoubleTroubleLauncher"));
        self.cfg.save();
        if Command::new(&exe).current_dir(root.join("launcher")).spawn().is_ok() {
            std::process::exit(0);
        }
    }

    /// carte Mises à jour : nouveautés de main, launcher et jeu à recompiler
    fn updates_card(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.lang;
        let tr = |fr: &'static str, e: &'static str| i18n::tr(lang, fr, e);
        let busy = self.busy != Busy::No || self.game_running;
        let u = self.updates.clone();
        let can_self = self.self_exe().is_some();
        let mut act = 0;
        card(ui, |ui| {
            ui.horizontal(|ui| {
                title(ui, tr("Mises à jour", "Updates"));
                if self.updates_busy {
                    ui.spinner();
                } else if ui
                    .add_enabled(u.as_ref().is_some_and(|u| u.git), egui::Button::new(tr("Vérifier", "Check")))
                    .on_hover_text(tr("Interroge le dépôt du projet (branche main).", "Asks the project's repository (main branch)."))
                    .clicked()
                {
                    act = 1;
                }
            });
            let Some(u) = u else {
                ui.label(RichText::new("…").weak());
                return;
            };
            if !u.git {
                if !u.version.is_empty() {
                    ui.label(RichText::new(format!("Version {}", u.version)).weak().small());
                }
                ui.label(RichText::new(tr(
                    "Projet installé sans Git (archive ZIP) : pas de mise à jour automatique. Téléchargez la nouvelle version, ou installez le projet avec git clone (guide, section 3).",
                    "Project installed without Git (ZIP archive): no automatic update. Download the new version, or install the project with git clone (guide, section 3).",
                )).weak());
                ui.hyperlink_to(tr("Versions publiées (GitHub)", "Published versions (GitHub)"), updates::RELEASES_URL);
                return;
            }
            ui.label(RichText::new(format!("{} {} · {}", tr("Branche", "Branch"), u.branch, u.head)).weak().small());
            if let Some(e) = &u.error {
                ui.label(RichText::new(format!("{} {e}", tr("Dépôt injoignable :", "Repository unreachable:"))).color(BAD).small());
            }
            let on_main = u.branch == "main";
            if u.behind > 0 && on_main {
                ui.label(RichText::new(tr("Mise à jour disponible : {n} changement(s) sur main.", "Update available: {n} change(s) on main.").replace("{n}", &u.behind.to_string())).color(ACCENT).strong());
                if u.launcher_up {
                    ui.label(format!("• {}", tr("le launcher (à recompiler ensuite, en un clic)", "the launcher (to rebuild afterwards, in one click)")));
                }
                if u.engine_up {
                    ui.label(format!("• {}", tr("le moteur du jeu (à recompiler ensuite)", "the game engine (to rebuild afterwards)")));
                }
                if !u.launcher_up && !u.engine_up {
                    ui.label(format!("• {}", tr("documentation et outils : rien à recompiler", "documentation and tools: nothing to rebuild")));
                }
                if u.dirty {
                    ui.label(RichText::new(tr(
                        "Des fichiers du projet ont été modifiés à la main : mise à jour automatique impossible (voir git status).",
                        "Some project files were changed by hand: automatic update impossible (see git status).",
                    )).color(BAD));
                } else if ui.add_enabled(!busy, egui::Button::new(RichText::new(tr("Mettre à jour", "Update")).strong())).clicked() {
                    act = 2;
                }
            } else if u.behind > 0 {
                ui.label(RichText::new(tr(
                    "Branche de travail : main a des nouveautés, à fusionner avec Git.",
                    "Work branch: main has new changes, to merge with Git.",
                )).weak());
            }
            if self.restart_ready {
                ui.label(RichText::new(tr("Nouveau launcher compilé.", "New launcher built.")).color(OK));
                if ui.button(RichText::new(tr("Redémarrer le launcher", "Restart the launcher")).strong()).clicked() {
                    act = 4;
                }
            } else if u.launcher_stale {
                ui.label(RichText::new(tr("Le launcher a été mis à jour : recompilez-le.", "The launcher was updated: rebuild it.")).color(ACCENT));
                if can_self {
                    if ui
                        .add_enabled(!busy, egui::Button::new(tr("Recompiler le launcher", "Rebuild the launcher")))
                        .on_hover_text(tr("Une à deux minutes, puis le launcher redémarre.", "One or two minutes, then the launcher restarts."))
                        .clicked()
                    {
                        act = 3;
                    }
                } else {
                    ui.label(RichText::new(tr("Dans le dossier launcher : cargo build --release", "In the launcher folder: cargo build --release")).monospace().small());
                }
            }
            if u.engine_stale {
                ui.label(RichText::new(tr("Le moteur du jeu a changé depuis la dernière compilation.", "The game engine changed since the last build.")).color(ACCENT));
                if ui.add_enabled(!busy && self.checks.can_build(), egui::Button::new(tr("Recompiler le jeu", "Rebuild the game"))).clicked() {
                    act = 5;
                }
            }
            if !self.update_pending() && u.error.is_none() {
                ui.label(RichText::new(tr("Tout est à jour.", "Everything is up to date.")).color(OK));
            }
            if let Some((ok, m)) = &self.update_msg {
                ui.label(RichText::new(m).color(if *ok { OK } else { BAD }));
            }
            ui.checkbox(&mut self.cfg.check_updates, tr("Vérifier au démarrage", "Check at startup"));
        });
        match act {
            1 => self.check_updates(true),
            2 => self.pull_updates(),
            3 => self.rebuild_launcher(),
            4 => self.restart_launcher(),
            5 => self.build(true),
            _ => {}
        }
    }

    /// carte Compilation : version du jeu choisi, reconnue d'après TUCKER.EXE et INTRO.EXE
    fn version_row(&self, ui: &mut egui::Ui, c: &Checks) {
        let lang = self.cfg.lang;
        ui.horizontal(|ui| {
            ui.label(i18n::tr(lang, "Version du jeu", "Game version"));
            match &c.version {
                None => {
                    ui.label(RichText::new("—").weak());
                }
                Some(version::Detect::Ok(v)) => {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(22.0, 14.0), egui::Sense::hover());
                    paint_flag(ui.painter(), r, v.index());
                    ui.label(RichText::new(v.name()).strong());
                    ui.label(RichText::new(i18n::tr(lang, "(reconnue)", "(detected)")).weak());
                }
                Some(version::Detect::Unknown(sum)) => {
                    ui.label(RichText::new(i18n::tr(lang, "non reconnue", "not recognised")).color(BAD))
                        .on_hover_text(format!("TUCKER.EXE : MD5 {sum}"));
                }
                Some(version::Detect::BadIntro(v)) => {
                    ui.label(RichText::new(i18n::tr(
                        lang,
                        "INTRO.EXE ne correspond pas à cette version : prenez les fichiers d'un même CD.",
                        "INTRO.EXE does not match this version: use files from a single CD.",
                    ).to_string() + " (" + v.name() + ")").color(BAD));
                }
            }
        })
        .response
        .on_hover_text(i18n::tr(
            lang,
            "Reconnue d'après TUCKER.EXE et INTRO.EXE. Chaque version se compile dans son propre dossier : build pour la française, build_en, build_de, build_es ou build_pl pour les autres.",
            "Detected from TUCKER.EXE and INTRO.EXE. Each version is built in its own folder: build for the French one, build_en, build_de, build_es or build_pl for the others.",
        ));
        match c.version {
            Some(version::Detect::Unknown(_)) => {
                ui.label(RichText::new(i18n::tr(
                    lang,
                    "Ce TUCKER.EXE n'est pas connu : versions prises en charge, française, anglaise, allemande, espagnole et polonaise.",
                    "This TUCKER.EXE is unknown: supported versions are French, English, German, Spanish and Polish.",
                )).weak());
            }
            _ => {}
        }
    }

    /// ligne sous « Reprendre ma partie » : quelle sauvegarde, avec sa vignette
    fn resume_row(&mut self, ui: &mut egui::Ui) {
        let lang = self.cfg.lang;
        let tr = |fr: &'static str, e: &'static str| i18n::tr(lang, fr, e);
        if self.checks.done && self.checks.built && !self.checks.can_load {
            ui.label(RichText::new(tr(
                "Le moteur compilé ne sait pas encore charger une sauvegarde au démarrage : recompilez-le quand il sera à jour. En attendant, le jeu démarre normalement.",
                "The compiled engine cannot load a save at startup yet: rebuild it once it is updated. Until then, the game starts normally.",
            )).color(ACCENT).small());
            return;
        }
        if self.saves.saves.is_empty() && self.saves.auto.is_none() {
            ui.label(RichText::new(tr("Aucune sauvegarde : la partie commencera depuis le début.", "No saved game: the game will start from the beginning.")).weak().small());
            return;
        }
        let last = self.saves.last_used;
        let name = |slot: u32, loc: u32| {
            if slot == 0 {
                tr("La dernière jouée", "The last one played").to_string()
            } else if slot == saves::AUTO_SLOT {
                format!("{} · {} {loc}", tr("Sauvegarde automatique", "Automatic save"), tr("lieu", "location"))
            } else {
                format!("{} {slot} · {} {loc}", tr("Partie", "Save"), tr("lieu", "location"))
            }
        };
        let mut rows: Vec<(u32, u32)> = self.saves.saves.iter().map(|s| (s.slot, s.location)).collect();
        if let Some(a) = &self.saves.auto {
            rows.insert(0, (a.slot, a.location));
        }
        let target = self.resume_target();
        let target_loc = rows.iter().find(|r| Some(r.0) == target).map(|r| r.1);
        let tex = target_loc.and_then(|l| self.thumb(l));
        ui.horizontal(|ui| {
            ui.add_space(26.0);
            if let Some(t) = &tex {
                let (r, _) = ui.allocate_exact_size(egui::vec2(64.0, 34.0), egui::Sense::hover());
                paint_cover(ui.painter(), r, t, 1.0, 0.0);
                ui.painter().rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.5, Color32::BLACK), egui::StrokeKind::Inside);
            }
            let cur = if self.cfg.resume_slot != 0 && rows.iter().any(|r| r.0 == self.cfg.resume_slot) { self.cfg.resume_slot } else { 0 };
            let shown = rows.iter().find(|r| r.0 == cur).map(|r| name(r.0, r.1)).unwrap_or_else(|| name(0, 0));
            egui::ComboBox::from_id_salt("resume_slot")
                .selected_text(shown)
                .width(220.0)
                .show_ui(ui, |ui| {
                    let mut pick = cur;
                    ui.selectable_value(&mut pick, 0, name(0, 0));
                    for (slot, loc) in &rows {
                        let mut label = name(*slot, *loc);
                        if *slot == last {
                            label += tr("  (dernière)", "  (last)");
                        }
                        ui.selectable_value(&mut pick, *slot, label);
                    }
                    self.cfg.resume_slot = pick;
                });
        });
    }

    fn play_column(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy != Busy::No;
        let c = self.checks.clone();
        let lang = self.cfg.lang;
        let tr = |fr: &'static str, e: &'static str| i18n::tr(lang, fr, e);
        card(ui, |ui| {
            title(ui, tr("Prêt à jouer", "Ready to play"));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.cfg.sound, tr("Son", "Sound"));
                ui.checkbox(&mut self.cfg.skip_intro, tr("Passer l'intro", "Skip intro"));
                ui.checkbox(&mut self.cfg.resume, tr("Reprendre ma partie", "Resume my game"))
                    .on_hover_text(tr(
                        "Démarre directement sur une sauvegarde, sans l'intro ni le menu du jeu.",
                        "Starts straight on a saved game, skipping the intro and the game menu.",
                    ));
                ui.checkbox(&mut self.cfg.verbose, tr("Journal détaillé", "Verbose log"));
            });
            if self.cfg.resume {
                self.resume_row(ui);
            }
            ui.add_space(4.0);
            // réglages partagés avec le jeu : figés pendant une partie (le menu F12 écrit le même fichier)
            let running = self.game_running;
            // taille de l'écran en pixels réels (monitor_size est en points)
            let screen = ui.ctx().input(|i| {
                i.viewport().monitor_size.map(|s| ((s.x * i.pixels_per_point).round() as u32, (s.y * i.pixels_per_point).round() as u32))
            });
            let gs = &mut self.gs;
            ui.add_enabled_ui(!running, |ui| {
                egui::CollapsingHeader::new(RichText::new(tr("Affichage", "Display")).strong())
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.checkbox(&mut gs.fullscreen, tr("Plein écran", "Fullscreen"));
                        ui.horizontal(|ui| {
                            ui.label(tr("Filtre", "Filter"));
                            let names = [i18n::tr(lang, "Net", "Sharp"), i18n::tr(lang, "Lissé", "Smooth"), i18n::tr(lang, "xBR", "xBR"), i18n::tr(lang, "CRT", "CRT")];
                            for (i, n) in names.iter().enumerate() {
                                ui.selectable_value(&mut gs.filter, i, *n);
                            }
                        });
                        ui.checkbox(&mut gs.aspect_43, tr("Format 4:3 (comme un écran VGA)", "4:3 aspect (like a VGA screen)"));
                        ui.checkbox(&mut gs.vsync, tr("Synchronisation verticale", "Vertical sync"));
                        ui.checkbox(&mut gs.wide_fill, tr("Bords flous (écran large)", "Blurred edges (wide screen)")).on_hover_text(tr(
                            "Sur un écran plus large que l'image, les bords sont remplis par l'image du jeu floutée et assombrie au lieu de bandes noires.",
                            "On a screen wider than the picture, the edges are filled with the game picture, blurred and darkened, instead of black bars.",
                        ));
                        ui.checkbox(&mut gs.hotspots, tr("Zones cliquables (maintenir Espace)", "Clickable areas (hold Space)")).on_hover_text(tr(
                            "En jeu, maintenir Espace montre les zones cliquables : sorties en cyan, objets en vert, personnages en rose, le reste en jaune.",
                            "In game, holding Space shows the clickable areas: exits in cyan, objects in green, characters in pink, the rest in yellow.",
                        ));
                        ui.horizontal(|ui| {
                            ui.label(tr("Résolution de la fenêtre", "Window resolution"));
                            resolution_combo(ui, gs, screen, lang);
                        });
                    });
                egui::CollapsingHeader::new(RichText::new(tr("Jeu", "Game")).strong())
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.checkbox(&mut gs.skip_speech, tr("Passer les dialogues au clic", "Skip dialogue lines with a click")).on_hover_text(tr(
                            "Un clic gauche pendant une réplique coupe la voix et fait disparaître la bulle. Ce clic ne lance pas d'action.",
                            "A left click during a line cuts the voice and removes the speech bubble. That click starts no action.",
                        ));
                        ui.horizontal(|ui| {
                            ui.label(tr("Vitesse de marche de Bud", "Bud's walking speed"));
                            let names = [i18n::tr(lang, "Normale", "Normal"), i18n::tr(lang, "× 1,5", "× 1.5"), i18n::tr(lang, "× 2", "× 2")];
                            for (i, n) in names.iter().enumerate() {
                                ui.selectable_value(&mut gs.walk_speed, i, *n);
                            }
                        })
                        .response
                        .on_hover_text(tr(
                            "Seulement quand Bud marche à votre demande : les scènes, la musique et les voix gardent leur vitesse.",
                            "Only when Bud walks at your request: cutscenes, music and voices keep their speed.",
                        ));
                    });
                egui::CollapsingHeader::new(RichText::new(tr("Volumes", "Volume")).strong())
                    .default_open(false)
                    .show(ui, |ui| {
                        let labels = [i18n::tr(lang, "Général", "Master"), i18n::tr(lang, "Musique", "Music"), i18n::tr(lang, "Voix", "Voices"), i18n::tr(lang, "Bruitages", "Effects")];
                        egui::Grid::new("volumes").num_columns(2).show(ui, |ui| {
                            for (i, l) in labels.iter().enumerate() {
                                ui.label(*l);
                                ui.add(egui::Slider::new(&mut gs.vol[i], 0..=100).suffix(" %"));
                                ui.end_row();
                            }
                        });
                    });
            });
            ui.add_space(12.0);
            let can_play = !busy && !self.game_running && c.built && c.game_dir.is_some();
            let label = if self.game_running { tr("EN JEU…", "PLAYING…") } else { tr("JOUER", "PLAY") };
            if play_button(ui, label, can_play).clicked() {
                self.play();
            }
            ui.add_space(6.0);
            if !c.built && c.done {
                ui.label(RichText::new(tr("Compilez d'abord le jeu (étape 3).", "Build the game first (step 3).")).color(BAD));
            } else if let (Some(n), true, false) = (self.resume_target(), c.can_load, self.game_running) {
                let loc = self.save_location(n);
                let text = if n == saves::AUTO_SLOT {
                    tr("Démarre sur la sauvegarde automatique (lieu {loc}).", "Starts on the automatic save (location {loc}).")
                        .replace("{loc}", &loc.to_string())
                } else {
                    tr("Démarre sur la partie {n} (lieu {loc}).", "Starts on save {n} (location {loc}).")
                        .replace("{n}", &n.to_string())
                        .replace("{loc}", &loc.to_string())
                };
                ui.label(RichText::new(text).color(ACCENT));
            } else if let Some(code) = self.last_exit.filter(|&c| c != 0) {
                ui.label(RichText::new(format!("{} {code}", tr("Le jeu s'est arrêté avec le code", "The game stopped with code"))).color(BAD));
            } else {
                ui.label(RichText::new(tr("En jeu : F12 réglages · F11 plein écran.", "In game: F12 settings · F11 fullscreen.")).weak());
            }
        });
    }
}

/// chemin lisible (sans le préfixe \\?\ de canonicalize)
fn dunce(p: &Path) -> String {
    let s = p.canonicalize().map(|c| c.display().to_string()).unwrap_or_else(|_| p.display().to_string());
    s.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(s)
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.pump();
        self.apply_zoom(ui.ctx());
        // position rétablie : la création de la fenêtre convertit avec l'échelle d'un seul écran, on corrige
        // une fois au premier affichage si elle est tombée à côté
        if let Some((x, y)) = self.pos_fix {
            let (outer, ppp) = ui.ctx().input(|i| (i.viewport().outer_rect, i.pixels_per_point()));
            if let Some(o) = outer {
                self.pos_fix = None;
                let (cx, cy) = ((o.min.x * ppp).round() as i32, (o.min.y * ppp).round() as i32);
                if (cx - x).abs() > 2 || (cy - y).abs() > 2 {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x as f32 / ppp, y as f32 / ppp)));
                }
            }
        }
        if let Some(p) = &mut self.progress {
            p.scan();
        }
        // fin du morceau : enchaîne sur l'autre version
        self.player.tick();
        if self.player.playing {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(1000));
        }
        // tâche en cours : 5 images/s pour le journal ; partie lancée : 1 par seconde suffit
        if self.busy != Busy::No {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        } else if self.game_running {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(1000));
        }

        egui::Panel::top("banner").frame(egui::Frame::NONE).show(ui, |ui| self.banner(ui));

        egui::Panel::bottom("status")
            .frame(egui::Frame::NONE.fill(CARD_DARK).inner_margin(egui::Margin::symmetric(14, 8)))
            .show(ui, |ui| self.status_bar(ui));

        if self.show_log {
            egui::Panel::bottom("log")
                .resizable(true)
                .default_size(180.0)
                .frame(egui::Frame::NONE.fill(CARD_DARK).inner_margin(egui::Margin::same(10)))
                .show(ui, |ui| self.log_view(ui));
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG).inner_margin(egui::Margin::symmetric(16, 10)))
            .show(ui, |ui| {
                if self.root.is_none() {
                    ui.label(RichText::new(self.t(
                        "Dossier du projet introuvable : placez le launcher dans DoubleTroubleRecomp (à côté de build.bat).",
                        "Project folder not found: put the launcher inside DoubleTroubleRecomp (next to build.bat).",
                    )).color(BAD));
                    return;
                };
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.columns(2, |cols| {
                        self.setup_column(&mut cols[0]);
                        self.play_column(&mut cols[1]);
                        cols[1].add_space(10.0);
                        self.mods_card(&mut cols[1]);
                    });
                });
            });

        if self.gs != self.gs_saved && !self.game_running {
            if let Err(e) = self.gs.save(&self.gs_saved) {
                self.log.push(format!("!! settings.ini : {e}"));
            }
            self.gs_saved = self.gs.clone();
        }
        // taille de la fenêtre : retenue quand on ne la redimensionne plus (bouton de souris relâché)
        let (rect, outer, ppp, maxi, mini, down) = self.ctx.input(|i| {
            (i.viewport().inner_rect, i.viewport().outer_rect, i.pixels_per_point(), i.viewport().maximized, i.viewport().minimized, i.pointer.any_down())
        });
        if !down && mini != Some(true) {
            if let Some(m) = maxi {
                self.cfg.maximized = m;
            }
            if let (Some(r), Some(false)) = (rect, maxi) {
                // en points Windows : la fenêtre en points egui rétrécit quand le zoom grandit
                let z = self.ctx.zoom_factor();
                self.cfg.win_w = (r.width() * z).round() as u32;
                self.cfg.win_h = (r.height() * z).round() as u32;
            }
            // position : seulement fenêtre normale (agrandie, Windows la place lui-même), et pas avant
            // d'avoir rétabli celle enregistrée
            if let (Some(o), Some(false), None) = (outer, maxi, self.pos_fix) {
                self.cfg.win_x = Some((o.min.x * ppp).round() as i32);
                self.cfg.win_y = Some((o.min.y * ppp).round() as i32);
            }
        }
        if self.cfg != self.saved {
            self.cfg.save();
            self.saved = self.cfg.clone();
        }
    }
}

/// icône de la fenêtre : assets/icon/dtr-256.png (tools/make_icon.py), intégrée à l'exécutable
fn window_icon() -> egui::IconData {
    let png = include_bytes!("../../assets/icon/dtr-256.png");
    match mods::decode_png(std::io::Cursor::new(&png[..])) {
        Some(i) => egui::IconData { rgba: i.px, width: i.w as u32, height: i.h as u32 },
        None => egui::IconData::default(),
    }
}

fn main() -> eframe::Result {
    let cfg = Config::load();
    let size = if cfg.win_w >= 760 && cfg.win_h >= 600 {
        [cfg.win_w.min(7680) as f32, cfg.win_h.min(4320) as f32]
    } else {
        [1000.0, 840.0]
    };
    let mut viewport = egui::ViewportBuilder::default();
    if let (Some(x), Some(y)) = (cfg.win_x, cfg.win_y) {
        if on_screen(x, y) {
            // à peu près juste dès l'ouverture (échelle de l'écran principal) ; App corrige au besoin
            let k = system_dpi_scale();
            viewport = viewport.with_position([x as f32 / k, y as f32 / k]);
        }
    }
    let options = eframe::NativeOptions {
        viewport: viewport
            .with_title(format!("DoubleTroubleRecomp  —  launcher v{}", env!("CARGO_PKG_VERSION")))
            .with_inner_size(size)
            .with_maximized(cfg.maximized)
            .with_icon(window_icon())
            .with_min_inner_size([760.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native("DoubleTroubleRecomp", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod progress_tests {
    use super::*;

    #[test]
    fn compilation_et_morceaux() {
        // compilation : @fichiers N, puis une ligne de zig --verbose-cc par fichier C ; lignes cachées du journal
        let mut p = Progress::new(1);
        p.extra = 10;
        p.line(r"> .\build_zig.bat nogen fr");
        p.line("@fichiers 50");
        assert_eq!((p.done, p.total), (0, 60));
        let cc = r"H:\Bud Tucker\x\third_party\zig\zig.exe clang runtime\cpu.c --no-default-config -target x86_64-unknown-windows-gnu";
        let cc_linux = "/opt/x/zig clang runtime/dos.c --no-default-config";
        assert!(is_cc_line(cc) && is_cc_line(cc_linux) && hidden_line(cc) && hidden_line("@fichiers 50"));
        assert!(!is_cc_line(r"Version du jeu : fr (adresses fr), sortie dans build\") && !hidden_line(r"OK : build\tucker.exe"));
        for _ in 0..5 {
            p.line(cc);
        }
        assert_eq!((p.done, p.total), (5, 60));
        p.line(r"OK : build\tucker.exe et build\tucker_headless.exe (version fr, zig)");
        assert_eq!(p.done, p.total);
        // pack : @progression FAIT TOTAL (agrandissement par morceaux, export)
        let mut q = Progress::new(3);
        q.line("@progression 0 16");
        q.line("@progression 7 16");
        assert_eq!((q.done, q.total), (7, 16));
    }
}
