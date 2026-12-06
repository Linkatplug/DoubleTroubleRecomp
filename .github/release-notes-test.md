**🇫🇷 Français** · 🇺🇸 English below

> ⚠️ **Version de test** (branche `portable`). Nouveautés : compiler le jeu sans rien installer, Linux,
> **Steam Deck** et Linux **ARM 64 bits** (ClockworkPi, Raspberry Pi). Certaines machines n'ont pas encore été
> essayées pour de vrai : chaque section dit ce qui marche et ce qui n'est pas encore sûr.
> Pour jouer sans essuyer les plâtres, la dernière version stable reste la valeur sûre.

Recompilation statique de *Bud Tucker in Double Trouble* (DOS, 1996). **Le jeu original est nécessaire** :
rien du jeu n'est dans ces fichiers. Le jeu est traduit et compilé chez vous, à partir de vos fichiers, en
une minute environ, la première fois seulement. Tout est fourni (compilateur zig, SDL2, traducteur).
Versions du jeu reconnues : française, anglaise, allemande, espagnole, polonaise.

### Quel fichier ?

| Machine | Fichier |
|---|---|
| Windows 64 bits | **DoubleTroubleRecomp-TAG_DE_LA_VERSION.zip** |
| Linux PC 64 bits, Steam Deck | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-x86_64.AppImage** (ou `…-Linux-x64.tar.xz`, en dossier) |
| Linux ARM 64 bits : ClockworkPi, Raspberry Pi | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-aarch64.AppImage** (ou `…-Linux-arm64.tar.xz`, en dossier) |

Seuls les systèmes **64 bits** sont pris en charge. Sous Linux, `uname -m` doit afficher `x86_64` ou `aarch64`.

### Préparer le jeu : le dossier `TUCKER`

Le jeu se donne par un **dossier**, pas par le fichier `.iso` : le **dossier `TUCKER`**, celui qui contient
`TUCKER.EXE` (on peut aussi donner le dossier qui le contient).
- **Versions française et polonaise (image `.iso`).** Il faut d'abord ouvrir l'image, de l'une de ces deux
  façons :
  - **la décompresser** (clic droit → Extraire, 7-Zip, Ark) : **c'est le plus simple**, le dossier reste en
    place ;
  - ou la monter (double-clic). Mais le jeu lit ses fichiers dans ce dossier à chaque partie : l'image devra
    être **montée à nouveau avant chaque lancement**, sinon le jeu redemande le dossier.
- **Versions anglaise, allemande, espagnole.** Décompressez l'archive d'installation.

---

### Windows

**Lancer.**
1. Décompressez le zip ailleurs que dans OneDrive (par exemple `C:\Jeux`).
2. Double-cliquez sur **`DoubleTroubleLauncher.exe`** (le launcher). Choisissez le dossier `TUCKER`
   (bouton **Dossier…**), puis cliquez sur **Générer et compiler**.
3. La première fois, la compilation prend environ 1 min ; ensuite, cliquez sur **Jouer**. Les fois suivantes,
   **Jouer** suffit.

Rien à installer : ni Python, ni Build Tools. Le launcher compile avec le compilateur fourni (zig).
Sans launcher, **`DoubleTroubleRecomp.bat`** fait la même chose : il demande le dossier, compile, puis lance.
Ses messages suivent la langue du système (français, anglais, allemand, espagnol, polonais) ; `--langue en`
la force. Pareil pour l'AppImage sous Linux.

**Ce qui marche** (essayé) :
- le launcher **sans Python ni Build Tools** : versions française, anglaise et allemande, compilées puis
  lancées ;
- `DoubleTroubleRecomp.bat` : les mêmes versions, avec le passage de l'une à l'autre ;
- images et son identiques à ceux de la version compilée avec Visual Studio.

