//! Mises à jour du projet (clone Git) : compare avec la branche main du dépôt d'origine et dit ce qui a
//! changé, le launcher (launcher/) et/ou le moteur du jeu (runtime/, traducteur, build.bat). Les deux
//! se mettent à jour séparément : récupérer (git pull), puis recompiler le launcher et/ou le jeu.
//! - le launcher connaît le commit dont il est compilé (build.rs, DTR_LAUNCHER_COMMIT) ;
//! - le jeu compilé par le launcher a son commit dans build[_xx]\commit.txt.

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

const NO_WINDOW: u32 = 0x0800_0000;

/// commit des sources du launcher qui tourne (vide si compilé hors d'un clone Git)
pub const LAUNCHER_COMMIT: &str = env!("DTR_LAUNCHER_COMMIT");

/// fichiers dont dépend le jeu compilé : un changement demande de le recompiler
pub const ENGINE: [&str; 8] =
    ["runtime", "tools/recomp.py", "tools/le.py", "tools/version.py", "build.bat", "build_zig.bat", "recomp/src", "assets/icon"];

/// page des releases : seule voie de mise à jour d'une archive (pas de .git)
pub const RELEASES_URL: &str = "https://github.com/Linkatplug/DoubleTroubleRecomp/releases";
pub const LAUNCHER: [&str; 1] = ["launcher"];

/// fichier du dossier de compilation qui retient le commit compilé
pub const STAMP: &str = "commit.txt";

/// fichier du dossier de compilation qui retient la version compilée (même fichier que DoubleTroubleRecomp.bat)
pub const VERSION_STAMP: &str = "version.txt";

/// version du projet : fichier VERSION d'une archive de release, sinon `git describe` (clone Git)
pub fn project_version(root: &Path) -> String {
    if let Ok(v) = std::fs::read_to_string(root.join("VERSION")) {
        return v.trim().to_string();
    }
    git(root, &["describe", "--tags", "--always"]).unwrap_or_default()
}

#[derive(Clone, Default, Debug)]
pub struct Info {
    /// le projet est un clone Git (sinon : installé depuis un ZIP, pas de mise à jour automatique)
    pub git: bool,
    /// version de l'archive de release (fichier VERSION, écrit par tools/paquet_release.sh) ; vide sinon
    pub version: String,
    pub branch: String,
    /// commit actuel, court
    pub head: String,
    /// le dépôt n'a pas pu être joint (hors ligne…)
    pub error: Option<String>,
    /// commits de main pas encore récupérés
    pub behind: u32,
    /// ces commits touchent le launcher / le moteur du jeu
    pub launcher_up: bool,
    pub engine_up: bool,
    /// fichiers suivis modifiés à la main : pas de mise à jour automatique
    pub dirty: bool,
    /// sources du launcher plus récentes que le launcher qui tourne : à recompiler
    pub launcher_stale: bool,
    /// moteur changé depuis la compilation du jeu : à recompiler
    pub engine_stale: bool,
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .creation_flags(NO_WINDOW)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("git").trim().to_string())
    }
}

/// une des lignes (chemins de git diff --name-only) est dans un des dossiers ou fichiers donnés
pub fn touches(files: &str, paths: &[&str]) -> bool {
    files.lines().map(str::trim).any(|f| paths.iter().any(|p| f == *p || f.starts_with(&format!("{p}/"))))
}

/// fichiers changés entre deux commits, limités à `paths` (Err si un commit est inconnu)
fn changed(root: &Path, from: &str, to: &str, paths: &[&str]) -> Result<bool, String> {
    let mut args = vec!["diff", "--name-only", from, to, "--"];
    args.extend_from_slice(paths);
    git(root, &args).map(|s| !s.is_empty())
}

