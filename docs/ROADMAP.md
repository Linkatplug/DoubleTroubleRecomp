# DoubleTroubleRecomp : feuille de route

🇫🇷 **Français** · 🇺🇸 [English](ROADMAP.en.md)

Recompilation statique de *Bud Tucker in Double Trouble* (DOS, 1996) en C, pour redonner vie au jeu
sur les machines et les écrans d'aujourd'hui.

**Objectif :** un jeu beau et fluide sur grand écran, de 1080p à 4K (1440p minimum visé), à la cadence
d'origine (pas de course aux FPS).

**Règle d'or :** le dépôt ne contient aucun fichier du jeu. Tout ce qui est généré à partir de
TUCKER.EXE et INTRO.EXE reste local (`build/`). Les mods remplacent les fichiers à l'exécution, sans
jamais modifier les originaux.

---

## État actuel (2026-12-06)

- [x] Traducteur x86 vers C (`tools/recomp.py`, puis `dtr-recomp` en Rust, même C) : 960 fonctions pour
      TUCKER.EXE, 540 pour INTRO.EXE
- [x] Runtime : CPU, FPU, DOS/DOS4GW, VGA, PIT, hôtes SDL2 et headless
- [x] L'intro (Merit, titre, labo) tourne entièrement
- [x] Le jeu tourne : chambre de Bud, interface, verbes, déplacements
- [x] Son : mixeur SDL2, remplacement des fonctions AIL (bruitages, musique, voix)
- [x] Rendu OpenGL : filtres net, lissé, xBR et CRT, format 4:3, plein écran, synchro verticale
- [x] Menu de réglages en jeu (F12) et `settings.ini` partagé avec le launcher
- [x] Mods (`mods/`) et pack HD des décors (Upscayl ou outil au choix)
- [x] Launcher (Rust, en 5 langues) : jeu, prérequis, compilation, réglages, aperçu des filtres, sauvegardes, mods,
      mises à jour depuis main, rapports de bug envoyés en issue GitHub
- [x] Cinq versions du jeu (FR, EN US, DE, ES, PL) reconnues et compilées, menu F12 dans la langue du jeu
- [x] Guide complet en 5 langues, wiki
- [x] Première Release (v0.1.0) avec le launcher déjà compilé, construite par GitHub Actions
- [x] Sprites HD : personnages, objets, curseur (`tools/hd_export.py --planches --sprites`)
- [x] Compilation sans rien installer : traducteur en Rust et compilateur zig livrés ; le launcher s'en
      sert (`v0.2.0`)
- [x] Version visible : launcher (barre de titre), jeu (titre de la fenêtre), jeu compilé (launcher)
- [x] Messages hors launcher (`DoubleTroubleRecomp.bat`, AppImage) en 5 langues, `--langue`
- [x] Linux PC, Steam Deck et Linux ARM 64 bits : AppImage, OpenGL ES 3.0, manette *(en test)*
- [ ] Cinématiques : son en flux de l'intro, séquences *(en cours)*
- [ ] Partie complète de bout en bout, sans plantage

---

## 1. Visuel : « beau sur grand écran »

- [x] **Mise à l'échelle propre** : correction du format 4:3 (×1,2 en hauteur), image centrée,
      synchronisation verticale
- [ ] Logique à 46 Hz et affichage au rythme de l'écran (images intermédiaires)
- [x] **Filtres au choix** : net, lissé (facteur entier, bords adoucis), xBR, CRT
- [x] **Pack HD des décors** : décors agrandis (Upscayl ou outil au choix), chargés à la place des
      originaux, créés depuis le launcher
- [x] **Sprites HD** : personnages et objets (`.SPR`, `BUD_*`, `SCROBJ*`, `PANOBJS*`), couleurs
      suivant la palette du jeu, réglage séparé dans F12
- [ ] Sprites HD, défauts restants (encore « expérimental ») : rectangles autour de certaines
      animations, trait en travers de Bud, bords en escalier, icônes d'inventaire jamais en HD
- [x] **Basculement original ↔ HD en jeu avec F10**, avec un fondu (même effet que « Pack HD »
      dans F12, enregistré dans `hd_pack`). Le jeu n'utilise F10 qu'en mode débogage : l'hôte
      l'intercepte et ne la transmet pas