**Pas encore sûr :**
- **Créer ou exporter un pack HD** (carte « Mods et décors HD ») demande encore Python : sans lui, ces boutons
  sont grisés. Un pack déjà fait s'utilise sans Python.
- Le launcher installé depuis le zip ne se met pas à jour tout seul : il affiche sa version et un lien vers les
  versions publiées.
- La fenêtre de choix du dossier n'a été essayée que sur un seul PC.
- Pas encore essayé sur un PC sans aucun outil de développement, ni avec les versions espagnole et polonaise.

---

### Linux PC (64 bits)

**Lancer.**
1. **AppImage.** Rendez-la exécutable (clic droit → Propriétés → « Est exécutable », ou `chmod +x`), puis
   ouvrez-la et choisissez le dossier `TUCKER`. La première fois, le jeu se compile (environ 1 min).
   - **Sans fenêtre de choix** (ni zenity, ni kdialog) : donnez le dossier en argument,
     `./DoubleTroubleRecomp-…-x86_64.AppImage --cd /chemin/TUCKER`.
2. **Archive** (au lieu de l'AppImage) : `tar -xJf DoubleTroubleRecomp-…-Linux-x64.tar.xz`, puis
   `./DoubleTroubleRecomp/DoubleTroubleRecomp.sh`.

Il faut SDL2 et OpenGL, déjà présents sur presque tous les bureaux. S'ils manquent, l'AppImage propose de les
installer (avec votre accord et le mot de passe administrateur), ou donne la commande. Le jeu compilé et les
sauvegardes vont dans `~/.local/share/DoubleTroubleRecomp`, les réglages dans `~/.config/DoubleTroubleRecomp`.
`--recompiler` force une nouvelle compilation.

**Ce qui marche** (essayé sous Ubuntu 24.04, dans WSL) : traduction, compilation (environ 6 s sur un PC
récent), jeu, et les 5 versions du jeu traduites.

**Pas encore sûr :**
- pas encore essayé sur un vrai bureau (fenêtres zenity ou kdialog, double-clic sur l'AppImage) ;
- la proposition d'installer SDL2 ou OpenGL n'a été essayée qu'en simulation ;
- les distributions anciennes (Debian 11, Ubuntu 20.04) sont visées, mais pas encore essayées.

---

### Steam Deck

**Lancer.**
1. Passez en **mode Bureau**, puis copiez l'AppImage `x86_64` et le dossier `TUCKER` sur le Deck.
2. Clic droit sur l'AppImage → Propriétés → Droits → cochez **« Est exécutable »**.
3. Double-cliquez sur l'AppImage et choisissez le dossier `TUCKER`. Le jeu se compile (environ 1 min), puis
   démarre.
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

**Ce qui marche** : plein écran, filtre et commandes de la manette, essayés sur PC avec une manette virtuelle.

**Pas encore sûr : rien n'a encore été essayé sur un vrai Steam Deck.** Ni l'AppImage en mode Bureau, ni le
mode Jeu, ni les commandes du Deck. Vos retours sont les bienvenus.

---

### Linux ARM 64 bits : ClockworkPi, Raspberry Pi

**Lancer.** Comme sur un PC Linux, avec les fichiers `aarch64` / `arm64` :
1. Rendez l'AppImage `aarch64` exécutable (`chmod +x`), puis ouvrez-la et choisissez le dossier `TUCKER`.
2. Il faut un **système 64 bits** (`uname -m` affiche `aarch64`) : Raspberry Pi OS 64 bits, Bullseye ou plus
   récent. Sur un système 32 bits, l'AppImage le dit et conseille la version 64 bits.

Le jeu utilise OpenGL ES 3.0 quand OpenGL 3.3 manque, ce qui est le cas des Raspberry Pi.

**Ce qui marche** (essayé sur un ClockworkPi, Raspberry Pi Compute Module 5, Raspberry Pi OS Bookworm) :
- compilation en 51 s la première fois ;
- rendu OpenGL ES 3.1 ;
- filtres « Net », « Lissé » et « CRT » fluides.

**Pas encore sûr :**
- le filtre **xBR** marche mais est un peu lent sur un Pi ;
- le **pack HD** n'a pas encore été essayé sur un Pi ;
- les autres modèles (Raspberry Pi 4, Pi 5) et Raspberry Pi OS Bullseye n'ont pas encore été essayés ;
- les fichiers de cette page ont été essayés en émulation ; sur le ClockworkPi, c'est une version équivalente,
  fabriquée sur PC, qui a été essayée.

---

### Un problème ?

Notez la machine, la version du jeu et ce qui s'est passé. Joignez si possible :
- le journal de compilation : `compilation.log` sous Linux (dans `~/.local/share/DoubleTroubleRecomp`),
  `build\compilation_<version>.log` sous Windows ;
- sous Linux, les messages du jeu : `jeu.log`, au même endroit (s'il existe) ;
- le rapport de bug du jeu (F12 → Signaler un bug).

---

### 🇺🇸 English

> ⚠️ **Test version** (`portable` branch). New: build the game with nothing to install, Linux, **Steam Deck**
> and **64-bit ARM** Linux (ClockworkPi, Raspberry Pi). Some machines have not been tried for real yet: each
> section says what works and what is not sure yet.
> To play without the rough edges, the latest stable version remains the safe choice.

Static recompilation of *Bud Tucker in Double Trouble* (DOS, 1996). **The original game is required**:
nothing from the game is in these files. The game is translated and built on your machine from your files,
in about a minute, the first time only. Everything is included (zig compiler, SDL2, translator).
Supported game versions: French, English, German, Spanish, Polish.

**Which file?**

| Machine | File |
|---|---|
| 64-bit Windows | **DoubleTroubleRecomp-TAG_DE_LA_VERSION.zip** |
| 64-bit Linux PC, Steam Deck | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-x86_64.AppImage** (or `…-Linux-x64.tar.xz`, as a folder) |
| 64-bit ARM Linux: ClockworkPi, Raspberry Pi | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-aarch64.AppImage** (or `…-Linux-arm64.tar.xz`, as a folder) |

Only **64-bit** systems are supported. On Linux, `uname -m` must print `x86_64` or `aarch64`.

**Prepare the game: the `TUCKER` folder**

The game takes a **folder**, not the `.iso` file: the **`TUCKER` folder**, the one containing `TUCKER.EXE`
(you can also give the folder that contains it).
- **French and Polish versions (`.iso` image).** First open the image, in one of two ways:
  - **extract it** (right click → Extract, 7-Zip, Ark): **this is the simplest**, the folder stays there;
  - or mount it (double click). But the game reads its files from that folder every time you play: the image
    will have to be **mounted again before each launch**, otherwise the game asks for the folder again.
- **English, German, Spanish versions.** Extract the installer archive.

**Windows**

*How to start.*
1. Extract the zip outside OneDrive (for example `C:\Games`).
2. Double click **`DoubleTroubleLauncher.exe`** (the launcher). Choose the `TUCKER` folder (**Folder…**
   button), then click **Generate and build**.
3. The first time, building takes about 1 min; then click **Play**. Next times, **Play** is enough.

Nothing to install: no Python, no Build Tools. The launcher builds with the bundled compiler (zig).
Without the launcher, **`DoubleTroubleRecomp.bat`** does the same: it asks for the folder, builds, then starts.
Its messages follow the system language (French, English, German, Spanish, Polish); `--langue en` forces it.
Same for the AppImage on Linux.

*What works* (tried):
- the launcher **without Python or Build Tools**: French, English and German versions, built then started;
- `DoubleTroubleRecomp.bat`: the same versions, including switching from one to another;
- images and sound identical to the build made with Visual Studio.

*Not sure yet:*
- **Creating or exporting an HD pack** ("Mods & HD backgrounds" card) still needs Python: without it, those
  buttons are greyed out. A ready-made pack works without Python.
- The launcher from the zip does not update itself: it shows its version and a link to the published
  versions.
- The folder picker has been tried on one PC only.
- Not yet tried on a PC without any development tools, nor with the Spanish and Polish versions.

**64-bit Linux PC**

*How to start.*
1. **AppImage.** Make it executable (right click → Properties → "Is executable", or `chmod +x`), then open
   it and choose the `TUCKER` folder. The first time, the game builds (about 1 min).
   - **Without a folder picker** (neither zenity nor kdialog): pass the folder as an argument,
     `./DoubleTroubleRecomp-…-x86_64.AppImage --cd /path/TUCKER`.
2. **Archive** (instead of the AppImage): `tar -xJf DoubleTroubleRecomp-…-Linux-x64.tar.xz`, then
   `./DoubleTroubleRecomp/DoubleTroubleRecomp.sh`.

You need SDL2 and OpenGL, already present on almost every desktop. If they are missing, the AppImage offers
to install them (with your consent and the administrator password), or gives the command. The built game and
the saves go to `~/.local/share/DoubleTroubleRecomp`, the settings to `~/.config/DoubleTroubleRecomp`.
`--recompiler` forces a new build.

*What works* (tried on Ubuntu 24.04, in WSL): translation, build (about 6 s on a recent PC), game, and all
5 game versions translated.

*Not sure yet:*
- not yet tried on a real desktop (zenity or kdialog dialogs, double clicking the AppImage);
- the offer to install SDL2 or OpenGL has only been tried in simulation;
- older distributions (Debian 11, Ubuntu 20.04) are targeted, but not tried yet.

**Steam Deck**

*How to start.*
1. Switch to **Desktop Mode**, then copy the `x86_64` AppImage and the `TUCKER` folder to the Deck.
2. Right click the AppImage → Properties → Permissions → tick **"Is executable"**.
3. Double click the AppImage and choose the `TUCKER` folder. The game builds (about 1 min), then starts.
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

*What works*: fullscreen, filter and controller commands, tried on a PC with a virtual controller.

*Not sure yet: nothing has been tried on a real Steam Deck yet.* Neither the AppImage in Desktop Mode, nor
Game Mode, nor the Deck's controls. Your feedback is welcome.

**64-bit ARM Linux: ClockworkPi, Raspberry Pi**

*How to start.* As on a Linux PC, with the `aarch64` / `arm64` files:
1. Make the `aarch64` AppImage executable (`chmod +x`), then open it and choose the `TUCKER` folder.
2. You need a **64-bit system** (`uname -m` prints `aarch64`): 64-bit Raspberry Pi OS, Bullseye or later. On
   a 32-bit system, the AppImage says so and recommends the 64-bit version.

The game uses OpenGL ES 3.0 when OpenGL 3.3 is missing, which is the case on Raspberry Pi.

*What works* (tried on a ClockworkPi, Raspberry Pi Compute Module 5, Raspberry Pi OS Bookworm):
- first build in 51 s;
- OpenGL ES 3.1 rendering;
- "Sharp", "Smooth" and "CRT" filters run smoothly.

*Not sure yet:*
- the **xBR** filter works but is a bit slow on a Pi;
- the **HD pack** has not been tried on a Pi yet;
- other models (Raspberry Pi 4, Pi 5) and Raspberry Pi OS Bullseye have not been tried yet;
- the files on this page have been tried in emulation; on the ClockworkPi, an equivalent version built on a PC
  was tried.

**Something wrong?**

Write down the machine, the game version and what happened. If you can, attach:
- the build log: `compilation.log` on Linux (in `~/.local/share/DoubleTroubleRecomp`),
  `build\compilation_<version>.log` on Windows;
- on Linux, the game's messages: `jeu.log`, in the same place (if present);
- the game's bug report (F12 → Report a bug).
