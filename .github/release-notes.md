**🇫🇷 Français** · 🇺🇸 English below

Recompilation statique de *Bud Tucker in Double Trouble* (DOS, 1996) en C natif : le jeu tourne sur une
machine actuelle, en grand écran, avec décors HD et mods. **Le jeu original est nécessaire** : rien du jeu
n'est dans ces fichiers. Le jeu est traduit et compilé chez vous, à partir de votre copie, en une minute
environ, la première fois seulement.

**Nouveau dans TAG_DE_LA_VERSION : rien à installer, et Linux, Steam Deck, Raspberry Pi.** Le compilateur
(zig), le traducteur et SDL2 sont fournis, le launcher est dedans, sous Windows comme sous Linux.

### Quel fichier ?

| Machine | Fichier |
|---|---|
| Windows 64 bits | **DoubleTroubleRecomp-TAG_DE_LA_VERSION.zip** |
| Linux PC 64 bits, Steam Deck | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-x86_64.AppImage** (ou `…-Linux-x64.tar.xz`, en dossier) |
| Linux ARM 64 bits : Raspberry Pi, ClockworkPi | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-aarch64.AppImage** (ou `…-Linux-arm64.tar.xz`) |

Systèmes 64 bits seulement. Sous Linux, `uname -m` affiche `x86_64` ou `aarch64`.

**Le jeu** : le dossier `TUCKER` du CD (celui qui contient `TUCKER.EXE`). Une image `.iso` se décompresse (le
plus simple) ou se monte ; une archive `.zip`, `.rar` ou `.7z` se décompresse d'abord. La version française
du CD est la référence ; les versions anglaise, allemande, espagnole et polonaise sont reconnues, en test.

### Lancer

- **Windows** : décompressez le zip (ailleurs que dans OneDrive), ouvrez **DoubleTroubleLauncher.exe**,
  choisissez le dossier `TUCKER`, **Générer et compiler** (environ 1 min la première fois), puis **JOUER**.
  Sans launcher : **DoubleTroubleRecomp.bat**.
- **Linux, Steam Deck (mode Bureau), Raspberry Pi** : rendez l'AppImage exécutable (clic droit → Propriétés,
  ou `chmod +x`), ouvrez-la : le launcher s'ouvre, puis mêmes étapes. Sans launcher : `--sans-launcher`.
  S'il manque SDL2 ou OpenGL, l'installation est proposée, toujours avec votre accord.
- **Steam Deck en mode Jeu** : clic droit sur l'AppImage → « Ajouter à Steam », après un premier lancement
  en mode Bureau. Mettez `--sans-launcher` dans les options de lancement pour aller directement au jeu, qui
  se joue entièrement à la manette.

Guide complet :
[docs/GUIDE.md](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/GUIDE.md) ; textures HD sur
chaque machine : [docs/TEXTURES.md](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/TEXTURES.md).

### Nouveautés depuis la version précédente (v0.1.0)

**Rien à installer**
- Traducteur x86 → C réécrit en Rust (`dtr-recomp`) : plus besoin de Python ni de capstone. Il produit le
  même C, octet pour octet, pour les 5 versions du jeu.
- Compilation par **zig**, fourni : plus besoin de Visual Studio Build Tools. Images et son identiques à la
  compilation MSVC (191 images et sons d'essai).
- Launcher et traducteur Windows sans dépendance au runtime Visual C++ (`VCRUNTIME140.dll`).
- Le launcher vérifie zig, le traducteur et SDL2 ; MSVC, Python et capstone ne sont plus qu'une option pour
  les développeurs.

**Linux, Steam Deck, ARM**
- Le jeu compile et tourne sous **Linux x86_64** et **Linux ARM 64 bits** (AppImage et archive `.tar.xz`).
- **Launcher sous Linux** : le même que sous Windows, ouvert par l'AppImage (dossier du jeu, compilation,
  sauvegardes, mods, pack HD, rapports de bug). Pas encore de musique sous Linux.
