<p align="center"><img src="images/title-guide.png" alt="Complete guide: install, build, play in 4K"></p>

# Complete guide: install and play

🇫🇷 [Français](GUIDE.md) · 🇺🇸 **English** · 🇩🇪 [Deutsch](GUIDE.de.md) · 🇪🇸 [Español](GUIDE.es.md) · 🇵🇱 [Polski](GUIDE.pl.md)

This guide goes from the download to the game in full screen, with filters, the HD pack and mods, on
Windows, on Linux, on the Steam Deck and on a Raspberry Pi. **There is nothing to install**: the compiler,
the translator and SDL2 come with the game. Allow a few minutes.

## ⚡ In short

| Step | Windows | Linux, Steam Deck, Raspberry Pi |
|:---:|---|---|
| **1** | Download `DoubleTroubleRecomp-<version>.zip` and extract it | Download the AppImage (`x86_64` or `aarch64`) and make it executable |
| **2** | Open `DoubleTroubleLauncher.exe`, choose the game folder | Open the AppImage: the launcher opens, choose the game folder |
| **3** | **Generate and build** (about 1 min the first time), then **PLAY** | **Generate and build** (about 1 min the first time), then **PLAY** |

Details: [section 3](#3-get-the-project) to pick the file, [section 4](#4-windows-the-launcher) for Windows, [section 6](#6-linux-pc) for Linux.

- [1. What you need](#1-what-you-need)
- [2. Prepare the original game](#2-prepare-the-original-game)
- [3. Get the project](#3-get-the-project)
- [4. Windows: the launcher](#4-windows-the-launcher)
- [5. Windows without the launcher](#5-windows-without-the-launcher)
- [6. Linux (PC)](#6-linux-pc)
- [7. Steam Deck](#7-steam-deck)
- [8. ARM Linux: Raspberry Pi, ClockworkPi](#8-arm-linux-raspberry-pi-clockworkpi)
- [9. In game: keyboard and controller](#9-in-game-keyboard-and-controller)
- [10. A great picture on a big screen](#10-a-great-picture-on-a-big-screen)
- [11. HD background pack](#11-hd-background-pack)
- [12. Mods](#12-mods)
- [13. Saved games](#13-saved-games)
- [14. Build from source](#14-build-from-source)
- [15. How it works](#15-how-it-works)
- [16. Troubleshooting](#16-troubleshooting)
- [17. Update, uninstall](#17-update-uninstall)

---

## 1. What you need

| | |
|---|---|
| **The original game** | *Bud Tucker in Double Trouble* (Merit Studios, 1996): the CD, its `.iso` image, or a copy of its files, preferably the **French version** (see [§ 2](#2-prepare-the-original-game)). The project provides **no** game files. |
| **System** | **64-bit**: Windows 10 or 11; Linux PC (`x86_64`), Steam Deck included; ARM Linux (`aarch64`), for instance 64-bit Raspberry Pi OS. No 32-bit systems. |
| **Graphics card** | OpenGL 3.3 (any graphics card or chip from the last ten years), or OpenGL ES 3.0 (Raspberry Pi and other ARM chips). |
| **Linux** | SDL2 (2.0.14 or newer) and OpenGL, already on almost every desktop. If they are missing, the AppImage and the launcher offer to install them. |
| **Disk** | About 300 MB for the extracted project (compiler included), 100 MB more after the first build, and about 350 MB per HD pack. |

The game is not emulated: its code is translated to C, then built on your machine. That is why the project
ships a compiler (zig). The translation is done **from your copy**: nothing from the game goes through the
Internet.

## 2. Prepare the original game

> 💿 **Supported version for now: the French CD, as an ISO image**, the one on [this Abandonware France page](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) ("ISO version" section, everything is explained there). How to check: `TUCKER\TUCKER.EXE` is **284,677 bytes**. The English, German, Spanish and Polish versions are recognized and build, but are still in testing (the Spanish one has no voices: its lines stay on screen long enough to read them) ([details](TECHNIQUE.en.md#7-game-versions)). The English (US), German, Spanish and Polish versions are on [this MyAbandonware page](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **An archive (`.zip`, `.rar`, `.7z`) does not work as is: extract it first** (right click → *Extract all*, or 7-Zip).

The project needs the **`TUCKER` folder**, the one containing **`TUCKER.EXE`** and **`INTRO.EXE`**, with the
other CD files (pictures, sounds, videos). You can also give the folder that contains it.

1. **A copy on the disk (recommended, and the simplest everywhere)**: extract the `.iso` image (right click
   → *Extract*, 7-Zip, Ark on Linux) or copy the CD's `TUCKER` folder, for instance to `C:\Games\TUCKER`. You
   will no longer need the CD or the image to play.
2. **The CD in the drive** (Windows): choose the drive, for instance `D:\`. The launcher finds the `TUCKER`
   subfolder by itself. The CD must stay in the drive while you play.
3. **An `.iso` image**:
   - with the launcher, choose it directly: it mounts it by itself at each launch (on Linux, through
     `udisksctl`);
   - without the launcher, on Linux, mount it (double click in the file manager), then choose its `TUCKER`
     folder. The game reads its files every time you play: the image will have to be **mounted again
     before each launch**. Extracting it is better (point 1).
4. **English, German, Spanish versions**: they come from an installer. Extract the archive, then choose the
   installed `TUCKER` folder.

*Advanced (launcher)*: if you also have the `C:\TUCKER` folder created by the original DOS install, you can
set it ("Advanced: install folder"). It is optional.

## 3. Get the project

Everything is on the [releases page](https://github.com/Linkatplug/DoubleTroubleRecomp/releases). Take the
file for your machine:

| Machine | File |
|---|---|
| 64-bit Windows | **`DoubleTroubleRecomp-<version>.zip`** |
| 64-bit Linux PC, Steam Deck | **`DoubleTroubleRecomp-<version>-x86_64.AppImage`** (or `…-Linux-x64.tar.xz`, as a folder) |
| 64-bit ARM Linux: Raspberry Pi, ClockworkPi | **`DoubleTroubleRecomp-<version>-aarch64.AppImage`** (or `…-Linux-arm64.tar.xz`, as a folder) |

On Linux, `uname -m` tells you which one: `x86_64` or `aarch64`.

This guide describes **version `v0.2.0`** and later. "Pre-release" versions (`…-test…`) are for trying new
features before they come out: their page says what has been tried and what has not yet.

> 📜 **Old version `v0.1.0`**: it only worked on Windows and required installing the **Visual Studio Build
> Tools 2022**, **Python 3.12** and the `capstone` module. Since `v0.2.0`, none of that: take the latest
> version.

**Windows**: extract the zip **outside OneDrive** (for instance to `C:\Games`): building in a synced folder
is slow. Keep the whole archive: the compiler (`third_party\zig`), the translator (`bin\`) and SDL2 are part
of it.

**Linux**: the AppImage is a single file, keep it wherever you like (for instance `~/Games`). The `.tar.xz`
archive holds the same thing as a folder.

**Developers**: the source code comes with Git, see [section 14](#14-build-from-source). A project fetched with
`git clone` can also update itself from the launcher ([section 17](#17-update-uninstall)).

## 4. Windows: the launcher

Double click **`DoubleTroubleLauncher.exe`**, at the root of the extracted folder. Windows may show
"Windows protected your PC": the file is not signed. Click **More info**, then **Run anyway**.

The same launcher exists **on Linux**: the AppImage opens it ([section 6](#6-linux-pc)). Everything below applies
to both systems; differences are mentioned along the way.

The **launcher's version** shows in its title bar (`launcher v0.2.0`), and the built game's version next
to "Game built". The game also shows its own in its window title.

The launcher speaks 5 languages: French, English, German, Spanish and Polish. The language is chosen at
the top right, in the **Language** menu (with a flag). The launcher's music follows the language: each
language has its own version of the title song (Windows only for now).

### First-time setup

On first launch, setup opens in three steps. On the left, the steps; on the right, the game, which cannot
be started yet:

<p align="center"><img src="images/launcher-en-1-premier-lancement.jpg" alt="First launch: the game is not found yet" width="900"></p>

1. **Original game**: **Folder…** (copy or CD drive) or **ISO image…**. The green "Game found" dot confirms
   that `TUCKER.EXE` and `INTRO.EXE` are there.
2. **Requirements**: **zig**, the **translator** and **SDL2** are checked (on Linux, **OpenGL** too). They
   come with the zip and the AppImage: the dots are green right away. On Windows, a red dot means the
   archive was not fully extracted: extract all of it again. On Linux, if SDL2 or OpenGL is missing from the
   system, the launcher shows the install command, and the **Install…** button runs it after your password.
   - *Optional: build with MSVC (build.bat)* (Windows): for developers who installed the Build Tools, Python
     and capstone. Same result; leave the box unticked.
3. **Build**:
   - **Game version**: the language of your CD, detected by itself from `TUCKER.EXE` and `INTRO.EXE`
     (French, English, German, Spanish or Polish). Each version is built in its own folder: `build\` for
     the French one, `build_en\`, `build_de\`… for the others, and **PLAY** starts the one of the chosen game.
     An unknown `TUCKER.EXE` is flagged in red.
   - **Generate and build**: the launcher translates `TUCKER.EXE` and `INTRO.EXE` to C (about 1,500
     functions), then compiles. **About one minute the first time** (the compiler prepares its C library
     once and for all), then 10 to 20 seconds, for instance for another game version. The **Log** shows
     progress. At the end: "Game built".

**Rebuild only** is for project updates that only touch the runtime: it does not regenerate the C.

Everything is green once the three steps are done:

<p align="center"><img src="images/launcher-en-2-configuration.jpg" alt="Setup done: game found, requirements present, game built" width="900"></p>

> The screenshots come from an earlier launcher: its **Requirements** card shows Python, capstone and
> MSVC, now replaced by zig, the translator and SDL2.

Then click **Collapse setup** (bottom right): the main page appears. **Setup** reopens it at any time.

<p align="center"><img src="images/launcher-en-3-accueil.jpg" alt="Launcher main page" width="900"></p>



### Play

<p align="center"><img src="images/launcher-en-carte-jouer.jpg" alt="Ready to play card" width="900"></p>

- **Sound**, **Skip intro**, **Verbose log**: launch options.
- **Resume my game**: starts straight on a saved game, skipping the intro and the game menu. The last
  one played by default; the list below lets you pick another one (with its thumbnail), and the
  launcher shows under **PLAY** which game will be loaded.
- **Display**: full screen, filter, 4:3 format, vertical sync, window resolution (1280 × 960, 1920 × 1080…).
- **Game**: skip dialogue lines with a click (a left click cuts the current line), Bud's walking speed
  (normal, × 1.5 or × 2, only when he walks at your request).
- **Volume**: master, music, voices, sound effects.
- **PLAY** starts the game. The launcher stays open and refreshes when you quit.

Display and volume settings are **the same as the in-game F12 menu**: what you change on one side
shows up on the other (file `%APPDATA%\DoubleTroubleRecomp\settings.ini`, on Linux
`~/.config/DoubleTroubleRecomp/settings.ini`).

Other cards on the main page:

- **Preview**: a preview of a background with the chosen filter, computed like in the
  game. With an active HD pack, the preview shows the HD background ("HD" badge). Backgrounds change
  every 7 seconds.
  - **Zoom ×4**: ticked, a detail at the size of a 1280-pixel-wide window; unticked, the whole picture.
  - **Compare**: the original (raw pixels) on the left, the game picture (filter or HD) on the right.
    Drag the yellow divider, or click in the picture to place it.

<p align="center"><img src="images/launcher-en-carte-apercu.jpg" alt="Filter preview" width="900"></p>

- **Saved games**: see [section 13](#13-saved-games).
- **Mods & HD backgrounds**: see [sections 11](#11-hd-background-pack) and [12](#12-mods).

- **Updates**: the project version, and a link to the releases page ([section 17](#17-update-uninstall)).

The launcher stores its own choices (language, game folder, options, window size) in
`%APPDATA%\DoubleTroubleRecomp\launcher.ini` (on Linux: `~/.config/DoubleTroubleRecomp/launcher.ini`).

## 5. Windows without the launcher

The zip also contains **`DoubleTroubleRecomp.bat`**, a launcher without a window:

1. double click it;
2. the first time, it asks for the `TUCKER` folder (folder picker), builds it (about 1 min), then starts
   the game;
3. the next times, it starts the game right away, with the same folder.

It rebuilds by itself when the project version changes. You can also give it the folder:
`DoubleTroubleRecomp.bat C:\Games\TUCKER`, and `--recompiler` forces a new build. Its messages follow the
Windows language (French, English, German, Spanish, Polish; English otherwise); `--langue en` (or `fr`,
`de`, `es`, `pl`) forces it and remembers it, `--langue auto` goes back to the Windows language. Saved games
are the same as with the launcher (`saves\`, or `saves_en\`… for the other versions). The build log is in
`build\compilation_<version>.log`.

Settings are then made in game, with **F12** ([section 9](#9-in-game-keyboard-and-controller)).

## 6. Linux (PC)

**With the AppImage** (`…-x86_64.AppImage`):

1. Make it executable: right click → *Properties* → *Permissions* → "Allow executing" (or "Is executable"),
   or in a terminal `chmod +x DoubleTroubleRecomp-*.AppImage`.
2. Open it (double click). **The launcher opens**: it is the same as on Windows ([section 4](#4-windows-the-launcher)).
   Choose the `TUCKER` folder (**Folder…**, or type its path in the box), then **Generate and build** (about
   1 min the first time) and **PLAY**.

**Without the launcher** (direct mode): `--sans-launcher` (see the table below). The AppImage then asks for
the `TUCKER` folder in a window, builds (progress bar), then starts the game; the next times, it starts it
right away. It also does this if the launcher cannot open, or in a terminal without a display. Saved games,
the built game and mods are **the same** with or without the launcher.

What the AppImage does first:
- it checks that the system is 64-bit and that the file matches the machine (`x86_64` or `aarch64`),
  otherwise it says which one to take;
- if **SDL2 or OpenGL is missing**, it offers to install them, shows the command (`apt`, `dnf`, `zypper` or
  `pacman` depending on the distribution) and asks for your consent, then the administrator password.
  Without your consent, nothing is installed.

Options, from a terminal:

| Command | Effect |
|---|---|
| `./DoubleTroubleRecomp-…-x86_64.AppImage --sans-launcher` | direct mode: asks for the folder, builds, starts the game |
| `… --cd /path/TUCKER` | direct mode, with the game folder given (useful without zenity or kdialog) |
| `… --recompiler` | direct mode, forcing a new build |
| `… --langue en` | language of the AppImage's messages (`fr`, `en`, `de`, `es`, `pl`, or `auto`: the system's), remembered |
| other options | passed to the game (`--plein`, `--filtre xbr`, `-v`… see [SETTINGS.en.md](SETTINGS.en.md)) |

Where the files are:

| What | Where |
|---|---|
| built game, saved games (`saves/`, `saves_en/`…), mods and HD packs (`mods/`), remembered game folder (`cd.txt`), logs (`compilation.log`, `jeu.log`, `launcher.log`) | `~/.local/share/DoubleTroubleRecomp` |
| settings (`settings.ini`, `launcher.ini`), F12 menu saves, bug reports | `~/.config/DoubleTroubleRecomp` |

**With the archive** (`…-Linux-x64.tar.xz`, as a folder, no AppImage): `tar -xJf
DoubleTroubleRecomp-…-Linux-x64.tar.xz`, then `./DoubleTroubleRecomp/DoubleTroubleRecomp.sh`. It does the
same as the AppImage (launcher, same options, same folders).

## 7. Steam Deck

1. Switch to **Desktop Mode** (Steam button → *Power* → *Switch to Desktop*).
2. Copy the **`x86_64`** AppImage and the game's `TUCKER` folder to the Deck (USB stick, SD card, network).
3. Right click the AppImage → *Properties* → *Permissions* → tick **"Is executable"**.
4. Double click the AppImage: the launcher opens. Choose the `TUCKER` folder, then **Generate and build**
   (about 1 min) and **PLAY**. The launcher is used with the trackpad or the touch screen.
5. For **Game Mode**: right click the AppImage → **"Add to Steam"**. The game shows in the library, in the
   "Non-Steam" collection. Open it once in Desktop Mode first: that is where you choose the folder and the
   game is built.
6. In Game Mode, the launcher cannot be driven with the controller: to go **straight to the game**, open the
   shortcut's properties in Steam and put `--sans-launcher` in **Launch options**.

On the Deck, the game starts **full screen (1280 × 800) with the "smooth" filter**, as long as you do not
change these settings (F12). It is fully playable with the controller ([section 9](#9-in-game-keyboard-and-controller)); the right
trackpad stays a mouse. To **name a saved game**, **Steam + X** opens Steam's keyboard: the game has no
on-screen keyboard.

> 🧪 The Steam Deck is supported, but **not yet tried on a real Deck**: settings and controller were checked
> on a PC. Feedback welcome ([section 16](#16-troubleshooting)).

## 8. ARM Linux: Raspberry Pi, ClockworkPi

As on a Linux PC ([section 6](#6-linux-pc)), with the **`aarch64`** AppImage (or the `…-Linux-arm64.tar.xz`
archive).

- **64-bit system required**: `uname -m` must print `aarch64`. On a Raspberry Pi, take **64-bit** Raspberry
  Pi OS (Bullseye or newer). On a 32-bit system, the AppImage says so and recommends the 64-bit version.
- **Rendering**: the game switches to OpenGL ES 3.0 by itself when OpenGL 3.3 is missing, which is the case
  on a Raspberry Pi. Nothing to set.
- **Build**: about one minute the first time (51 s on a Raspberry Pi Compute Module 5).
- **Filters**: "Sharp", "Smooth" and "CRT" are fluid; **xBR** works, but a bit slowly on a Pi.
- **Launcher**: the AppImage opens it as on a PC. If it cannot open, it switches to direct mode (folder,
  build, game).
- **HD pack**: Upscayl does not exist for ARM. Create the pack on a PC, then copy it
  ([HD textures, by machine](TEXTURES.en.md#2-depending-on-your-machine)).

> 🧪 The game was tried on a ClockworkPi (Raspberry Pi Compute Module 5, Raspberry Pi OS Bookworm). The ARM
> launcher, the HD pack and other models (Pi 4, Pi 5) have not been tried yet.

## 9. In game: keyboard and controller

| Key | Effect |
|---|---|
| **F12** | settings menu, in the language of the game version, in three tabs: **Sound** (master volume, music, voices, effects), **Display** (full screen, window size, filter, 4:3, blurred edges on wide screens, sync, clickable areas, HD pack: backgrounds, characters and objects, action bar), **Game** (click to skip dialogue, Bud's walking speed, subtitles, autosave, **Save the game**, saved games). At the bottom: **Resume**, **Report a bug**, **Quit game** |
| In the F12 menu | **Tab** / **Shift+Tab** or **Page Up** / **Page Down**: tab; **arrows**: choose and adjust; **Enter** or **Space**: confirm; **Esc**: back to the game |
| **Esc** | closes the F12 menu (otherwise, the original game's key) |
| **F11** or **Alt+Enter** | full screen / window |
| **F10** | HD pack on / off, with a fade (to compare with the original picture); a bubble confirms |
| **F2** | subtitles shown / hidden, in the English, German, Spanish and Polish versions (the French one always shows them); a bubble confirms. The state at startup is set in F12, Game tab, "Subtitles (F2)": *Auto* shows them when the game has no voices (Spanish version) |
| **Space** (held) | shows the room's clickable areas: exits in cyan, objects in green, characters in pink, the rest in yellow (can be turned off: launcher or F12); also skips the current line (**Esc**: the whole cutscene) |
| Mouse | as in the original game: verbs at the bottom, click to act |

**Controller** (Xbox, PlayStation, Nintendo, Steam Deck, plugged in at any time). The game is fully playable
with a controller:

| Button (Xbox / Deck) | In game | In the F12 menu |
|---|---|---|
| Left stick | cursor, faster or slower depending on the tilt | choose, adjust |
| Right stick | slow cursor, for aiming | — |
| **A** | left click (act) | confirm |
| **B** | right click (next verb) | back |
| **Y** (held) | **verb wheel**: aim at a verb with the stick, release Y to pick it (B cancels) | — |
| **X** or **LT** (held) | like Space: clickable areas, line skipped | X: delete a saved game |
| **LB** / **RB** | cursor on the inventory slots and its arrows | previous / next tab |
| **Start** (☰) | F12 menu | close the menu |
| **Select** (⧉) | Esc; **held: button help card** | — |
| D-pad up | full screen or window (F11) | choose, adjust |
| D-pad down | subtitles (F2, EN, DE, ES, PL versions) | choose, adjust |
| D-pad right | HD pack on or off (F10) | adjust |

The help card also shows for 5 seconds when the first controller is plugged in. Button names follow the
controller: Cross, Circle, Square, Triangle, L1, R1 on PlayStation; A, B, X, Y, L, R, +, − on Nintendo.
F2 does not exist in the French version: it always shows the text of the lines, with the voice.

The F12 menu saves its changes when it closes. The game saves
and loads through its own menu, as in 1996.

## 10. A great picture on a big screen

The game always draws its picture at 320×200; the graphics card then scales it with a filter:

<p align="center"><img src="images/filtres-en.jpg" alt="Sharp, Smooth, xBR, CRT filters and the HD pack compared" width="900"></p>

| Filter | Look | Advice |
|---|---|---|
| **Sharp** (`nearest`) | raw pixels | faithful, very "pixel art" |
| **Smooth** (`smooth`) | crisp pixels, softened edges | the best compromise for purists |
| **xBR** | redrawn outlines, "drawn" look | great on a 1440p or 4K screen |
| **CRT** | simulated tube screen | nostalgia; does not show the HD pack |

- **4:3 format**: the original picture was made for a 4:3 screen (pixels taller than wide). Keep it
  on for correct proportions; turn it off for square pixels.
- **Full screen** uses the desktop resolution, without changing video mode. The picture is centred
  with black bars on the sides.
- **Vertical sync** removes tearing if you see any.
- On a 1080p, 1440p or 4K screen, try **xBR** or **Smooth**, with the **HD pack** on.

On the Steam Deck, the default filter is **Smooth**; on a Raspberry Pi, **xBR** is a bit slow.

## 11. HD background pack

> 🎨 **Full tutorial: [HD textures](TEXTURES.en.md)**: install Upscayl, export the backgrounds,
> upscale them with the tool of your choice, retouch them by hand, troubleshooting.

The HD pack replaces the room backgrounds (320×200) on screen with high-definition pictures, and, if
the pack has them, Bud, the characters, the objects and the cursor ([HD sprites](TEXTURES.en.md#i-hd-characters-and-objects-sprites)).
The action bar (verbs and background) goes HD too; texts stay the game's own. The pictures are made
**on your PC from your copy**: nothing is downloaded or distributed.

> ⚠️ **For now: HD backgrounds yes, HD sprites no.** HD backgrounds look good, but HD characters
> and objects (sprites) are still buggy: cut-off pictures, some characters don't show up. It is
> recommended to play with an HD pack **with "Characters and objects" unticked** (in the launcher,
> or in game with F12).

> 🐍 **Creating a pack still needs Python 3**, on top of Upscayl: on Windows,
> [python.org](https://www.python.org/downloads/) ("Add python.exe to PATH" ticked); on Linux, `python3`,
> almost always already there. Without Python, the **Create pack** and **Export original images** buttons are
> greyed out, with a sentence explaining why. **Playing with a ready-made pack does not need Python.**
> Windows, Linux, Steam Deck, Raspberry Pi: how to do it on each machine, in
> [HD textures, by machine](TEXTURES.en.md#2-depending-on-your-machine).

<p align="center"><img src="images/launcher-en-carte-mods.jpg" alt="Mods & HD backgrounds card" width="900"></p>

### With Upscayl (easiest)

1. Install [Upscayl](https://upscayl.org) ([step by step](TEXTURES.en.md#1-install-upscayl)). While
   it's missing, the launcher shows a yellow "Upscayl is not installed" box.
2. In the launcher, **Mods & HD backgrounds** card, "Create an HD pack with Upscayl": pick a model,
   keep **Backgrounds**, **Cutscenes** and **Action bar** ticked, then **Create pack**. The 148 images (122
   backgrounds, 24 cutscene pictures, the action bar) are upscaled ×4 in a few minutes. **Characters
   and objects** (experimental, unticked by default) adds several thousand images and takes much
   longer. Everything goes into `mods\hd_upscayl` (or `mods\hd_upscayl_<model>`),
   with **one model for the whole pack**. Untick **One model for everything** to pick a model per
   part (composed pack, in `mods\hd_perso`). The **Stop** button (next to it, or in the bottom bar)
   interrupts the creation; **Repair** then redoes the empty pictures. For an existing background pack: **+ HD sprites** button
   on its line. The 24 still pictures of the cutscenes (pyramid, maps, newspapers…) are made with the
   backgrounds. **Close games and 3D applications while the pack is made**: Upscayl puts a heavy load
   on the graphics card. If pictures are missing after a crash, **Repair** button on the pack's line.
3. Make sure **Enable mods**, **HD pack** and **Backgrounds** are ticked (for now, untick
   **Characters and objects**: see the box above), then play. Each box can be turned off separately, in game too with F12.

**One pack per game version**: the pictures are not the same from one version to another (text drawn
in backgrounds, newspapers, maps, action bar: from 28 pictures in English to nearly 80 in German and
Polish). So a pack only works with the version it comes from: the launcher greys it out with another
game ("other game version"), and creates the other versions' packs in their own folder
(`hd_upscayl_en`…).

Models give different looks; you can create several and switch with each mod's checkbox:

| Model | Look |
|---|---|
| `digital-art-4x` (default) | clean flat colours, sharp outlines: suits the game's cartoon style |
| `high-fidelity-4x` | close to the original, keeps the pixel dithering |
| `remacri-4x` | sharp and detailed, rather made for photos |
| `ultrasharp-4x` | very sharp, can stress flaws |
| `ultramix-balanced-4x` | softer compromise |
| `upscayl-lite-4x`, `upscayl-standard-4x` | general purpose; "lite" is faster |

Command line: `python tools\hd_export.py C:\Games\TUCKER mods\hd_upscayl\hd --upscayl [MODEL]`.

**On Linux**, the mods folder is `~/.local/share/DoubleTroubleRecomp/mods/`. A pack made on another machine
is copied there as is (the whole folder, for instance `hd_upscayl`), if it comes from the same game version.

### With the tool of your choice

1. Launcher: **Export original images** (a window sums up what will happen; **Stop** interrupts
   the export). The backgrounds (320×200 PNGs) go to `mods\_decors_originaux`
   (the `_` makes the game ignore that folder), then the characters and objects into its `SHEETS` and
   `SPRITES` subfolders (2-3 minutes). The folder opens at the end.
2. Upscale them with anything you like: Upscayl, chaiNNer, waifu2x, Topaz, hand retouching…
3. Launcher: type a name, then **New mod**. The `mods\<name>\hd\` folder is created and opens.
4. Drop the upscaled pictures there **with the same name and subfolder** (`LOC01.png`,
   `SHEETS\BUD_1.png`, `SPRITES\A01_04.png`), then **Refresh**.

Picture rules:

- same framing as the original: the whole 320×200 picture, bottom part included;
- any size at a 16:10 ratio: 1280×800 (×4) is a good choice, 2560×1600 works too;
- all pieces of one room (`LOC03A`, `LOC03B`…) have the same size;
- RGB or RGBA PNG (alpha is ignored), non-interlaced;
- a partial pack works: a background without a PNG stays at 320×200.

Step by step, retouching and troubleshooting: [TEXTURES.en.md](TEXTURES.en.md). Technical details: [MODS.en.md](MODS.en.md).

## 12. Mods

A mod is a folder in `mods\` at the project root:

```
mods\
  my_mod\
    mod.ini        name, author, description (shown by the launcher)
    hd\            HD backgrounds (LOC01.png…), HD sprites (SHEETS\, SPRITES\)
    files\         replaced game files (same name and path as on the CD)
```

- Mods apply in alphabetical order; for the same file, the last one wins. Prefix with `10_`, `20_`
  to set the order.
- A folder whose name starts with `_` or `.` is ignored.
- In the launcher, each mod has its checkbox; **Enable mods** turns them all off. Mod changes take
  effect at the next launch; the HD pack can also be set in game with F12, and F10 turns it on or off.

`mod.ini`:

```ini
[mod]
name=My mod
author=Me
description=What the mod does
```

Full format: [MODS.en.md](MODS.en.md).

On Linux, the mods folder is `~/.local/share/DoubleTroubleRecomp/mods/`.

## 13. Saved games

Games are saved in the project's `saves\` folder (`SAVEGM.01`, `SAVEGM.02`… and `NOFILES.DTA`). The
launcher's **Saved games** card lists them with a thumbnail of the location and the date:

<p align="center"><img src="images/launcher-en-carte-sauvegardes.jpg" alt="Saved games card" width="900"></p>

It also lets you:

- **delete** a game: a copy is kept, and later games are renumbered the way the game expects;
- make a **backup** of all games (`saves\backups\`);
- **restore** a backup: the current saves are copied first;
- **open the folder**;
- **play** a game: the yellow button starts the game straight on that save.

**Automatic save**: the game also saves by itself when leaving each location, in `SAVEGM.99`, apart
from your games (it never replaces them). It shows at the top of the card, framed in yellow, with its
**Play** button. **Resume my game** picks it when it is more recent than your last game. A box on the
card (or F12, Game tab) turns it off. Slot `SAVEGM.98` is used by the bug reports' **Replay** button.

**F12 menu saves**: in game, F12, Game tab, **Save the game** makes a new save each time,
with no limit and without overwriting anything, along with a picture of the game at that moment.
The launcher's **F12 menu saves** card lists them (newest first) with that picture, the location and
the date: **Play** starts the game on it, **Delete** moves the file to the bin after a confirmation.
They're kept in `%APPDATA%\DoubleTroubleRecomp\parties` (`parties\en`… for the other game versions), apart from the original game's saves; to
load one, the launcher (like the F12 menu) goes through the reserved slot `SAVEGM.97`.

**One game version, its own saves**: each version has its folder, so that none overwrites another's
games: `saves\` for the French one, `saves_en\`, `saves_de\`, `saves_es\`, `saves_pl\` for the
others. The launcher shows those of the chosen game. The other versions' saves are in the collapsed
**Saves from other versions** section: **Play** starts the game on one without copying it, **Copy
here** adds it to your saves under a new number (nothing is overwritten). A save from another version
loads; the game may just show the chapter title first.

Loading at startup (that button and **Resume my game**) needs an engine that knows the `--charger`
option: if the compiled game is older, the launcher says so; just rebuild it after updating the
project.

These actions are locked while the game runs. To keep your games, back up the `saves\` folder.

On Linux, saved games are in `~/.local/share/DoubleTroubleRecomp/saves/` (`saves_en/`… for the other
versions), and the F12 menu saves in `~/.config/DoubleTroubleRecomp/parties`.

## 14. Build from source

For developers, or to follow the project day by day. Get the code with Git:

```powershell
git clone https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp.git
cd DoubleTroubleRecomp
```

(Mirror: `https://github.com/Linkatplug/DoubleTroubleRecomp.git`.)

**Windows, with zig (no MSVC or Python)**:

| What | Where | How |
|---|---|---|
| zig 0.14.1 | `third_party\zig\zig.exe` | [ziglang.org/download](https://ziglang.org/download/), archive `zig-x86_64-windows-0.14.1.zip`, extracted and renamed `zig` |
| SDL2 2.32.10 | `third_party\SDL2-2.32.10\` | archive [`SDL2-devel-2.32.10-VC.zip`](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10), extracted into `third_party\` |
| the `dtr-recomp` translator | `recomp\target\release\dtr-recomp.exe` | [Rust](https://rustup.rs/), then `cargo build --release` in `recomp\` |

```powershell
.\build_zig.bat C:\Games\TUCKER     # translates then builds
.\build_zig.bat nogen [VER]         # rebuilds without translating again (VER: fr by default, en, de, es, pl)
```

**Windows, with MSVC**: Visual Studio Build Tools 2022 ("Desktop development with C++"), Python 3.12 (PATH
box ticked) with `python -m pip install capstone`, and SDL2 as above. Same arguments:
`.\build.bat C:\Games\TUCKER`, `.\build.bat nogen [VER]`. Both ways give the same pictures, pixel for pixel.

**Linux**:

```sh
sh build_zig.sh /path/TUCKER     # zig (third_party/zig-linux or PATH), SDL2 headers, dtr-recomp
make gen CD=/path/TUCKER         # or gcc, make, libsdl2-dev, Python and capstone
```

**Result**: `build\tucker.exe` (`build/tucker` on Linux) for the French version, `build_en\`, `build_de\`…
for the others, and `tucker_headless`, without display, for tests. To play:

```powershell
.\build\tucker.exe --cd C:\Games\TUCKER --son
```

| Option | Effect |
|---|---|
| `--cd FOLDER` | CD files (or their copy) |
| `--hd FOLDER` | DOS install `TUCKER` folder (otherwise, give the CD folder again) |
| `--root FOLDER` | root of the "C:" seen by the game (the parent of `--hd`) |
| `--saves FOLDER` | saved games folder (default: `saves`) |
| `--son` | turns sound on |
| `--sans-intro` / `--intro` | skips the intro / plays only the intro |
| `--charger N` | starts right on saved game `SAVEGM.N`, without the intro |
| `--plein`, `--fenetre` | full screen, window |
| `--resolution WxH` | W × H pixel window (for instance `--resolution 1920x1080`); `--echelle N`: old ×N setting |
| `--filtre nearest\|smooth\|xbr\|crt` | picture filter |
| `--sans-mods`, `--sans-hd` | no mods, no HD pack |
| `-v` | verbose log |

Display options only last for the session; lasting settings are in `settings.ini` (full list in
[SETTINGS.en.md](SETTINGS.en.md)).

**The launcher** is built with Rust: `cargo build --release` in `launcher\`, then
`launcher\target\release\DoubleTroubleLauncher.exe` (on Linux, `launcher/target/release/DoubleTroubleLauncher`).
It finds zig, the translator and SDL2 in the project by itself, and MSVC if it is installed. On Linux, for a
launcher that also runs on older systems (glibc 2.28), link it with zig:
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=$PWD/../tools/zig_linker.sh cargo build --release`.

## 15. How it works

```
TUCKER.EXE / INTRO.EXE  (your copy, LE format for DOS/4GW)
        │  dtr-recomp (Rust): disassembly (Capstone), one C function per x86 function
        ▼
build/gen_*/*.c  +  runtime/ (processor, FPU, DOS, VGA, sound, menu, mods, HD pack)
        │  zig (included), or MSVC, gcc
        ▼
build/tucker.exe  ── SDL2 (window, keyboard, mouse, controller, sound) + OpenGL or OpenGL ES (filters, HD backgrounds)
```

- **Static recompilation**: each x86 instruction becomes C acting on an emulated processor (registers,
  stack, flags). The original behavior is kept, at the speed of a native program.
- **Runtime**: it replaces what the game expected from DOS and the 1996 PC: DOS/4GW memory, files, timer,
  VGA card, sound card (emulated AIL driver).
- **Overrides**: some game functions are rewritten by hand in C (`runtime/overrides.c`). That is where modern
  sound, display, the controller, mods and the HD pack plug in.
- **Legal**: the repository and the published files contain no game files and no code generated from its
  executables. All of that is produced on your machine, in `build\` and `mods\`.

Roadmap: [ROADMAP.en.md](ROADMAP.en.md).

## 16. Troubleshooting

| Problem | Fix |
|---|---|
| **"Game not found"** | The chosen folder must contain `TUCKER.EXE` and `INTRO.EXE`, or a `TUCKER` subfolder that does. A `.zip`, `.rar` or `.7z` archive must be extracted first. |
| **"Windows protected your PC"** | The launcher is not signed: **More info**, then **Run anyway**. |
| **Red requirements (zig, translator or SDL2)** | The archive was not fully extracted, or an antivirus removed a file. Extract the whole zip again, outside OneDrive. |
| **Build fails** | Open the **Log**, then **Copy**, and attach the text to your report (without the launcher: `build\compilation_<version>.log`; on Linux: `~/.local/share/DoubleTroubleRecomp/compilation.log`). **Generate and build** starts from scratch. |
| **The first build is long** | That is normal: about one minute, only once. The next ones take a few seconds. |
| **Linux: the AppImage does not open** | Make it executable ([section 6](#6-linux-pc)). "Exec format error": wrong file for the machine (`x86_64` or `aarch64`, see `uname -m`). |
| **Linux: no window to choose the folder** | Neither zenity nor kdialog is installed: type the folder's path in the launcher's box, or start the AppImage in a terminal with `--cd /path/TUCKER`. |
| **Linux: the launcher does not open** | The AppImage then switches to direct mode and starts the game. The cause is in `~/.local/share/DoubleTroubleRecomp/launcher.log`. `--sans-launcher` skips trying. |
| **Linux: SDL2 or OpenGL missing** | Accept the installation offered by the AppImage or the launcher, or run the command it shows yourself. |
| **Messages of the AppImage or the `.bat` in another language** | They follow the system language. `--langue en` (or `fr`, `de`, `es`, `pl`) changes it and remembers it. |
| **"Neither OpenGL 3.3 nor OpenGL ES 3.0"** | The graphics card or its driver is too old. Update the driver; on Linux, install your distribution's Mesa drivers. |
| **No sound** | Tick **Sound** in the launcher (`--son` option) and check the volumes (F12). |
| **Black screen or the game does not open** | Update the graphics driver. Tick **Verbose log** and relaunch: the launcher log shows the cause (on Linux: `jeu.log`). |
| **"game exited, code 0"** | That is a normal exit (you quit the game). |
| **No HD backgrounds** | Check **Enable mods**, **HD pack**, **Backgrounds** and the mod's box; the **CRT** filter always shows the original backgrounds. |
| **"Create pack" is greyed out** | You need Python 3 ([section 11](#11-hd-background-pack)) and Upscayl, and a game found. |
| **Picture too small / too big** | Window resolution in the launcher or F12, or full screen (F11). |
| **Odd settings** | Delete `settings.ini` (`%APPDATA%\DoubleTroubleRecomp\`, on Linux `~/.config/DoubleTroubleRecomp/`): the game starts again from the defaults. |
| **Old version v0.1.0: Python or MSVC not found** | Move to the latest version, which does not need them. |

To report a problem: in game, **F12 → Report a bug**. Pick the kind of bug, add a
comment if you like, then **Écrire le rapport** (Write the report). The game creates a folder with a
screenshot, the game state at that moment and your settings (nothing is sent). If it crashes, it
writes a report by itself (**Rapport automatique si le jeu plante** box).

In the launcher, the **Bug reports** card (under Saved games) lists the latest reports:

<p align="center"><img src="images/launcher-en-carte-rapports.jpg" alt="Bug reports card" width="720"></p>

- **Replay** starts the game again on the report's save, at the moment of the bug;
- **Report** opens the project's bug form on GitHub, already filled in with the report (type,
  comment, location, version), and shows its zip in Explorer: drop the zip into the form, review it,
  add your Windows version and graphics card, then post it;
- **Zip** makes a zip to attach to your message;
- **Open** shows the folder;
- **Delete** moves the report to the recycle bin.

Nothing is sent by itself: posting the issue needs a (free) GitHub account, which keeps spam away.
Without the launcher, open
[a new issue](https://github.com/Linkatplug/DoubleTroubleRecomp/issues/new?template=bug.yml), fill in
the form and drop the report's zip into it (right-click its folder → *Compress*).
The folder's contents are detailed in [SETTINGS.en.md](SETTINGS.en.md#bug-reports).

## 17. Update, uninstall

**Update (zip or AppImage)**: download the new version from the
[releases page](https://github.com/Linkatplug/DoubleTroubleRecomp/releases). The launcher's **Updates** card
shows the installed version and a link to that page.
- **Windows**: extract the new zip into a new folder, then copy your `saves\` (and `saves_en\`…) and `mods\`
  folders into it. The game is rebuilt on first launch. Settings, in `%APPDATA%\DoubleTroubleRecomp`, are kept.
- **Linux**: replace the AppImage. It rebuilds by itself when its version changes; saved games, mods and
  settings are kept (they are in your home folder).

**Update a project fetched with `git clone`**: the launcher checks at startup whether there is something new
on the repository's `main` branch (**Updates** card, **Check at startup** box). It says what changed, the
launcher, the game engine, or only the documentation: one can change without the other.

1. **Update** fetches the changes (`git pull`);
2. if the launcher changed: **Rebuild the launcher** (one or two minutes, Rust needed), then **Restart the
   launcher**;
3. if the game engine changed: **Rebuild the game**.

No tracked file may have been changed by hand. Otherwise, by hand:

```powershell
git pull
cd launcher
cargo build --release
```

Then, in the launcher: **Setup → Generate and build**.

**Uninstall**:
- **Windows**: delete the project folder (keep `saves\` and `mods\` if you care about them) and the
  `%APPDATA%\DoubleTroubleRecomp` folder. Upscayl and Python, if you installed them, are removed from
  *Settings → Apps*.
- **Linux**: delete the AppImage, then `~/.local/share/DoubleTroubleRecomp` (built game, saved games, mods)
  and `~/.config/DoubleTroubleRecomp` (settings).
