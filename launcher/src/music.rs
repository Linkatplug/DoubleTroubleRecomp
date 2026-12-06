//! Musique du launcher : « Double Trouble » (VF et VUS, créées avec Suno par LinkAtPlug), jouée en boucle par
//! le lecteur MCI de Windows (winmm.dll, décodage MP3 fourni par le système) : aucune dépendance de plus.
//! Les MP3 sont embarqués dans l'exécutable et copiés au premier besoin dans %APPDATA%\DoubleTroubleRecomp\music.

use std::path::PathBuf;

#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn mciSendStringW(command: *const u16, ret: *mut u16, ret_len: u32, hwnd: isize) -> u32;
}

/// hors de Windows : pas de lecteur MP3 du système, la musique reste muette (choix de l'utilisateur, pas de
/// dépendance de plus) ; le bouton de musique est caché
#[cfg(not(windows))]
fn mci(_cmd: &str) -> u32 {
    1
}

#[cfg(not(windows))]
fn mci_query(_cmd: &str) -> String {
    String::new()
}

/// envoie une commande MCI ; 0 = réussite
#[cfg(windows)]
fn mci(cmd: &str) -> u32 {
    let w: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY : chaîne UTF-16 terminée par 0, pas de tampon de retour
    unsafe { mciSendStringW(w.as_ptr(), std::ptr::null_mut(), 0, 0) }
}

/// réponse texte d'une commande MCI (status…)
#[cfg(windows)]
fn mci_query(cmd: &str) -> String {
    let w: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
    let mut buf = [0u16; 64];
    // SAFETY : chaîne terminée par 0, tampon de 64 caractères annoncé tel quel
    let r = unsafe { mciSendStringW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32, 0) };
    if r != 0 {
        return String::new();
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

const ALIAS: &str = "dtr_music";

/// (étiquette, nom de fichier, contenu), dans l'ordre des langues du launcher : FR, EN (US), DE, ES, PL
pub const TRACKS: [(&str, &str, &[u8]); 5] = [
    ("VF", "double-trouble-vf.mp3", include_bytes!("../assets/music/double-trouble-vf.mp3")),
    ("VUS", "double-trouble-vus.mp3", include_bytes!("../assets/music/double-trouble-vus.mp3")),
    ("DE", "double-trouble-de.mp3", include_bytes!("../assets/music/double-trouble-de.mp3")),
    ("ES", "double-trouble-es.mp3", include_bytes!("../assets/music/double-trouble-es.mp3")),
    ("PL", "double-trouble-pl.mp3", include_bytes!("../assets/music/double-trouble-pl.mp3")),
];

pub struct Player {
    pub track: usize,
    pub playing: bool,
    /// volume en %, 0 à 100
    pub volume: u32,
    open: bool,
    /// dernière vérification de fin de morceau
    checked: Option<std::time::Instant>,
}

impl Player {
    pub fn new(track: usize, volume: u32) -> Self {
        Self { track: track.min(TRACKS.len() - 1), playing: false, volume: volume.min(100), open: false, checked: None }
    }

    /// MCI compte de 0 à 1000
    pub fn set_volume(&mut self, volume: u32) {
        self.volume = volume.min(100);
        if self.open {
            mci(&format!("setaudio {ALIAS} volume to {}", self.volume * 10));
        }
    }

    /// copie du MP3 sur le disque (MCI lit un fichier), refaite si la taille ne correspond pas
    fn file(&self) -> Option<PathBuf> {
        let (_, name, data) = TRACKS[self.track];
        let dir = crate::plat::config_dir()?.join("music");
        let path = dir.join(name);
        if std::fs::metadata(&path).map(|m| m.len() as usize) .ok() != Some(data.len()) {
            std::fs::create_dir_all(&dir).ok()?;
            std::fs::write(&path, data).ok()?;
        }
        Some(path)
    }

    fn ensure_open(&mut self) -> bool {
        if self.open {
            return true;
        }
        let Some(path) = self.file() else { return false };
        mci(&format!("close {ALIAS}"));
        self.open = mci(&format!("open \"{}\" type mpegvideo alias {ALIAS}", path.display())) == 0;
        if self.open {
            mci(&format!("setaudio {ALIAS} volume to {}", self.volume * 10));
        }
        self.open
    }

    /// lecture, reprise là où la pause l'a laissée ; à la fin du morceau, `tick` passe à l'autre version
    pub fn play(&mut self) {
        if self.ensure_open() {
            self.playing = mci(&format!("play {ALIAS}")) == 0;
        }
    }

    /// à appeler à chaque image : une fois par seconde, regarde si le morceau est fini et enchaîne alors
    /// sur la version suivante (VF, VUS, DE, ES, PL, puis VF…). Renvoie vrai si le morceau a changé.
    pub fn tick(&mut self) -> bool {
        if !self.playing || !self.open {
            return false;
        }
        let now = std::time::Instant::now();
        if self.checked.is_some_and(|t| now.duration_since(t).as_millis() < 1000) {
            return false;
        }
        self.checked = Some(now);
        if mci_query(&format!("status {ALIAS} mode")) != "stopped" {
            return false;
        }
        self.close();
        self.track = (self.track + 1) % TRACKS.len();
        self.play();
        true
    }

    pub fn pause(&mut self) {
        if self.open {
            mci(&format!("pause {ALIAS}"));
        }
        self.playing = false;
    }

    pub fn toggle(&mut self) {
        if self.playing {
            self.pause()
        } else {
            self.play()
        }
    }

    /// change de version ; continue de jouer si la musique jouait
    pub fn set_track(&mut self, track: usize) {
        if track == self.track || track >= TRACKS.len() {
            return;
        }
        let was = self.playing;
        self.close();
        self.track = track;
        if was {
            self.play();
        }
    }

    fn close(&mut self) {
        if self.open {
            mci(&format!("close {ALIAS}"));
            self.open = false;
        }
        self.playing = false;
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.close();
    }
}
