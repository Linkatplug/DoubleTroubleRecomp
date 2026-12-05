# HD textures: export, upscale, retouch

🇫🇷 [Français](TEXTURES.md) · 🇺🇸 **English**

This tutorial shows how to replace the game's backgrounds (320×200) with your own high-definition
images: automatically with Upscayl, or by hand with the tool of your choice (another AI, a painting
program, room-by-room retouching). The images are made **on your PC, from your own copy of the
game**: the project downloads and distributes nothing.

<p align="center"><img src="images/textures-en.jpg" alt="The same corner of Bud's bedroom: original, Scale2x, Upscayl digital-art-4x, Upscayl high-fidelity-4x" width="900"></p>

## ⚡ In short

| I want… | Path | Time |
|---|---|---|
| An HD pack right now, no settings | [A. Fully automatic (launcher + Upscayl)](#a-fully-automatic-launcher--upscayl) | 5 min |
| To pick Upscayl's settings myself | [B. Export](#b-export-the-original-backgrounds), then [C. Upscayl by hand](#c-upscale-with-upscayl-by-hand) | 15 min |
| To use another AI (chaiNNer, waifu2x, Topaz…) | [B](#b-export-the-original-backgrounds), then [D. Another tool](#d-upscale-with-another-tool) | varies |
| To redraw or fix some rooms | [E. Retouch by hand](#e-retouch-by-hand) | your own pace |

Contents:

- [0. What can be replaced (and what can't yet)](#0-what-can-be-replaced-and-what-cant-yet)
- [1. Install Upscayl](#1-install-upscayl)
- [A. Fully automatic (launcher + Upscayl)](#a-fully-automatic-launcher--upscayl)
- [B. Export the original backgrounds](#b-export-the-original-backgrounds)
- [C. Upscale with Upscayl by hand](#c-upscale-with-upscayl-by-hand)
- [D. Upscale with another tool](#d-upscale-with-another-tool)
- [E. Retouch by hand](#e-retouch-by-hand)
- [F. Put the images in a mod](#f-put-the-images-in-a-mod)
- [G. Check in game](#g-check-in-game)
- [H. Combine several packs](#h-combine-several-packs)
- [The rules, in one table](#the-rules-in-one-table)
- [Troubleshooting](#troubleshooting)
- [Sharing your pack?](#sharing-your-pack)

---

## 0. What can be replaced (and what can't yet)

| Element | In HD? |
|---|---|
| **Room backgrounds** (`LOC01` to `LOC82`, 122 images) | ✅ yes, this is what the tutorial covers |
| Characters (Bud, Fester…), animated objects, cursor, inventory | 🚧 in development: they stay 320×200, drawn on top of the HD background |
| Text, speech bubbles, action panel | ❌ no (they stay the game's own) |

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

### Linux (for later)

Upscayl comes as an AppImage, a `.deb` and on Flathub. The game doesn't run on Linux yet (it's
planned, see the [roadmap](ROADMAP.en.md)); meanwhile, steps B to F work with Upscayl on Linux, then
copy the images to the Windows machine.

### Without a compatible graphics card

Upscayl won't work, but you can:

- use the built-in **Scale2x** upscaling, without AI (picture no. 2 at the top of the page):
  `python tools\hd_export.py GAME_FOLDER mods\scale2x\hd --echelle 4`;
- upscale with another tool (section D) or an online service, following the rules.

---

## A. Fully automatic (launcher + Upscayl)

1. Install Upscayl ([section 1](#1-install-upscayl)).
2. Launcher → **Mods & HD backgrounds** card → "Create an HD pack with Upscayl".
3. Pick a **model** (see the table), then **Create pack**.
4. Wait: a few seconds to a few minutes depending on the graphics card. The log (**Log** button, at
   the bottom) shows progress.
5. The pack appears in the mod list: `hd_upscayl` for the default model, `hd_upscayl_<model>` for the
   others.
6. Make sure **Enable mods** and **HD backgrounds** are ticked, then **PLAY**.

<p align="center"><img src="images/launcher-en-carte-mods.jpg" alt="Launcher's Mods & HD backgrounds card" width="900"></p>

| Model | Look | For |
|---|---|---|
| `digital-art-4x` (default) | clean flat colours, sharp outlines, "cartoon" look | most players |
| `high-fidelity-4x` | very close to the original, keeps the pixel texture | purists |
| `ultramix-balanced-4x` | softer middle ground | in between |
| `ultrasharp-4x` | very sharp, may enhance flaws | experiments |
| `remacri-4x` | detailed, designed for photos | experiments |
| `upscayl-standard-4x`, `upscayl-lite-4x` | general purpose; "lite" is faster | modest PCs |

You can create several packs and switch between them with their checkbox in the mod list (tick only
one at a time, otherwise the last one in alphabetical order is shown).

On the command line, it's the same thing:

```
python tools\hd_export.py "C:\Games\TUCKER" mods\hd_upscayl\hd --upscayl digital-art-4x
```

---

## B. Export the original backgrounds

To work with your own tool, you first need the original backgrounds as PNG files.

**With the launcher:** **Mods & HD backgrounds** card → **Export original backgrounds**. The 122
images land in `mods\_decors_originaux\` and the folder opens by itself.

**On the command line:**

```
python tools\hd_export.py "C:\Games\TUCKER" mods\_decors_originaux
```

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

**With the launcher:** **Mods & HD backgrounds** card → type a name in "Mod name" → **New mod**. The
`mods\<name>\hd\` folder and its `mod.ini` are created, and the `hd` folder opens. Drop your images
there, then **Refresh**: the mod appears with the number of HD images found.

**By hand:** create the folders as above. `mod.ini` is optional:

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

1. Launcher: **Refresh**, then check that your mod is ticked, along with **Enable mods** and **HD
   backgrounds**.
2. **Welcome to Barryville** card (the preview): it shows a room with your pack, using the same
   filters as the game.
3. **PLAY**. In game, **F12** opens the settings: "HD backgrounds" turns the pack on or off, to
   compare with the original in the same room.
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
| The launcher says "Upscayl is not installed" but it is | Click **Refresh**. Otherwise Upscayl is in a non-standard place: `UPSCAYL_BIN` variable ([section 1](#1-install-upscayl)). |
| The pack is created but stays empty / Vulkan error in the log | Update your graphics driver; open Upscayl on its own to check that it works. On a laptop with two GPUs, pick the dedicated one in Upscayl's settings. |
| My image doesn't show in game | Exact name (`LOC01.png`, not `LOC01_upscayl…png`); `mods\<name>\hd\` folder; mod ticked; **HD backgrounds** ticked; a filter other than CRT; 16:10 image. |
| The image is offset or "bleeds" around characters | The framing changed (crop, border, ratio). Start again from the export and keep the whole image. |
| A vertical seam in the middle of a scrolling room | The `A`/`B`… pieces weren't processed the same way; redo them with the same tool and size. |
| Some areas stay pixelated | Normal: the game draws there (animated object, character). HD sprites are in development. |
| Rooms load slowly, the game uses a lot of memory | Images beyond 2560×1600 cost memory with no visible gain: stay at ×4 (1280×800) or ×8. |
| I want the original back | Untick **HD backgrounds** (or F12 in game); or rename the mod folder with a leading `_`. |

For everything else: [complete guide, Troubleshooting](GUIDE.en.md#13-troubleshooting) and [mod
technical details](MODS.md) (in French).

---

## Sharing your pack?

Upscaled images are **derived from the game's backgrounds**, which remain their authors' property.
That's why the project distributes no images and everything is made from **your** copy. Keep your
packs to yourself; to help someone else, share **the method** instead (tool, model, settings): anyone
can redo it in a few minutes with their own copy.
