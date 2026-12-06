//! settings.ini, partagé avec le jeu (menu F12) : voir docs/SETTINGS.md.
//! Une clé n'est reconnue que dans sa section ([display], [audio], [mods]).
//! Le launcher ne réécrit que les valeurs de ses clés : ordre, commentaires et clés inconnues restent intacts.

use std::path::PathBuf;

pub const FILTERS: [&str; 4] = ["nearest", "smooth", "xbr", "crt"];
/// valeurs de la clé [game] walk_speed (même ordre que le menu F12)
pub const WALK_SPEEDS: [&str; 3] = ["normal", "fast", "faster"];
pub const VOLUMES: [&str; 4] = ["master_volume", "music_volume", "voice_volume", "sfx_volume"];

#[derive(Clone, PartialEq)]
pub struct GameSettings {
    pub fullscreen: bool,
    pub window_scale: u32,
    /// taille de la fenêtre en pixels ; 0 = `window_scale` est utilisé
    pub window_width: u32,
    pub window_height: u32,
    pub filter: usize,
    pub aspect_43: bool,
    pub vsync: bool,
    /// interrupteur général du pack HD ; hd_decors / hd_sprites en coupent une partie
    pub hd_pack: bool,
    pub hd_decors: bool,
    pub hd_sprites: bool,
    /// barre d'actions HD (PANEL1/PANEL2 du pack)
    pub hd_panel: bool,
    /// écran large : bords remplis par l'image floutée au lieu de bandes noires
    pub wide_fill: bool,
    /// maintenir Espace montre les zones cliquables
    pub hotspots: bool,
    /// [debug] rapport de bug écrit tout seul si le jeu plante
    pub crash_report: bool,
    /// [game] sauvegarde automatique à chaque changement de lieu (SAVEGM.99)
    pub autosave: bool,
    /// [game] un clic pendant une réplique la passe
    pub skip_speech: bool,
    /// [game] vitesse de marche de Bud : index dans WALK_SPEEDS (normale, × 1,5, × 2)
    pub walk_speed: usize,
    pub vol: [u32; 4],
    pub mods_enabled: bool,
    /// dossier des mods ; vide = détection automatique par le jeu
    pub mods_dir: String,
    /// noms de dossiers de mods désactivés
    pub mods_disabled: Vec<String>,
}

/// Steam Deck : la variable SteamDeck=1 (posée par Steam), sinon la carte mère de Valve ; comme le jeu
/// (runtime/host_sdl.c), qui y prend d'autres défauts : plein écran et filtre « lissé »
pub fn steam_deck() -> bool {
    if std::env::var("SteamDeck").is_ok_and(|v| v == "1") {
        return true;
    }
    cfg!(target_os = "linux")
        && std::fs::read_to_string("/sys/devices/virtual/dmi/id/board_vendor").is_ok_and(|v| v.trim() == "Valve")
}

impl Default for GameSettings {
    fn default() -> Self {
        // mêmes défauts que le jeu (settings_defaults), Steam Deck compris
        let deck = steam_deck();
        Self {
            fullscreen: deck,
            window_scale: 3,
            window_width: 0,
            window_height: 0,
            filter: if deck { 1 } else { 0 },
            aspect_43: true,
            vsync: false,
            hd_pack: true,
            hd_decors: true,
            hd_sprites: true,
            hd_panel: true,
            wide_fill: true,
            hotspots: true,
            crash_report: true,
            autosave: true,
            skip_speech: false,
            walk_speed: 0,
            vol: [100; 4],
            mods_enabled: true,
            mods_dir: String::new(),
            mods_disabled: Vec::new(),
        }
    }
}

pub fn path() -> Option<PathBuf> {
    crate::plat::config_dir().map(|d| d.join("settings.ini"))
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "1" | "true" | "on" => Some(true),
        "0" | "false" | "off" => Some(false),
        _ => None,
    }
}

enum Line<'a> {
    Section(String),
    Pair(&'a str, &'a str),
    Other,
}

fn classify(line: &str) -> Line<'_> {
    let l = line.trim();
    if l.starts_with('[') && l.ends_with(']') {
        return Line::Section(l[1..l.len() - 1].trim().to_ascii_lowercase());
    }
    if l.is_empty() || l.starts_with('#') || l.starts_with(';') {
        return Line::Other;
    }
    match l.split_once('=') {
        Some((k, v)) => Line::Pair(k.trim(), v.trim()),
        None => Line::Other,
    }
}

