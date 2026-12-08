//! Ce qui dépend du système : processus, dossiers, dialogues, corbeille, image ISO, zip, heure locale.
//! Windows garde exactement le fonctionnement d'avant (PowerShell, cmd, explorer) ; Linux passe par les
//! outils du bureau (zenity ou kdialog, xdg-open, gio, udisksctl) et par sh.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// extension des exécutables
pub const EXE: &str = if cfg!(windows) { ".exe" } else { "" };

/// séparateur de chemin affiché dans l'interface
pub const SEP: &str = if cfg!(windows) { "\\" } else { "/" };

/// nom de fichier d'un exécutable du projet (tucker.exe sous Windows, tucker sous Linux)
pub fn exe(name: &str) -> String {
    format!("{name}{EXE}")
}

/// commande sans fenêtre de console (Windows) ; commande ordinaire ailleurs
pub fn hidden(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// lance une commande et renvoie sa sortie standard (sans les espaces de fin) si elle a réussi
pub fn capture(cmd: &mut Command) -> Option<String> {
    let out = cmd.stdin(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let mut s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        s = String::from_utf8_lossy(&out.stderr).trim().to_string();
    }
    Some(s)
}

/// le programme existe dans le PATH
#[cfg(not(windows))]
pub fn in_path(program: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// argument entre apostrophes pour sh
#[cfg(not(windows))]
pub fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// ligne de commande d'une étape de tâche, sortie d'erreur mêlée à la sortie standard
pub fn shell_line(line: &str) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = hidden("cmd");
        c.raw_arg(format!("/S /C \"{line} 2>&1\""));
        c
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::process::CommandExt;
        let mut c = Command::new("sh");
        c.arg("-c").arg(format!("{line} 2>&1"));
        // groupe de processus à part : le bouton Arrêter arrête l'étape et tous ses enfants
        c.process_group(0);
        c
    }
}

/// arrête un processus et tous ses enfants (bouton Arrêter)
pub fn kill_tree(pid: u32) {
    #[cfg(windows)]
    let _ = hidden("taskkill").args(["/F", "/T", "/PID", &pid.to_string()]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    #[cfg(not(windows))]
    let _ = Command::new("kill").args(["-TERM", "--", &format!("-{pid}")]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// modes sans fenêtre (--prepare, --play) : le launcher est une application fenêtrée sous Windows, sans console.
/// Lancé depuis un terminal sans redirection, il reprend la console de son parent pour y écrire ; lancé par
/// RecompLauncher, sa sortie est déjà redirigée et rien ne change.
pub fn attach_console() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetStdHandle(n: u32) -> isize;
            fn AttachConsole(pid: u32) -> i32;
        }
        const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
        const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
        // SAFETY : appels Win32 sans pointeur ; un échec laisse simplement la sortie perdue, comme avant
        unsafe {
            let h = GetStdHandle(STD_OUTPUT_HANDLE);
            if h == 0 || h == -1 {
                AttachConsole(ATTACH_PARENT_PROCESS);
            }
        }
    }
}

/// lancé par RecompLauncher (variable RECOMPLAUNCHER=1) : il installe les mises à jour lui-même
pub fn under_recomplauncher() -> bool {
    std::env::var_os("RECOMPLAUNCHER").is_some_and(|v| v == "1")
}

/// dossier de données donné par RecompLauncher (RECOMPLAUNCHER_DATA) : le seul où écrire sous lui
pub fn recomp_data() -> Option<PathBuf> {
    std::env::var_os("RECOMPLAUNCHER_DATA").filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// dossier des réglages, partagé avec le jeu (runtime/menu.c, settings_default_path) :
/// %APPDATA%\DoubleTroubleRecomp ; sous Linux $XDG_CONFIG_HOME/DoubleTroubleRecomp, sinon ~/.config/… ;
/// sous RecompLauncher, son dossier de données (launcher.ini, settings.ini, parties, rapports, musique)
pub fn config_dir() -> Option<PathBuf> {
    if let Some(d) = recomp_data() {
        return Some(d);
    }
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    base.map(|b| b.join("DoubleTroubleRecomp"))
}

/// fichier `name` dans `dir`, à la casse près sous Linux (une ISO montée montre souvent des minuscules)
pub fn find_nocase(dir: &Path, name: &str) -> Option<PathBuf> {
    let p = dir.join(name);
    if p.exists() {
        return Some(p);
    }
    #[cfg(not(windows))]
    {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
                    return Some(e.path());
                }
            }
        }
    }
    None
}

/// ouvre un dossier dans le gestionnaire de fichiers
pub fn open_dir(dir: &Path) {
    #[cfg(windows)]
    let _ = Command::new("explorer").arg(dir).spawn();
    #[cfg(not(windows))]
    let _ = Command::new("xdg-open").arg(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

/// montre un fichier : sélectionné dans l'Explorateur sous Windows ; son dossier ailleurs
pub fn reveal(file: &Path) {
    #[cfg(windows)]
    let _ = Command::new("explorer").arg(format!("/select,{}", file.display())).spawn();
    #[cfg(not(windows))]
    if let Some(d) = file.parent() {
        open_dir(d);
    }
}

#[cfg(windows)]
pub fn powershell(script: &str) -> Option<String> {
    capture(hidden("powershell").args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script]))
}