/// état des mises à jour ; `fetch` : interroger le dépôt (réseau), sinon seulement l'état local
pub fn check(root: &Path, build_dir: &Path, fetch: bool) -> Info {
    let mut i = Info {
        git: root.join(".git").exists(),
        version: std::fs::read_to_string(root.join("VERSION")).map(|s| s.trim().to_string()).unwrap_or_default(),
        ..Default::default()
    };
    if !i.git {
        return i;
    }
    i.branch = git(root, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    i.head = git(root, &["rev-parse", "--short", "HEAD"]).unwrap_or_default();
    if fetch {
        if let Err(e) = git(root, &["fetch", "-q", "origin", "main"]) {
            i.error = Some(e);
        }
    }
    if git(root, &["rev-parse", "--verify", "-q", "origin/main"]).is_ok() {
        i.behind = git(root, &["rev-list", "--count", "HEAD..origin/main"]).ok().and_then(|n| n.parse().ok()).unwrap_or(0);
        if i.behind > 0 {
            let files = git(root, &["diff", "--name-only", "HEAD...origin/main"]).unwrap_or_default();
            i.launcher_up = touches(&files, &LAUNCHER);
            i.engine_up = touches(&files, &ENGINE);
        }
    }
    i.dirty = git(root, &["status", "--porcelain", "--untracked-files=no"]).is_ok_and(|s| !s.is_empty());
    if !LAUNCHER_COMMIT.is_empty() {
        i.launcher_stale = changed(root, LAUNCHER_COMMIT, "HEAD", &LAUNCHER).unwrap_or(false);
    }
    if let (true, Ok(stamp)) = (build_dir.join("tucker.exe").is_file(), std::fs::read_to_string(build_dir.join(STAMP))) {
        i.engine_stale = changed(root, stamp.trim(), "HEAD", &ENGINE).unwrap_or(false);
    }
    i
}

/// retient le commit compilé dans le dossier de compilation du jeu
pub fn stamp_build(root: &Path, build_dir: &Path) {
    if let Ok(h) = git(root, &["rev-parse", "HEAD"]) {
        let _ = std::fs::write(build_dir.join(STAMP), h + "\n");
    }
    let v = project_version(root);
    if !v.is_empty() {
        let _ = std::fs::write(build_dir.join(VERSION_STAMP), v + "\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_paths() {
        let f = "docs/GUIDE.md\nlauncher/src/main.rs\n";
        assert!(touches(f, &LAUNCHER));
        assert!(!touches(f, &ENGINE));
        assert!(touches("runtime/hd.c\n", &ENGINE));
        assert!(touches("build.bat\n", &ENGINE));
        assert!(!touches("tools/hd_export.py\nlauncher.txt\n", &ENGINE));
        assert!(!touches("launcher.txt\n", &LAUNCHER));
    }

    /// un dépôt « origine » avance sur main : le clone voit le retard et ce qui a changé
    #[test]
    fn sees_updates_on_main() {
        let base = std::env::temp_dir().join(format!("dtr_updates_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (orig, clone) = (base.join("orig"), base.join("clone"));
        std::fs::create_dir_all(orig.join("runtime")).unwrap();
        let g = |d: &Path, a: &[&str]| git(d, a).unwrap();
        g(&orig, &["init", "-q", "-b", "main"]);
        g(&orig, &["config", "user.email", "t@t"]);
        g(&orig, &["config", "user.name", "t"]);
        std::fs::write(orig.join("runtime").join("a.c"), "1").unwrap();
        g(&orig, &["add", "."]);
        g(&orig, &["commit", "-q", "-m", "1"]);
        g(&base, &["clone", "-q", "orig", "clone"]);
        let i = check(&clone, &clone.join("build"), true);
        assert!(i.git && i.branch == "main" && i.behind == 0 && i.error.is_none());
        // le moteur change sur main
        std::fs::write(orig.join("runtime").join("a.c"), "2").unwrap();
        g(&orig, &["commit", "-q", "-am", "2"]);
        let i = check(&clone, &clone.join("build"), true);
        assert_eq!(i.behind, 1);
        assert!(i.engine_up && !i.launcher_up && !i.dirty);
        // un jeu compilé avant la mise à jour est à recompiler une fois celle-ci récupérée
        std::fs::create_dir_all(clone.join("build")).unwrap();
        std::fs::write(clone.join("build").join("tucker.exe"), "").unwrap();
        stamp_build(&clone, &clone.join("build"));
        g(&clone, &["pull", "-q", "--ff-only", "origin", "main"]);
        let i = check(&clone, &clone.join("build"), false);
        assert!(i.behind == 0 && i.engine_stale);
        let _ = std::fs::remove_dir_all(&base);
    }
}