- [x] **Écran large sans bandes noires** : bords remplis par le décor flouté ou une illustration
- [ ] **Cinématiques FLC agrandies**
- [ ] Police HD pour les textes et les sous-titres
- [x] Icône du jeu : `tucker.exe` (ressource `assets/icon/dtr.rc` compilée avec `rc` dans `build.bat`)
      et fenêtre (`SDL_SetWindowIcon` avec `assets/icon/dtr-256.png`). Le launcher l'a déjà

## 2. Son

- [ ] Musique MIDI en haute qualité : banque de sons (SoundFont), mode Roland MT-32 en option
- [ ] Pack de musiques réenregistrées, chargées à la place des originales
- [ ] Voix nettoyées (débruitage, agrandissement)
- [x] Volumes séparés : général, musique, voix, bruitages (menu F12 et launcher)

## 3. Confort de jeu moderne

- [x] Afficher les zones cliquables en maintenant Espace
- [x] Passer les dialogues au clic ; accélérer les déplacements de Bud
- [x] Démarrer sur une sauvegarde (`--charger N`) : « Reprendre ma partie » et bouton Jouer par
      sauvegarde dans le launcher ; le moteur charge la partie par la routine du jeu
- [x] Sauvegarde automatique ; emplacements illimités avec miniature
- [x] Manette : curseur au joystick, roulette des verbes, inventaire, menu F12, carte d'aide des
      boutons (noms Xbox, PlayStation, Nintendo)
- [x] Sous-titres toujours affichés : réglage `subtitles=on` (menu F12, onglet Jeu), F2 en cours de partie

## 4. Langues et accessibilité

- [x] Choix de la langue au lancement : le launcher reconnaît la version possédée et compile la bonne ;
      menu F12 et bulles dans la langue de cette version
- [ ] Mod « traduction française complète » : la version française du CD n'est traduite qu'en
      partie (verbes, objets et **voix** en français, mais ~80 % des textes de dialogue en anglais) ;
      le mod complète `PT1TEXT.C` à `PT3TEXT.C` (dossier `files/`) pour que les bulles suivent les voix
- [x] Autres versions (anglaise, allemande, espagnole, polonaise) dans **le même projet**, pas un fork.
      Constat (2026-12-05) : chaque langue a son propre `TUCKER.EXE` (283 à 285 Ko, code décalé) ;
      les textes y sont dans des `.ENC` (simple XOR 0x80 des `.C`, même format) ; la version
      espagnole n'a pas de voix (texte seul). Le recompilateur est générique, mais `runtime/` code en dur
      les adresses de la version française (~20 fonctions remplacées, des dizaines de variables) :
      il faut une table d'adresses par version, retrouvée par signature d'octets, et la détection de
      la version à l'installation (empreinte de `TUCKER.EXE`).
      Fait (2026-12-06) : adresses par version (`tools/port_addr.py`), une compilation par version
      (`build_xx`), sous-titres de la version espagnole, parties et mods liés à leur version ;
      voir `docs/VERSIONS.md` (reste : partie complète dans chaque langue)
- [ ] Traductions de la communauté (autres langues, même principe que le mod français)
- [ ] Polices agrandies, mode contraste élevé

## 5. Ouvert aux mods

- [x] Dossier `mods/` : chaque mod remplace des images, des sons ou des textes ; empilés par
      ordre de priorité, activables un par un dans le launcher
- [ ] Mode développeur (sur une autre touche : F12 ouvre les réglages) : zones et chemins de marche, variables, saut vers un lieu, captures
      (repartir de `tucker-viewer`)
- [ ] Accès aux fonctions du jeu en C, sur le modèle de `overrides.txt` et `overrides.c`
- [x] Documentation du format des mods ([MODS.md](MODS.md))

## 6. Préservation et diffusion

- [x] Installation légale : le launcher demande le CD, le dossier ou l'ISO, puis génère et compile
- [x] Vérification des empreintes des fichiers du jeu : le launcher reconnaît la version (MD5 de `TUCKER.EXE` et `INTRO.EXE`)
- [x] `.gitignore` strict : `build/`, `frames*/`, `saves/`, `third_party/dl/`, tout ce qui vient de
      l'ISO
