//! Modes sans fenêtre pour RecompLauncher (voir docs/RECOMPLAUNCHER.md). Sans ces options, le launcher s'ouvre
//! comme avant.
//!
//! ```text
//! DoubleTroubleLauncher --prepare [--game=COPIE] [--data DOSSIER]
//! DoubleTroubleLauncher --play [--data DOSSIER] [--launcher] [options du jeu…]
//! ```
//!
//! - `--prepare` : copie le dossier TUCKER de la copie du joueur (.iso, .zip ou dossier) dans DONNÉES/cd,
//!   reconnaît la version, traduit et compile avec build_zig (dans le dossier du jeu, comme la fenêtre), puis
//!   écrit DONNÉES/prepared.txt. Sans `--game`, repart de DONNÉES/cd (nouvelle release). Affiche des lignes
//!   `progress 0.4 texte` et `wrong-input game raison`, comme le demande RecompLauncher.
//! - `--play` : lance le jeu compilé avec ses fichiers sous DONNÉES ; les autres options vont au jeu.
//!   Avec `--launcher`, ouvre plutôt la fenêtre du launcher, réglée sur DONNÉES.
//!
//! DONNÉES : `--data`, sinon RECOMPLAUNCHER_DATA. Les textes sont en anglais : RecompLauncher est en anglais, et
//! ne dit pas au jeu la langue du joueur.

use crate::{copie, plat, updates, version};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// témoin d'une préparation terminée (`prepare.done` de recomplauncher.json)
pub const MARQUE: &str = "prepared.txt";

/// ce que main doit faire ensuite
pub enum Suite {
    /// quitter avec ce code
    Quitter(i32),
    /// ouvrir la fenêtre du launcher (--play --launcher)
    Fenetre,
}

struct Options {
    prepare: bool,
    play: bool,
    launcher: bool,
    game: Option<PathBuf>,
    data: Option<PathBuf>,
    /// options passées au jeu (--play)
    reste: Vec<OsString>,
}

fn options(args: impl Iterator<Item = OsString>) -> Options {
    let mut o = Options { prepare: false, play: false, launcher: false, game: None, data: None, reste: Vec::new() };
    let mut it = args.peekable();
    while let Some(a) = it.next() {
        let s = a.to_string_lossy();
        match s.as_ref() {
            "--prepare" => o.prepare = true,
            "--play" => o.play = true,
            "--launcher" => o.launcher = true,
            "--game" => o.game = it.next().map(PathBuf::from),
            "--data" => o.data = it.next().map(PathBuf::from),
            _ if s.starts_with("--game=") => o.game = Some(PathBuf::from(&s["--game=".len()..])),
            _ if s.starts_with("--data=") => o.data = Some(PathBuf::from(&s["--data=".len()..])),
            _ => o.reste.push(a),
        }
    }
    // RecompLauncher retire `--game={input:game}` quand il n'a pas la copie : un `--game=` vide n'en est pas une
    o.game = o.game.filter(|g| !g.as_os_str().is_empty());
    o
}

/// None : pas de mode RecompLauncher, la fenêtre s'ouvre comme avant
pub fn depuis_arguments() -> Option<Suite> {
    let o = options(std::env::args_os().skip(1));
    if !o.prepare && !o.play {
        return None;
    }
    plat::attach_console();
    let Some(data) = o.data.clone().or_else(plat::recomp_data) else {
        eprintln!("No data folder: give --data FOLDER, or start from RecompLauncher (RECOMPLAUNCHER_DATA).");
        return Some(Suite::Quitter(2));
    };
    let Some(root) = crate::find_root() else {
        eprintln!("The game's files (runtime, build_zig) are missing next to DoubleTroubleLauncher: reinstall the game.");
        return Some(Suite::Quitter(2));
    };
    if let Err(e) = std::fs::create_dir_all(&data) {
        eprintln!("Cannot create the data folder {}: {e}", data.display());
        return Some(Suite::Quitter(2));
    }
    if o.prepare {
        return Some(Suite::Quitter(preparer(&root, &data, o.game.as_deref())));
    }
    if o.launcher {
        ouvrir_fenetre(&data);
        return Some(Suite::Fenetre);
    }
    Some(Suite::Quitter(jouer(&root, &data, &o.reste)))
}

fn progress(f: f32, texte: &str) {
    println!("progress {:.2} {texte}", f.clamp(0.0, 1.0));
    let _ = std::io::stdout().flush();
}

// ------------------------------------------------------------------ --prepare

/// ce que retient prepared.txt
#[derive(PartialEq, Debug, Default)]
struct Marque {
    release: String,
    lang: String,
    source: String,
}

impl Marque {
    fn lire(p: &Path) -> Option<Marque> {
        let t = std::fs::read_to_string(p).ok()?;
        let mut m = Marque::default();
        for l in t.lines() {
            match l.split_once('=') {
                Some(("release", v)) => m.release = v.to_string(),
                Some(("lang", v)) => m.lang = v.to_string(),
                Some(("source", v)) => m.source = v.to_string(),
                _ => {}
            }
        }
        Some(m)
    }