impl GameSettings {
    pub fn load() -> Self {
        let mut s = Self::default();
        let Some(text) = path().and_then(|p| std::fs::read_to_string(p).ok()) else { return s };
        let mut section = String::new();
        for line in text.lines() {
            let (k, v) = match classify(line) {
                Line::Section(n) => {
                    section = n;
                    continue;
                }
                Line::Pair(k, v) => (k, v),
                Line::Other => continue,
            };
            match (section.as_str(), k) {
                ("display", "fullscreen") => s.fullscreen = parse_bool(v).unwrap_or(s.fullscreen),
                ("display", "window_scale") => {
                    s.window_scale = v.parse().map(|n: u32| n.clamp(1, 16)).unwrap_or(s.window_scale)
                }
                ("display", "window_width") => {
                    s.window_width = v.parse().map(|n: u32| n.min(16384)).unwrap_or(s.window_width)
                }
                ("display", "window_height") => {
                    s.window_height = v.parse().map(|n: u32| n.min(16384)).unwrap_or(s.window_height)
                }
                ("display", "filter") => {
                    s.filter = FILTERS.iter().position(|f| f.eq_ignore_ascii_case(v)).unwrap_or(s.filter)
                }
                ("display", "aspect_43") => s.aspect_43 = parse_bool(v).unwrap_or(s.aspect_43),
                ("display", "vsync") => s.vsync = parse_bool(v).unwrap_or(s.vsync),
                ("display", "hd_pack") => s.hd_pack = parse_bool(v).unwrap_or(s.hd_pack),
                ("display", "hd_decors") => s.hd_decors = parse_bool(v).unwrap_or(s.hd_decors),
                ("display", "hd_sprites") => s.hd_sprites = parse_bool(v).unwrap_or(s.hd_sprites),
                ("display", "hd_panel") => s.hd_panel = parse_bool(v).unwrap_or(s.hd_panel),
                ("display", "wide_fill") => s.wide_fill = parse_bool(v).unwrap_or(s.wide_fill),
                ("display", "hotspots") => s.hotspots = parse_bool(v).unwrap_or(s.hotspots),
                ("game", "autosave") => s.autosave = parse_bool(v).unwrap_or(s.autosave),
                ("game", "skip_speech") => s.skip_speech = parse_bool(v).unwrap_or(s.skip_speech),
                ("game", "walk_speed") => {
                    s.walk_speed = WALK_SPEEDS.iter().position(|w| w.eq_ignore_ascii_case(v)).unwrap_or(s.walk_speed)
                }
                ("debug", "crash_report") => s.crash_report = parse_bool(v).unwrap_or(s.crash_report),
                ("mods", "enabled") => s.mods_enabled = parse_bool(v).unwrap_or(s.mods_enabled),
                ("mods", "dir") => s.mods_dir = v.to_string(),
                ("mods", "disabled") => {
                    s.mods_disabled = v.split(',').map(str::trim).filter(|n| !n.is_empty()).map(str::to_string).collect()
                }
                ("audio", _) => {
                    if let Some(i) = VOLUMES.iter().position(|&n| n == k) {
                        s.vol[i] = v.parse().map(|n: u32| n.min(100)).unwrap_or(s.vol[i]);
                    }
                }
                _ => {}
            }
        }
        s
    }

    fn entries(&self) -> Vec<(&'static str, &'static str, String)> {
        let b = |x: bool| if x { "1".to_string() } else { "0".to_string() };
        let mut e = vec![
            ("display", "fullscreen", b(self.fullscreen)),
            ("display", "window_scale", self.window_scale.to_string()),
            ("display", "window_width", self.window_width.to_string()),
            ("display", "window_height", self.window_height.to_string()),
            ("display", "filter", FILTERS[self.filter].to_string()),
            ("display", "aspect_43", b(self.aspect_43)),
            ("display", "vsync", b(self.vsync)),
            ("display", "hd_pack", b(self.hd_pack)),
            ("display", "hd_decors", b(self.hd_decors)),
            ("display", "hd_sprites", b(self.hd_sprites)),
            ("display", "hd_panel", b(self.hd_panel)),
            ("display", "wide_fill", b(self.wide_fill)),
            ("display", "hotspots", b(self.hotspots)),
        ];
        for (i, k) in VOLUMES.iter().enumerate() {
            e.push(("audio", k, self.vol[i].to_string()));
        }
        e.push(("game", "autosave", b(self.autosave)));
        e.push(("game", "skip_speech", b(self.skip_speech)));
        e.push(("game", "walk_speed", WALK_SPEEDS[self.walk_speed.min(2)].to_string()));
        e.push(("debug", "crash_report", b(self.crash_report)));
        e.push(("mods", "enabled", b(self.mods_enabled)));
        e.push(("mods", "dir", self.mods_dir.clone()));
        e.push(("mods", "disabled", self.mods_disabled.join(",")));
        e
    }

