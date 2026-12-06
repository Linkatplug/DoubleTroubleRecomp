# HD textures: export, upscale, retouch

🇫🇷 [Français](TEXTURES.md) · 🇺🇸 **English**

This tutorial shows how to replace the game's backgrounds (320×200), and its characters and objects
too ([section I](#i-hd-characters-and-objects-sprites)), with your own high-definition images: automatically with Upscayl, or by hand with the tool of your choice (another AI, a painting
program, room-by-room retouching). The images are made **on your PC, from your own copy of the
game**: the project downloads and distributes nothing.

<p align="center"><img src="images/textures-en.jpg" alt="The same corner of Bud's bedroom: original, Scale2x, Upscayl digital-art-4x, Upscayl high-fidelity-4x" width="900"></p>

## ⚡ In short

| I want… | Path | Time |
|---|---|---|
| To know what to do on my machine (Windows, Linux, Steam Deck, Raspberry Pi) | [2. Depending on your machine](#2-depending-on-your-machine) | 2 min |
| An HD pack right now, no settings | [A. Fully automatic (launcher + Upscayl)](#a-fully-automatic-launcher--upscayl) | 5 min |
| To pick Upscayl's settings myself | [B. Export](#b-export-the-original-backgrounds), then [C. Upscayl by hand](#c-upscale-with-upscayl-by-hand) | 15 min |
| To use another AI (chaiNNer, waifu2x, Topaz…) | [B](#b-export-the-original-backgrounds), then [D. Another tool](#d-upscale-with-another-tool) | varies |
| To redraw or fix some rooms | [E. Retouch by hand](#e-retouch-by-hand) | your own pace |
| Bud, the characters and the objects in HD too (⚠️ still buggy) | [I. HD characters and objects](#i-hd-characters-and-objects-sprites) | long |

Contents:

- [0. What can be replaced (and what can't yet)](#0-what-can-be-replaced-and-what-cant-yet)
- [1. Install Upscayl](#1-install-upscayl)
- [2. Depending on your machine](#2-depending-on-your-machine)
- [A. Fully automatic (launcher + Upscayl)](#a-fully-automatic-launcher--upscayl)
- [B. Export the original backgrounds](#b-export-the-original-backgrounds)
- [C. Upscale with Upscayl by hand](#c-upscale-with-upscayl-by-hand)
- [D. Upscale with another tool](#d-upscale-with-another-tool)
- [E. Retouch by hand](#e-retouch-by-hand)
- [F. Put the images in a mod](#f-put-the-images-in-a-mod)
- [G. Check in game](#g-check-in-game)
- [H. Combine several packs](#h-combine-several-packs)
- [I. HD characters and objects (sprites)](#i-hd-characters-and-objects-sprites)
- [The rules, in one table](#the-rules-in-one-table)
- [Troubleshooting](#troubleshooting)
- [Sharing your pack?](#sharing-your-pack)

---

## 0. What can be replaced (and what can't yet)

| Element | In HD? |
|---|---|
| **Room backgrounds** (`LOC01` to `LOC82`, 122 images) | ✅ yes, this is what the tutorial covers |
| Still pictures of the cutscenes and part screens (pyramid, maps, newspapers, "PART ONE"…, 24 images) | ✅ yes, exported and upscaled with the backgrounds |
| Characters (Bud, Fester…), animated objects, cursor, inventory | ✅ yes: [section I](#i-hd-characters-and-objects-sprites) |
| Action bar (background, verbs) and options panel (`PANEL1`, `PANEL2`) | ✅ yes, exported and upscaled with the backgrounds (**Action bar** box) |
| Text, speech bubbles, current action text | ❌ no (they stay the game's own) |

How it works, in one sentence: the game still runs at 320×200; on every frame, the engine finds the
background on screen and shows your HD image in its place, wherever the game hasn't drawn anything on
top. That's why **the HD image must keep exactly the same framing as the original**.

> In the picture at the top, the black square under the clock isn't an upscaling glitch: it's where
> the game draws the animated pendulum itself. In game, it's covered.

---

## 1. Install Upscayl

[Upscayl](https://upscayl.org) is a **free, open-source** program that upscales images with AI
(Real-ESRGAN). The launcher uses it to create an HD pack in one click. It is **not** bundled with the
project: install it yourself.

Creating a pack also needs **Python 3** (the launcher runs `tools/hd_export.py`): on Windows,
[python.org](https://www.python.org/downloads/), "Add python.exe to PATH" ticked; on Linux, `python3`, almost
always already installed. Without Python, the creation and export buttons are greyed out. **Playing with a
ready-made pack needs neither Upscayl nor Python.**

**You need:** a **Vulkan**-capable graphics card (NVIDIA, AMD or Intel from the last ten years, with
up-to-date drivers) and about 500 MB of disk space.

### Windows

1. Go to [upscayl.org](https://upscayl.org) → **Download** → **Windows**.
2. Run the `upscayl-…-win.exe` installer and keep the suggested folder.
3. Open Upscayl once to check that it starts, then close it.
4. In the launcher, **Mods & HD backgrounds** card, click **Refresh**: the yellow "Upscayl is not
   installed" box is replaced by the "Create an HD pack with Upscayl" line, with the list of models.

The launcher looks for Upscayl here, in this order:

| Location | When |
|---|---|
| environment variable `UPSCAYL_BIN` | full path of `upscayl-bin.exe`, if you put it somewhere else |
| `C:\Program Files\Upscayl\` | "for all users" install |
| `C:\Program Files (x86)\Upscayl\` | same, older location |
| `%LOCALAPPDATA%\Programs\Upscayl\` | "just for me" install (the most common case) |

The file it looks for is `resources\bin\upscayl-bin.exe` inside that folder.

> Upscayl installed elsewhere (Microsoft Store, portable version, another drive): create the
> `UPSCAYL_BIN` environment variable with the full path of `upscayl-bin.exe` (Start → "environment
> variables" → User variables → New), then restart the launcher.

### Linux (PC)

Upscayl exists for Linux as a `.deb`, an AppImage and on Flathub. The launcher (opened by the game's AppImage)
and `tools/hd_export.py` look for it here, in order:

| Location | When |
|---|---|
| `UPSCAYL_BIN` environment variable | full path of `upscayl-bin` |
| `/opt/Upscayl/resources/bin/upscayl-bin` | Upscayl's `.deb` package (Debian, Ubuntu, Mint…): **the simplest** |
| `upscayl-bin` in the `PATH` | installed or linked by hand (`~/.local/bin`, `/usr/local/bin`…) |

**Upscayl AppImage or Flatpak**: their `upscayl-bin` is locked inside. For the AppImage, extract it once,
then give the path to the game:

```sh
./Upscayl-*-linux.AppImage --appimage-extract            # creates squashfs-root/
UPSCAYL_BIN="$PWD/squashfs-root/resources/bin/upscayl-bin" ./DoubleTroubleRecomp-*-x86_64.AppImage
```

(The variable must be given at every launch: make a small script of it, or rather install the `.deb`.)

### Steam Deck

The Deck has a Vulkan graphics card: Upscayl works there, in **Desktop Mode**. SteamOS does not install
`.deb` packages: take **Upscayl's AppImage** and follow the method above (extraction, then `UPSCAYL_BIN`), in
Konsole. **Not yet tried on a real Deck.** The simplest is still to create the pack on a PC and copy it
([section 2](#2-depending-on-your-machine)).

### Raspberry Pi, ClockworkPi (ARM)

Upscayl does not exist for ARM. In the launcher, choose the **Processor** method at **×2** (built-in
Scale2x, with no AI or graphics card), or create the **×2** pack on a PC (Windows or Linux) and copy it. ×2
takes 4 times less memory than ×4: the right size for a Pi.

### Without a compatible graphics card

Upscayl won't work, but you can:

- use the built-in **Scale2x** upscaling, without AI (picture no. 2 at the top of the page):
  `python tools\hd_export.py GAME_FOLDER mods\scale2x\hd --echelle 4` (on Linux:
  `python3 tools/hd_export.py GAME_FOLDER ~/.local/share/DoubleTroubleRecomp/mods/scale2x/hd --echelle 4`);
- upscale with another tool (section D) or an online service, following the rules.

---

## 2. Depending on your machine

| Machine | Create the pack | Where mods go |
|---|---|---|
| **Windows** | Launcher + Upscayl + Python: [A](#a-fully-automatic-launcher--upscayl) (automatic) or [B to F](#b-export-the-original-backgrounds) (any tool) | `mods\` in the extracted game folder |
| **Linux PC** | The same: the AppImage opens the same launcher; Upscayl for Linux ([section 1](#linux-pc)) and `python3` | `~/.local/share/DoubleTroubleRecomp/mods/` |
| **Steam Deck** | In Desktop Mode, as on a Linux PC ([section 1](#steam-deck), not yet tried); or on a PC, then copy | `~/.local/share/DoubleTroubleRecomp/mods/` |
| **Raspberry Pi, ClockworkPi** | Launcher, Processor method ×2; or on a PC at ×2, then copy | `~/.local/share/DoubleTroubleRecomp/mods/` |

**Copying a pack from one machine to another.** A pack is a folder: copy it **whole** (for instance
`hd_upscayl`, with its `mod.ini` and its `hd` folder) into the other machine's mods folder (USB stick,
network, SD card), then **Refresh** in the launcher. It must come from the **same game version**: a pack from
the French version only works with the French version. On Linux, the `~/.local` folder is hidden: in the
file manager, **Ctrl+H** shows it.

**Without the launcher**, everything is done on the command line with `tools/hd_export.py` (Python 3), in the
extracted game folder (Windows), in the `.tar.xz` archive, or in `~/.local/share/DoubleTroubleRecomp/` (Linux,
once the AppImage has opened the launcher):

| Goal | Windows | Linux, Steam Deck, Raspberry Pi |
|---|---|---|
| Automatic pack (Upscayl) | `python tools\hd_export.py C:\Games\TUCKER mods\hd_upscayl\hd --upscayl digital-art-4x` | `python3 tools/hd_export.py ~/Games/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/hd_upscayl/hd --upscayl digital-art-4x` |
| Export the original images | `python tools\hd_export.py C:\Games\TUCKER mods\_decors_originaux` | `python3 tools/hd_export.py ~/Games/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/_decors_originaux` |
| Scale2x, no AI | `python tools\hd_export.py C:\Games\TUCKER mods\scale2x\hd --echelle 4` | `python3 tools/hd_export.py ~/Games/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/scale2x/hd --echelle 4` |

Add `--sans-decors --planches --sprites` for characters and objects ([section I](#i-hd-characters-and-objects-sprites),
`numpy` needed too). The game without the launcher takes mods from that same folder, and the pack is set in
game with **F12** (Display tab) and **F10**.

---

## A. Fully automatic (launcher + Upscayl)

1. Install Upscayl ([section 1](#1-install-upscayl)).
2. Launcher → **Mods & HD backgrounds** card → "Create an HD pack".
3. **Method**:
   - **Upscayl (graphics card)**: the nicest result (neural network), but the graphics card works hard;
   - **Processor (Scale2x)**: no graphics card, no risk for the driver, suits the Raspberry Pi and small
     machines; smoothed edges, less detailed than with Upscayl. No Upscayl needed.
4. **Size**: ×2, ×3 (Upscayl only) or ×4. **×2 takes 4 times less memory** than ×4 while playing: recommended
   for a Raspberry Pi or a small graphics card. The game accepts any size.
5. With Upscayl: pick a **model** (see the table; every model installed in Upscayl is offered). Untick **One
   model for everything** to pick a model per part (composed pack in `mods\hd_perso`). Tick **Modest graphics
   card** if the screen goes black or the card is small: 256 px pieces instead of 384, 1.5 s pauses instead
   of 0.5 s.
6. Leave **Backgrounds**, **Cutscenes** and **Action bar** ticked; **Characters and objects** (experimental,
   unticked by default) adds the HD sprites (much longer, see [section I](#i-hd-characters-and-objects-sprites)).
   Then **Create pack**.
7. Wait. The **progress bar** moves piece by piece (the log, **Log** button, gives the details). **Close games,
   videos and 3D applications meanwhile**: Upscayl puts a heavy load on the graphics card (see "Why in pieces"
   below and [troubleshooting](#troubleshooting)).
8. The pack appears in the mod list: `hd_upscayl` for the default model, `hd_upscayl_<model>` for the others,
   with `_x2` or `_x3` for a size other than ×4; `hd_processeur_x2` or `_x4` for the Processor method.
   "+ HD sprites", "+ action bar" and "Repair" reuse the pack's method and size.
6. Make sure **Enable mods**, **HD pack** and **Backgrounds** (and **Characters and objects**) are
   ticked, then **PLAY**.

<p align="center"><img src="images/launcher-en-carte-mods.jpg" alt="Launcher's Mods & HD backgrounds card" width="900"></p>

| Model | Look | For |
|---|---|---|
| `digital-art-4x` (default) | clean flat colours, sharp outlines, "cartoon" look | most players |
| `high-fidelity-4x` | very close to the original, keeps the pixel texture | purists |
| `ultramix-balanced-4x` | softer middle ground | in between |
| `ultrasharp-4x` | very sharp, may enhance flaws | experiments |
| `remacri-4x` | detailed, designed for photos | experiments |
| `upscayl-standard-4x`, `upscayl-lite-4x` | general purpose; "lite" is faster | modest PCs |

**Why in pieces.** Upscayl has no pause or throttle: once a picture is started, it runs all its tiles without
letting go. A 1024×1024 character sheet thus kept the graphics card busy for long seconds in a row, enough for
the driver to reset (black screens, card error), even on a recent card. The launcher therefore cuts every
large picture into pieces, with an overlapping margin it removes when stitching back (no seam), and sends them
**in batches** (16 pieces per Upscayl run, 8 with "Modest graphics card"), at low priority, with a pause after each
batch. Batches matter: every Upscayl run costs about ten processor cores for 1.5 s (preparing its programs for
the card, loading the model); one run per piece made the processor hot and the pack last hours.

**Stop at the first problem, then resume.** On some recent cards (tried on an RTX 5070), Upscayl can cause
graphics memory errors: the driver resets (black screens), sometimes without coming back. The launcher
therefore stops **at the first failed piece**, or **as soon as the Windows log reports a graphics driver error**
(`nvlddmkm`, `Display`), checked after every batch. It then runs nothing more on the card. Pictures already done
are kept: run **Create pack** again (same settings) or **Complete the HD sprites** to resume at the first
missing picture. If it happens again: **Modest graphics card**, another model (`upscayl-lite-4x`), an
up-to-date graphics driver, or the **Processor** method.

**Pictures that take the driver down.** On an RTX 5070, Upscayl took the driver down at once (black screens,
nothing in the Windows log), always on the same character sheets (`A35_03`, `A35_05`, `A35_06`, strips of about
1024×135). Before each batch, the launcher writes its pictures in the pack (`hd\.upscayl_en_cours`) and erases
the note afterwards. If it finds the note on the next run, the previous run stopped dead during these pictures:
they are then upscaled **by the processor** (Scale2x), and the rest goes on with Upscayl. Such a crash
therefore costs **one restart per faulty picture**, never two.

**×2 models (to add yourself).** The models shipped with Upscayl are all ×4. For a ×2 pack, Upscayl computes
at ×4 then shrinks: the graphics card works as hard as for ×4 (only the final pack is lighter). A true ×2
model computes about 4 times less: for instance `realesr-animevideov3-x2`, shipped with
[Real-ESRGAN-ncnn-vulkan](https://github.com/xinntao/Real-ESRGAN-ncnn-vulkan/releases) (BSD-3 licence). An
ncnn model is two files, `.param` and `.bin`: drop them into Upscayl's `models` folder (next to
`digital-art-4x.param`), then **Refresh** in the launcher. It shows up in the list, and the launcher recognises
it by its name ("x2", "x3") to run it at the right scale. Result not guaranteed: these models target
animation, try them on the backgrounds first.

You can create several packs and switch between them with their checkbox in the mod list (tick only
one at a time, otherwise the last one in alphabetical order is shown).

Without the launcher, on the command line, it's the same thing:

```
python tools\hd_export.py "C:\Games\TUCKER" mods\hd_upscayl\hd --upscayl digital-art-4x
python3 tools/hd_export.py ~/Games/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/hd_upscayl/hd --upscayl digital-art-4x
```

(the first line on Windows, the second on Linux.)

---

## B. Export the original backgrounds

To work with your own tool, you first need the original backgrounds as PNG files.

**With the launcher** (Windows or Linux): **Mods & HD backgrounds** card → **Export original images**. The 122
backgrounds and the 24 cutscene pictures land in `mods\_decors_originaux\`, then the characters and objects in its `SHEETS\` and
`SPRITES\` subfolders (2-3 minutes, see section I); the folder opens by itself at the end.

**Without the launcher**, on the command line:

```
python tools\hd_export.py "C:\Games\TUCKER" mods\_decors_originaux
python3 tools/hd_export.py ~/Games/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/_decors_originaux
```

(Windows, then Linux.) Add `--sans-decors --planches --sprites` for characters and objects (`numpy` needed).

What you get:

- 122 PNG files at **320×200**, named after the game's backgrounds: `LOC01.png`, `LOC02.png`…
- Rooms wider than the screen come in **several pieces**: `LOC03A` + `LOC03B`, `LOC15A` to `LOC15D`,
  and so on. The game puts them side by side and scrolls; treat them as separate images, but with
  **the same tool and the same settings** to avoid a visible seam.
- The bottom of the image (the strip under the background, often black or plain) is part of the
  image: keep it.

The folder name starts with `_`: the game ignores it, so it will never show by mistake. Don't work
directly in it: the next export overwrites it.

---

## C. Upscale with Upscayl by hand

Useful to set Upscayl up yourself (custom model, another scale, a chosen graphics card…).

1. Open Upscayl.
2. Turn on **Batch Upscayl** (process a whole folder).
3. **Step 1**: pick the `mods\_decors_originaux` folder.
4. **Step 2**: pick a model (see the table in section A).
5. In **Settings**:
   - **Image Scale**: `4` (320×200 → 1280×800);
   - **Save Image As**: `PNG`;
   - leave compression at `0`.
6. **Step 3**: output folder, for example a new `mods\my_pack\hd` folder (see
   [section F](#f-put-the-images-in-a-mod) to create it from the launcher).
7. **Upscayl**, and wait.

### ⚠️ Restore the original names

Depending on its version, Upscayl adds the scale and model to file names
(`LOC01_upscayl_4x_digital-art-4x.png`). The game looks for **exactly** `LOC01.png`. If your files
already have the right name, skip this step. Otherwise, in the output folder, right-click → **Open in
Terminal** (PowerShell), then:

```powershell
Get-ChildItem *.png | Rename-Item -NewName { $_.Name -replace '_upscayl.*\.png$', '.png' }
```

On Linux, in a terminal opened in that folder:

```sh
for f in *_upscayl*.png; do mv "$f" "${f%%_upscayl*}.png"; done
```

Then check that only names like `LOC01.png`, `LOC03A.png`… are left.

---

## D. Upscale with another tool

Any tool that outputs PNG files works: [chaiNNer](https://chainner.app), waifu2x, command-line
Real-ESRGAN, Topaz Gigapixel, Photoshop "Super Resolution", an online service… Start from the folder
exported in [B](#b-export-the-original-backgrounds) and follow these points:

- **×4** preferably (1280×800). ×2 (640×400) or ×8 (2560×1600) work too: what matters is keeping the
  **16:10 ratio**;
- **no cropping**, no added border, no "fill" on the sides;
- pieces of one room (`A`, `B`, `C`, `D`) at **the same size**;
- **PNG** output (no JPG or WebP);
- **the same names** as the original files (see the renaming tip in C if your tool adds a suffix;
  adapt the `_upscayl.*` pattern to your tool).

> Tip: the game's backgrounds are drawings, not photos. Models made for anime, drawings or pixel art
> usually give better results than models made for photos.

---

## E. Retouch by hand

You can fix an upscaled image (a botched face, blurry text, a seam) or fully redraw a room in
[GIMP](https://www.gimp.org), [Krita](https://krita.org), Photoshop, Affinity, Aseprite…

**Starting from an upscaled image** (the easiest): open the PNG from your pack, retouch, then export
it **with the same name and the same size**.

**Starting from the original** to redraw:

1. Open `mods\_decors_originaux\LOCxx.png` (320×200).
2. Scale it ×4 **without smoothing** to get a sharp guide layer:
   - GIMP: *Image → Scale Image* → 1280×800, interpolation **None**;
   - Krita: *Image → Scale Image To New Size* → **Box** filter;
   - Photoshop: *Image → Image Size* → **Nearest Neighbor**.
3. Draw on a layer above it, keeping objects **exactly in place**.
4. Export as PNG (RGB, 8 bits, **non-interlaced**) with the original name, into your mod's `hd\`
   folder.

What to respect while retouching:

- **Don't move anything**: doors, objects, floor and walls stay where they are. The game keeps
  computing Bud's movements, clickable areas and animated objects on the original background; an
  element moved in the HD image would no longer be where the game thinks it is.
- **Don't cover animated areas**: where the game draws an animated object with its own background
  (clock, lamp, water…), the game has the last word.
- Colours are free: lighting, mood, saturation, anything goes. The game's fades (entering a room,
  night) apply to your image automatically.

A mod doesn't need all 122 images: **a single retouched image is enough**. Missing backgrounds stay
at 320×200 (or come from another pack, see [H](#h-combine-several-packs)).

---

## F. Put the images in a mod

The game only reads images placed in a **mod**:

```
mods\
  my_pack\
    mod.ini          name, author, description (shown in the launcher)
    hd\
      LOC01.png
      LOC02.png
      LOC03A.png
      …
```

**With the launcher** (Windows or Linux): **Mods & HD backgrounds** card → type a name in "Mod name" → **New mod**. The
`mods\<name>\hd\` folder and its `mod.ini` are created, and the `hd` folder opens. Drop your images
there, then **Refresh**: the mod appears with the number of HD images found.

**Without the launcher**, by hand: create the folders as above, in your machine's mods folder
([section 2](#2-depending-on-your-machine)). On Linux, for instance:

```sh
mkdir -p ~/.local/share/DoubleTroubleRecomp/mods/my_pack/hd
cp ~/my_images/*.png ~/.local/share/DoubleTroubleRecomp/mods/my_pack/hd/
```

On Windows, in Explorer: `mods` → new folder `my_pack` → new folder `hd` inside. `mod.ini` is optional:

```ini
[mod]
name=My retouched pack
author=Me
description=Backgrounds upscaled with chaiNNer, Bud's bedroom redrawn
```

The folder name must not start with `_` or `.` (otherwise it's ignored: handy to set a pack aside
without deleting it).

---

## G. Check in game

1. Launcher: **Refresh**, then check that your mod is ticked, along with **Enable mods**, **HD
   pack** and **Backgrounds**.
2. **Preview** card: it shows a room with your pack, using the same
   filters as the game. Tick **Compare** to see the original and your pack side by side, and untick
   **Zoom ×4** for the whole picture.
3. **PLAY**. In game, **F12** opens the settings: "Pack HD (mods)" turns the whole pack on or off,
   "Décors HD" (backgrounds) and "Personnages et objets HD" (characters and objects) only part of it:
   handy to compare with the original in the same room. The **F10** key switches directly between the
   original picture and the HD pack, with a fade.
4. To see what the engine found, tick **Verbose log** before playing, then open the **Log**: a line
   like `[mods] 0 fichier(s) remplacé(s), 122 image(s) HD` sums up what was loaded.

The **CRT** filter always shows the original image (it simulates a 1996 screen): switch to **Sharp**,
**Smooth** or **xBR** to see the pack.

---

## H. Combine several packs

- Several mods with HD images can be active at once. For a given background, **the last one in
  alphabetical order wins**.
- Example: a full pack `10_hd_upscayl` + your retouches `20_my_retouches` (a few rooms only). The
  retouched rooms come from `20_…`, all the others from `10_…`.
- To compare two full packs, tick only one at a time.

## I. HD characters and objects (sprites)

> ⚠️ **For now: HD backgrounds yes, HD sprites no.** HD backgrounds look good, but HD characters
> and objects (sprites) are still buggy: cut-off pictures, some characters don't show up. It is
> recommended to play with an HD pack **with "Characters and objects" unticked** (in the launcher,
> or in game with F12).

The pack can also contain **Bud, the other characters, the objects and the cursor** in HD. The engine
recognises them when the game draws them, and gives them the game's colours on every frame: fades,
night, each room's own palette.

**With the launcher:**

- **New pack**: next to the model, leave **Backgrounds** and **Characters and objects** ticked, then
  **Create pack**.
- **Existing background pack**: on its line, click **+ HD sprites** (or **Complete the HD sprites** if
  some are missing). The launcher reuses **that pack's model**.
- It takes **much longer** than the backgrounds: several thousand images (about 55 million pixels);
  the time depends mostly on the graphics card. The game stays playable
  meanwhile with what is already done: a sprite without an HD image stays the game's own.

> ⚠️ **One model per pack.** Two Upscayl models don't upscale colours the same way: an object upscaled
> with `digital-art-4x` on top of an `ultramix-balanced-4x` background would show, with a rectangle
> around it. The launcher always puts backgrounds and sprites of the same model in the same mod; by
> hand, do the same.

**From the command line** (needs `numpy`: `pip install numpy`):

```powershell
python tools\hd_export.py GAME_PATH mods\hd_upscayl\hd --sans-decors --planches --sprites --upscayl digital-art-4x
```

- `--planches` (sheets): the PCX sheets (Bud, room objects, inventory icons `PANOBJS1` to `3`: computer,
  map, notebook and picked-up objects, cursor);
- `--sprites`: the `.SPR` files (character animations). To try a single room first:
  `--sprites A01_*`;
- `--sans-decors` (no backgrounds): does not redo the backgrounds.

**Where the images go, and what you can retouch:**

| Folder | Contents | Retouching by hand |
|---|---|---|
| `hd\SHEETS\BUD_1.png`… | sheets cut up by the game, same framing as the 320×200 sheet (1280×800 at ×4) | yes, like a background: same size, and keep the transparency (alpha channel) |
| `hd\SPRITES\A01_04.png`… | frames of a `.SPR` file, laid out the way the engine expects | only without moving or resizing anything; an image of the wrong size is ignored ("à réexporter", re-export, in the log) |

**Turn off HD sprites but keep HD backgrounds**: launcher, **Characters and objects** box under
**HD pack**; or in game, **F12** → "Personnages et objets HD" (HD characters and objects).

Known limits: the bedroom's ceiling lamp and the clock's pendulum keep a rectangle: the original
background has a hole there, which the game fills with the object's own background, and the engine
cannot guess the missing background. For a hand-edited pack, the `png_alpha=1` key of `mod.ini` lets
your PNGs' transparency decide ([MODS.en.md](MODS.en.md), "Cutting objects out by hand"): erase the
object's background in the sheet, and fill the hole in the HD background image. The outlines of some
objects are slightly less fine than the backgrounds', because the object sheet has its own palette. HD
sprite edges follow the original sprite's shape, softened (not the PNG's alpha, often staircase-shaped
after upscaling): they stay at the precision of the original pixels; for a finer hand-drawn edge,
`png_alpha=1`.

---

## The rules, in one table

| Rule | Why |
|---|---|
| Same name as the original: `LOC01.png`, `LOC03A.png` | the game finds the image by its name |
| Same framing, whole image (bottom included) | the engine overlays the HD image pixel by pixel |
| **16:10** ratio (1280×800 recommended, 2560×1600 possible) | 320×200 scaled without distortion |
| Pieces of one room at the same size | they are put side by side |
| PNG RGB or RGBA, 8 or 16 bits, **non-interlaced** | format read by the engine; alpha is ignored |
| Nothing moved | clickable areas and movements stay those of the original background |
| In `mods\<name>\hd\`, folder not starting with `_` | otherwise the game ignores it |

---

## Troubleshooting

| Problem | Fix |
|---|---|
| The launcher says "Upscayl is not installed" but it is | Click **Refresh**. Otherwise Upscayl is in a non-standard place: `UPSCAYL_BIN` variable ([section 1](#1-install-upscayl)). On Linux, Upscayl's AppImage and Flatpak are not found by themselves: `.deb`, or `UPSCAYL_BIN` ([Linux](#linux-pc)). |
| "Create pack" and "Export" are greyed out | Python 3 is needed (Windows: python.org; Linux: `python3`) and a game found. |
| A pack copied from another machine does not show | Whole folder copied into the right mods folder ([section 2](#2-depending-on-your-machine)); **Refresh**; same game version (the launcher greys out a pack from another version). |
| Black or flickering screens while the pack is being made, or a frozen PC | The graphics driver failed under Upscayl's load. Close games and 3D apps, update the driver, then resume with **Repair** (below); the export stops by itself after three failures in a row. On a modest PC, pick `upscayl-lite-4x`. |
| Pictures are missing after a crash or an interrupted export | Failed pictures are removed from the pack (the game keeps the original). **Repair** button on the pack's line, or: `python tools\hd_export.py "C:\Games\TUCKER" mods\hd_upscayl\hd --reparer --upscayl <pack model>`. |
| The pack is created but stays empty / Vulkan error in the log | Update your graphics driver; open Upscayl on its own to check that it works. On a laptop with two GPUs, pick the dedicated one in Upscayl's settings. |
| The action bar or the cutscenes stay pixelated | The pack predates their addition (December 5, 2026): create it again with **Backgrounds**, **Cutscenes** and **Action bar** ticked (same model); for the bar alone, **+ action bar** button on the pack's line. Also check the **Action bar** box. |
| My image doesn't show in game | Exact name (`LOC01.png`, not `LOC01_upscayl…png`); `mods\<name>\hd\` folder; mod ticked; **HD pack** and **Backgrounds** ticked; a filter other than CRT; 16:10 image. |
| The image is offset or "bleeds" around characters | The framing changed (crop, border, ratio). Start again from the export and keep the whole image. |
| A vertical seam in the middle of a scrolling room | The `A`/`B`… pieces weren't processed the same way; redo them with the same tool and size. |
| Rectangle around an object (lamp, clock pendulum…) | The original background has a hole under the object, or the object replaces a piece of the background. Hand-edited pack: `png_alpha=1` in `mod.ini`, object background erased in the HD sheet, hole filled in the HD background ([section I](#i-hd-characters-and-objects-sprites), "Known limits"). |
| Characters and objects stay pixelated | The pack doesn't have HD sprites (yet): **+ HD sprites** button on its line ([section I](#i-hd-characters-and-objects-sprites)); check **Characters and objects**. Text always stays the game's own. |
| A rectangle or a different tint around an object | Backgrounds and sprites made with two different models: redo the sprites with the backgrounds' model, in the same mod. |
| Rooms load slowly, the game uses a lot of memory | Images beyond 2560×1600 cost memory with no visible gain: stay at ×4 (1280×800) or ×8. |
| I want the original back | Untick **HD pack** (or F10 / F12 in game); or rename the mod folder with a leading `_`. |

For everything else: [complete guide, Troubleshooting](GUIDE.en.md#16-troubleshooting) and [mod
technical details](MODS.en.md).

---

## Sharing your pack?

Upscaled images are **derived from the game's backgrounds**, which remain their authors' property.
That's why the project distributes no images and everything is made from **your** copy. Keep your
packs to yourself; to help someone else, share **the method** instead (tool, model, settings): anyone
can redo it in a few minutes with their own copy.
