//! settings.ini, partagé avec le jeu (menu F12) : voir docs/SETTINGS.md.
//! Le launcher ne réécrit que les valeurs de ses clés : ordre, commentaires et clés inconnues restent intacts.

use std::path::PathBuf;

pub const FILTERS: [&str; 4] = ["nearest", "smooth", "xbr", "crt"];
pub const VOLUMES: [&str; 4] = ["master_volume", "music_volume", "voice_volume", "sfx_volume"];

#[derive(Clone, PartialEq)]
pub struct GameSettings {
    pub fullscreen: bool,
    pub window_scale: u32,
    pub filter: usize,
    pub aspect_43: bool,
    pub vsync: bool,
    pub vol: [u32; 4],
}

impl Default for GameSettings {
    fn default() -> Self {
        // mêmes défauts que le jeu (settings_defaults)
        Self { fullscreen: false, window_scale: 3, filter: 0, aspect_43: true, vsync: false, vol: [100; 4] }
    }
}

pub fn path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("DoubleTroubleRecomp").join("settings.ini"))
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "1" | "true" | "on" => Some(true),
        "0" | "false" | "off" => Some(false),
        _ => None,
    }
}

/// (clé, valeur) d'une ligne `cle=valeur`, hors commentaires et sections
fn key_value(line: &str) -> Option<(&str, &str)> {
    let l = line.trim();
    if l.is_empty() || l.starts_with('#') || l.starts_with(';') || l.starts_with('[') {
        return None;
    }
    let (k, v) = l.split_once('=')?;
    Some((k.trim(), v.trim()))
}

impl GameSettings {
    pub fn load() -> Self {
        let mut s = Self::default();
        let Some(text) = path().and_then(|p| std::fs::read_to_string(p).ok()) else { return s };
        for line in text.lines() {
            let Some((k, v)) = key_value(line) else { continue };
            match k {
                "fullscreen" => s.fullscreen = parse_bool(v).unwrap_or(s.fullscreen),
                "window_scale" => s.window_scale = v.parse().map(|n: u32| n.clamp(1, 16)).unwrap_or(s.window_scale),
                "filter" => s.filter = FILTERS.iter().position(|f| f.eq_ignore_ascii_case(v)).unwrap_or(s.filter),
                "aspect_43" => s.aspect_43 = parse_bool(v).unwrap_or(s.aspect_43),
                "vsync" => s.vsync = parse_bool(v).unwrap_or(s.vsync),
                _ => {
                    if let Some(i) = VOLUMES.iter().position(|&n| n == k) {
                        s.vol[i] = v.parse().map(|n: u32| n.min(100)).unwrap_or(s.vol[i]);
                    }
                }
            }
        }
        s
    }

    fn entries(&self) -> Vec<(&'static str, &'static str, String)> {
        let b = |x: bool| if x { "1".to_string() } else { "0".to_string() };
        let mut e = vec![
            ("display", "fullscreen", b(self.fullscreen)),
            ("display", "window_scale", self.window_scale.to_string()),
            ("display", "filter", FILTERS[self.filter].to_string()),
            ("display", "aspect_43", b(self.aspect_43)),
            ("display", "vsync", b(self.vsync)),
        ];
        for (i, k) in VOLUMES.iter().enumerate() {
            e.push(("audio", k, self.vol[i].to_string()));
        }
        e
    }

    pub fn save(&self) -> std::io::Result<()> {
        let Some(p) = path() else { return Ok(()) };
        let old = std::fs::read_to_string(&p).unwrap_or_default();
        let mut lines: Vec<String> = old.lines().map(str::to_string).collect();
        for (section, key, value) in self.entries() {
            // 1. la clé existe : on remplace sa valeur sur place
            if let Some(l) = lines.iter_mut().find(|l| key_value(l).is_some_and(|(k, _)| k == key)) {
                *l = format!("{key}={value}");
                continue;
            }
            // 2. sinon : à la fin de sa section, créée au besoin
            let header = format!("[{section}]");
            match lines.iter().position(|l| l.trim().eq_ignore_ascii_case(&header)) {
                Some(h) => {
                    let mut end = h + 1;
                    while end < lines.len() && !lines[end].trim().starts_with('[') {
                        end += 1;
                    }
                    while end > h + 1 && lines[end - 1].trim().is_empty() {
                        end -= 1;
                    }
                    lines.insert(end, format!("{key}={value}"));
                }
                None => {
                    if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                        lines.push(String::new());
                    }
                    lines.push(header);
                    lines.push(format!("{key}={value}"));
                }
            }
        }
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut text = lines.join("\n");
        text.push('\n');
        std::fs::write(p, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_keeps_unknown_lines() {
        let dir = std::env::temp_dir().join(format!("dtr-settings-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("DoubleTroubleRecomp")).unwrap();
        // SAFETY : test isolé, aucun autre fil ne lit APPDATA ici
        unsafe { std::env::set_var("APPDATA", &dir) };
        let file = dir.join("DoubleTroubleRecomp").join("settings.ini");
        std::fs::write(&file, "# commentaire\n[display]\nfilter=CRT\nhd_pack=perso\n\n[mods]\nfoo=1\n").unwrap();
        let mut s = GameSettings::load();
        assert_eq!(s.filter, 3);
        s.window_scale = 5;
        s.vol[1] = 40;
        s.save().unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.starts_with("# commentaire\n[display]\nfilter=crt\nhd_pack=perso\n"), "{text}");
        assert!(text.contains("window_scale=5"), "{text}");
        assert!(text.contains("[mods]\nfoo=1"), "{text}");
        assert!(text.contains("[audio]\nmaster_volume=100\nmusic_volume=40"), "{text}");
        let again = GameSettings::load();
        assert!(again == s);
        let _ = std::fs::remove_dir_all(dir);
    }
}
