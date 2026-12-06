# Launcher : ce qu'il faudra adapter (compilation autonome, Linux, Steam Deck)

Le chantier « portable » (branche `portable`, détail dans [PORTABLE.md](PORTABLE.md)) n'a **rien changé dans
`launcher/`**. Le launcher est entre les mains d'une autre session sur `main`. Cette page liste ce qu'il faudra y
reprendre, pour que le travail se fasse en une fois et sans conflit.

- **Versions du jeu.** Tout vaut pour les cinq versions (FR, EN, ES, DE, PL) : les outils ci-dessous prennent
  la version en argument ou la reconnaissent eux-mêmes.
- **Essais.** Ce qui est vérifié et ce qui reste à essayer (Windows, Linux, Steam Deck, ARM) est dans
  [ESSAIS_A_FAIRE.md](ESSAIS_A_FAIRE.md). Une session qui essaie le launcher y ajoute ses lignes.
- **Références.** Les numéros de ligne renvoient à `launcher/src` tel qu'il est sur `main` au commit `80e5893`
  (toujours la tête de `main` au 2026-12-06).

---

## 1. Ce que la branche `portable` fournit déjà

| Outil | Rôle | Interface |
|---|---|---|
| `build_zig.bat` (Windows) | compile sans MSVC ni Python | **mêmes arguments et sorties que `build.bat`** : `build_zig.bat DOSSIER` (traduit puis compile), `build_zig.bat nogen [VER]` (compile seulement) ; sortie dans `build\` ou `build_<ver>\` ; code de sortie ≠ 0 en cas d'échec ; écrit `Version du jeu : xx` puis `OK : …` |
| `build_zig.sh` (Linux, Steam Deck) | compile sans `make`, Python ni paquets `-dev` | mêmes arguments que `build_zig.bat` ; sortie `build/tucker` et `build/tucker_headless`, **sans `.exe`** |
| `Makefile` (Linux, développeurs) | même chose avec `make` et gcc | `make gen CD=DOSSIER VER=xx RECOMP=recomp/target/release/dtr-recomp` (traduit puis compile), `make VER=xx` (compile seulement), `CC="zig cc"` facultatif ; sortie `build/tucker` et `build/tucker_headless`, **sans `.exe`** |
| `dtr-recomp` (Rust, `recomp/`) | traducteur, remplace `tools/recomp.py` + capstone | `dtr-recomp EXE DOSSIER [module] [préfixe] [version]`, mêmes arguments que `recomp.py` |
| `dtr-recomp --version-jeu DOSSIER [addr]` | reconnaît la version du jeu | affiche `fr`, `en`, `es`, `pl` ou `de` (avec `addr` : le jeu d'adresses, `pl` → `es`) ; code 1 et message si inconnue ; trouve `TUCKER.EXE` à la casse près |
| `DoubleTroubleRecomp.bat` (Windows) | lanceur sans interface, pour le zip de release : demande le dossier du jeu, compile avec `build_zig.bat`, lance | dossier mémorisé dans `build\dossier_jeu.txt`, sauvegardes dans `saves` / `saves_<ver>` comme le launcher |
| `DoubleTroubleRecomp.sh` / AppImage (Linux) | lanceur sans interface : demande le dossier du jeu, compile, lance | voir section 3 : il fait déjà sous Linux ce que fait le launcher (sans sauvegardes, mods ni rapports) |
| `third_party\zig\` | compilateur zig 0.14.1 (MIT) | Windows : 273 Mo allégé ; Linux : `third_party/zig-linux`, 202 Mo allégé en x86_64, 192 Mo en aarch64 (zig de l'architecture du paquet) |
| `third_party\SDL2-2.32.10\` | SDL2 (zlib) | inchangé : la même archive `-VC` que `build.bat` |
| `third_party/SDL2-linux/` | en-têtes SDL2 pour Linux (zlib) | ceux de `libsdl2-dev` **de la même architecture** (`_real_SDL_config.h` diffère : `HAVE_IMMINTRIN_H` en x86_64 seulement) ; la bibliothèque vient du système (SDL 2.0.14 ou plus récente suffit) |
| `bin\dtr-recomp(.exe)` | traducteur livré dans la release | les scripts le préfèrent à `recomp\target\release\` ; `DTR_RECOMP` et `DTR_ZIG` remplacent les deux outils. Sous Linux : binaire **statique** (musl), sans dépendance au système |
| `tools/dtr_recomp_musl.sh` | compile ce traducteur statique en local | `sh tools/dtr_recomp_musl.sh x86_64` (comme la CI) ou `aarch64` (croisé avec zig) ; il faut rustup et ses cibles musl |
| `VERSION` | version de la release | écrit par `tools/paquet_release.sh` ; inscrit dans les rapports de bug à la place du commit |

Le jeu, de son côté, a reçu des nouveautés que le launcher doit connaître :
- **Steam Deck.** Il reconnaît la machine et y prend d'autres valeurs par défaut (section 4).
- **Manette.** Elle est gérée, avec une carte d'aide des boutons en jeu.
- **Rendu OpenGL ES 3.0.** Il est choisi seul quand OpenGL 3.3 manque (GPU ARM). Sans l'un ni l'autre, une
  fenêtre d'erreur traduite s'affiche (section 7).
- **Réglages.** Il n'y a **aucune nouvelle clé** dans `settings.ini`.

---

## 2. Windows : compiler sans MSVC, Python ni capstone

**Fait** (2026-12-06, suivi dans [SUIVI_LAUNCHER.md](SUIVI_LAUNCHER.md)). Les numéros de ligne sont ceux de
`80e5893`, avant les changements.

| Où | Aujourd'hui | À faire |
|---|---|---|
| `main.rs:4-5`, `228`, `1202`, `3096` (prérequis) | Python + capstone + MSVC + SDL2 obligatoires | ~~Deux voies, **zig d'abord**~~ **fait** (`eced0b8`) : zig + traducteur + SDL2 suffisent ; résumé « zig · traducteur · SDL2 » |
| `main.rs:3179-3196` (écran des prérequis) | lignes Python, capstone (bouton pip), MSVC 2022, SDL2 | **fait** (`eced0b8`) : lignes zig, traducteur, SDL2 ; MSVC, Python et capstone dans « Facultatif », sans bouton pip |
| `main.rs:2562-2568` (compilation) | `call vcvars64.bat && .\build.bat ARG` | **fait** (`eced0b8`) : `.\build_zig.bat ARG` par défaut ; case « Compiler avec MSVC » (`use_msvc` dans `launcher.ini`) si MSVC, Python et capstone sont là ; MSVC en repli sans zig |
| `main.rs:1059` (racine du projet) | exige `build.bat` et `tools\recomp.py` | **fait** (`eced0b8`) : `runtime\` et `build_zig.bat`, ou `build.bat` avec `tools\recomp.py` |
| `main.rs:354` et `version.rs` (version du jeu) | détection MD5 propre au launcher | **fait** (`b49ad72`) : table gardée, un test vérifie qu'elle est identique à `recomp/src/version.rs` |
| Journal de compilation | — | **fait** (`eced0b8`) : message « environ une minute » avant la première compilation zig (pas encore de `build\zig-cache`) |
| `main.rs:2572-2583` (installer capstone, SDL2) | `pip install capstone`, téléchargement SDL2 | **fait** (`eced0b8`) : plus de pip ; le bouton de téléchargement de SDL2 reste (inutile avec le zip, qui la livre) |
| `main.rs:1322-1362`, `1718` (pack HD) | `python -I tools\hd_export.py` | **fait** (`c526512`) : « Créer le pack » et « Exporter les images d'origine » grisés sans Python, phrase et lien python.org. Reste : porter `hd_export.py` en Rust |
| `updates.rs` (version, mise à jour) | git seulement | **fait** (`b1a299e`) : hors git, version lue dans `VERSION` et lien vers les releases GitHub (pas de téléchargement : choix de l'utilisateur) |

---

## 3. Linux (et Steam Deck en mode bureau)

**Fait** (2026-12-06, commits `f20f390`, `2fca7af`, `8b4064f` ; suivi : [SUIVI_LAUNCHER.md](SUIVI_LAUNCHER.md)).
Tout ce qui dépend du système est dans `launcher/src/plat.rs`. Restent : musique (muette sous Linux, choix de
l'utilisateur), lecture de l'ISO sans la monter (RecompLauncher, section 8), manette dans le launcher.
Le tableau ci-dessous est celui d'avant les changements.

Aujourd'hui, le launcher **ne compile pas** hors de Windows :
- `use std::os::windows::process::CommandExt` en `main.rs:26` et `updates.rs:7` ;
- `creation_flags` en `main.rs:248`.

À mettre sous `#[cfg(windows)]`, puis à reprendre ainsi :

