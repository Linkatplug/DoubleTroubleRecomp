**🇫🇷 Français** · 🇺🇸 English below

Recompilation statique de *Bud Tucker in Double Trouble* (DOS, 1996) en C natif : le jeu tourne
sur un PC actuel, en grand écran, avec décors HD et mods. **Le jeu original est nécessaire** :
rien du jeu n'est dans ce zip.

### Installer

1. Téléchargez **DoubleTroubleRecomp-v0.1.0.zip** ci-dessous et décompressez-le (évitez OneDrive).
2. Lancez **DoubleTroubleLauncher.exe** : il vérifie les outils (Python, Build Tools, SDL2),
   demande votre jeu (dossier `TUCKER` du CD ou image `.iso` ; une archive `.zip`/`.rar` se
   décompresse d'abord), puis compile le jeu chez vous.
3. **Jouer.**

Le launcher est déjà compilé : pas besoin de Rust. Guide complet :
[docs/GUIDE.md](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/GUIDE.md).

### Linux et Steam Deck (expérimental)

- **DoubleTroubleRecomp-v0.1.0-x86_64.AppImage** : rendez-la exécutable, puis ouvrez-la. Elle demande le
  dossier `TUCKER` du jeu, le compile (environ une minute, la première fois seulement), puis le lance.
  Rien à installer : SDL2 et OpenGL sont déjà sur le Steam Deck et sur les distributions de bureau. Sur le
  Deck, ajoutez-la à Steam comme « jeu non-Steam » : la manette est gérée.
- **DoubleTroubleRecomp-v0.1.0-Linux-x64.tar.xz** : la même chose en dossier ; lancez
  `./DoubleTroubleRecomp.sh`.

### Dans cette version

- Versions du jeu : française (ISO), et en test anglaise (US), allemande, espagnole, polonaise,
  reconnues automatiquement ([MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads)).
- Grand écran jusqu'en 4K, filtres net, lissé, xBR, CRT, format 4:3, bords flous en écran large.
- Pack HD des décors en un clic avec Upscayl ; sprites HD (expérimental) ; F10 compare avec l'original.
- Menu F12 dans la langue du jeu : volumes, affichage, sous-titres (F2), sauvegardes illimitées.
- Launcher en 5 langues : sauvegardes par version, mods, rapports de bug envoyés sur GitHub.

Cette version est une photo de l'état actuel, **stable, mais sans mise à jour automatique** :
pour les nouveautés, téléchargez la Release suivante. Un bug ? En jeu, F12 → Signaler un bug,
puis le bouton **Signaler** du launcher.

---

### 🇺🇸 English

Static recompilation of *Bud Tucker in Double Trouble* (DOS, 1996) to native C: the game runs on
a modern PC, on big screens, with HD backgrounds and mods. **The original game is required**:
nothing from the game is in this zip.

**Install**

1. Download **DoubleTroubleRecomp-v0.1.0.zip** below and extract it (avoid OneDrive).
2. Run **DoubleTroubleLauncher.exe**: it checks the tools (Python, Build Tools, SDL2), asks for
   your game (the CD's `TUCKER` folder or an `.iso` image; extract a `.zip`/`.rar` archive first),
   then builds the game on your PC.
3. **Play.**

The launcher is already built: no need for Rust. Full guide:
[docs/GUIDE.en.md](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/GUIDE.en.md).

**Linux and Steam Deck (experimental)**

- **DoubleTroubleRecomp-v0.1.0-x86_64.AppImage**: make it executable, then open it. It asks for the game's
  `TUCKER` folder, builds the game (about a minute, the first time only), then starts it. Nothing to
  install: SDL2 and OpenGL are already on the Steam Deck and on desktop distributions. On the Deck, add
  it to Steam as a "non-Steam game": the controller is supported.
- **DoubleTroubleRecomp-v0.1.0-Linux-x64.tar.xz**: the same as a folder; run `./DoubleTroubleRecomp.sh`.

**In this version**

- Game versions: French (ISO), and in testing English (US), German, Spanish, Polish, detected
  automatically ([MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads)).
- Big screens up to 4K, sharp, smooth, xBR and CRT filters, 4:3 format, blurred edges on wide screens.
- One-click HD background pack with Upscayl; HD sprites (experimental); F10 compares with the original.
- F12 menu in the game's language: volumes, display, subtitles (F2), unlimited saves.
- Launcher in 5 languages: saves per version, mods, bug reports sent to GitHub.

This version is a snapshot of the current state, **stable, but without automatic updates**: for new
features, download the next Release. Found a bug? In game, F12 → Report a bug, then the launcher's
**Report** button.
