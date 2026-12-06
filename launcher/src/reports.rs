//! Rapports de bug écrits par le jeu (F12 → Signaler un bug, ou tout seul si le jeu plante) :
//! un dossier par rapport dans %APPDATA%\DoubleTroubleRecomp\rapports\AAAA-MM-JJ_HHMMSS, avec
//! rapport.txt (type, commentaire, lieu…), jeu.bmp, ecran.bmp, SAVEGM.99, settings.ini, memoire.bin.
//! Voir docs/SETTINGS.md, « Rapports de bug ».

use std::path::{Path, PathBuf};

pub struct Report {
    pub path: PathBuf,
    /// date lisible, tirée du nom du dossier (AAAA-MM-JJ_HHMMSS)
    pub date: String,
    pub kind: String,
    pub comment: String,
    pub location: Option<u32>,
    /// ligne Version du rapport : commit du jeu et date de compilation
    pub version: String,
    /// la partie à cet instant (SAVEGM.98 ; SAVEGM.99 dans les premiers rapports) : de quoi retomber sur le bug
    pub save: Option<PathBuf>,
}

pub fn dir() -> Option<PathBuf> {
    crate::settings::path().and_then(|p| p.parent().map(|d| d.join("rapports")))
}

fn field<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        (k.trim() == name).then(|| v.trim())
    })
}

fn pretty_date(name: &str) -> String {
    // 2026-12-05_134501 -> 2026-12-05 13:45
    match name.split_once('_') {
        Some((d, t)) if t.len() >= 4 => format!("{d} {}:{}", &t[0..2], &t[2..4]),
        _ => name.to_string(),
    }
}

/// rapports, le plus récent d'abord
pub fn list() -> Vec<Report> {
    let Some(d) = dir() else { return Vec::new() };
    list_in(&d)
}

pub fn list_in(d: &Path) -> Vec<Report> {
    let mut v: Vec<Report> = std::fs::read_dir(d)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_dir())
                .filter_map(|e| {
                    let path = e.path();
                    let text = std::fs::read_to_string(path.join("rapport.txt")).ok()?;
                    let name = e.file_name().to_string_lossy().to_string();
                    let save = ["SAVEGM.98", "SAVEGM.99"].iter().map(|n| path.join(n)).find(|p| p.is_file());
                    Some(Report {
                        date: pretty_date(&name),
                        kind: field(&text, "Type").unwrap_or("?").to_string(),
                        comment: field(&text, "Commentaire").filter(|c| *c != "(aucun)").unwrap_or("").to_string(),
                        location: field(&text, "Lieu").and_then(|l| l.parse().ok()),
                        version: field(&text, "Version").unwrap_or("").to_string(),
                        save,
                        path,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b.path.file_name().cmp(&a.path.file_name()));
    v
}

/// zip du rapport à côté de son dossier (rapports\<nom>.zip), pour le joindre à un message
pub fn zip(report: &Path) -> Result<PathBuf, String> {
    let name = report.file_name().ok_or("dossier invalide")?.to_string_lossy().to_string();
    let out = report.with_file_name(format!("{name}.zip"));
    let q = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "''"));
    let script = format!("Compress-Archive -Path {} -DestinationPath {} -Force", q(&report.join("*")), q(&out));
    let ok = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if ok && out.is_file() { Ok(out) } else { Err("Compress-Archive a échoué".into()) }
}

/// dépôt du projet, où les bugs se signalent (issues)
pub const ISSUES: &str = "https://github.com/Linkatplug/DoubleTroubleRecomp/issues";

/// encodage d'une valeur de paramètre d'URL
fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// page « nouvelle issue » de GitHub, formulaire de bug (.github/ISSUE_TEMPLATE/bug.yml) pré-rempli avec le
/// rapport. Rien n'est envoyé tout seul : la personne relit, joint le zip et publie avec son compte GitHub.
pub fn issue_url(r: &Report, game: &str) -> String {
    let comment: String = r.comment.chars().take(1500).collect();
    let short: String = r.comment.chars().take(60).collect();
    let title = if short.is_empty() { r.kind.clone() } else { format!("{} : {short}", r.kind) };
    let fields = [
        ("title", title),
        ("type", r.kind.clone()),
        ("comment", comment),
        ("location", r.location.map(|l| l.to_string()).unwrap_or_default()),
        ("version", r.version.clone()),
        ("game", game.to_string()),
        ("date", r.date.clone()),
    ];
    let q: Vec<String> = fields.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{k}={}", encode(v))).collect();
    format!("{ISSUES}/new?template=bug.yml&labels=bug&{}", q.join("&"))
}

/// envoie le dossier du rapport à la corbeille (récupérable)
pub fn trash(report: &Path) -> bool {
    let p = report.display().to_string().replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName Microsoft.VisualBasic; \
         [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteDirectory('{p}', 'OnlyErrorDialogs', 'SendToRecycleBin')"
    );
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdin(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
        && !report.exists()
}

/// montre un fichier sélectionné dans l'Explorateur
pub fn reveal(file: &Path) {
    let _ = std::process::Command::new("explorer").arg(format!("/select,{}", file.display())).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_report() {
        let base = std::env::temp_dir().join(format!("dtr_reports_{}", std::process::id()));
        let r = base.join("2026-12-05_134501");
        std::fs::create_dir_all(&r).unwrap();
        std::fs::write(
            r.join("rapport.txt"),
            "Rapport de bug - DoubleTroubleRecomp\n\nType        : Graphismes HD\nCommentaire : (aucun)\n\nOù\nLieu        : 32\n",
        )
        .unwrap();
        std::fs::write(r.join("SAVEGM.98"), [0u8; 2000]).unwrap();
        let l = list_in(&base);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].date, "2026-12-05 13:45");
        assert_eq!(l[0].kind, "Graphismes HD");
        assert_eq!(l[0].comment, "");
        assert_eq!(l[0].location, Some(32));
        assert!(l[0].save.is_some());
        let u = issue_url(&l[0], "fr");
        assert!(u.contains("template=bug.yml") && u.contains("type=Graphismes%20HD") && u.contains("location=32"));
        assert!(!u.contains("comment="));
        let _ = std::fs::remove_dir_all(&base);
    }
}