- Compatibilité large : launcher et jeu demandent au plus la glibc 2.28 (Debian 10 et plus récents),
  traducteur statique. SDL2 et OpenGL, s'ils manquent, sont proposés à l'installation avec votre accord.
- **Rendu OpenGL ES 3.0** choisi tout seul quand OpenGL 3.3 manque (Raspberry Pi) ; fenêtre d'erreur claire
  si ni l'un ni l'autre n'est là.
- **Steam Deck** : plein écran 1280 × 800 et filtre « lissé » par défaut.
- **Manette** (Xbox, PlayStation, Nintendo, Deck) : curseur, clics, **roulette des verbes** (Y), inventaire
  (LB / RB), menu F12 (Start), zones cliquables (X), **carte d'aide des boutons** (Select maintenu), noms des
  boutons selon la manette.
- Fichiers du jeu trouvés à la casse près (ISO montée sous Linux, en minuscules).

**Confort**
- **Version visible** : dans la barre de titre du launcher, le titre de la fenêtre du jeu, et à côté de
  « Jeu compilé ».
- Messages hors launcher (`DoubleTroubleRecomp.bat`, AppImage) en **5 langues**, selon la langue du système ;
  `--langue en` la force.
- Jouer sous Windows **sans launcher** : `DoubleTroubleRecomp.bat` demande le dossier, compile et lance.
- Rapport de plantage aussi sous Linux.
- Le pack HD (création, export des images) marche depuis le launcher Linux ; sans Python, ses boutons sont
  grisés avec une explication. Un pack déjà fait ne demande ni Python ni Upscayl.

**Pas encore sûr** (essayé sur peu de machines, vos retours sont les bienvenus)
- Le **launcher Linux** : essayé dans WSL (Ubuntu 24.04), pas encore sur un vrai bureau (fenêtres zenity
  ou kdialog), ni sur ARM.
- Le **Steam Deck** : réglages et manette vérifiés sur PC, pas encore sur un vrai Deck.
- Le **Raspberry Pi** : jeu essayé sur un ClockworkPi (Compute Module 5) ; xBR y est un peu lent ; pack HD
  pas encore essayé.
- Les **sprites HD** (personnages et objets) restent expérimentaux : jouez avec le pack HD en décochant
  « Personnages et objets ».

Un bug ? En jeu, **F12 → Signaler un bug**, puis le bouton **Signaler** du launcher. Pas de mise à jour
automatique depuis une archive : le launcher affiche sa version et un lien vers cette page.

---

### 🇺🇸 English

Static recompilation of *Bud Tucker in Double Trouble* (DOS, 1996) to native C: the game runs on a modern
machine, on big screens, with HD backgrounds and mods. **The original game is required**: nothing from the
game is in these files. The game is translated and built on your machine, from your copy, in about a
minute, the first time only.

**New in TAG_DE_LA_VERSION: nothing to install, and Linux, Steam Deck, Raspberry Pi.** The compiler (zig),
the translator and SDL2 are included, and so is the launcher, on Windows and on Linux.

**Which file?**

| Machine | File |
|---|---|
| 64-bit Windows | **DoubleTroubleRecomp-TAG_DE_LA_VERSION.zip** |
| 64-bit Linux PC, Steam Deck | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-x86_64.AppImage** (or `…-Linux-x64.tar.xz`, as a folder) |
| 64-bit ARM Linux: Raspberry Pi, ClockworkPi | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-aarch64.AppImage** (or `…-Linux-arm64.tar.xz`) |

64-bit systems only. On Linux, `uname -m` prints `x86_64` or `aarch64`.

**The game**: the CD's `TUCKER` folder (the one containing `TUCKER.EXE`). An `.iso` image is extracted (the
simplest) or mounted; extract a `.zip`, `.rar` or `.7z` archive first. The French CD is the reference; the
English, German, Spanish and Polish versions are recognized, in testing.