    /// écrit seulement les clés qui diffèrent de `old` (pour ne pas écraser un changement fait en jeu)
    pub fn save(&self, old: &GameSettings) -> std::io::Result<()> {
        let Some(p) = path() else { return Ok(()) };
        let before = old.entries();
        let changes: Vec<_> = self.entries().into_iter().filter(|e| !before.contains(e)).collect();
        if changes.is_empty() {
            return Ok(());
        }
        let text = std::fs::read_to_string(&p).unwrap_or_default();
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        for (section, key, value) in changes {
            set(&mut lines, section, key, &value);
        }
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut out = lines.join("\n");
        out.push('\n');
        std::fs::write(p, out)
    }
}

/// remplace `key` dans `[section]`, ou l'ajoute à la fin de la section (créée au besoin)
fn set(lines: &mut Vec<String>, section: &str, key: &str, value: &str) {
    let mut cur = String::new();
    let mut sec_start: Option<usize> = None;
    let mut sec_end = lines.len();
    for i in 0..lines.len() {
        match classify(&lines[i]) {
            Line::Section(n) => {
                if sec_start.is_some() && cur == section {
                    sec_end = i;
                    break;
                }
                cur = n;
                if cur == section {
                    sec_start = Some(i);
                }
            }
            Line::Pair(k, _) if cur == section && k == key => {
                lines[i] = format!("{key}={value}");
                return;
            }
            _ => {}
        }
    }
    match sec_start {
        Some(h) => {
            let mut end = sec_end;
            while end > h + 1 && lines[end - 1].trim().is_empty() {
                end -= 1;
            }
            lines.insert(end, format!("{key}={value}"));
        }
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(format!("[{section}]"));
            lines.push(format!("{key}={value}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_are_respected() {
        let dir = std::env::temp_dir().join(format!("dtr-settings-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("DoubleTroubleRecomp")).unwrap();
        // SAFETY : test isolé, aucun autre fil ne lit APPDATA ici
        unsafe { std::env::set_var("APPDATA", &dir) };
        // SAFETY : idem ; sous Linux, le dossier des réglages vient de XDG_CONFIG_HOME
        unsafe { std::env::set_var("XDG_CONFIG_HOME", &dir) };
        let file = dir.join("DoubleTroubleRecomp").join("settings.ini");
        std::fs::write(
            &file,
            "# commentaire\n[display]\nfilter=CRT\nhd_pack=0\nperso=1\n\n[mods]\nenabled=1\ndisabled=a, b\n\n[autre]\nfilter=nearest\n",
        )
        .unwrap();
        let old = GameSettings::load();
        assert_eq!(old.filter, 3);
        assert!(!old.hd_pack);
        assert_eq!(old.mods_disabled, vec!["a", "b"]);
        let mut s = old.clone();
        s.window_scale = 5;
        s.vol[1] = 40;
        s.mods_disabled = vec!["b".into()];
        s.hd_pack = true;
        s.save(&old).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.starts_with("# commentaire\n[display]\nfilter=CRT\nhd_pack=1\nperso=1\nwindow_scale=5\n"), "{text}");
        assert!(text.contains("[mods]\nenabled=1\ndisabled=b\n"), "{text}");
        assert!(text.contains("[autre]\nfilter=nearest\n"), "{text}");
        assert!(text.contains("[audio]\nmusic_volume=40"), "{text}");
        assert!(!text.contains("master_volume"), "seules les clés changées sont écrites : {text}");
        assert!(GameSettings::load() == s);
        let _ = std::fs::remove_dir_all(dir);
    }
}
