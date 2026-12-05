# DoubleTroubleRecomp: roadmap

🇫🇷 [Français](ROADMAP.md) · 🇺🇸 **English**

Static recompilation of *Bud Tucker in Double Trouble* (DOS, 1996) to C, to bring the game back to
life on today's machines and screens.

**Goal:** a game that looks great and runs smoothly on big screens, from 1080p to 4K (1440p minimum
target), at the original game speed (no chasing FPS).

**Golden rule:** the repository contains no game files. Everything generated from TUCKER.EXE and
INTRO.EXE stays local (`build/`). Mods replace files at runtime, never touching the originals.

---

## Current status (2026-12-05)

- [x] x86 → C translator (`tools/recomp.py`): 960 functions for TUCKER.EXE, 540 for INTRO.EXE
- [x] Runtime: CPU, FPU, DOS/DOS4GW, VGA, PIT, SDL2 and headless hosts
- [x] The intro (Merit, title, lab) runs fully
- [x] The game runs: Bud's bedroom, interface, verbs, walking
- [x] Sound: SDL2 mixer, AIL function overrides (effects, music, speech)
- [ ] Cutscenes: streamed intro audio, sequences *(in progress)*
- [ ] Settings menu (volumes, display)
- [ ] Graphics mod: upscaling

---

## 1. Visuals: "beautiful on a big screen"

- [ ] **Clean scaling**: 4:3 aspect correction (×1.2 vertical), centered image, vsync; game logic at
      46 Hz, display at the monitor's refresh rate
- [ ] **Selectable filters**: sharp pixels (integer scale), smooth (xBRZ, ScaleFX), CRT shader
- [ ] **HD pack**: backgrounds and sprites upscaled with AI then retouched, loaded instead of the
      originals
- [ ] **Original ↔ HD toggle** on a key (F1), with a crossfade
- [ ] **Widescreen without black bars**: sides filled with a blurred background or an illustration
- [ ] **Upscaled FLC cutscenes**
- [ ] HD font for text and subtitles

## 2. Sound

- [ ] High-quality MIDI music: SoundFont, optional Roland MT-32 mode
- [ ] Re-recorded music pack, loaded instead of the originals
- [ ] Cleaned-up speech (denoising, upscaling)
- [ ] Separate volumes: music, speech, effects

## 3. Modern quality of life

- [ ] Show hotspots while holding Space
- [ ] Double-click an exit to change location instantly
- [ ] Skip dialogue lines with a click; speed up Bud's walking
- [ ] Autosave; unlimited save slots with thumbnails
- [ ] Gamepad: joystick cursor, verb wheel
- [ ] Always-on subtitles

## 4. Languages and accessibility

- [ ] Language choice at startup (French, English, depending on the version owned)
- [ ] Community translations (text in the `.C` files)
- [ ] Larger fonts, high-contrast mode

## 5. Open to mods

- [ ] `mods/` folder: each mod replaces images, sounds or text; stacked by priority
- [ ] Developer mode (F12): hotspots and walk paths, variables, jump to any location, captures
      (building on `tucker-viewer`)
- [ ] Access to game functions in C, following the `overrides.txt` / `overrides.c` model
- [ ] Mod format documentation

## 6. Preservation and distribution

- [ ] Legal setup: on first launch, the engine asks for the CD or ISO, checks the hashes, then
      generates and compiles
- [ ] Strict `.gitignore`: `build/`, `frames*/`, `saves/`, `third_party/dl/`, anything from the ISO
- [ ] Web version (Emscripten), playable with the player's own files
- [ ] Technical wiki based on `ANALYSE_TUCKER.md` (formats, cutscene language, structures)
- [ ] README with a before/after gallery (slider, GIF or video)

---

## Top 5 for the first public release

1. Original ↔ HD toggle on a key
2. Hotspot display
3. High-quality music
4. Install from the user's CD, no game files in the repository
5. README with a before/after gallery
