**🇺🇸 English** · 🇫🇷 Français plus bas

Static recompilation of *Bud Tucker in Double Trouble* (DOS, 1996) to native C: the game runs on a modern
machine, on big screens, with HD backgrounds and mods. **You need your own copy of the game**: nothing from
the game is in these files. The game is translated and built on your machine, from your copy, in about a
minute, the first time only.

**TAG_DE_LA_VERSION fixes the controller's verb wheel in the German version.** Since v0.3.0, **the game installs and plays from [RecompLauncher](https://recomplauncher.com).**
Give it your CD (`.iso` image, `.zip` or folder): it sets up and builds the game, then **Play** starts it
directly, full screen. Our own launcher is still there, unchanged.

### Which file?

| Machine | File |
|---|---|
| 64-bit Windows | **DoubleTroubleRecomp-TAG_DE_LA_VERSION.zip** |
| 64-bit Linux PC, Steam Deck | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-x86_64.AppImage** (or `…-Linux-x64.tar.xz`, as a folder) |
| 64-bit ARM Linux: Raspberry Pi, ClockworkPi | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-aarch64.AppImage** (or `…-Linux-arm64.tar.xz`) |

With RecompLauncher there's nothing to pick: it takes the right file by itself.

**The game**: versions recognized: English (US), French, German, Spanish and Polish. The game is no longer
sold; it can be found on abandonware sites. With our launcher, give the CD's `TUCKER` folder (extract an
`.iso`, `.zip`, `.rar` or `.7z` first); RecompLauncher takes the `.iso` or `.zip` directly.

### How to start

- **With RecompLauncher**: install the game from its Catalog (or **Bring Your Games** with this release's
  folder), give your copy, wait about a minute, **Play**. Guide:
  [Playing with RecompLauncher](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/AVEC_RECOMPLAUNCHER.en.md).
- **Windows**: extract the zip (outside OneDrive), open **DoubleTroubleLauncher.exe**, choose the `TUCKER`
  folder, **Generate and build**, then **PLAY**.
- **Linux, Steam Deck (Desktop Mode), Raspberry Pi**: make the AppImage executable, open it: the launcher
  opens, then the same steps.

Full guide: [docs/GUIDE.en.md](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/GUIDE.en.md).

### What's new in TAG_DE_LA_VERSION

- Controller: the **verb wheel** (hold Y) now opens in the **German** version too (its CD names the verb file `INFOBRGR.TXT`).

### What's new in v0.3.0 (since v0.2.0)

*RecompLauncher*
- `recomplauncher.json` in every file of the release: one-click setup, the game's settings on its page
  (display, sound, game), saves backed up after every session, buttons for the mods folder, the game folder,
  bug reports and saves.
- The launcher's new `--prepare` and `--play` modes, without a window: they read the CD's `.iso` image or
  `.zip` directly (nothing to mount or extract), recognize the version, build the game, and rebuild it by
  themselves after an update, from the copy they kept.
- Under RecompLauncher, everything the game writes stays in the game's folder; no update check of our own.
- Full screen by default, and always in Big Picture mode.
- To make an HD pack, open `DoubleTroubleLauncher` from the game's folder (or add `--launcher` to the launch
  options).

*Controller and keyboard*
- **Left trigger** (LT, L2, ZL) does like Space and X: clickable areas, and skips the current line.
- **D-pad**: up = full screen (F11), down = subtitles (F2), right = HD pack (F10). The slow cursor is on the
  right stick.
- **Space** goes to the game again when the clickable areas are on: it skips the current line, as in 1996.
  **Esc** (short press on Select) skips the whole cutscene.
- Button help card updated.

*Fixes*
- Quitting the game normally no longer looks like a crash (exit code 0; the launcher no longer opens its log).

*Documentation*
- The default README is now in English (French in `README.fr.md`). New guide: playing with RecompLauncher.

**Not sure yet** (feedback welcome)
- RecompLauncher on **Linux**, the **Steam Deck** and in its **Flatpak**: setup tried on Linux (WSL), not yet
  inside RecompLauncher there.
- **HD sprites** (characters and objects) are still experimental: play with the HD pack and untick
  "Characters and objects".

Found a bug? In game, **F12 → Report a bug**.

---

### 🇫🇷 Français

Recompilation statique de *Bud Tucker in Double Trouble* (DOS, 1996) en C natif : le jeu tourne sur une
machine actuelle, en grand écran, avec décors HD et mods. **Il faut votre propre copie du jeu** : rien du jeu
n'est dans ces fichiers. Le jeu est traduit et compilé chez vous, à partir de votre copie, en une minute
environ, la première fois seulement.

