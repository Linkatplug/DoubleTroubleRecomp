# DoubleTroubleRecomp: roadmap

🇫🇷 [Français](ROADMAP.md) · 🇺🇸 **English**

Static recompilation of *Bud Tucker in Double Trouble* (DOS, 1996) to C, to bring the game back to
life on today's machines and screens.

**Goal:** a game that looks great and runs smoothly on big screens, from 1080p to 4K (1440p minimum
target), at the original game speed (no chasing FPS).

**Golden rule:** the repository contains no game files. Everything generated from TUCKER.EXE and
INTRO.EXE stays local (`build/`). Mods replace files at runtime, never touching the originals.

---

## Current status (2026-12-06)

- [x] x86 → C translator (`tools/recomp.py`, then `dtr-recomp` in Rust, same C): 960 functions for
      TUCKER.EXE, 540 for INTRO.EXE
- [x] Runtime: CPU, FPU, DOS/DOS4GW, VGA, PIT, SDL2 and headless hosts
- [x] The intro (Merit, title, lab) runs fully
- [x] The game runs: Bud's bedroom, interface, verbs, walking
- [x] Sound: SDL2 mixer, AIL function overrides (effects, music, speech)
- [x] OpenGL rendering: sharp, smooth, xBR and CRT filters, 4:3 aspect, full screen, vsync
- [x] In-game settings menu (F12) and `settings.ini` shared with the launcher
- [x] Mods (`mods/`) and HD background pack (Upscayl or any tool)
- [x] Launcher (Rust, in 5 languages): game, requirements, build, settings, filter preview, saved games, mods,
      updates from main, bug reports sent as GitHub issues
- [x] Five game versions (FR, EN US, DE, ES, PL) recognised and built, F12 menu in the game's language
- [x] Complete guide in 5 languages, wiki
- [x] First Release (v0.1.0) with the launcher already built, made by GitHub Actions
- [x] HD sprites: characters, objects, cursor (`tools/hd_export.py --planches --sprites`)
- [x] Build with nothing to install: translator in Rust and zig compiler shipped; the launcher uses them
      (`v0.2.0`)
- [x] Linux PC, Steam Deck and 64-bit ARM Linux: AppImage with the launcher, OpenGL ES 3.0, controller
      *(in testing)*
- [x] Visible version: launcher (title bar), game (window title), built game (launcher)
- [x] Messages outside the launcher (`DoubleTroubleRecomp.bat`, AppImage) in 5 languages, `--langue`
- [ ] Cutscenes: streamed intro audio, sequences *(in progress)*
- [ ] Full playthrough from start to end, without crashes

---

## 1. Visuals: "beautiful on a big screen"

- [x] **Clean scaling**: 4:3 aspect correction (×1.2 vertical), centered image, vsync
- [ ] Game logic at 46 Hz, display at the monitor's refresh rate (in-between frames)
- [x] **Selectable filters**: sharp, smooth (integer scale, softened edges), xBR, CRT
- [x] **HD background pack**: backgrounds upscaled (Upscayl or any tool), loaded instead of the
      originals, created from the launcher
- [x] **HD sprites**: characters and objects (`.SPR`, `BUD_*`, `SCROBJ*`, `PANOBJS*`), colors
      following the game palette, separate switch in F12
- [ ] HD sprites, remaining flaws (still "experimental"): boxes around some animations, a line
      across Bud, staircase edges, inventory icons never in HD
- [x] **Original ↔ HD toggle in game with F10**, with a crossfade (same as "HD pack" in
      F12, saved in `hd_pack`). The game only uses F10 in debug mode: the host intercepts it and
      does not pass it on
- [x] **Widescreen without black bars**: sides filled with a blurred background or an illustration
- [ ] **Upscaled FLC cutscenes**
- [x] Game icon: `tucker.exe` (`assets/icon/dtr.rc` resource compiled with `rc` in `build.bat`) and
      window (`SDL_SetWindowIcon` with `assets/icon/dtr-256.png`). The launcher already has it

## 2. Sound

- [ ] High-quality MIDI music: SoundFont, optional Roland MT-32 mode
- [ ] Re-recorded music pack, loaded instead of the originals
- [ ] Cleaned-up speech (denoising, upscaling)
- [x] Separate volumes: master, music, speech, effects (F12 menu and launcher)

## 3. Modern quality of life

- [x] Show hotspots while holding Space
- [x] Skip dialogue lines with a click; speed up Bud's walking
- [x] Start on a saved game (`--charger N`): "Resume my game" and a Play button per save in the
      launcher; the engine loads the game through the game's own routine