    fn texte(&self) -> String {
        format!("release={}\nlang={}\nsource={}\n", self.release, self.lang, self.source)
    }
}

/// empreinte d'une copie : chemin, taille et date (de TUCKER.EXE pour un dossier). La même copie donnée à
/// nouveau n'est pas recopiée.
fn cle_copie(g: &Path) -> String {
    let fichier = if g.is_dir() {
        copie::dossier_tucker(g).and_then(|d| plat::find_nocase(&d, "TUCKER.EXE")).unwrap_or_else(|| g.to_path_buf())
    } else {
        g.to_path_buf()
    };
    let m = std::fs::metadata(&fichier).ok();
    let date = m.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let chemin = std::fs::canonicalize(g).unwrap_or_else(|_| g.to_path_buf());
    format!("{}|{}|{date}", chemin.display(), m.map_or(0, |m| m.len()))
}

fn copie_valide(cd: &Path) -> bool {
    plat::find_nocase(cd, "TUCKER.EXE").is_some_and(|p| p.is_file())
}

fn preparer(root: &Path, data: &Path, game: Option<&Path>) -> i32 {
    progress(0.0, "Checking your copy of the game");
    let (cd, tmp, marque) = (data.join("cd"), data.join("cd.tmp"), data.join(MARQUE));
    // une copie interrompue (étape annulée : RecompLauncher arrête tous ses processus) ne sert à rien
    let _ = std::fs::remove_dir_all(&tmp);
    let release = updates::project_version(root);
    let cle = game.map(cle_copie);
    let ancienne = Marque::lire(&marque);
    if let Some(m) = &ancienne {
        let lang = crate::Lang::ALL.into_iter().find(|l| l.code() == m.lang);
        let compile = lang.is_some_and(|l| version::build_dir(root, l).join(plat::exe("tucker")).is_file());
        if m.release == release && cle.as_ref().is_none_or(|c| *c == m.source) && compile && copie_valide(&cd) {
            progress(1.0, "Already built");
            return 0;
        }
    }
    // écrit en dernier : une préparation coupée en route ne passe jamais pour finie
    let _ = std::fs::remove_file(&marque);

    let meme_copie = cle.is_some() && ancienne.as_ref().map(|m| &m.source) == cle.as_ref() && copie_valide(&cd);
    let source = match game {
        Some(g) if !meme_copie => {
            if !g.exists() {
                println!("wrong-input game This file or folder doesn't exist anymore: {}", g.display());
                return 1;
            }
            let mut dernier = -1i32;
            let mut avance = |f: f32, nom: &str| {
                let pct = (f * 100.0) as i32;
                if pct != dernier {
                    dernier = pct;
                    progress(0.02 + 0.28 * f, &format!("Copying the game's files from your copy ({nom})"));
                }
            };
            match copie::copier(g, &tmp, &mut avance) {
                Ok(()) => {}
                Err(copie::Erreur::PasLeJeu(m)) => {
                    let _ = std::fs::remove_dir_all(&tmp);
                    println!("wrong-input game {m}");
                    return 1;
                }
                Err(copie::Erreur::Io(e)) => {
                    let _ = std::fs::remove_dir_all(&tmp);
                    println!("Could not copy the game's files from your copy: {e}");
                    return 1;
                }
            }
            let _ = std::fs::remove_dir_all(&cd);
            if let Err(e) = std::fs::rename(&tmp, &cd) {
                println!("Could not move the copied files into {}: {e}", cd.display());
                return 1;
            }
            cle.clone().unwrap_or_default()
        }
        Some(_) => cle.clone().unwrap_or_default(),
        None if copie_valide(&cd) => ancienne.map(|m| m.source).unwrap_or_default(),
        None => {
            println!("wrong-input game The game's files are needed to build it: pick your CD image (.iso), a .zip of the CD, or the CD's folder.");
            return 1;
        }
    };

    progress(0.3, "Recognizing the version of the game");
    let lang = match version::detect(&cd) {
        version::Detect::Ok(v) => v,
        version::Detect::Unknown(md5) => {
            println!(
                "wrong-input game This TUCKER.EXE is not a known version of the game (MD5 {md5}). Known: the French, English, German, Spanish and Polish CDs."
            );
            return 1;
        }
        version::Detect::BadIntro(_) => {
            println!("wrong-input game INTRO.EXE doesn't match TUCKER.EXE in this copy: the CD's files are mixed or damaged.");
            return 1;
        }
    };

    progress(0.35, &format!("Translating and compiling the game ({} version), about a minute the first time", lang.name()));
    #[cfg(windows)]
    let ligne = format!(".\\build_zig.bat \"{}\"", cd.display());
    #[cfg(not(windows))]
    let ligne = format!("sh build_zig.sh {}", plat::sh_quote(&cd.display().to_string()));
    let child = plat::shell_line(&ligne).current_dir(root).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            println!("Could not start the build ({ligne}): {e}");
            return 1;
        }
    };
    // la sortie du script, telle quelle (journal complet de RecompLauncher), et la barre qui avance doucement
    let mut f = 0.35f32;
    if let Some(out) = child.stdout.take() {
        let mut r = BufReader::new(out);
        let mut buf = Vec::new();
        while matches!(r.read_until(b'\n', &mut buf), Ok(n) if n > 0) {
            let s = String::from_utf8_lossy(&buf);
            let s = s.trim_end();
            if !s.is_empty() {
                println!("{s}");
                f = (f + 0.02).min(0.95);
                progress(f, "Translating and compiling the game");
            }
            buf.clear();
        }
    }
    let ok = matches!(child.wait(), Ok(s) if s.success());
    let build_dir = version::build_dir(root, lang);
    if !ok || !build_dir.join(plat::exe("tucker")).is_file() {
        println!("The game could not be built. The full log (Open Full Log) has the details; please send it with a bug report.");
        return 1;
    }
    updates::stamp_build(root, &build_dir);
    let m = Marque { release, lang: lang.code().to_string(), source };
    if let Err(e) = std::fs::write(&marque, m.texte()) {
        println!("Could not write {}: {e}", marque.display());
        return 1;
    }
    progress(1.0, "Ready to play");
    0
}

