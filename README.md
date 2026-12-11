<p align="center"><img src="docs/images/logo-en.png" alt="DoubleTroubleRecomp"></p>

🇺🇸 **English** · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇪🇸 [Español](README.es.md) · 🇵🇱 [Polski](README.pl.md)

**Static recompilation of *Bud Tucker in Double Trouble* (Merit Studios, DOS, 1996) to native C.**

No more DOSBox: the original x86 code is translated to C, built for your machine and hooked up to SDL2. The
goal is to bring the game back to life: beautiful and smooth on big screens, from 1080p to 4K, open to mods,
without ever changing or redistributing the original files. **Windows, Linux, Steam Deck and 64-bit ARM
Linux** (Raspberry Pi, ClockworkPi).

<p align="center"><a href="https://www.youtube.com/watch?v=W6_eQepEjxk"><img src="https://img.youtube.com/vi/W6_eQepEjxk/maxresdefault.jpg" alt="Watch the video" width="640"></a><br>▶️ <b><a href="https://www.youtube.com/watch?v=W6_eQepEjxk">Watch the video</a></b></p>

> ⚠️ Work in progress. **You must own the original game**: this repository contains no game files and no
> code generated from its executables.

> 💿 **You need your own copy of the game.** Recognized versions: **English (US)**, French, German, Spanish and Polish. The game is no longer sold; it can be found on abandonware sites. **With our launcher, an archive (`.zip`, `.rar`, `.7z`) does not work as is: extract it first** (right click → *Extract all*, or 7-Zip). RecompLauncher takes the CD's `.iso` image or `.zip` directly.