- [x] Autosave; unlimited save slots with thumbnails
- [x] Gamepad: joystick cursor, verb wheel, inventory, F12 menu, button help card (Xbox, PlayStation,
      Nintendo names)
- [x] Always-on subtitles: `subtitles=on` setting (F12 menu, Game tab), F2 while playing

## 4. Languages and accessibility

- [x] Language choice at startup: the launcher recognises the version owned and builds the right one;
      F12 menu and bubbles in that version's language
- [ ] "Complete French translation" mod: the French CD release is only partly translated (verbs,
      objects and **voices** in French, but ~80% of the dialogue text in English); the mod completes
      `PT1TEXT.C` to `PT3TEXT.C` (`files/` folder) so the bubbles match the voices
- [x] Other versions (English, German, Spanish, Polish) in **this project**, not a fork.
      Findings (2026-12-05): each language has its own `TUCKER.EXE` (283 to 285 KB, shifted code);
      text lives in `.ENC` files (a plain XOR 0x80 of the `.C` files, same format); the Spanish
      release has no voices (text only). The recompiler is generic, but `runtime/` hard-codes the
      French version's addresses (~20 replaced functions, dozens of variables): it needs a per-version
      address table, found by byte signatures, and version detection at install time (`TUCKER.EXE` hash).
      Done (2026-12-06): per-version addresses (`tools/port_addr.py`), one build per version
      (`build_xx`), subtitles for the Spanish release, saves and mods tied to their version;
      see `docs/VERSIONS.md` (left: a full playthrough in each language)
- [ ] Community translations (other languages, same approach as the French mod)
- [ ] Larger fonts, high-contrast mode

## 5. Open to mods

- [x] `mods/` folder: each mod replaces images, sounds or text; stacked by priority, toggled one by
      one in the launcher
- [ ] Developer mode (on another key: F12 opens the settings): hotspots and walk paths, variables, jump to any location, captures
      (building on `tucker-viewer`)
- [ ] Access to game functions in C, following the `overrides.txt` / `overrides.c` model
- [x] Mod format documentation ([MODS.en.md](MODS.en.md))

## 6. Preservation and distribution

- [x] Legal setup: the launcher asks for the CD, folder or ISO, then generates and compiles
- [x] Game file hash check: the launcher recognises the version (MD5 of `TUCKER.EXE` and `INTRO.EXE`)
- [x] Strict `.gitignore`: `build/`, `frames*/`, `saves/`, `third_party/dl/`, anything from the ISO
- [ ] Web version (Emscripten), playable with the player's own files
- [x] User wiki: illustrated [complete guide](GUIDE.en.md), in French, English, German, Spanish and Polish
- [x] Updates in the launcher (Git clone): launcher and game engine separately, one-click rebuild
- [x] Bug reporting: GitHub issue form prefilled from the launcher (posted by the player, nothing sent automatically)
- [x] GitHub Release with the launcher built (`.github/workflows/release.yml`, on each `vX.Y.Z` tag)
- [x] Releases for Windows, x86_64 Linux and 64-bit ARM Linux, with the compiler, the translator and SDL2
- [ ] Updates from the Releases for players without Git (today: the launcher shows its version and a link
      to the releases page)
- [x] Technical wiki based on `ANALYSE_TUCKER.md`: [technical documentation](TECHNIQUE.en.md) and [game analysis](ANALYSE.en.md) (formats, cutscene language, structures)
- [ ] README with a before/after gallery (slider, GIF or video)

## 7. Linux, Steam Deck and resource use

It is a game from 1996: it must not bring any machine to its knees, whether Windows, Linux or a handheld.

**Measurements (2026-12-05, i5-14600KF, RTX 5070, windowed):**

| | CPU (of one core) | RAM | GPU |
|---|---|---|---|
| Launcher, before | 11% all the time | 137 MB | 2% |
| Launcher, now | 0% idle, a few % while animating | 137 MB | 0% idle |
| Game (sharp or CRT filter) | ~20% | ~165 MB | 1% |
| Game (xBR filter) | ~20% | ~165 MB | 4.6% |
| Game now, still screen (sharp, CRT; HD pack) | 1 to 3% | 166 to 170 MB | 0.3% |
| Game now (xBR filter, HD pack) | ~2% | 170 MB | 1.5% |
| Intro now | ~1% (55% before) | 168 MB | — |

- [x] Launcher: the banner slideshow freezes when the window is in the background, while the game
      runs, and after one minute without input (no more redraws)
- [x] Game: wait by sleeping instead of spinning (vsync, next tick, the original game's wait
      loops), target < 5% of one core on a still screen
