**🇫🇷 Français** · 🇺🇸 English below

> ⚠️ **Version de test** (branche `portable`) : compiler le jeu sans rien installer, Linux, **Steam Deck** et
> Linux **ARM 64 bits** (ClockworkPi, Raspberry Pi).
> Pour jouer normalement sous Windows, prenez plutôt la dernière version stable, pas celle-ci.

Recompilation statique de *Bud Tucker in Double Trouble* (DOS, 1996). **Le jeu original est nécessaire** :
rien du jeu n'est dans ces fichiers. Le jeu est traduit et compilé chez vous, à partir de vos fichiers, en
une minute environ, la première fois seulement. Tout est fourni (compilateur zig, SDL2, traducteur).

### Quel fichier ?

| Machine | Fichier |
|---|---|
| Steam Deck, Linux | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-x86_64.AppImage** |
| Linux (en dossier) | DoubleTroubleRecomp-TAG_DE_LA_VERSION-Linux-x64.tar.xz |
| Linux ARM 64 bits : ClockworkPi, Raspberry Pi (système 64 bits) | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-aarch64.AppImage** |
| Linux ARM 64 bits (en dossier) | DoubleTroubleRecomp-TAG_DE_LA_VERSION-Linux-arm64.tar.xz |
| Windows | DoubleTroubleRecomp-TAG_DE_LA_VERSION.zip |

### 1. Préparer le jeu : le dossier `TUCKER`

Il faut le **dossier `TUCKER`**, celui qui contient `TUCKER.EXE`. On peut aussi donner le dossier qui le
contient.
- **Version française (image `.iso`).** Décompressez l'ISO (clic droit → Extraire, ou 7-Zip, ou Ark sur le
  Deck), ou ouvrez-la dans un lecteur virtuel (double-clic).
- **Versions anglaise, allemande, espagnole.** Décompressez l'archive d'installation.
- **Version polonaise (image `.iso`).** Comme la française.

### 2a. Steam Deck

1. Passez en **mode Bureau**, puis copiez l'AppImage et le dossier `TUCKER` sur le Deck.
2. Clic droit sur l'AppImage → Propriétés → Droits → cochez **« Est exécutable »**.
3. Double-cliquez sur l'AppImage et choisissez le dossier `TUCKER`. La première fois, le jeu se compile
   (environ 1 min), puis il démarre.
4. Pour le mode Jeu : clic droit sur l'AppImage → **« Ajouter à Steam »**. Le jeu est alors dans la
   bibliothèque, onglet « Non-Steam ». Ouvrez-le d'abord une fois en mode Bureau : c'est là qu'on choisit le
   dossier et que le jeu se compile.

Sur le Deck, le jeu démarre en plein écran avec le filtre « lissé ». Les commandes :

| Bouton | Action |
|---|---|
| Stick gauche, pavé tactile | curseur (stick droit ou croix : curseur lent) |
| A / B | clic gauche / clic droit (verbe suivant) |
| Y maintenu | roulette des verbes (viser, puis relâcher) |
| X maintenu | montrer les zones cliquables |
| L1 / R1 | curseur sur les cases de l'inventaire |
| Start (☰) | menu F12 : sauvegardes, réglages |
| Select (⧉) | Échap ; **maintenu : carte d'aide des boutons** |

Pour nommer une sauvegarde : Steam + X ouvre le clavier.

### 2b. Linux

- **AppImage.** Rendez-la exécutable (`chmod +x`), puis ouvrez-la. Elle demande le dossier `TUCKER`. Sans
  fenêtre de choix (ni zenity, ni kdialog), passez-le en argument :
  `./DoubleTroubleRecomp-…-x86_64.AppImage --cd /chemin/TUCKER`.
- **Archive.** `tar -xJf DoubleTroubleRecomp-…-Linux-x64.tar.xz`, puis `./DoubleTroubleRecomp/DoubleTroubleRecomp.sh`.
- **Prérequis.** Il faut SDL2 et OpenGL, déjà présents sur presque tous les bureaux. S'ils manquent, l'AppImage
  propose de les installer (avec votre accord et le mot de passe administrateur), ou donne la commande.
- **Fichiers.** Le jeu compilé et les sauvegardes vont dans `~/.local/share/DoubleTroubleRecomp`, les réglages
  dans `~/.config/DoubleTroubleRecomp`. `--recompiler` force une nouvelle compilation.
- **ARM 64 bits** (ClockworkPi, Raspberry Pi). Prenez les fichiers `aarch64` / `arm64` ; `uname -m` doit
  afficher `aarch64` (un système 32 bits ne convient pas). Il faut un système récent : Raspberry Pi OS Bookworm
  (Debian 12) ou plus. Le jeu utilise OpenGL ES 3.0 quand OpenGL 3.3 manque.
  La compilation prend plus de temps que sur un PC. Si le jeu est lent, essayez les filtres « Net » ou « Lissé »
  (F12) et coupez le pack HD.

### 2c. Windows

Décompressez le zip (évitez OneDrive), puis double-cliquez sur **`DoubleTroubleRecomp.bat`**. Choisissez le
dossier `TUCKER` : le jeu se compile (environ 1 min la première fois), puis démarre. Les fois suivantes, il
démarre directement. Rien à installer : ni Python ni Build Tools.