**How to start**

- **Windows**: extract the zip (outside OneDrive), open **DoubleTroubleLauncher.exe**, choose the `TUCKER`
  folder, **Generate and build** (about 1 min the first time), then **PLAY**. Without the launcher:
  **DoubleTroubleRecomp.bat**.
- **Linux, Steam Deck (Desktop Mode), Raspberry Pi**: make the AppImage executable (right click →
  Properties, or `chmod +x`), open it: the launcher opens, then the same steps. Without the launcher:
  `--sans-launcher`. If SDL2 or OpenGL is missing, installing it is offered, always with your consent.
- **Steam Deck in Game Mode**: right click the AppImage → "Add to Steam", after a first run in Desktop Mode.
  Put `--sans-launcher` in the launch options to go straight to the game, which is fully playable with the
  controller.

Full guide: [docs/GUIDE.en.md](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/GUIDE.en.md);
HD textures on each machine:
[docs/TEXTURES.en.md](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/TEXTURES.en.md).

**What's new since the previous version (v0.1.0)**

*Nothing to install*
- x86 → C translator rewritten in Rust (`dtr-recomp`): no more Python or capstone. It produces the same C,
  byte for byte, for the 5 game versions.
- Built with the bundled **zig**: no more Visual Studio Build Tools. Images and sound identical to the MSVC
  build (191 test images and sounds).
- Windows launcher and translator no longer depend on the Visual C++ runtime (`VCRUNTIME140.dll`).
- The launcher checks zig, the translator and SDL2; MSVC, Python and capstone are now only a developer option.

*Linux, Steam Deck, ARM*
- The game builds and runs on **x86_64 Linux** and **64-bit ARM Linux** (AppImage and `.tar.xz` archive).
- **Launcher on Linux**: the same as on Windows, opened by the AppImage (game folder, build, saves, mods,
  HD pack, bug reports). No music on Linux yet.
- Wide compatibility: launcher and game need at most glibc 2.28 (Debian 10 and newer), static translator.
  SDL2 and OpenGL, if missing, are offered for installation with your consent.
- **OpenGL ES 3.0 rendering** picked automatically when OpenGL 3.3 is missing (Raspberry Pi); a clear error
  window if neither is there.
- **Steam Deck**: 1280 × 800 full screen and "smooth" filter by default.
- **Controller** (Xbox, PlayStation, Nintendo, Deck): cursor, clicks, **verb wheel** (Y), inventory
  (LB / RB), F12 menu (Start), clickable areas (X), **button help card** (hold Select), button names
  matching the controller.
- Game files found regardless of case (ISO mounted on Linux, in lowercase).

*Comfort*
- **Visible version**: in the launcher's title bar, the game window's title, and next to "Game built".
- Messages outside the launcher (`DoubleTroubleRecomp.bat`, AppImage) in **5 languages**, following the
  system language; `--langue en` forces it.
- Play on Windows **without the launcher**: `DoubleTroubleRecomp.bat` asks for the folder, builds, starts.
- Crash reports on Linux too.
- The HD pack (creation, image export) works from the Linux launcher; without Python, its buttons are
  greyed out with an explanation. A ready-made pack needs neither Python nor Upscayl.

*Not sure yet* (tried on few machines, feedback welcome)
- The **Linux launcher**: tried in WSL (Ubuntu 24.04), not yet on a real desktop (zenity or kdialog
  windows), nor on ARM.
- The **Steam Deck**: settings and controller checked on a PC, not yet on a real Deck.
- The **Raspberry Pi**: game tried on a ClockworkPi (Compute Module 5); xBR is a bit slow there; HD pack not
  tried yet.
- **HD sprites** (characters and objects) are still experimental: play with the HD pack and untick
  "Characters and objects".

Found a bug? In game, **F12 → Report a bug**, then the launcher's **Report** button. No automatic update from
an archive: the launcher shows its version and a link to this page.