- [x] Game: no rendering when nothing changes (still screen, minimized or hidden window)
- [x] RAM: target < 256 MB for the game, even with an HD pack (load HD backgrounds on demand, free
      those of rooms left behind)
- [x] Linux: `Makefile` (gcc) and `build_zig.sh` (zig, no `make` or development packages)
- [x] Launcher on Linux: file dialogs (zenity, kdialog), ISO mounting (`udisksctl`), opening folders
      (`xdg-open`), settings in `~/.config`; the AppImage opens it, linked against glibc 2.28 *(in
      testing; no music on Linux yet)*
- [x] Steam Deck: 1280×800 fullscreen and "smooth" filter by default, gamepad (see section 3); Steam's
      keyboard (Steam + X) to name saves, no in-game keyboard. Still to try on a real Deck
- [x] Packages: x86_64 and aarch64 AppImages (without the game files), added as a "non-Steam game"
- [x] AppImage catalog ([appimage.github.io](https://appimage.github.io)): test passed with v0.3.3
      (fallback SDL2 and `libxkbcommon-x11` shipped, see [PORTABLE](PORTABLE.md))
- [ ] Update information in the AppImage (`.zsync`), for AppImageUpdate and AppImage managers:
      `appimagetool -u` when building, and the `.zsync` file published next to the AppImage in each
      Release (suggested by the AppImage catalog)
- [x] 64-bit ARM Linux (Raspberry Pi, ClockworkPi): OpenGL ES 3.0 fallback, tried on a Raspberry Pi
      Compute Module 5

## 8. Distribution: RecompLauncher

[RecompLauncher](https://github.com/elripalda/RecompLauncher) installs, updates and starts recomps
from their developers' GitHub releases, with the player's own copy; everything is described in a
`recomplauncher.json` shipped in the release ([developer guide](https://github.com/elripalda/RecompLauncher/blob/main/docs/DEVELOPERS.md)).
The player would drop their ISO or CD folder, a one-time prepare step would translate and compile,
then Play; on top of that: cloud saves and backups before every update, Big Picture mode with a
controller, one-click updates. Our own launcher stays for those who don't use it.

- [x] Check that a DOS recomp is accepted in their catalog: yes, under the "PC" origin (545 games,
      DOS recomps among them); full study in [RECOMPLAUNCHER.md](RECOMPLAUNCHER.md) (French)
- [x] **Self-contained build** (prerequisite for everything else): translator in Rust (`dtr-recomp`) and
      zig shipped, the prepare step runs without MSVC, Python or capstone on the player's machine; our
      launcher uses them
- [x] Nothing from the game in releases: the translated code is generated on the
      player's PC
- [x] Write everything to `{data}` or `{install}`: `RECOMPLAUNCHER_DATA` for `settings.ini`, saved games,
      bug reports, saves, the CD copy and the log; the compiled game and mods stay in the game's folder
      (`recomplauncher` branch)
- [x] Read the ISO without mounting it (ISO 9660 reader in the prepare step): their Flatpak cannot
      mount anything; the CD zips (EN, ES, DE) too
- [ ] Releases without an installer, built by GitHub Actions on the GitHub mirror (done:
      `DoubleTroubleRecomp-vX.Y.Z.zip` for Windows, `…-Linux-x64.tar.xz`, `…-Linux-arm64.tar.xz` and the
      `x86_64` and `aarch64` AppImages, which run unpacked; their names suit RecompLauncher);
      `recomplauncher.json` at the top ready (`recomplauncher` branch), a release with it still to do
- [x] `recomplauncher.json`: `game` input (ISO, zip or folder), `prepare` (copy, translate and compile),
      `start`, saves, game settings (`config` / `settings`), buttons (`recomplauncher` branch)
- [ ] `dumps` hashes for the "verified copy" badge: only if Redump has the game
- [ ] Try it in RecompLauncher itself (developer tools are for verified developers only)
- [ ] `RECOMPLAUNCHER_MODE=bigpicture`: fullscreen and controller menus; `RECOMPLAUNCHER_PAD`: Xbox or
      PlayStation glyphs (same work as the Steam Deck)
- [x] Never self-update when `RECOMPLAUNCHER=1`

Order: engine stable in French → Linux → self-contained build → automatic releases → `recomplauncher.json`.

---

## Top 5 for the first public release

1. ~~Original ↔ HD toggle in game with F10~~ (done)
2. ~~Hotspot display~~ (done)
3. High-quality music
4. ~~Install from the user's CD, no game files in the repository~~ (done)
5. README with a before/after gallery