Le launcher (`DoubleTroubleLauncher.exe`) est aussi dans le zip. Dans cette version de test, il demande
encore Python et les Build Tools.

### Un problème ?

Notez la machine, la version du jeu et ce qui s'est passé. Joignez si possible :
- le journal de compilation : `compilation.log` sous Linux, `build\compilation_<version>.log` sous Windows ;
- le rapport de bug du jeu (F12 → Signaler un bug).

---

### 🇺🇸 English

> ⚠️ **Test version** (`portable` branch): build the game with nothing to install, Linux, **Steam Deck** and
> **64-bit ARM** Linux (ClockworkPi, Raspberry Pi).
> To play normally on Windows, take the latest stable version instead.

Static recompilation of *Bud Tucker in Double Trouble* (DOS, 1996). **The original game is required**:
nothing from the game is in these files. The game is translated and built on your machine from your files,
in about a minute, the first time only. Everything is included (zig compiler, SDL2, translator).

**Which file?**

| Machine | File |
|---|---|
| Steam Deck, Linux | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-x86_64.AppImage** |
| Linux (as a folder) | DoubleTroubleRecomp-TAG_DE_LA_VERSION-Linux-x64.tar.xz |
| 64-bit ARM Linux: ClockworkPi, Raspberry Pi (64-bit system) | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-aarch64.AppImage** |
| 64-bit ARM Linux (as a folder) | DoubleTroubleRecomp-TAG_DE_LA_VERSION-Linux-arm64.tar.xz |
| Windows | DoubleTroubleRecomp-TAG_DE_LA_VERSION.zip |

**1. Prepare the game: the `TUCKER` folder**

You need the **`TUCKER` folder**, the one containing `TUCKER.EXE`. You can also give the folder that
contains it.
- **French version (`.iso` image).** Extract the ISO (right click → Extract, 7-Zip, or Ark on the Deck), or
  open it in a virtual drive (double click).
- **English, German, Spanish versions.** Extract the installer archive.
- **Polish version (`.iso` image).** Same as the French one.

**2a. Steam Deck**

1. Switch to **Desktop Mode**, then copy the AppImage and the `TUCKER` folder to the Deck.
2. Right click the AppImage → Properties → Permissions → tick **"Is executable"**.
3. Double click the AppImage and choose the `TUCKER` folder. The first time, the game builds (about 1 min),
   then it starts.
4. For Game Mode: right click the AppImage → **"Add to Steam"**. The game is then in your library, under
   "Non-Steam". Open it once in Desktop Mode first: that is where you choose the folder and the game builds.

On the Deck, the game starts in fullscreen with the "smooth" filter. Controls:

| Button | Action |
|---|---|
| Left stick, trackpad | cursor (right stick or d-pad: slow cursor) |
| A / B | left click / right click (next verb) |
| Hold Y | verb wheel (aim, then release) |
| Hold X | show clickable areas |
| L1 / R1 | cursor on the inventory slots |
| Start (☰) | F12 menu: saves, settings |
| Select (⧉) | Escape; **hold: button help card** |

To name a save: Steam + X opens the keyboard.

**2b. Linux**

- **AppImage.** Make it executable (`chmod +x`), then open it. It asks for the `TUCKER` folder. Without a
  folder picker (neither zenity nor kdialog), pass it as an argument:
  `./DoubleTroubleRecomp-…-x86_64.AppImage --cd /path/TUCKER`.
- **Archive.** `tar -xJf DoubleTroubleRecomp-…-Linux-x64.tar.xz`, then `./DoubleTroubleRecomp/DoubleTroubleRecomp.sh`.
- **Requirements.** You need SDL2 and OpenGL, already present on almost every desktop. If they are missing, the
  AppImage offers to install them (with your consent and the administrator password), or gives the command.
- **Files.** The built game and the saves go to `~/.local/share/DoubleTroubleRecomp`, the settings to
  `~/.config/DoubleTroubleRecomp`. `--recompiler` forces a new build.
- **64-bit ARM** (ClockworkPi, Raspberry Pi). Take the `aarch64` / `arm64` files; `uname -m` must print
  `aarch64` (a 32-bit system won't do). You need a recent system: Raspberry Pi OS Bookworm (Debian 12) or later. The game uses OpenGL ES 3.0 when OpenGL 3.3 is missing. Building takes
  longer than on a PC. If the game is slow, try the "Sharp" or "Smooth" filters (F12) and turn off the HD pack.

**2c. Windows**

Extract the zip (avoid OneDrive), then double click **`DoubleTroubleRecomp.bat`**. Choose the `TUCKER`
folder: the game builds (about 1 min the first time), then starts. Next times, it starts right away. Nothing
to install: no Python, no Build Tools.

The launcher (`DoubleTroubleLauncher.exe`) is also in the zip. In this test version, it still asks for
Python and the Build Tools.

**Something wrong?**

Write down the machine, the game version and what happened. If you can, attach:
- the build log: `compilation.log` on Linux, `build\compilation_<version>.log` on Windows;
- the game's bug report (F12 → Report a bug).