> 🎮 **Compatible with [RecompLauncher](https://recomplauncher.com)**: install and play in one click, from your CD's `.iso` or `.zip`. **[How-to: playing with RecompLauncher](https://github.com/Linkatplug/DoubleTroubleRecomp/wiki/RecompLauncher-EN)**

[![Get it on RecompLauncher](https://recomplauncher.com/assets/press/launcher/badge-dark.svg)](https://recomplauncher.com/game/doubletroublerecomp)

## Download

Everything is on the [releases page](https://github.com/Linkatplug/DoubleTroubleRecomp/releases).
**Nothing to install**: the compiler (zig), the translator and SDL2 are included, and so is the launcher.

| Machine | Release **v0.3.1** |
|---|---|
| **64-bit Windows** | `DoubleTroubleRecomp-v0.3.1.zip`: extract, then open `DoubleTroubleLauncher.exe` |
| **Linux PC, Steam Deck** | `DoubleTroubleRecomp-v0.3.1-x86_64.AppImage` (or `…-Linux-x64.tar.xz`, as a folder): it opens the launcher |
| **64-bit ARM Linux** (Raspberry Pi, ClockworkPi) | `DoubleTroubleRecomp-v0.3.1-aarch64.AppImage` (or `…-Linux-arm64.tar.xz`) |

The game is **translated and built on your machine, from your copy**, in about a minute, the first time
only. "Pre-releases" (`…-test…`) are for trying new features before they come out. The old `v0.1.0` required
installing Python, capstone and the Build Tools: not anymore.

### 🎮 With [RecompLauncher](https://recomplauncher.com)

The game also installs from RecompLauncher, which gathers game recomps: one-click install and updates, saves copied after every session, Big Picture mode for controllers. Give it your copy (`.iso` image, `.zip` of the CD or folder): it sets up and compiles the game once, then **Play** starts it directly, full screen. Settings are on the game's page. To extract the pictures or make an HD pack, open `DoubleTroubleLauncher` in the game's folder. **[Playing with RecompLauncher](docs/AVEC_RECOMPLAUNCHER.en.md)**

> ⚠️ **For now: HD backgrounds yes, HD sprites no.** HD backgrounds look good, but HD characters and objects
> (sprites) are still buggy: cut pictures, some characters do not show. It is best to play with an HD pack
> **with "Characters and objects" unticked** (in the launcher, or in game with F12).

### 📖 [Complete guide: install and play](docs/GUIDE.en.md)

Everything step by step: which file to take, the launcher on Windows, the AppImage on Linux, the Steam Deck
and the controller, filters, the HD pack, mods, saved games, troubleshooting. Also on the
[wiki](https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki).

### 🎨 [HD textures: export, upscale, retouch](docs/TEXTURES.en.md)

One-click HD background pack with [Upscayl](https://upscayl.org) (free, **installed separately**), or with
the tool of your choice: export of the original backgrounds, another AI, hand retouching, rules and
troubleshooting. On Windows, Linux, Steam Deck and Raspberry Pi.

---

## Status

| Part | Status |
|---|---|
| x86 → C translation (`TUCKER.EXE`: 960 functions, `INTRO.EXE`: 540) | ✅ |
| Runtime: CPU, x87 FPU, DOS/4GW, VGA, PIT timer | ✅ |
| Intro (Merit logo, title, lab) | ✅ |
| Game: locations, interface, verbs, movement | ✅ playable |
| Sound: SDL2 mixer, emulated AIL driver (effects, music, voices) | ✅ |
| Cutscenes | 🚧 |
| In-game settings menu (F12), `settings.ini` shared with the launcher | ✅ |
| OpenGL 3.3, or OpenGL ES 3.0 (Raspberry Pi) rendering; sharp, smooth, xBR, CRT filters; 4:3 format | ✅ |
| Mods and HD background pack (Upscayl or any tool) | ✅ |
| HD sprites: characters, objects, cursor | ✅ experimental |
| Game versions: English (US), French, German, Spanish, Polish | ✅ |
| Subtitles (F2) in the EN, DE, ES, PL versions | ✅ |
| Build with nothing to install: translator in Rust, bundled zig compiler | ✅ |
| Windows and Linux launcher: build, saves per version, mods, HD pack, updates | ✅ |
| Linux PC and 64-bit ARM Linux (AppImage, launcher included) | ✅ |
| Steam Deck: full screen, controller (verb wheel, help card) | ✅ tried on a real Deck |
| Messages outside the launcher in 5 languages (`--langue`) | ✅ |
| Bug reports (F12 or crash), reporting on GitHub | ✅ |

The full roadmap is in [docs/ROADMAP.en.md](docs/ROADMAP.en.md).

### 🔍 [Technical documentation: what we know about the game](docs/TECHNIQUE.en.md)

The executable, the game loop, file formats, the cutscene language, the game versions and how the
recompilation works. The full reverse-engineering notebook: [docs/ANALYSE.en.md](docs/ANALYSE.en.md).

## How it works

```
TUCKER.EXE / INTRO.EXE  (LE, DOS/4GW, the player's)
        │
        ▼  dtr-recomp  (translator in Rust, Capstone; or tools/recomp.py in Python)
build/gen_*/*.c  ─────────►  one C function per x86 function
        │
        ▼  zig cc (bundled); or MSVC, gcc
runtime/  ── cpu, fpu, loader, dos, machine, audio, ail
          ── overrides.c   game functions rewritten by hand (mod hook)
          ── host_sdl.c    window, keyboard, mouse, controller, sound
        │
        ▼
build/tucker.exe  (build/tucker on Linux)
```

- **Faithful translation**: each instruction becomes C acting on the state of the emulated processor
  (registers, stack in memory, flags computed on demand). The original behavior is kept.
- **Overrides**: `runtime/overrides_tucker.txt` and `runtime/overrides_intro.txt` list the addresses of the
  functions replaced by hand-written C (`overrides.c`). The original function stays available as
  `F_xxxxxxxx_orig`. Sound, system calls, then display and mods go through this mechanism.

## Launcher (Windows and Linux)

The graphical launcher does everything for you: choose the game (folder, drive or `.iso` image mounted
automatically), check the requirements, generate and build, then start the game. It also sets display and
sound (with a filter preview), manages saved games, mods and creates the HD pack. It is available in 5
languages: French, English, German, Spanish and Polish.

<p align="center"><img src="docs/images/launcher-en-3-accueil.jpg" alt="The launcher" width="800"></p>

It is ready in the release: on Windows, double click `DoubleTroubleLauncher.exe`; on Linux and the Steam
Deck, open the AppImage, which opens it. It builds with the bundled zig; MSVC stays possible as an option,
for developers. Its version shows in its title bar. Without the launcher, `DoubleTroubleRecomp.bat`
(Windows) and the AppImage with `--sans-launcher` (Linux) ask for the game folder, build and start the game;
their messages follow the system language (`--langue en` to force it).

## Build from source

For developers. Details in the [guide, section 14](docs/GUIDE.en.md#14-build-from-source).

| System | Command | Needs |
|---|---|---|
| Windows | `build_zig.bat GAME_FOLDER` | zig 0.14.1 in `third_party\zig`, SDL2 2.32.10 in `third_party\SDL2-2.32.10`, the translator (`cargo build --release` in `recomp\`) |
| Windows | `build.bat GAME_FOLDER` | Build Tools 2022 (MSVC), Python 3.12 with `capstone`, SDL2 |
| Linux | `sh build_zig.sh GAME_FOLDER` | zig, SDL2 headers, the translator; or `make gen CD=FOLDER` with gcc, `libsdl2-dev`, Python and `capstone` |

`… nogen [VER]` rebuilds without translating again. Result: `build\tucker.exe` (or `build_<ver>\` for the
other game versions) and `build\tucker_headless.exe`, without display, for tests. The launcher builds with
`cargo build --release` in `launcher\`.

## Run by hand

```bat
build\tucker.exe --cd C:\Games\TUCKER --son
```

| Option | Effect |
|---|---|
| `--cd FOLDER` | CD files (including `TUCKER.EXE`, `INTRO.EXE`) |
| `--saves FOLDER` | saved games (default: `saves`) |
| `--son` | turns sound on |
| `--sans-intro` | starts the game directly |
| `--intro` | plays only the intro |
| `--resolution WxH` | window size in pixels (for instance `1920x1080`) |
| `--plein` | starts in full screen |
| `--filtre NAME` | `nearest`, `smooth`, `xbr` or `crt` |
| `--sans-mods`, `--sans-hd` | no mods, no HD pack |
| `-v` | verbose log |

**F11** or **Alt+Enter**: full screen. **F10**: HD pack on / off. **Space** (held): clickable areas. **F2**:
subtitles (English, German, Spanish, Polish versions). **F12**: settings menu. Controllers are supported
(see the guide). All options and settings keys: [docs/SETTINGS.en.md](docs/SETTINGS.en.md). Mods and HD
pack: [docs/TEXTURES.en.md](docs/TEXTURES.en.md) (tutorial) and [docs/MODS.en.md](docs/MODS.en.md) (format).

## Tree

```
build_zig.bat        Windows build with zig (no MSVC or Python)
build_zig.sh         Linux build with zig (Steam Deck, ARM)
build.bat            Windows build with MSVC
Makefile             Linux build with make and gcc
DoubleTroubleRecomp.bat / .sh   launchers without a window (Windows zip, Linux archive)
recomp/              x86 → C translator in Rust (dtr-recomp)
tools/
  le.py, recomp.py   LE format reader and translator in Python (MSVC way)
  appimage/          AppRun of the Linux AppImage
runtime/             C runtime (CPU, DOS, hardware, sound, hosts, overrides)
launcher/            graphical launcher (Rust, egui)
assets/icon/         project icon (tools/make_icon.py)
docs/                guide, settings, mods, roadmap
mods/                your mods and HD packs (made on your machine, not in the repository)
```

## Legal

*Bud Tucker in Double Trouble* © 1996 Merit Studios. This project is not affiliated with any rights
holder. It contains and distributes no game files and no code derived from its executables: the C is
generated locally, from the player's copy, in `build/` (not in the repository).

## License

**Open source** project, under the [MIT license](LICENSE): you may reuse the code, change it, redistribute it
or start over from it, freely, **as long as you credit the author** (LinkAtPlug) by keeping the copyright
notice of the `LICENSE` file.

The license covers the project's code and documentation, not the game (© 1996 Merit Studios), none of whose
files are provided. The tools shipped in the releases keep their own licenses: SDL2 (zlib), zig (MIT),
Capstone, built into the translator (BSD), and the Bangers font (SIL Open Font License).

☕ Enjoying the project? [Buy me a coffee](https://buymeacoffee.com/linkatplug).