// ------------------------------------------------------------------ --play

fn jouer(root: &Path, data: &Path, reste: &[OsString]) -> i32 {
    let cd = data.join("cd");
    let lang = match version::detect(&cd) {
        version::Detect::Ok(v) => v,
        _ => {
            eprintln!("The game is not set up: press Set Up in RecompLauncher (no copy of the game in {}).", cd.display());
            return 3;
        }
    };
    let exe = version::build_dir(root, lang).join(plat::exe("tucker"));
    if !exe.is_file() {
        eprintln!("The game is not built: press Set Up in RecompLauncher ({} is missing).", exe.display());
        return 3;
    }
    let saves = version::saves_dir(data, lang);
    let _ = std::fs::create_dir_all(&saves);
    // journal du jeu : RecompLauncher joint le .log le plus récent de logs/ à un rapport de plantage
    let logs = data.join("logs");
    let _ = std::fs::create_dir_all(&logs);
    let journal = logs.join("tucker.log");
    let _ = std::fs::rename(&journal, logs.join("tucker.1.log"));
    let err = std::fs::File::create(&journal).map(Stdio::from).unwrap_or_else(|_| Stdio::null());
    let mut cmd = plat::hidden(&exe.to_string_lossy());
    cmd.current_dir(root)
        .arg("--cd").arg(&cd)
        .arg("--exe").arg(plat::find_nocase(&cd, "TUCKER.EXE").unwrap_or_else(|| cd.join("TUCKER.EXE")))
        .arg("--hd").arg(&cd)
        .arg("--root").arg(data)
        .arg("--saves").arg(&saves)
        .arg("--config").arg(data.join("settings.ini"))
        .arg("--son")
        .args(reste)
        .env("RECOMPLAUNCHER_DATA", data)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(err);
    match cmd.status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("Could not start {}: {e}", exe.display());
            1
        }
    }
}

/// --play --launcher : la fenêtre du launcher, avec ses fichiers sous DONNÉES (plat::config_dir le suit) et la
/// copie du jeu de la préparation
fn ouvrir_fenetre(data: &Path) {
    // un seul fil à ce moment : la fenêtre n'est pas encore ouverte
    std::env::set_var("RECOMPLAUNCHER_DATA", data);
    let ini = data.join("launcher.ini");
    let cd = data.join("cd");
    if !ini.is_file() && copie_valide(&cd) {
        let _ = std::fs::write(&ini, format!("game_path={}\n", cd.display()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o(v: &[&str]) -> Options {
        options(v.iter().map(OsString::from))
    }

    #[test]
    fn lit_les_options() {
        let x = o(&["--prepare", "--game=C:\\cd\\BudT.iso", "--data", "D:\\x y\\recompdata"]);
        assert!(x.prepare && !x.play);
        assert_eq!(x.game, Some(PathBuf::from("C:\\cd\\BudT.iso")));
        assert_eq!(x.data, Some(PathBuf::from("D:\\x y\\recompdata")));
        let x = o(&["--play", "--data=/g/recompdata", "--sans-intro", "--plein"]);
        assert!(x.play && !x.launcher && x.game.is_none());
        assert_eq!(x.reste, vec![OsString::from("--sans-intro"), OsString::from("--plein")]);
        assert!(o(&["--prepare", "--game="]).game.is_none());
        assert!(!o(&[]).prepare && !o(&["--cd", "x"]).play);
    }

    #[test]
    fn marque_aller_retour() {
        let m = Marque { release: "v0.3.0".into(), lang: "fr".into(), source: "C:\\a b\\BudT.iso|591|17".into() };
        let p = std::env::temp_dir().join(format!("dtr_marque_{}", std::process::id()));
        std::fs::write(&p, m.texte()).unwrap();
        assert_eq!(Marque::lire(&p), Some(m));
        let _ = std::fs::remove_file(&p);
    }
}