- [ ] Version web (Emscripten), jouable avec les fichiers du joueur
- [x] Wiki utilisateur : [guide complet](GUIDE.md) illustré, en français, anglais, allemand, espagnol et polonais
- [x] Mises à jour dans le launcher (clone Git) : launcher et moteur du jeu séparément, recompilation en un clic
- [x] Signalement de bug : formulaire d'issue GitHub pré-rempli depuis le launcher (publié par le joueur, pas d'envoi automatique)
- [x] Release GitHub avec le launcher compilé (`.github/workflows/release.yml`, à chaque tag `vX.Y.Z`)
- [x] Releases Windows, Linux x86_64 et Linux ARM 64 bits, avec le compilateur, le traducteur et SDL2
      (pré-releases `v0.2.0-test`)
- [ ] Mise à jour depuis les Releases pour qui n'a pas Git (aujourd'hui : le launcher affiche sa version et
      un lien vers la page des versions publiées)
- [x] Wiki technique tiré de `ANALYSE_TUCKER.md` : [documentation technique](TECHNIQUE.md) et [analyse du jeu](ANALYSE.md) (formats, langage des cinématiques, structures)
- [ ] README avec une galerie avant/après (curseur glissant, GIF ou vidéo)

## 7. Linux, Steam Deck et sobriété

C'est un jeu de 1996 : il ne doit mettre à genoux aucune machine, ni Windows, ni Linux, ni une console portable.

**Mesures (2026-12-05, i5-14600KF, RTX 5070, fenêtré) :**