| Où | Windows | Linux |
|---|---|---|
| `main.rs:419-431` (étapes d'une tâche) | `cmd /C` | `sh -c` |
| `main.rs:2545` (bouton Arrêter) | `taskkill /F /T /PID` | lancer l'étape dans son propre groupe de processus (`setsid`), puis `kill -TERM -PGID` |
| `main.rs:2568` (compilation) | `build.bat` / `build_zig.bat` | `sh build_zig.sh DOSSIER` ou `sh build_zig.sh nogen VER` (section 1) : pas `make`, absent de SteamOS |
| `main.rs:242`, `371-372`, `2651` (exécutable) | `build\tucker.exe` | `build/tucker` (sans `.exe`, séparateur `/`) |
| `main.rs:303-317` (image `.iso`) | `Mount-DiskImage` (PowerShell) | `udisksctl loop-setup -r -f X.iso` puis `udisksctl mount -b /dev/loopN` ; mieux encore : lire l'ISO 9660 sans la monter (indispensable sous Flatpak et pour RecompLauncher) |
| `main.rs:470` (choisir un fichier) | boîte de dialogue WinForms via PowerShell | `zenity --file-selection` ou `kdialog`, ou le portail `xdg-desktop-portal` (une crate comme `rfd` serait une **nouvelle dépendance** : à demander) |
| `reports.rs:138`, `saves.rs:187` (ouvrir un dossier) | `explorer /select,…` | `xdg-open DOSSIER` (pas d'équivalent de `/select`) |
| `main.rs:2645-2658` (lancement du jeu, `play_slot`) | `--cd`, `--exe`, `--hd`, `--root`, `--saves` (`racine/saves`) | mêmes arguments ; `AppRun` range les sauvegardes dans `~/.local/share/DoubleTroubleRecomp/saves` (ou `saves_<ver>`) et le dernier dossier du jeu dans `cd.txt` au même endroit : les reprendre, pour que launcher et AppImage voient les mêmes parties |
| `main.rs:135`, `settings.rs:78`, `reports.rs` (réglages, rapports) | `%APPDATA%\DoubleTroubleRecomp\` | `$XDG_CONFIG_HOME/DoubleTroubleRecomp/`, sinon `~/.config/DoubleTroubleRecomp/` : **exactement** le chemin du jeu (`settings_default_path`, `runtime/menu.c:144`), sinon le jeu et le launcher ne partagent plus `settings.ini` |
| `main.rs:38`, `273` (MSVC) | `vswhere`, `vcvars64.bat` | sans objet : cacher ces lignes |
| `mods.rs:179-198` (Upscayl) | `%LOCALAPPDATA%\Programs\Upscayl\…\upscayl-bin.exe` | `upscayl-bin` dans le `PATH` ou l'AppImage d'Upscayl ; rappel : tâche lourde pour le GPU, jamais lancée sans le joueur |
| `main.rs:1079`, `3286-3317` (mise à jour du launcher) | `DoubleTroubleLauncher.exe`, `.old.exe` | nom sans `.exe` ; sous Linux on peut remplacer un exécutable en cours d'usage, le `.old` n'y est pas nécessaire |
| `build.rs` (icône) | `rc.exe` du SDK Windows | rien à compiler : fichier `.desktop` + `assets/icon/dtr-256.png` (le jeu cherche déjà `dtr-256.png` à côté de l'exécutable) |

**Noms de fichiers.** Sous Linux, ils dépendent de la casse. Une ISO montée ou une installation décompressée
montre souvent `tucker.exe`, en minuscules. Le runtime (`path_nocase`), `dtr-recomp` et `build_zig.sh` le gèrent
déjà. Le launcher (`version.rs`, contrôle du dossier) doit chercher `TUCKER.EXE` sans tenir compte de la casse,
ou appeler `dtr-recomp --version-jeu`.

**Faut-il un launcher sous Linux ?** L'AppImage et `DoubleTroubleRecomp.sh` jouent déjà sans lui. Le launcher
n'y ajouterait que le confort : sauvegardes, mods, pack HD, rapports, réglages. Pour qu'il soit livré, il
faudrait aussi le compiler dans le job `linux` de `release.yml` (egui demande alors des paquets X11/Wayland sur
le runner). C'est à décider.

---

## 4. Steam Deck

- **Valeurs par défaut.** Sur le Deck, le jeu prend `fullscreen=1` et `filter=smooth` tant que `settings.ini`
  ne dit rien d'autre. Il reconnaît la machine à la variable `SteamDeck=1` (posée par Steam), sinon à
  `/sys/devices/virtual/dmi/id/board_vendor` = `Valve`.
  - **Problème.** `settings.rs:50` reprend les défauts de PC : le launcher afficherait « fenêtre, net ».
    Il n'écrit que les clés modifiées (`settings.rs:197`), donc il n'écrase rien tant que le joueur ne
    touche à rien, mais l'affichage serait faux.
  - **À faire.** Même détection dans `GameSettings::default()`.
- **Manette dans le launcher.** egui ne se pilote pas à la manette. En mode jeu (Steam, gamescope), soit le
  launcher apprend la manette, soit on ajoute à Steam `tucker` directement, comme « jeu non-Steam ». Le jeu,
  lui, se joue entièrement à la manette.
- **Clavier.** Pas de clavier virtuel dans le jeu (choix de l'utilisateur). Pour nommer une sauvegarde sur
  le Deck : Steam + X ouvre le clavier de Steam. À dire dans le guide.

---

## 5. Documentation (guides, launcher)

- **GUIDE (5 langues), section « En jeu ».** Ajouter le tableau des commandes de la manette.
  - Source : la section « Steam Deck : plein écran et manette » de PORTABLE.md, en particulier Select
    maintenu = carte d'aide, et les noms des boutons PlayStation et Nintendo.
  - F2 : rappeler que la version française n'a pas de F2 et affiche toujours le texte (question posée par
    un joueur).
- **Prérequis.** Les remplacer par « rien à installer » quand la release livre zig, le traducteur et SDL2.
- **Linux et Steam Deck.** Écrire une section d'installation dans les guides. Points à couvrir :
  - AppImage : la rendre exécutable, puis l'ouvrir ;
  - le dossier `TUCKER` à choisir : l'ISO doit être décompressée (Ark) ou montée ;
  - l'ajout à Steam comme « jeu non-Steam » ;
  - Steam + X pour le clavier.
  Les notes de release en ont déjà un résumé (`.github/release-notes.md`).
- **Linux ARM 64 bits** (ClockworkPi, Raspberry Pi). À ajouter aux guides :
  - prendre le fichier `aarch64` / `arm64` ;
  - système 64 bits obligatoire (`uname -m` = `aarch64`), Raspberry Pi OS Bullseye ou plus récent ;
  - SDL2 et OpenGL manquants : l'AppImage propose de les installer ;
  - xBR un peu lent sur un Pi.
  Le résumé est dans `.github/release-notes-test.md`.

---

## 6. Release (GitHub Actions)

| À livrer | Taille | Licence |
|---|---|---|
| `dtr-recomp` Windows ; Linux x86_64 et aarch64 (statiques, musl) | 2,7 Mo ; 3,0 Mo et 2,8 Mo | MIT ; capstone (embarqué) BSD-3 ; musl MIT |
| zig 0.14.1 allégé (`tools/alleger_zig.sh`) | Windows 273 Mo ; Linux 202 Mo (x86_64) et 192 Mo (aarch64) décompressés | MIT |
| SDL2 2.32.10 Windows (DLL, lib, en-têtes) | 3 Mo | zlib |
| SDL2 en-têtes Linux, un jeu par architecture (pour compiler chez le joueur) | 2,8 Mo, ceux de `libsdl2-dev` | zlib |

Les archives se fabriquent avec `tools/paquet_release.sh` et `tools/paquet_appimage.sh` (PORTABLE.md, section
« Release »). Pour le launcher :
- **Dans l'archive Windows**, tout est déjà là : rien à télécharger ni à installer pour compiler. Le
  launcher ne le sait pas encore : il demande toujours Python et MSVC (section 2).
- **Le chemin du traducteur** devient `bin\dtr-recomp.exe`.
- **Version affichée.** Une archive n'a pas de `.git` : la mise à jour par git (`updates.rs`) n'y marche pas.
  Le fichier `VERSION` donne la version (`git describe`, par ex. `v0.1.0-40-gd3aa5de`), à afficher.
- **L'AppImage n'a pas besoin du launcher** : son `AppRun` demande le CD, compile et lance.

Le workflow `release.yml` fabrique cinq fichiers. Le dernier run (commit `a143039`, lancé à la main sur
`portable`) a été essayé sur le PC : traducteurs statiques, C identique pour les 5 versions, AppImage qui
marchent de bout en bout (l'aarch64 sous qemu, en OpenGL ES).
- `DoubleTroubleRecomp-<tag>.zip` (Windows, 97 Mo avec le launcher) : il garde son nom, que citent les
  notes de release. La feuille de route prévoyait `…-Windows-x64.zip`.
- `DoubleTroubleRecomp-<tag>-Linux-x64.tar.xz` : 54 Mo.
- `DoubleTroubleRecomp-<tag>-x86_64.AppImage` : 55 Mo.
- `DoubleTroubleRecomp-<tag>-Linux-arm64.tar.xz` : 49 Mo.
- `DoubleTroubleRecomp-<tag>-aarch64.AppImage` : 52 Mo.

`release.yml` n'est que sur `portable` : un tag posé sur `main` utiliserait encore l'ancien workflow (zip sans
zig ni traducteur) tant que `portable` n'y est pas fusionnée.

Aucune ne contient de fichier du jeu : le C est généré chez le joueur.

---

## 7. Linux ARM (aarch64) : ClockworkPi, Raspberry Pi

Chantier terminé : il ne reste que la pré-release `v0.2.0-test.2`, qui attend l'accord de l'utilisateur
(suivi : [SUIVI_ARM.md](SUIVI_ARM.md)). Le jeu marche sur le ClockworkPi de l'utilisateur (Raspberry Pi Compute
Module 5). Ce que le chantier change pour le launcher :

- **Systèmes pris en charge** (décision de l'utilisateur). 64 bits seulement : Windows x64, Linux x86_64
  (Steam Deck compris) et Linux aarch64. Pas de version 32 bits.
  - **Côté joueur, sous Linux.** SDL 2.0.14 ou plus récente, et OpenGL 3.3 ou OpenGL ES 3.0. Le jeu compilé
    ne demande que glibc 2.17, et le traducteur est statique.
  - **Distributions.** Debian 11 et Raspberry Pi OS Bullseye sont visés, mais pas encore essayés.

- **Rendu.** Le jeu passe seul en OpenGL ES 3.0 quand OpenGL 3.3 manque (GPU ARM). Il n'y a **aucune nouvelle
  clé** dans `settings.ini`. `DTR_GLES=1` force GLES : c'est une variable d'environnement d'essai, que le
  launcher n'a pas à proposer.
- **Prérequis affichés.** Sous Linux ARM, il faut écrire « OpenGL 3.3 ou OpenGL ES 3.0 », et non plus
  « OpenGL 3.3 ».
- **Fichiers de release.** Deux de plus, fabriqués sur une machine ARM de GitHub (`ubuntu-24.04-arm`) :
  - `DoubleTroubleRecomp-<tag>-Linux-arm64.tar.xz` : même contenu que `Linux-x64`, avec zig, `bin/dtr-recomp`
    et les en-têtes SDL2 en aarch64 ;
  - `DoubleTroubleRecomp-<tag>-aarch64.AppImage`.

  Les fichiers x86 gardent leur nom. Un launcher Linux qui télécharge une release doit choisir selon
  `uname -m` : `x86_64` donne `Linux-x64` / `x86_64.AppImage`, `aarch64` donne `Linux-arm64` / `aarch64.AppImage`.
- **Traducteur Linux.** `bin/dtr-recomp` est un binaire statique (musl), en x86_64 comme en aarch64 : il
  tourne sans rien demander au système. Un launcher Linux qui le compilerait lui-même devrait faire de même
  (voir `release.yml`), pour garder la compatibilité avec Debian 11.
- **Compilation.** `build_zig.sh` choisit seul la cible selon `uname -m`. Le launcher n'a rien à passer, mais il
  doit refuser un système ARM 32 bits (`armv7l`), comme le script, avec le même message.
- **Contrôles avant de compiler.** `AppRun` les fait déjà, et un launcher Linux devrait faire les mêmes. Le
  détail est dans PORTABLE.md, section AppImage, point 6.
  - système 64 bits (`getconf LONG_BIT`) ;
  - paquet de la bonne architecture ;
  - `libSDL2-2.0.so.0` et `libGL.so.1` présents, sinon proposer de les installer : commande selon la
    distribution, **toujours après confirmation**, avec `pkexec`.
- **Erreur de démarrage du jeu.** Si le jeu écrit `fenêtre d'erreur impossible` sur sa sortie d'erreur, c'est
  qu'il n'a pas pu afficher sa fenêtre d'erreur : le launcher doit montrer les lignes qui précèdent. C'est le
  cas sans OpenGL 3.3 ni GLES 3.0. Le message existe dans les 5 langues (`TXT_NO_GL`, `runtime/texts.h`).
- **Filtres sur un Pi.** Mesures de l'utilisateur sur un Raspberry Pi Compute Module 5 (ClockworkPi, OpenGL ES
  3.1, V3D 7.1) : Net, Lissé et CRT sont fluides, et **xBR marche mais un peu lentement**. Les réglages par
  défaut ne changent pas.
  - **Idée pour le launcher.** Sur Linux ARM, signaler à côté de xBR qu'il est lourd pour un Pi, sans
    l'interdire.
  - **Pack HD.** Pas encore essayé sur Pi : l'utilisateur le fera avec le launcher.
- **Temps de compilation sur un Pi.** 51 s la première fois sur un CM5 (traduction + zig), 76 s sous qemu sur
  PC. Le message « environ une minute la première fois » reste juste.

---

## 8. Plus tard : RecompLauncher

Compatibilité avec [RecompLauncher](https://github.com/elripalda/RecompLauncher), **sur une branche à part**
(demande de l'utilisateur). La liste est dans [ROADMAP.md](ROADMAP.md), section 8 :
- `RECOMPLAUNCHER_DATA` ;
- ISO lue sans montage ;
- `recomplauncher.json` ;
- mode Big Picture ;
- pas de mise à jour automatique.

La compilation autonome ci-dessus en est le prérequis.
