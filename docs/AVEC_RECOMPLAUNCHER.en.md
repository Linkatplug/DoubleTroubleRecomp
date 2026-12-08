# Playing with RecompLauncher

🇫🇷 [Français](AVEC_RECOMPLAUNCHER.md) · 🇺🇸 **English**

[RecompLauncher](https://recomplauncher.com) (free, GPL-3) gathers game recomps in one library: one-click install
and updates, saves copied after every session (and to the cloud if you want), and a Big Picture mode for
controllers. DoubleTroubleRecomp installs like the others: you give it your copy of the game, it sets everything
up, and **Play** starts the game directly.

Our own launcher is still there for those who don't use RecompLauncher: see the [complete guide](GUIDE.en.md).

---

## 1. What you need

- **RecompLauncher**, from [recomplauncher.com](https://recomplauncher.com) (Windows, Linux, Steam Deck).
- **Your own copy of the game**: the game is no longer sold; it can be found on abandonware sites.
  RecompLauncher takes:

  | Version | What you have | What to give |
  |---|---|---|
  | English (US) | `.zip` archive of the CD | the `.zip` as is |
  | French | `.iso` image of the CD | the `.iso` as is |
  | German, Spanish | `.zip` archive of the CD | the `.zip` as is |
  | Polish | `.iso` image | the `.iso` as is |
  | any | CD or an already extracted folder | the CD's folder, or its `TUCKER` folder |

  `.rar` and `.7z` archives aren't read: extract them first and give the folder. The French version is the most
  tested; the others are still in testing (the Spanish one has no voices: its lines stay on screen long enough to
  read them).
- **The PC**: Windows 10 or newer, or Linux (glibc 2.28 or newer); OpenGL 3.3 (OpenGL ES 3.0 on ARM boards). On
  Linux, SDL2 and OpenGL come from the system: they're already there on the Steam Deck and on an ordinary Linux
  desktop.

## 2. Install

1. **Add the game.** In the **Catalog**, look for *Bud Tucker in Double Trouble* and install it.
   If it isn't there yet: download the release from the [releases page](https://github.com/Linkatplug/DoubleTroubleRecomp/releases)
   (`…zip` on Windows, `…AppImage` on Linux), extract the zip, then in RecompLauncher use **Bring Your Games**
   and pick that folder.
2. **Give your copy.** The setup screen asks for *Your Bud Tucker in Double Trouble CD*: drop the `.iso` image,
   the `.zip` or the folder.
3. **Setup.** RecompLauncher copies the CD's files, recognizes the version, then translates and compiles the game:
   **about a minute the first time**, with a progress bar. If it's the wrong file, it says so and lets you pick
   another one.
4. **Play.** The game opens directly, full screen.

Nothing is sent anywhere: the copy and the compiled game stay on your PC, in the game's folder.

## 3. Settings

The game's page in RecompLauncher shows the main settings:

- **Display**: full screen, window size, filter (Sharp, Smooth, xBR, CRT), 4:3 aspect, blurred borders on wide
  screens, V-Sync, HD pack;
- **Sound**: overall volume, music, voices, sound effects;
- **Game**: subtitles, Bud's walking speed, skip lines with a click, clickable areas, autosave; **Show Advanced
  Options**: mods on or off.

They are the same settings as the game's **F12** menu: a change on one side shows on the other. Each setting is
detailed in [Settings](SETTINGS.en.md).

## 4. Controller

The game plays entirely with a controller (Xbox, PlayStation, Nintendo, Steam Deck). In **Big Picture** mode, it
always starts full screen.

| Button | In the game |
|---|---|
| Left stick / right stick | cursor / slow cursor, for aiming |
| A / B | left click (act) / right click (next verb) |
| Y (held) | verb wheel |
| X or left trigger (LT, L2, ZL), held | like Space: clickable areas, line skipped |
| LB / RB | cursor on the inventory |
| D-pad up / down / right | full screen (F11) / subtitles (F2) / HD pack (F10) |
| Start | F12 menu |
| Select (short press / held) | Esc, skips the cutscene / button help card |

On a keyboard: **Space** shows the clickable areas and skips the line, **Esc** skips the whole cutscene.

## 5. Mods and HD pack

- **Open Mods Folder** button: mods and HD packs go there (one folder per mod), as with our launcher. See
  [Mods and HD pack](MODS.en.md).
- **Extracting the game's pictures or making an HD pack** is done in our launcher. **Open Game Folder** button,
  then open `DoubleTroubleLauncher` (`DoubleTroubleLauncher.exe` on Windows). You can also add `--launcher` to the
  game's launch options in RecompLauncher: **Play** then opens our launcher instead of the game. Everything is
  explained in [HD textures](TEXTURES.en.md).

## 6. Saves and updates

- **Saves**: RecompLauncher copies your games after every session (the last ten copies stay on the PC) and, if
  you're signed in, can put them in the cloud. That covers the game's saves, the F12 menu's saved games and the
  settings. **Open Saves** button to see them.
- **Updates**: RecompLauncher installs every new version. The game is then recompiled by itself, from the copy kept
  during the first setup: no need to give the CD again. The game never looks for updates itself.

## 7. Troubleshooting

| Message or problem | What to do |
|---|---|
| *This file is neither a CD image (.iso) nor a .zip* | give the `.iso`, the `.zip` or the CD's folder; extract a `.rar` or `.7z` |
| *…has no TUCKER.EXE* / *not a known version* | it isn't the Bud Tucker in Double Trouble CD, or it's incomplete |
| *The game isn't built yet* (code 3) | on the game's page, run the setup again and give your copy |
| *The game stopped on an error* (code 99) | a bug report was written: **Open Bug Reports** button, then send it with what you were doing |
| Linux: SDL2 or OpenGL missing | install them with your package manager (`libsdl2-2.0-0` on Debian or Ubuntu, `sdl2` on Arch) |
| The game crashes | RecompLauncher attaches the game's log (`logs/tucker.log`) to the report it offers to send; in the game, **F12** → *Report a bug* writes a full report |

For the curious and for developers: how the game fits into RecompLauncher is explained (in French) in
[RECOMPLAUNCHER.md](RECOMPLAUNCHER.md).