#[cfg(windows)]
pub fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// met un fichier ou un dossier à la corbeille (récupérable)
pub fn trash(path: &Path) -> bool {
    #[cfg(windows)]
    {
        let p = path.display().to_string().replace('\'', "''");
        let what = if path.is_dir() { "DeleteDirectory" } else { "DeleteFile" };
        let script = format!(
            "Add-Type -AssemblyName Microsoft.VisualBasic; \
             [Microsoft.VisualBasic.FileIO.FileSystem]::{what}('{p}', 'OnlyErrorDialogs', 'SendToRecycleBin')"
        );
        let _ = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .stdin(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        let gio = Command::new("gio")
            .arg("trash")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !gio {
            let _ = trash_freedesktop(path);
        }
    }
    !path.exists()
}

/// corbeille du bureau (spécification freedesktop) quand gio manque : ~/.local/share/Trash/files et info
#[cfg(not(windows))]
fn trash_freedesktop(path: &Path) -> std::io::Result<()> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
        .ok_or_else(|| std::io::Error::other("HOME"))?;
    let (files, info) = (data.join("Trash").join("files"), data.join("Trash").join("info"));
    std::fs::create_dir_all(&files)?;
    std::fs::create_dir_all(&info)?;
    let name = path.file_name().ok_or_else(|| std::io::Error::other("nom"))?.to_string_lossy().to_string();
    let mut n = 0;
    let mut dest = name.clone();
    while files.join(&dest).exists() || info.join(format!("{dest}.trashinfo")).exists() {
        n += 1;
        dest = format!("{name}.{n}");
    }
    let abs = std::fs::canonicalize(path)?;
    let date = Command::new("date").arg("+%Y-%m-%dT%H:%M:%S").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    std::fs::write(info.join(format!("{dest}.trashinfo")), format!("[Trash Info]\nPath={}\nDeletionDate={date}\n", abs.display()))?;
    std::fs::rename(&abs, files.join(&dest))
}

/// zip du contenu de `dir` dans `out`
pub fn zip_dir(dir: &Path, out: &Path) -> bool {
    let _ = std::fs::remove_file(out);
    #[cfg(windows)]
    {
        let q = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "''"));
        let script = format!("Compress-Archive -Path {} -DestinationPath {} -Force", q(&dir.join("*")), q(out));
        let _ = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        let ok = Command::new("zip")
            .arg("-r")
            .arg("-q")
            .arg(out)
            .arg(".")
            .current_dir(dir)
            .stdin(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            // sans zip : le module zipfile de Python
            let names: Vec<PathBuf> = std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.file_name().into()).collect()).unwrap_or_default();
            let _ = Command::new("python3")
                .args(["-m", "zipfile", "-c"])
                .arg(out)
                .args(&names)
                .current_dir(dir)
                .stdin(Stdio::null())
                .status();
        }
    }
    out.is_file()
}

/// boîte de dialogue : choisir un dossier (`iso` faux) ou une image .iso ; None si annulé
pub fn pick_dialog(iso: bool, title: &str) -> Option<String> {
    #[cfg(windows)]
    {
        let owner = "(New-Object System.Windows.Forms.Form -Property @{TopMost=$true})";
        let script = if iso {
            format!(
                "Add-Type -AssemblyName System.Windows.Forms; $f=New-Object System.Windows.Forms.OpenFileDialog; \
                 $f.Title={}; $f.Filter='ISO (*.iso)|*.iso|*.*|*.*'; if($f.ShowDialog({owner}) -eq 'OK'){{$f.FileName}}",
                ps_quote(title)
            )
        } else {
            format!(
                "Add-Type -AssemblyName System.Windows.Forms; $f=New-Object System.Windows.Forms.FolderBrowserDialog; \
                 $f.Description={}; $f.ShowNewFolderButton=$false; if($f.ShowDialog({owner}) -eq 'OK'){{$f.SelectedPath}}",
                ps_quote(title)
            )
        };
        powershell(&script).filter(|s| !s.is_empty())
    }
    #[cfg(not(windows))]
    {
        let home = std::env::var("HOME").unwrap_or_default() + "/";
        let out = if in_path("zenity") {
            let mut c = Command::new("zenity");
            c.args(["--file-selection", "--title", title]);
            if iso {
                c.args(["--file-filter", "ISO | *.iso *.ISO", "--file-filter", "* | *"]);
            } else {
                c.arg("--directory");
            }
            capture(&mut c)
        } else if in_path("kdialog") {
            let mut c = Command::new("kdialog");
            c.args(["--title", title]);
            if iso {
                c.args(["--getopenfilename", &home, "*.iso *.ISO"]);
            } else {
                c.args(["--getexistingdirectory", &home]);
            }
            capture(&mut c)
        } else {
            None
        };
        out.filter(|s| !s.is_empty())
    }
}

/// une fenêtre de choix existe (Windows : toujours ; Linux : zenity ou kdialog)
pub fn has_dialogs() -> bool {
    #[cfg(windows)]
    {
        true
    }
    #[cfg(not(windows))]
    {
        in_path("zenity") || in_path("kdialog")
    }
}