| | CPU (d'un cœur) | RAM | GPU |
|---|---|---|---|
| Launcher, avant | 11 % en permanence | 137 Mo | 2 % |
| Launcher, maintenant | 0 % au repos, quelques % en animation | 137 Mo | 0 % au repos |
| Jeu (filtre net ou CRT) | ~20 % | ~165 Mo | 1 % |
| Jeu (filtre xBR) | ~20 % | ~165 Mo | 4,6 % |
| Jeu maintenant, écran fixe (net, CRT ; pack HD) | 1 à 3 % | 166 à 170 Mo | 0,3 % |
| Jeu maintenant (filtre xBR, pack HD) | ~2 % | 170 Mo | 1,5 % |
| Intro maintenant | ~1 % (55 % avant) | 168 Mo | — |

- [x] Launcher : le diaporama du bandeau se fige quand la fenêtre est en arrière-plan, pendant la
      partie et après une minute sans interaction (plus aucun redessin)
- [x] Jeu : attendre en dormant au lieu de boucler (attente de la vsync, du prochain tic, des
      boucles d'attente du jeu d'origine), objectif < 5 % d'un cœur à l'arrêt sur un écran
- [x] Jeu : pas de rendu quand rien ne change (écran fixe, fenêtre réduite ou masquée)
- [x] RAM : objectif < 256 Mo pour le jeu, même avec un pack HD (charger les décors HD à la demande,
      libérer ceux des lieux quittés)
- [x] Linux : `Makefile` (gcc) et `build_zig.sh` (zig, sans `make` ni paquets de développement)
- [x] Launcher sous Linux : dialogues de fichiers (zenity, kdialog), montage de l'ISO (`udisksctl`),
      ouverture des dossiers (`xdg-open`), réglages dans `~/.config` ; l'AppImage l'ouvre, lié avec la glibc
      2.28 *(en test ; pas encore de musique sous Linux)*
- [x] Steam Deck : plein écran 1280×800 et filtre « lissé » par défaut, manette (voir section 3) ;
      clavier de Steam (Steam + X) pour nommer les sauvegardes, pas de clavier dans le jeu. Reste à
      essayer sur un vrai Deck
- [x] Paquets : AppImage x86_64 et aarch64 (sans les fichiers du jeu), ajout comme « jeu non-Steam »
- [x] Catalogue AppImage ([appimage.github.io](https://appimage.github.io)) : test passé avec la v0.3.3
      (SDL2 et `libxkbcommon-x11` de secours livrées, voir [PORTABLE](PORTABLE.md))
- [ ] Information de mise à jour dans l'AppImage (`.zsync`), pour AppImageUpdate et les gestionnaires
      d'AppImage : `appimagetool -u` à la fabrication, et le fichier `.zsync` publié à côté de l'AppImage
      dans chaque Release (suggestion du catalogue AppImage)
- [x] Linux ARM 64 bits (Raspberry Pi, ClockworkPi) : repli OpenGL ES 3.0, essayé sur un Raspberry Pi
      Compute Module 5

## 8. Distribution : RecompLauncher

[RecompLauncher](https://github.com/elripalda/RecompLauncher) installe, met à jour et lance des
recomps depuis les releases GitHub de leurs développeurs, avec la copie du joueur ; tout se décrit
dans un `recomplauncher.json` livré dans la release ([guide développeur](https://github.com/elripalda/RecompLauncher/blob/main/docs/DEVELOPERS.md)).
Le joueur déposerait son ISO ou son dossier du CD, une étape de préparation traduirait et compilerait
une fois, puis Jouer ; en plus : sauvegardes dans le cloud et avant chaque mise à jour, mode Big
Picture à la manette, mises à jour en un clic. Notre launcher reste pour qui ne l'utilise pas.

- [x] Vérifier qu'une recomp DOS est acceptée dans leur catalogue : oui, origine « PC » (545 jeux, dont des
      recomps DOS) ; étude complète dans [RECOMPLAUNCHER.md](RECOMPLAUNCHER.md)
- [x] **Compilation autonome** (prérequis de tout le reste) : traducteur en Rust (`dtr-recomp`) et zig
      livrés, l'étape de préparation tourne sans MSVC, Python ni capstone chez le joueur ; notre launcher
      Windows s'en sert
- [x] Rien du jeu dans les releases : le code traduit est généré chez le joueur
- [x] Tout écrire dans `{data}` ou `{install}` : `RECOMPLAUNCHER_DATA` pour `settings.ini`, parties, rapports,
      sauvegardes, copie du CD, journal ; le jeu compilé et les mods restent dans le dossier du jeu
      (branche `recomplauncher`)
- [x] Lire l'ISO sans la monter (lecteur ISO 9660 dans l'étape de préparation) : leur Flatpak ne
      peut rien monter ; les zip du CD (EN, ES, DE) aussi
- [ ] Releases sans installateur, construites par GitHub Actions sur le miroir GitHub (fait :
      `DoubleTroubleRecomp-vX.Y.Z.zip` pour Windows, `…-Linux-x64.tar.xz`, `…-Linux-arm64.tar.xz` et les
      AppImage `x86_64` et `aarch64`, qui tournent décompressés ; leurs noms conviennent à RecompLauncher) ;
      `recomplauncher.json` à la racine prêt (branche `recomplauncher`), reste une release qui le contienne
- [x] `recomplauncher.json` : entrée `game` (ISO, zip ou dossier), `prepare` (copie, traduction et
      compilation), `start`, sauvegardes, réglages du jeu (`config` / `settings`), boutons (branche
      `recomplauncher`)
- [ ] Empreintes `dumps` pour le badge « copie vérifiée » : seulement si Redump a le jeu
- [ ] Essai dans RecompLauncher lui-même (outils développeur réservés aux développeurs vérifiés)
- [ ] `RECOMPLAUNCHER_MODE=bigpicture` : plein écran et menus à la manette ; `RECOMPLAUNCHER_PAD` :
      icônes Xbox ou PlayStation (même travail que le Steam Deck)
- [x] Jamais de mise à jour automatique quand `RECOMPLAUNCHER=1`

Ordre : moteur stable en FR → Linux → compilation autonome → releases automatiques → `recomplauncher.json`.

---

## Top 5 pour la première version publique

1. ~~Basculement original ↔ HD en jeu avec F10~~ (fait)
2. ~~Affichage des zones cliquables~~ (fait)
3. Musique en haute qualité
4. ~~Installation à partir du CD de l'utilisateur, sans fichiers du jeu dans le dépôt~~ (fait)
5. README avec une galerie avant/après