**TAG_DE_LA_VERSION corrige la roulette des verbes à la manette dans la version allemande.** Depuis la v0.3.0, **le jeu s'installe et se lance depuis [RecompLauncher](https://recomplauncher.com).**
Donnez-lui votre CD (image `.iso`, `.zip` ou dossier) : il prépare et compile le jeu, puis **Jouer** le lance
directement, en plein écran. Notre launcher est toujours là, sans changement.

**Quel fichier ?**

| Machine | Fichier |
|---|---|
| Windows 64 bits | **DoubleTroubleRecomp-TAG_DE_LA_VERSION.zip** |
| Linux PC 64 bits, Steam Deck | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-x86_64.AppImage** (ou `…-Linux-x64.tar.xz`, en dossier) |
| Linux ARM 64 bits : Raspberry Pi, ClockworkPi | **DoubleTroubleRecomp-TAG_DE_LA_VERSION-aarch64.AppImage** (ou `…-Linux-arm64.tar.xz`) |

Avec RecompLauncher, rien à choisir : il prend tout seul le bon fichier.

**Le jeu** : versions reconnues : anglaise (US), française, allemande, espagnole et polonaise. Le jeu n'est
plus vendu ; on le trouve sur les sites d'abandonware. Avec notre launcher, donnez le dossier `TUCKER` du CD
(décompressez d'abord une `.iso`, un `.zip`, `.rar` ou `.7z`) ; RecompLauncher prend directement l'`.iso` ou
le `.zip`.

**Lancer**

- **Avec RecompLauncher** : installez le jeu depuis son Catalogue (ou **Importer vos jeux** avec le dossier de
  cette release), donnez votre copie, attendez une minute environ, **Jouer**. Guide :
  [Jouer avec RecompLauncher](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/AVEC_RECOMPLAUNCHER.md).
- **Windows** : décompressez le zip (ailleurs que dans OneDrive), ouvrez **DoubleTroubleLauncher.exe**,
  choisissez le dossier `TUCKER`, **Générer et compiler**, puis **JOUER**.
- **Linux, Steam Deck (mode Bureau), Raspberry Pi** : rendez l'AppImage exécutable, ouvrez-la : le launcher
  s'ouvre, puis mêmes étapes.

Guide complet : [docs/GUIDE.md](https://github.com/Linkatplug/DoubleTroubleRecomp/blob/main/docs/GUIDE.md).

**Nouveau dans TAG_DE_LA_VERSION**

- Manette : la **roulette des verbes** (Y maintenu) s'ouvre aussi dans la **version allemande** (son CD nomme le fichier des verbes `INFOBRGR.TXT`).

**Nouveautés de la v0.3.0 (depuis la v0.2.0)**

*RecompLauncher*
- `recomplauncher.json` dans chaque fichier de la release : configuration en un clic, réglages du jeu sur sa
  page (affichage, son, jeu), sauvegardes copiées après chaque partie, boutons vers le dossier des mods, le
  dossier du jeu, les rapports de bug et les sauvegardes.
- Nouveaux modes `--prepare` et `--play` du launcher, sans fenêtre : ils lisent directement l'image `.iso` ou
  le `.zip` du CD (rien à monter ni à décompresser), reconnaissent la version, compilent le jeu, et le
  recompilent seuls après une mise à jour, à partir de la copie gardée.
- Sous RecompLauncher, tout ce que le jeu écrit reste dans le dossier du jeu ; pas de recherche de mise à jour
  de notre côté.
- Plein écran par défaut, et toujours en mode Big Picture.
- Pour faire un pack HD : ouvrez `DoubleTroubleLauncher` depuis le dossier du jeu (ou ajoutez `--launcher` aux
  options de lancement).

*Manette et clavier*
- **Gâchette gauche** (LT, L2, ZL) : comme Espace et X, zones cliquables et réplique passée.
- **Croix** : haut = plein écran (F11), bas = sous-titres (F2), droite = pack HD (F10). Le curseur lent est
  sur le stick droit.
- **Espace** va de nouveau au jeu quand les zones cliquables sont activées : elle passe la réplique en cours,
  comme en 1996. **Échap** (appui court sur Select) passe toute la cinématique.
- Carte d'aide des boutons à jour.

*Corrections*
- Quitter le jeu normalement ne ressemble plus à un plantage (code de sortie 0 ; le launcher n'ouvre plus son
  journal).

*Documentation*
- Le README par défaut est en anglais (français dans `README.fr.md`). Nouveau guide : jouer avec RecompLauncher.

**Pas encore sûr** (vos retours sont les bienvenus)
- RecompLauncher sous **Linux**, sur le **Steam Deck** et dans son **Flatpak** : préparation essayée sous Linux
  (WSL), pas encore dans RecompLauncher sur ces systèmes.
- Les **sprites HD** (personnages et objets) restent expérimentaux : jouez avec le pack HD en décochant
  « Personnages et objets ».

Un bug ? En jeu, **F12 → Signaler un bug**.