/// monte l'image (si besoin) et renvoie le dossier où elle est montée
pub fn mount_iso(iso: &str) -> Result<String, String> {
    #[cfg(windows)]
    {
        let script = format!(
            "$ErrorActionPreference='Stop'; $p={}; $d=Get-DiskImage -ImagePath $p; \
             if(-not $d.Attached){{ $d=Mount-DiskImage -ImagePath $p -PassThru }}; \
             ($d | Get-Volume).DriveLetter",
            ps_quote(iso)
        );
        match powershell(&script) {
            Some(l) if l.len() == 1 => Ok(format!("{l}:\\")),
            Some(other) => Err(other),
            None => Err("Mount-DiskImage".into()),
        }
    }
    #[cfg(not(windows))]
    {
        // déjà attachée ? (losetup -j) ; sinon udisksctl, sans droits d'administrateur sur un bureau
        let iso_abs = std::fs::canonicalize(iso).map(|p| p.display().to_string()).unwrap_or_else(|_| iso.to_string());
        let mut dev = capture(Command::new("losetup").args(["-j", &iso_abs]))
            .and_then(|s| s.lines().next().and_then(|l| l.split(':').next()).map(str::to_string))
            .filter(|d| d.starts_with("/dev/"));
        if dev.is_none() {
            let out = capture(Command::new("udisksctl").args(["loop-setup", "-r", "-f", &iso_abs]))
                .ok_or("udisksctl loop-setup : échec / failed (décompressez l'image / extract the image)")?;
            // « Mapped file X as /dev/loop7. »
            dev = out.split_whitespace().find(|w| w.starts_with("/dev/")).map(|w| w.trim_end_matches('.').to_string());
        }
        let dev = dev.ok_or("udisksctl : périphérique inconnu / unknown device")?;
        if let Some(m) = capture(Command::new("findmnt").args(["-n", "-o", "TARGET", "--source", &dev])) {
            if let Some(l) = m.lines().next().filter(|l| !l.is_empty()) {
                return Ok(l.to_string());
            }
        }
        let out = capture(Command::new("udisksctl").args(["mount", "-b", &dev])).ok_or("udisksctl mount : échec / failed")?;
        // « Mounted /dev/loop7 at /media/moi/TUCKER »
        out.split(" at ").nth(1).map(|s| s.trim().trim_end_matches('.').to_string()).ok_or(out)
    }
}

/// décalage du fuseau horaire en minutes (UTC = local + décalage), pour dater les sauvegardes
pub fn tz_bias_minutes() -> i64 {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetTimeZoneInformation(tzi: *mut u8) -> u32;
        }
        let mut b = [0u8; 172];
        // SAFETY : tampon de la taille de TIME_ZONE_INFORMATION
        let r = unsafe { GetTimeZoneInformation(b.as_mut_ptr()) };
        let rd = |o: usize| i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as i64;
        rd(0) + if r == 2 { rd(168) } else { rd(84) }
    }
    #[cfg(not(windows))]
    {
        // `date +%z` : « +0100 » ; lu une fois
        static BIAS: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
        *BIAS.get_or_init(|| {
            let z = capture(&mut Command::new("date").arg("+%z")).unwrap_or_default();
            let (sign, d) = match z.as_bytes().first() {
                Some(b'-') => (-1, &z[1..]),
                Some(b'+') => (1, &z[1..]),
                _ => return 0,
            };
            let (h, m) = (d.get(..2).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0), d.get(2..4).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0));
            -sign * (h * 60 + m)
        })
    }
}

/// bibliothèque partagée présente sur le système (Linux : libSDL2-2.0.so.0, libGL.so.1)
#[cfg(not(windows))]
pub fn has_lib(name: &str) -> bool {
    let dirs = [
        "/usr/lib", "/usr/lib64", "/lib", "/lib64", "/usr/lib/x86_64-linux-gnu", "/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu", "/lib/aarch64-linux-gnu", "/usr/local/lib",
    ];
    if dirs.iter().any(|d| Path::new(d).join(name).exists()) {
        return true;
    }
    capture(Command::new("sh").args(["-c", "ldconfig -p 2>/dev/null || /sbin/ldconfig -p"])).is_some_and(|s| s.contains(name))
}

/// commande d'installation de SDL2 et libGL selon la distribution (la même que tools/appimage/AppRun)
#[cfg(not(windows))]
pub fn install_command() -> Option<String> {
    if in_path("apt-get") {
        Some("apt-get update && apt-get install -y libsdl2-2.0-0 libgl1".into())
    } else if in_path("dnf") {
        Some("dnf install -y 'libSDL2-2.0.so.0()(64bit)' 'libGL.so.1()(64bit)'".into())
    } else if in_path("zypper") {
        Some("zypper --non-interactive install 'libSDL2-2.0.so.0()(64bit)' 'libGL.so.1()(64bit)'".into())
    } else if in_path("pacman") {
        Some("pacman -S --needed --noconfirm sdl2 libglvnd".into())
    } else {
        None
    }
}
