# DoubleTroubleRecomp : compilation autonome, Linux et Steam Deck

Journal du chantier « portable » (branche `portable`) : choix faits, commandes, ce qui marche, ce qui reste.
Voir aussi la [feuille de route](ROADMAP.md), sections 7 et 8.

**Essais.** La liste de ce qui est vérifié et de ce qui reste à essayer, par machine, est dans
[ESSAIS_A_FAIRE.md](ESSAIS_A_FAIRE.md). Chaque session la tient à jour après un essai, et on la relit avant un tag.

**Buts.**

1. **Compilation autonome** : le joueur n'installe ni Python, ni capstone, ni MSVC, ni SDL2. Le traducteur et un
   compilateur sont livrés avec le projet.
2. **Linux** : construction sans `build.bat`, launcher natif.
3. **Steam Deck** : plein écran 1280×800, manette, clavier virtuel, filtre léger.

**Règle.** Le jeu produit par la nouvelle chaîne doit être *identique* à celui de MSVC : mêmes images et même son,
octet pour octet, sur les scénarios d'essai ci-dessous.

---

## Essai de non-régression : `tools/essai_images.sh`

L'hôte sans affichage (`tucker_headless`) tourne en temps virtuel déterministe : deux compilations correctes du même
C donnent les mêmes images BMP et le même WAV. Le script rejoue six scénarios :

| Scénario | Contenu |
|---|---|
| `intro` | intro complète (4 200 images, une sur 60) et son mixé (`intro.wav`) |
| `jeu` | début du jeu, deux clics (40 images) |
| `p01`, `p03`, `p05`, `p07` | parties `SAVEGM.01/03/05/07` (lieux 1, 6, 15, 32 ; 20 images chacune) |

```sh
sh tools/essai_images.sh build/tucker_headless.exe build/essai_msvc     # Windows (Git Bash)
sh tools/essai_images.sh build/tucker_headless build/essai_linux        # Linux
sh tools/essai_images.sh --comparer build/essai_msvc build/essai_linux  # 191 fichiers (BMP + WAV)
```

Les sauvegardes viennent de `saves/` (jamais dans le dépôt) ; il faut au moins `SAVEGM.01`, `03`, `05` et `07`.
La référence MSVC est reproductible : deux exécutions donnent 0 différence.

---

## Mesures de référence (MSVC, 2026-12-06)

i5-14600KF (20 fils), Windows 11, version française.

| Étape | Temps |
|---|---|
| `build.bat` complet (traduction + compilation, `/MP`) | 6,5 s |
| dont traduction Python (`recomp.py`, TUCKER + INTRO) | 2,0 s |
| C généré | 5,6 Mo (TUCKER) + 2,6 Mo (INTRO) |

---

## Linux : `Makefile`

```sh
make gen CD=/chemin/vers/TUCKER    # traduit (python3 + capstone) puis compile
make -j"$(nproc)"                  # compile sans retraduire (C déjà dans build/gen_*)
make VER=en -j"$(nproc)"           # autre version : build_en/
```

Dépendances : un compilateur C (gcc ou clang), `make`, `pkg-config`, SDL2 (`libsdl2-dev`), OpenGL (Mesa).
Sorties : `build/tucker` et `build/tucker_headless` (objets dans `build/obj-unix/`, à côté de ceux de MSVC).

Options de compilation : `-O2 -fwrapv -fno-strict-aliasing`. Le C traduit suppose l'arithmétique et la mémoire
« à la x86 », comme MSVC qui n'exploite ni le débordement signé ni l'aliasing strict.

### Résultats (WSL2, Ubuntu 24.04, gcc 13.3)

- Compilation (le C généré sous Windows est réutilisé tel quel) : **5,1 s** avec `make -j20`, 4 avertissements
  bénins (`-Wformat-truncation`).
- `tucker_headless` : **191 fichiers identiques** à la référence MSVC (intro, son, jeu, 4 parties).
- `tucker` sous WSLg : fenêtre SDL, OpenGL 4.5 (Mesa llvmpipe), son, chargement d'une partie.
- `settings.ini` est lu dans `$XDG_CONFIG_HOME/DoubleTroubleRecomp/` ou `~/.config/DoubleTroubleRecomp/`.

### Corrections du runtime

- **`dos.c`, `lseek` (int 21h, AH=42h)** : le décalage CX:DX est signé sur 32 bits. Il était converti en `long`,
  qui fait 32 bits avec MSVC mais 64 bits sous Linux. Un recul (`SEEK_CUR` négatif) devenait un saut de 4 Go en
  avant, et l'écran du jeu restait noir. Il passe maintenant par `int32_t`.
- **`main.c`, pile de 64 Mo** : le C traduit empile un appel C par appel x86. Sous Windows, `/STACK:67108864`
  réserve la pile. Ailleurs, le fil principal n'a que `ulimit -s` (8 Mo), alors le jeu tourne dans un fil
  `pthread` doté d'une pile de 64 Mo. Essai : identique même avec `ulimit -s 1024`.
- **`dos.c`, `loader.c` : casse des noms de fichiers.**
  - **Le problème.** Le jeu demande ses fichiers en majuscules (`SPEECH\X.WAV`). Une ISO montée sous Linux
    ou une copie peut les montrer en minuscules.
  - **La correction.** `path_nocase()` corrige le chemin sur place, élément par élément. Elle commence par un
    `stat` : rien ne change quand le nom existe tel quel, ni sous Windows. Elle sert à `dos_map_path` (jeu
    installé, CD, racine) et à `load_le_image` (`TUCKER.EXE`, `INTRO.EXE`). Les mods étaient déjà indexés
    sans tenir compte de la casse.
  - **Essai.** Copie entière du jeu en minuscules (liens symboliques), avec `--exe …/TUCKER.EXE` en
    majuscules : 191 fichiers identiques.
- **`crash.c` : rapport de plantage sur signal.**
  - **Ce qui est rapporté.** `SIGSEGV`, `SIGBUS`, `SIGILL`, `SIGFPE` et `SIGABRT` donnent le même rapport que
    l'exception non gérée de Windows. On y lit le signal, l'adresse et la pile d'appels (`backtrace` de glibc :
    module + décalage, lisible sans symboles).
  - **Pile à part.** Le gestionnaire tourne sur sa propre pile (`sigaltstack`), ce qui rapporte aussi un
    débordement de la pile du jeu.
  - **Essai.** Un accès à l'adresse 0x10 et une récursion sans fin donnent chacun un rapport complet.

---

## Traducteur en Rust : `recomp/` (`dtr-recomp`)

Portage fidèle de `tools/recomp.py` et `tools/le.py` : une bibliothèque (`dtr_recomp`, pour le launcher plus tard)
et un exécutable aux mêmes arguments que le script Python.

```sh
cd recomp && cargo build --release
recomp/target/release/dtr-recomp CHEMIN/TUCKER.EXE build/gen_tucker tucker F fr
recomp/target/release/dtr-recomp CHEMIN/INTRO.EXE  build/gen_intro  intro  I fr
make gen RECOMP=recomp/target/release/dtr-recomp     # sous Linux, sans Python
```

- Désassembleur : la crate `capstone` 0.14 (MIT), avec `capstone-sys` 0.18 qui embarque **capstone 5.0.6**
  (BSD-3), la version du module Python. Seule l'architecture x86 est compilée. Autres dépendances, pour la
  compilation seulement : `cc`, `find-msvc-tools`, `shlex`, `static_assertions` (MIT ou Apache-2.0). Il faut un
  compilateur C au moment de `cargo build` (MSVC sous Windows, gcc ou clang sous Linux), mais pas chez le joueur.
- Exécutable : 2,7 Mo, sans dépendance.
- Le dossier `runtime/` (listes de remplacements et d'attentes, `cpu.h`) est lu dans `./runtime`, ou via
  `--runtime DOSSIER`.

**Résultat.** C produit identique à `recomp.py` pour les 5 versions (fr, en, de, es, pl), TUCKER.EXE et INTRO.EXE,
rapports compris. Il n'y a que deux différences : la ligne d'en-tête de `recomp_<module>.h`, qui nomme les deux
traducteurs, et les fins de ligne (LF partout, alors que Python écrit CRLF sous Windows). Le jeu compilé avec ce C
donne les 191 mêmes fichiers d'essai que la référence MSVC.

| | `recomp.py` | `dtr-recomp` |
|---|---|---|
| TUCKER + INTRO (fr) | 2,0 s | 0,3 s |

Toute évolution du traducteur doit se faire dans les deux tant que `recomp.py` sert à `build.bat`.

---

## Compilateur zig sous Windows : `build_zig.bat`

Mêmes arguments et mêmes sorties que `build.bat` (`build\tucker.exe`, `build\tucker_headless.exe`, `build_xx\` pour
les autres versions), mais sans MSVC ni Python : traduction par `dtr-recomp`, version reconnue par
`dtr-recomp --version-jeu`, compilation par `zig build-exe`.

```bat
build_zig.bat                 :: traduit puis compile (jeu dans ..\extracted\iso\TUCKER ou TUCKER_CD)
build_zig.bat D:\TUCKER       :: autre dossier du jeu
build_zig.bat nogen [VER]     :: recompile sans retraduire
```

**Installation pour les développeurs**, en attendant que la release livre tout :

| Quoi | Où | Poids | Licence |
|---|---|---|---|
| [zig 0.14.1](https://ziglang.org/download/) `zig-x86_64-windows-0.14.1.zip` (SHA-256 `554f5378…feed2c`, vérifiée) | `third_party\zig\` | 82 Mo (327 Mo décompressé) | MIT |
| SDL2 2.32.10, archive `-VC` (déjà utilisée par `build.bat`) | `third_party\SDL2-2.32.10\` | 3 Mo | zlib |
| `dtr-recomp` | `cargo build --release` dans `recomp\` | 2,7 Mo | MIT |

**Choix.**

- `zig build-exe` plutôt qu'une boucle de `zig cc` : une seule commande, compilation en parallèle et cache intégré.
  Les deux exécutables ont les mêmes options, si bien que le second reprend les objets du premier.
- `-O ReleaseFast` (le C est compilé en `-O2`, sans les vérifications du mode Debug), `-fstrip` (pas de `.pdb`,
  comme MSVC), `--stack 67108864` (comme `/STACK`).
- `-Wno-date-time` : zig refuse `__DATE__` et `__TIME__` par défaut, alors que `report.c` les utilise pour dater
  les rapports de bug.
- L'icône `assets\icon\dtr.rc` est compilée par zig lui-même (même ressource qu'avec `rc.exe`).
- L'import `SDL2.lib` de l'archive `-VC` se lie sans problème : pas besoin de l'archive mingw de SDL2.
- Cache de zig dans `build\zig-cache` (74 Mo), et non dans `%LOCALAPPDATA%` : tout reste dans le projet.

**Résultats (i5-14600KF, version française).**

| Cas | MSVC (`build.bat`) | zig (`build_zig.bat`) |
|---|---|---|
| Première compilation (cache vide) | 6,5 s | 54 s, une seule fois (bibliothèque C mingw) |
| Autre version du jeu (nouveau C) | 6,5 s | 8,8 s |
| Rien n'a changé | 6,5 s | 0,6 s |

- Les 191 fichiers d'essai sont **identiques** à ceux de MSVC.
- `tucker.exe` démarre sur la carte graphique (OpenGL 3.3, NVIDIA) et charge une partie.
- L'icône et le numéro de commit sont bien inscrits dans l'exécutable.

**Alléger zig pour la release : `tools/alleger_zig.sh`.** zig contient les en-têtes et les sources de la
bibliothèque C de toutes les cibles. Le script travaille **sur place**, donc sur une copie :

```sh
sh tools/alleger_zig.sh COPIE_DE_ZIG windows   # garde any-windows-any et mingw
sh tools/alleger_zig.sh COPIE_DE_ZIG linux     # garde generic-glibc, x86_64-linux-gnu, *-linux-any et glibc
```

Il retire aussi libc++, les sanitizers, le fuzzer et la documentation : le jeu est en C.

| zig 0.14.1 | Complet | Allégé | Essai |
|---|---|---|---|
| Windows | 326 Mo | 273 Mo | `DTR_ZIG=…\zig.exe build_zig.bat nogen`, cache vide : 51 s, 191 fichiers identiques |
| Linux | 339 Mo | 205 Mo | `DTR_ZIG=…/zig sh build_zig.sh nogen`, cache vide : 7 s, 191 fichiers identiques |

`build_zig.bat` et `build_zig.sh` prennent le zig de la variable `DTR_ZIG` s'il est donné.

---

## zig sous Linux et pour le Steam Deck

zig 0.14.1 pour Linux (`zig-x86_64-linux-0.14.1.tar.xz`, 49 Mo, SHA-256 `24aeeec8…c4716c` vérifiée, MIT),
décompressé dans `third_party/zig-linux/`. Le chemin du projet contient une espace (« Bud Tucker ») : on met zig
dans le `PATH` plutôt que de donner son chemin dans `CC`.

```sh
export PATH="$PWD/third_party/zig-linux:$PATH"

# pour la machine elle-même (SDL2 et en-têtes du système, comme avec gcc)
make -j"$(nproc)" CC="zig cc"

# binaire portable (Steam Deck, toute distribution récente) : glibc 2.28 visée
make -j"$(nproc)" CC="zig cc -target x86_64-linux-gnu.2.28" \
     CFLAGS="-O2 -idirafter /usr/include/x86_64-linux-gnu" LDFLAGS="-L/usr/lib/x86_64-linux-gnu -s"
```

- `-target x86_64-linux-gnu.2.28` : zig utilise sa propre glibc 2.28 (celle du runtime Steam « soldier »,
  Debian 10). Le binaire n'exige au plus que **`GLIBC_2.14`** (`objdump -T`) ; il dépend seulement de
  `libSDL2-2.0.so.0`, `libGL.so.1`, `libm`, `libpthread` et `libc`.
- `-idirafter /usr/include/x86_64-linux-gnu` : le `SDL_config.h` d'Ubuntu inclut `SDL2/_real_SDL_config.h`, rangé
  dans ce dossier. `-idirafter` ne le consulte qu'en dernier, donc les en-têtes glibc de zig restent prioritaires.
- Le Makefile ajoute ses options avec `override CFLAGS +=` : un `CFLAGS` donné en ligne de commande s'y ajoute au
  lieu de les remplacer.
- Dans WSL, `git` ne lit pas cette copie de travail (son `.git` pointe vers un chemin Windows) : le commit inscrit
  vaut `inconnu+`. On peut le donner avec `make COMMIT=…`.

**Résultats (WSL2, 20 fils).**

| Cas | Temps |
|---|---|
| `zig cc` natif, cache vide (libc construite une fois, cache dans `~/.cache/zig`, 62 Mo) | 13,2 s |
| `zig cc` natif, libc déjà construite | 4,6 s |
| glibc 2.28, libc déjà construite pour cette cible | 11,3 s la première fois |

- Les 191 fichiers d'essai sont **identiques** à la référence MSVC, en natif comme pour glibc 2.28.
- Le binaire glibc 2.28 (2,2 Mo, allégé avec `-s`) s'ouvre sous WSLg et charge une partie.
- gcc, toujours la voie par défaut, donne lui aussi 191 fichiers identiques.

### Compiler chez le joueur (Steam Deck) : `build_zig.sh`

SteamOS a SDL2 et libGL, mais ni `make`, ni compilateur, ni paquets de développement. `build_zig.sh` est le
pendant de `build_zig.bat` : mêmes arguments, appel direct de `zig build-exe`, sans `make` ni Python.

```sh
sh build_zig.sh               # traduit (dtr-recomp) puis compile build/tucker et build/tucker_headless
sh build_zig.sh /chemin/du/CD # autre dossier du jeu
sh build_zig.sh nogen [VER]   # recompile sans retraduire
```

- **Outils.** zig vient de `DTR_ZIG`, sinon `third_party/zig-linux/zig`, sinon du `PATH`. Le traducteur vient de
  `DTR_RECOMP`, sinon `bin/dtr-recomp` (release), sinon `recomp/target/release/dtr-recomp`.
- **En-têtes SDL2.** Ils viennent de `third_party/SDL2-linux/include/SDL2`, sinon de `pkg-config sdl2`. Pour la
  release, ce sont ceux du paquet `libsdl2-dev` d'Ubuntu (2,8 Mo, licence zlib) : `SDL2/*` plus
  `_real_SDL_config.h`, rangé à part par Debian. Les en-têtes officiels (ceux du paquet Windows) ne
  conviennent pas : sous Linux, leur `SDL_config.h` retombe sur `SDL_config_minimal.h`.
- **Bibliothèques.** On se lie aux `.so` versionnés du système, sans les `.so` de développement.
  - Le script cherche `libSDL2-2.0.so.0` et `libGL.so.1` dans les dossiers usuels, puis avec `ldconfig -p`.
  - Il crée des liens `libSDL2.so` et `libGL.so` dans `build/lib-systeme/`, puis lie avec `-lSDL2 -lGL`.
  - Le binaire garde le nom versionné (`NEEDED libSDL2-2.0.so.0`), comme avec gcc.
- **SDL2 livrée (systèmes sans SDL2).** L'AppImage et l'archive Linux contiennent aussi
  `third_party/SDL2-linux/lib/libSDL2-2.0.so.0` (SDL 2.32.10, licence zlib, environ 1,9 Mo).
  - Elle est compilée par `tools/compiler_sdl2.sh`, avec zig, pour la glibc 2.28. X11, Wayland, PulseAudio,
    PipeWire et ALSA y sont chargés à l'exécution : elle ne dépend que de la libc.
  - `build_zig.sh` prend toujours la SDL2 du système si elle existe, comme avant. Sinon, il se lie à celle
    livrée et inscrit le chemin relatif `$ORIGIN/../third_party/SDL2-linux/lib` dans le jeu.
  - `DTR_SDL_LIVREE=1` force celle livrée (essais). `AppRun` et le launcher ne réclament alors plus qu'OpenGL.
  - Raison : le test du catalogue AppImage tourne sur un système sans SDL2. L'AppImage s'y fermait sans
    fenêtre, faute de pouvoir proposer l'installation.
  - Essai (WSL2, `DTR_SDL_LIVREE=1`) : le jeu se lie à la SDL2 livrée (`ldd`), s'ouvre sous X11 et tourne.
- **Bibliothèques de secours du launcher (`lib-secours/`).** Sous X11, winit (la fenêtre du launcher) exige
  `libxkbcommon-x11.so.0`. Sans elle, le launcher plante aussitôt (« Library libxkbcommon-x11.so could not be
  loaded ») : c'est ce qui faisait échouer le test du catalogue AppImage, et un WSL Ubuntu de base n'en a pas.
  - L'AppImage et l'archive Linux livrent `libxkbcommon-x11.so.0`, `libxkbcommon.so.0` et `libxcb-xkb.so.1` de
    Debian 10 (paquets 0.8.2-1 et 1.13.1-2, glibc 2.17 au plus, licences MIT dans `lib-secours/licences`).
    La release les télécharge sur archive.debian.org et vérifie leurs empreintes.
  - `AppRun` ne s'en sert que si le système n'a pas `libxkbcommon-x11.so.0`. Il les prend alors **toutes les
    trois** (liens dans `$donnees/lib-secours`, ajouté à `LD_LIBRARY_PATH` du launcher) : `libxkbcommon-x11`
    de Debian 10 avec une `libxkbcommon` plus récente du système plante.
  - Si le launcher ne s'ouvre toujours pas, et sans boîte de dialogue, `AppRun` écrit la fin de
    `launcher.log` dans la console.
  - Essai (WSL2, sans `libxkbcommon-x11`, X11, AppDir fabriquée par `paquet_appimage.sh`) : avec
    `lib-secours`, la fenêtre du launcher s'ouvre ; sans, le plantage du catalogue est reproduit.
- **Cible.** glibc 2.28 (`-target x86_64-linux-gnu.2.28`), cache de zig dans `build/zig-cache-linux`.
- **Version des en-têtes.** Ceux d'Ubuntu 24.04 sont en SDL 2.30, alors que SteamOS a une SDL 2.30 ou plus
  récente, ou sdl2-compat. Des en-têtes plus anciens que la bibliothèque, c'est sans risque ; l'inverse
  pourrait appeler une fonction absente.

**Essai (WSL2, sans Rust : `nogen` sur le C déjà généré).**
- zig allégé et en-têtes de `third_party/SDL2-linux` : compilé en 7 s, cache vide.
- Le binaire n'exige au plus que `GLIBC_2.14`, avec `libSDL2-2.0.so.0` et `libGL.so.1` pris dans le système.
- 191 fichiers identiques à la référence MSVC.
- Le jeu s'ouvre sous WSLg (OpenGL 4.5, Mesa).
- `build_zig.sh` trouve `TUCKER.EXE` et `INTRO.EXE` à la casse près, comme `dtr-recomp --version-jeu`
  (`find_nocase`) : une ISO montée sous Linux montre souvent des noms en minuscules.

---

## Release : archives Windows et Linux, AppImage

Aucune archive ne contient de fichier du jeu : le C est généré chez le joueur, à partir de son CD. Les scripts
prennent les outils déjà téléchargés en arguments ; ils ne téléchargent rien eux-mêmes.

| Archive | Script | Contenu en plus des sources (`git archive`) | Taille (essai) |
|---|---|---|---|
| `…-Windows-x64.zip` | `tools/paquet_release.sh windows` | `third_party/zig` (allégé), `third_party/SDL2-2.32.10` (en-têtes, `SDL2.lib`, `SDL2.dll`, licence), `bin/dtr-recomp.exe`, le launcher s'il est donné | 84 Mo (297 Mo décompressé) |
| `…-Linux-x64.tar.xz` | `tools/paquet_release.sh linux` | `third_party/zig-linux` (allégé), `third_party/SDL2-linux` (en-têtes et `copyright`), `bin/dtr-recomp` | 53 Mo (226 Mo décompressé) |
| `….AppImage` | `tools/paquet_appimage.sh` | `runtime/` et `build_zig.sh` seulement, zig allégé, en-têtes SDL2, `dtr-recomp`, `AppRun` | — (attend `appimagetool`) |

```sh
sh tools/paquet_release.sh windows SORTIE NOM ZIG SDL RECOMP [LAUNCHER]
sh tools/paquet_release.sh linux   SORTIE NOM ZIG SDL RECOMP
sh tools/paquet_appimage.sh        SORTIE NOM ZIG SDL RECOMP APPIMAGETOOL   # « aucun » : AppDir seul
```

- **`VERSION`.** Les archives n'ont pas de `.git`. Le script y écrit `git describe --tags --always`.
  `build_zig.bat` et `build_zig.sh` le lisent : c'est la version inscrite dans les rapports de bug, au lieu de
  « inconnu+ ».
- **Traducteur.** `bin/dtr-recomp(.exe)` passe avant `recomp/target/release/` dans les deux scripts.
  `DTR_RECOMP` les remplace tous les deux.
- **Zip Windows.** Il est écrit par le `tar.exe` de Windows (`tar -a`), sinon par `zip`, sinon par PowerShell.
- **Essais.**
  - **Windows.** Archive décompressée, `build_zig.bat "…\TUCKER"` : traduction et compilation en 52 s, cache
    vide compris. 191 fichiers identiques.
  - **Linux.** L'archive a été faite dans WSL, depuis un clone (WSL ne lit pas ce worktree), avec un
    traducteur factice. `build_zig.sh nogen` y compile en 5 s, avec `libSDL2` et `libGL` du système.
    191 fichiers identiques.

### AppImage : `tools/appimage/AppRun`

1. **Première ouverture.** `AppRun` demande le dossier `TUCKER` du CD. Le dialogue vient de zenity (GNOME, SteamOS)
   ou de kdialog (KDE). On peut aussi le donner avec `--cd DOSSIER`. Le dossier choisi ou son sous-dossier
   `TUCKER` conviennent ; `dtr-recomp --version-jeu` le vérifie.
2. **Compilation.** `runtime/`, `build_zig.sh` et `VERSION` sont copiés dans
   `~/.local/share/DoubleTroubleRecomp/` (`XDG_DATA_HOME`). `third_party/SDL2-linux` y est un lien vers l'AppImage.
   La compilation se fait là, avec `DTR_ZIG` et `DTR_RECOMP` pris dans l'AppImage. Une barre zenity
   s'affiche pendant ce temps, et le journal va dans `compilation.log`.
3. **Lancement.** Le jeu reçoit les arguments du launcher Windows : `--cd`, `--exe`, `--hd` (= le CD),
   `--root`, `--saves` (`saves/` ou `saves_<ver>/` dans le même dossier) et `--son`. Les autres options
   passent au jeu. Réglages et rapports restent dans `~/.config/DoubleTroubleRecomp`.
4. **Ouvertures suivantes.** Le dossier est repris (`cd.txt`). On recompile seulement si la version de
   l'AppImage ou celle du jeu change (`build/appimage.txt`), ou avec `--recompiler`. Si le CD a disparu, on
   le redemande.
5. **Messages : 5 langues, sans accents** (2026-12-06, demande de l'utilisateur). Français, anglais, allemand,
   espagnol, polonais, selon `LC_ALL`, `LC_MESSAGES` ou `LANG` ; anglais pour une autre langue, `C` ou rien.
   - **Forcer.** `--langue fr|en|de|es|pl` la retient dans `langue.txt` (à côté de `cd.txt`) ; `--langue auto`
     l'efface. L'option n'est pas passée au jeu.
   - **Textes.** Une table `msg CLE`, avec `%s` pour les valeurs ; ASCII seulement (ä → ae, ñ → n, ą → a…),
     guillemets droits. Mêmes clés que `DoubleTroubleRecomp.bat` quand le sens est le même.
   - **Inchangé.** Le motif `fenêtre d'erreur impossible`, écrit par le jeu, reste cherché tel quel dans `jeu.log`.
   - **Essais (WSL).** Les 5 langues, `it_IT`, `C` et vide (anglais) sur le message « système 32 bits » (faux
     `getconf`) ; `--langue` retenue, `auto`, langue inconnue ; aucun octet non ASCII ; mode direct en allemand
     jusqu'au jeu.
6. **Contrôles avant tout** (consigne de l'utilisateur, 2026-12-06 : « compatible au plus grand nombre »,
   installer ce qui manque, mais avec confirmation).
   - **Système 32 bits.** Il est refusé avec un message qui conseille l'OS 64 bits. `getconf LONG_BIT` repère
     aussi un Raspberry Pi OS 32 bits sur noyau 64 bits, où `uname -m` dit `aarch64`. `build_zig.sh` fait le
     même contrôle.
   - **Mauvaise architecture.** Le paquet x86_64 sur ARM, par exemple (l'archive `.tar.xz` se lance quand même) :
     un message nomme le bon fichier. L'architecture du paquet est lue dans l'en-tête ELF de `bin/dtr-recomp`.
   - **SDL2 ou libGL absents.** `AppRun` propose de les installer et montre la commande.
     - **Commande selon la distribution.** `apt-get update && apt-get install -y libsdl2-2.0-0 libgl1` ;
       `dnf` ou `zypper` avec le nom de la bibliothèque (`'libSDL2-2.0.so.0()(64bit)'`) ;
       `pacman -S --needed sdl2 libglvnd`.
     - **Confirmation.** Elle est toujours demandée : zenity, kdialog, ou `[o/N]` dans un terminal.
     - **Droits.** L'installation passe par `pkexec` (dialogues) ou `sudo` (terminal), puis la bibliothèque est
       cherchée de nouveau. Sans moyen de demander, la commande est seulement affichée.
   - **Erreur de démarrage.** Quand il y a des dialogues, les messages du jeu vont dans `jeu.log`. Si le jeu n'a
     pas pu afficher sa propre fenêtre d'erreur, il écrit `fenêtre d'erreur impossible`, et `AppRun` montre
     l'erreur à sa place. C'est le cas sans OpenGL 3.3 ni GLES 3.0, sur un bureau Wayland sans zenity. En
     terminal, le jeu est lancé par `exec`, comme avant.

**Essais des contrôles (WSL2).** Ils passent par une copie d'`AppRun` qui déclare libGL absente, et par de faux
`getconf`, `zenity` et `kdialog`.
- **Cas normal.** Aucune question ; compilation, puis jeu.
- **libGL « absente ».** Sans terminal, la commande `apt-get` est affichée. Avec la réponse « n », installation
  annulée et commande rappelée. Avec « o » (root), `apt-get` est bien lancé.
- **Système et paquet.** Le paquet aarch64 sur x86_64 est refusé avec le bon nom de fichier. `LONG_BIT` = 32
  est refusé par `AppRun` et par `build_zig.sh`.
- **GPU sans OpenGL 3.3 ni GLES 3.0** (`MESA_GL_VERSION_OVERRIDE=2.1`, `MESA_GLES_VERSION_OVERRIDE=2.0`). Avec
  zenity, SDL affiche lui-même le message. Avec kdialog seul, c'est `AppRun` qui le montre.

**Essai (WSL2).** AppDir préparé avec `paquet_appimage.sh … aucun` et un traducteur factice, qui recopie le C
déjà généré.
- CD aux noms en minuscules : compilation, puis intro jouée.
- Deuxième lancement : pas de recompilation, et le dossier du CD est repris.
- Pas encore essayé : l'AppImage elle-même (`appimagetool`), et les dialogues zenity, absents de WSL.

### AppImage fabriquée par appimagetool

- **Outils.** appimagetool 1.9.1 (15 Mo, MIT) et le runtime AppImage `20251108` (0,9 Mo, MIT), versions fixées,
  téléchargés dans `third_party/dl/appimage/` (accord de l'utilisateur, 2026-12-06). SHA-256 identiques à
  celles publiées sur GitHub (voir `release.yml`).
- **Runtime donné.** Le runtime est passé avec `--runtime-file` (7e argument de `paquet_appimage.sh`). Sans
  lui, appimagetool le télécharge à chaque fabrication.
- **Sans FUSE.** appimagetool et l'AppImage se lancent avec `APPIMAGE_EXTRACT_AND_RUN=1`.
- **Essai (WSL2, traducteur factice).** AppImage de 54 Mo.
  - Premier lancement avec `--cd` sur un CD aux noms en minuscules : compilation, puis intro jouée.
  - Deuxième lancement : départ direct.

### Versions US et DE (installations, pas d'ISO)

Les versions anglaise et allemande viennent d'un installateur : leur dossier `TUCKER` est une installation
décompressée, pas un CD. On l'a essayé avec les outils de la release.
- **Windows.** `build_zig.bat …\extracted\en\TUCKER` et `…\de\TUCKER` : traduction et compilation sans erreur.
  Le jeu sans affichage joue l'intro et les premiers clics : « Look at map », « Betrachte Karte ».
- **Linux.** `build_zig.sh nogen en|de`, avec les dossiers recopiés en noms minuscules (comme une installation
  décompressée sous Linux) : images et sons identiques à ceux de Windows.

### Windows sans launcher : `DoubleTroubleRecomp.bat`

C'est l'équivalent Windows de `DoubleTroubleRecomp.sh` : le zip de release se joue sans launcher.
1. **Dossier du jeu.** Il le prend en argument, sinon celui de la dernière fois (`build\dossier_jeu.txt`),
   sinon il le demande (fenêtre WinForms via PowerShell). Le dossier donné ou son sous-dossier `TUCKER`
   conviennent ; `dtr-recomp --version-jeu` le vérifie.
2. **Compilation.** Il appelle `build_zig.bat` la première fois, quand `VERSION` change
   (`build<_ver>\version.txt`), ou avec `--recompiler`. Le journal va dans `build\compilation_<ver>.log`.
3. **Lancement.** Le jeu reçoit les arguments du launcher, avec les sauvegardes dans `saves` ou `saves_<ver>`.
4. **Essais.** FR donné par son dossier parent, avec `--recompiler` placé devant ; relance sans argument ; DE ;
   passage à l'US avec recompilation. La fenêtre de choix du dossier n'a pas été essayée automatiquement.
5. **Pièges de cmd corrigés.** `shift` décale aussi `%0` : le dossier du script est noté avant. `set X=1 )`
   garde l'espace. L'ancien `tucker.exe` est supprimé avant de compiler, pour qu'un échec se voie.
6. **Messages : 5 langues, sans accents** (2026-12-06). Langue de Windows (`Get-UICulture`), anglais sinon ;
   `--langue fr|en|de|es|pl` la retient dans `build\langue.txt`, `--langue auto` l'efface. Les textes sont des
   variables `M_…` remplies par une étiquette `:textes_xx` ; ni parenthèses (elles fermeraient un bloc), ni
   apostrophe dans la description de la fenêtre (chaîne PowerShell). Fichier en CRLF et ASCII.
   - **Essais.** Les 5 langues, langue retenue puis `auto`, langue inconnue (message en anglais) ; FR en
     allemand avec `--recompiler`, jeu lancé.
7. **Erreurs des scripts de compilation** (`build_zig.bat`, `build_zig.sh`) : en anglais, sans accents (choix
   de l'utilisateur). Les lignes `Version du jeu : …` et `OK : …` ne changent pas.

### GitHub Actions : `release.yml`

| Job | Machine | Fait |
|---|---|---|
| `windows` | `windows-latest` | launcher et `dtr-recomp.exe` (cargo), zig et SDL2 VC téléchargés et vérifiés, `paquet_release.sh windows` → `DoubleTroubleRecomp-<tag>.zip` (même nom qu'avant) |
| `linux` (x86_64) | `ubuntu-latest` | `dtr-recomp` (cargo, glibc demandée affichée dans le journal), en-têtes de `libsdl2-dev` (apt), zig, appimagetool et runtime vérifiés → `…-Linux-x64.tar.xz` et `…-x86_64.AppImage` |
| `linux` (aarch64) | `ubuntu-24.04-arm` | même chose pour ARM 64 bits (matrice) → `…-Linux-arm64.tar.xz` et `…-aarch64.AppImage` |
| `publier` | `ubuntu-latest` | seulement sur un tag, après les autres : une Release avec tous les fichiers et `.github/release-notes.md` |

- **Versions fixées.** Les versions et SHA-256 des outils sont en tête du workflow (`env`).
- **Lancement à la main.** Actions → Release → *Run workflow*, sur n'importe quelle branche
  (`workflow_dispatch`). Il fabrique les mêmes fichiers, gardés comme artefacts du run, sans Release.
- **Archive Linux.** Elle contient aussi `DoubleTroubleRecomp.sh`, le même lanceur que l'AppImage.
- **Pré-release.** Un tag avec un tiret (`v0.2.0-test.1`) donne une pré-release, jamais « Latest ». Son
  texte vient de `.github/release-notes-test.md`, un mode d'emploi FR/EN pour essayer sur d'autres machines
  et sur le Steam Deck.
- **Notes de release.** Elles ont une section « Linux et Steam Deck (expérimental) ».
- **Launcher.** Le zip Windows contient de quoi compiler sans rien installer, mais le launcher demande encore
  Python et MSVC (voir [LAUNCHER_A_ADAPTER.md](LAUNCHER_A_ADAPTER.md)).

**Premier run (2026-12-06, lancé à la main sur `portable`, commit `d3aa5de`) : vert, sans Release.** Les
artefacts ont été téléchargés et essayés sur le PC.

| Fichier | Taille | Essai |
|---|---|---|
| `DoubleTroubleRecomp-d3aa5de.zip` (Windows) | 97 Mo | `build_zig.bat` depuis l'archive décompressée : FR 53 s (cache vide), US et DE 8 s ; FR 191 fichiers identiques à MSVC, US et DE identiques aux essais précédents |
| `…-Linux-x64.tar.xz` | 53 Mo | dans WSL, avec le **vrai** `dtr-recomp` Linux, sur des copies en minuscules : FR, US et DE traduits et compilés en 5 s chacun ; **C généré identique à celui de Windows** ; mêmes images |
| `…-x86_64.AppImage` | 55 Mo | dans WSL : FR (CD en minuscules) compilé puis intro jouée ; passage à l'US (recompilation, `saves_en/`) ; relance sans recompiler |

- **`VERSION`.** Il vaut `v0.1.0-40-gd3aa5de` : les tags sont bien lus (`fetch-depth: 0`).
- **glibc.** Le `dtr-recomp` Linux, compilé sur `ubuntu-latest`, demandait au plus `GLIBC_2.34`. Ça
  couvre SteamOS 3, Ubuntu 22.04 et plus, Debian 12. Le jeu compilé, lui, ne demande que `GLIBC_2.14`.
  Depuis le chantier ARM, `dtr-recomp` est compilé en musl statique et ne dépend plus de la glibc (section
  « Linux ARM »).

---

## Steam Deck : plein écran et manette (`runtime/host_sdl.c`)

### Réglages par défaut

Le jeu reconnaît le Deck à la variable `SteamDeck=1`, que Steam pose pour les jeux qu'il lance, ou, à défaut, à
la carte mère de Valve (`/sys/devices/virtual/dmi/id/board_vendor`). Il prend alors, avant de lire
`settings.ini` :

- `fullscreen=1` : l'écran entier, 1280×800 ;
- `filter=smooth` : le filtre « lissé » (*sharp bilinear*). Il se fait en un seul passage, aussi léger que
  « net », mais donne des pixels réguliers à l'échelle 3,33 (800 / 240), là où « net » en ferait de 3 et de 4
  lignes.

`settings.ini` et la ligne de commande passent devant : le joueur garde la main. `-v` affiche
`[réglages] … (Steam Deck)`.

### Manette

SDL GameController : toute manette reconnue par SDL, branchée à chaud. En mode jeu, Steam présente les
commandes du Deck comme une manette. Son pavé tactile droit reste une souris, et la souris marche toujours.

| Commande | En jeu | Dans le menu F12 |
|---|---|---|
| Stick gauche | curseur ; vitesse selon l'inclinaison (n², 240 px/s au bout) | choisir, régler (avec répétition) |
| Stick droit | curseur lent, pour viser (50 px/s) | — |
| A | clic gauche | valider |
| B | clic droit : verbe suivant, comme la souris | revenir |
| X ou gâchette gauche (LT, L2, ZL) (maintenus) | zones cliquables (comme Espace) | X : effacer (supprimer une partie) |
| Y (maintenu) | roulette des verbes | — |
| LB / RB | curseur sur les cases de l'inventaire et ses flèches | onglet précédent / suivant |
| Start | menu F12 | fermer le menu |
| Select (Back) | Échap ; maintenu : carte d'aide des boutons | — |
| Croix haut / bas / droite | plein écran (F11) / sous-titres (F2) / pack HD (F10) ; gauche : rien | choisir, régler |

**Roulette des verbes.** Y maintenu met le jeu en pause et montre les 9 verbes en cercle : Aller en haut, puis
dans le sens des aiguilles d'une montre. On vise avec le stick ou la croix ; le verbe courant est entouré. Y
relâché choisit ; B annule.

- **Noms des verbes.** Ils sont lus dans `INFOBAR.TXT`, celui du jeu ou d'un mod : ils sont donc toujours
  dans la langue de la version. La page de code est la 850, ou la 852 pour le polonais.
- **Choix du verbe.** Le verbe est transmis par le chemin du jeu lui-même. On écrit le verbe *précédent*
  dans `ADR_VERBE`, puis on simule un clic droit. Le jeu le traite comme celui de la souris : verbe suivant,
  figé jusqu'à l'action, phrase en cours abandonnée.
- **Clic refusé.** Si le jeu refuse le clic (pendant une réplique, par exemple), l'ancien verbe est remis
  250 ms plus tard.
- **Adresses.** `ADR_VERBE` vaut FR 0x472c8, EN 0x46f94, ES/PL 0x472b0 et DE 0x47330. Elles ont été trouvées
  par `tools/port_addr.py`, avec l'accord des 42 sites sur 42.

**Inventaire.** LB / RB posent le curseur sur les 8 places de l'inventaire. Ce sont, dans l'ordre : flèche du
haut, les 2 × 3 cases, puis flèche du bas. On clique ensuite avec A. RB part de la première case, LB de la
dernière. Ces places sont les mêmes dans toutes les versions, et le curseur seul ne change rien au jeu.

**Aide des boutons.** Le jeu montre une carte « Manette » : chaque bouton et son action, dans la langue de la
version.
- **Quand.** 5 s à la première manette de la session (un appui la ferme), et tant que Select est maintenu ;
  un appui bref sur Select reste Échap.
- **Noms des boutons.** Ils suivent le type de manette donné par SDL : Xbox et Steam Deck (A B X Y, LB RB,
  Start Select), PlayStation (Croix Rond Carré Triangle, L1 R1, Options Share), Nintendo (A B X Y, L R, + −).
- **Menu F12.** Les lignes d'aide du bas parlent des boutons après une entrée à la manette, du clavier après
  une touche ou un clic. La roulette nomme aussi le bon bouton (« Relâcher Triangle » sur PlayStation).
- **Essais.** Manettes virtuelles de type Xbox et PlayStation (identifiants de Sony) : la carte apparaît à la
  détection et un appui la ferme ; Select tenu 1 s la montre puis la cache. Les noms et les lignes du menu
  F12 suivent le type. 191 fichiers identiques ; MSVC, zig et gcc compilent.

**Sous-titres et F2 en version française.** C'est normal : la version française d'origine n'a pas de touche
F2. Elle affiche toujours le texte des répliques avec la voix ; F2 n'existe que dans les versions EN, ES, PL
et DE (voir docs/VERSIONS.md).

### Essais

- **Manette virtuelle de SDL** (`SDL_JoystickAttachVirtual`), pilotée par un minuteur dans un essai
  temporaire, non commité :
  - curseur : 68 px en 2 s, stick à mi-course (34 px/s attendus) ; 50 px en 1 s à la croix ;
  - menu F12 : Start l'ouvre, la croix tenue 1,2 s donne 10 pas (1 + 9 répétitions), RB change d'onglet,
    Start le ferme ;
  - roulette, sur une partie chargée : visée vers « Ouvrir », Y relâché, le jeu passe au verbe 3. B annule
    sans rien changer. RB, RB puis LB posent le curseur sur les cases 1, 2, puis 1.
- **Mode Steam Deck** (`SteamDeck=1`) : `settings.ini` reçoit `fullscreen=1` et `filter=smooth`, sous Windows
  comme sous Linux (WSLg).
- **Non-régression** : 191 fichiers identiques à la référence MSVC (zig). MSVC, zig et gcc compilent ; gcc
  ne signale rien de neuf pour les cinq versions (`-Wall`).
- **Sobriété** (Windows, partie chargée, 10 s, manette Switch Pro branchée) : 1,3 % d'un cœur et 173 Mo,
  comme avant.

---

## Linux ARM (aarch64) : ClockworkPi, Raspberry Pi

Chantier en cours, suivi pas à pas dans [SUIVI_ARM.md](SUIVI_ARM.md).

**Systèmes pris en charge.** 64 bits seulement (décision de l'utilisateur) : Windows x64, Linux x86_64 (Steam
Deck compris) et Linux aarch64.
- **glibc.** Le traducteur `dtr-recomp` des releases est compilé en **musl statique**, avec la cible Rust
  `<arch>-unknown-linux-musl`, et `musl-gcc` pour le C de capstone. Il ne dépend donc d'aucune bibliothèque du
  système. Le jeu compilé demande au plus `GLIBC_2.17` sur aarch64 (`GLIBC_2.14` sur x86_64).
  - **Ce que ça couvre en principe.** Debian 11, Raspberry Pi OS Bullseye, Ubuntu 20.04 et plus récent.
    Avant, il fallait une glibc 2.34 ou plus.
  - **Pas encore essayé** sur un vrai Debian 11.
  - **Compilation locale** (WSL ou PC Linux) : `sh tools/dtr_recomp_musl.sh x86_64|aarch64`. Il faut rustup,
    les cibles musl et, pour x86_64, `musl-tools`. En x86_64, c'est la même chaîne que la CI (`musl-gcc`). En
    aarch64, c'est une compilation croisée où zig remplace `musl-gcc` et l'éditeur de liens :
    - l'enveloppe retire `--target=` (cc-rs) et `-Wl,--fix-cortex-a53-843419` (rustc) ;
    - `-C link-self-contained=no` évite les `crt1.o` en double, en prenant la libc musl de zig.
  - **Essais locaux** (WSL2, Rust 1.100.1, 2026-12-06).
    - **x86_64.** Compilé en 10 s : `static-pie linked`, 3,0 Mo.
    - **aarch64.** Compilé en 17 à 26 s : `statically linked`, 2,8 Mo, lancé sous qemu.
    - **Comparaison.** Les deux donnent un C **identique** à celui du `dtr-recomp` glibc du premier run, pour
      les 5 versions (FR, EN, DE, ES, PL) : 158 fichiers, 0 différence.
  - **Dans `release.yml`.** `musl-tools` (apt) et `rustup target add` sur les machines de GitHub (accord de
    l'utilisateur, 2026-12-06). Le run échoue si le binaire n'est pas statique ou ne se lance pas.
- **SDL2.** Le jeu compilé ne demande que `GLIBC_2.17`, et une SDL 2.0.14 ou plus récente (`SDL_OpenURL` est la
  fonction la plus récente qu'il appelle).

### Rendu OpenGL ES 3.0

Les GPU ARM (Raspberry Pi V3D, Mali Panfrost) n'offrent qu'OpenGL 3.1 ou OpenGL ES 3. Le jeu demandait OpenGL 3.3
core, sans repli.

- **Contexte.** `host_sdl.c` essaie OpenGL 3.3 core. En cas d'échec, il recrée la fenêtre en OpenGL ES 3.0 ;
  sous X11, SDL choisit EGL ou GLX à la création de la fenêtre. `DTR_GLES=1` force GLES, pour les essais.
  `-v` affiche le contexte obtenu (`[gfx] OpenGL OpenGL ES 3.2 Mesa…`).
- **Shaders.** Ce sont les mêmes, avec un autre en-tête : `#version 300 es`, et la précision `highp` pour
  `float`, `int` et `sampler2D`.
- **Couleurs.** GLES n'a pas `GL_BGRA`. Les images ARGB partent donc en `GL_RGBA`, et la texture échange
  rouge et bleu à la lecture (`GL_TEXTURE_SWIZZLE_R/B`). Les cibles de FBO (xBR, fondu) ne sont pas
  concernées. Aucune copie n'est faite sur le processeur.
- **Capture** (rapport de bug). Elle est lue en `GL_RGBA`, seul format garanti en GLES, puis convertie en RGB.
- **OpenGL 3.3.** Rien n'y change : Windows et Linux x86 gardent exactement le même rendu.

**Essais (WSL2, Mesa llvmpipe).** Les images sont lues après le rendu, avec la même image du jeu dans les deux
contextes.
- **Sans pack HD.** GLES contre GL 3.3 : 0 pixel différent sur les 4 filtres, le menu F12 et la capture.
- **Avec le pack HD.** Seul un sprite animé diffère, pris à deux instants ; les couleurs sont justes.
- **Repli.** Il marche quand OpenGL est limité à 3.1 (`MESA_GL_VERSION_OVERRIDE=3.1`, comme un Pi).
- **EGL.** Images identiques aussi sous X11 avec EGL et sous Wayland. Les fonctions GL 1.x liées à `-lGL`
  passent par GLVND.

### Scripts et archives aarch64

- **`build_zig.sh`.** Il lit l'architecture avec `uname -m` (`x86_64` ou `aarch64` ; ARM 32 bits refusé). Il
  vise alors `aarch64-linux-gnu.2.28` et cherche `libSDL2` et `libGL` d'abord dans `/usr/lib/aarch64-linux-gnu`.
- **`-fsigned-char`.** Ajouté à `build_zig.sh` et au `Makefile` : `char` n'est pas signé sur ARM. Le C généré
  utilise `int8_t`, et les 191 fichiers d'essai sont identiques même sans l'option. Elle reste par prudence,
  pour le runtime et les chemins que les scénarios ne parcourent pas.
- **`tools/alleger_zig.sh DOSSIER linux-aarch64`.** Il garde `generic-glibc`, `aarch64-linux-gnu`,
  `aarch64-linux-any` et `any-linux-any` : 302 Mo, ramenés à 189 Mo. `linux` reste l'alias de `linux-x86_64`.
- **`paquet_release.sh linux` et `paquet_appimage.sh`.**
  - **Architecture.** Ils la lisent dans l'en-tête ELF du zig fourni (`e_machine`).
  - **Contrôles.** `dtr-recomp` et le runtime AppImage doivent être de la même architecture, sinon le
    script s'arrête.
  - **appimagetool.** Il reçoit `ARCH=aarch64`. Celui de x86_64 fabrique aussi une AppImage aarch64, si on
    lui donne `runtime-aarch64`.
- **Noms.** `…-Linux-arm64.tar.xz` et `…-aarch64.AppImage`, à côté de `…-Linux-x64.tar.xz` et `…-x86_64.AppImage`.

**Outils aarch64** (accord de l'utilisateur, 2026-12-06). Tous sous licence MIT, rangés dans `third_party/dl/`.

| Outil | Taille | SHA-256 | Vérification |
|---|---|---|---|
| zig 0.14.1 `zig-aarch64-linux-0.14.1.tar.xz` | 45 Mo | `f7a654ac…7c992b` | index de ziglang.org |
| appimagetool 1.9.1 `appimagetool-aarch64.AppImage` | 14 Mo | `f0837e74…6a9158` | `digest` de l'API GitHub |
| runtime AppImage `20251108` `runtime-aarch64` | 0,9 Mo | `00cbdfcf…d87444` | `digest` de l'API GitHub |

### Essais aarch64 sans machine ARM (WSL2, qemu-user 8.2.2)

- **Exactitude.** `tucker_headless` compilé en `aarch64-linux-musl` statique (zig complet), puis lancé sous
  `qemu-aarch64` : **191 fichiers identiques** à la référence MSVC, en 12 s.
- **Compilation croisée glibc 2.28.** Avec le zig allégé `linux-aarch64` : `tucker_headless` en 5 s (au plus
  `GLIBC_2.17`). `host_sdl.c`, `gfx_gl.c`, `hd_sprites.c` et `dxt.c` compilent pour aarch64, avec
  `-DSDL_DISABLE_IMMINTRIN_H`, car le `_real_SDL_config.h` livré est celui de x86.
- **Paquets.** L'archive `Linux-arm64` (49 Mo) et l'AppImage `aarch64` (52 Mo) se fabriquent depuis un clone.
  L'AppImage s'extrait sous qemu ; son zig et son `dtr-recomp` sont bien aarch64.
- **zig aarch64 sur ARM.** Le zig allégé tiré de l'AppImage, lancé sous qemu comme sur un Pi, compile le jeu
  (headless) en 43 s, cache vide. Le binaire est le même que celui du zig x86, à l'heure de compilation près
  (`__TIME__`).
- **qemu dans WSL.** Le paquet `qemu-user-binfmt` n'enregistre rien tout seul (pas de `systemd-binfmt` actif). Il
  faut le faire à la main, en root, jusqu'au redémarrage de WSL :
  `grep -v '^#' /usr/lib/binfmt.d/qemu-aarch64.conf > /proc/sys/fs/binfmt_misc/register`. Sans cela, zig
  aarch64 ne peut pas relancer ses sous-processus, et `qemu-aarch64 BINAIRE` reste la seule voie.
- **Jeu complet sous qemu.** Les bibliothèques arm64 sont installées dans WSL (multiarch apt), et un faux
  `uname` répond `aarch64`.
  - **Premier lancement.** L'AppImage aarch64 (traducteur musl, en-têtes SDL2 arm64) traduit et compile le jeu
    en 76 s, avec son zig ARM. Le jeu démarre en OpenGL 4.5 (Mesa llvmpipe arm64).
  - **OpenGL limité à 3.1**, comme le CM5. Le jeu passe en OpenGL ES 3.2, et les shaders compilent.
  - **Lancement.** L'AppImage se lance par `qemu-aarch64 X.AppImage` : sa signature dans l'en-tête ELF empêche
    binfmt de la reconnaître. Le détail est dans [SUIVI_ARM.md](SUIVI_ARM.md).

---

## Launcher Windows : zig d'abord

Suivi détaillé : [SUIVI_LAUNCHER.md](SUIVI_LAUNCHER.md). Commits `eced0b8`, `b1a299e`, `c526512`, `b49ad72`.

- **Prérequis.** zig (`third_party\zig\zig.exe` ou `DTR_ZIG`), traducteur (`bin\dtr-recomp.exe`, sinon
  `recomp\target\release\dtr-recomp.exe`, ou `DTR_RECOMP`) et SDL2 : même ordre de recherche que
  `build_zig.bat`. MSVC 2022, Python et capstone sont dans « Facultatif ».
- **Compilation.** `.\build_zig.bat DOSSIER` ou `.\build_zig.bat nogen VER`, sans argument d'outil : les
  chemins du projet contiennent souvent des espaces, que `build_zig.bat` ne met pas entre guillemets
  (`%ZIG%`), alors qu'il trouve seul les mêmes outils. La case « Compiler avec MSVC » (`use_msvc=1` dans
  `launcher.ini`) n'est active que si MSVC, Python, capstone **et** zig sont là ; sans zig, MSVC sert de repli.
- **Racine du projet.** `runtime\` plus `build_zig.bat`, ou `build.bat` avec `tools\recomp.py`.
- **Archive.** Sans `.git`, la carte « Mises à jour » montre `VERSION` et un lien vers les releases GitHub.
  `build_zig.bat`, `recomp/src` comptent parmi les fichiers du moteur (jeu à recompiler s'ils changent).
- **Pack HD.** Toujours `tools\hd_export.py` : boutons grisés sans Python, avec une phrase.
- **Essais** (zip local, `APPDATA` temporaire) : voir [ESSAIS_A_FAIRE.md](ESSAIS_A_FAIRE.md), section
  « Launcher Windows ». Sans Python dans le `PATH` : FR, US, DE compilés ; avec MSVC : FR par `build.bat` ;
  191 fichiers identiques dans les deux cas. Même résultat avec le zip **de la CI** (run manuel sur `portable`,
  `35e29f6`) : FR, US, DE compilés par le launcher sans Python, FR identique sur 191 fichiers.

---

## Choix

| Sujet | Choix | Raison |
|---|---|---|
| Traducteur | Portage en Rust dans le launcher, avec la crate `capstone` (même désassembleur que Python) | Un seul exécutable, Windows et Linux, sans Python ; le C produit dépend du texte de capstone, donc on garde capstone pour qu'il soit identique |
| Compilateur livré | `zig cc` (MIT) | Compile pour Windows *et* Linux (glibc ancienne ciblable pour le Steam Deck, qui n'a aucun compilateur) ; compile aussi les `.rc` |
| Construction Linux | `Makefile` (GNU make) | `make` est partout ; CMake n'apporterait rien ici |
| SDL2 | Livrée dans la release (pas dans git) | Licence zlib |

---

## Reste à faire

- [x] Traducteur en Rust (`capstone`), C produit identique à `recomp.py` sur les 5 versions
- [x] Reconnaissance de la version sans Python : `dtr-recomp --version-jeu DOSSIER [addr]`
- [x] `zig cc` sous Windows (`build_zig.bat`) : images identiques, temps mesurés
- [x] Le launcher Windows compile par `build_zig.bat` (zig d'abord, MSVC en option) : section « Launcher »
      ci-dessous, suivi dans [SUIVI_LAUNCHER.md](SUIVI_LAUNCHER.md)
- [x] zig sous Linux (`make CC="zig cc"`) et binaire portable glibc 2.28 : images identiques
- [x] Compiler sur le Steam Deck lui-même : `build_zig.sh`, en-têtes SDL2 livrés, liaison aux `.so` du système
      (essayé dans WSL, pas encore sur un vrai Deck)
- [x] Archives de release avec zig allégé, SDL2 et `dtr-recomp` : `tools/paquet_release.sh` (essayées)
- [x] Les fabriquer dans GitHub Actions (`release.yml`), avec l'AppImage
- [x] Premier run du workflow (à la main, sur `portable`) et essai de ses fichiers : tout marche
- [ ] `tools/hd_export.py` (création du pack HD) dépend encore de Python
- [x] Casse des noms de fichiers sous Linux (`path_nocase`). Avant : `dos.c` cherchait les noms en MAJUSCULES.
- [x] `crash.c` sous Linux : rapport de plantage sur signal (`SIGSEGV`…), avec la pile d'appels
- [ ] Launcher sous Linux (dialogues, `udisksctl`, `xdg-open`, `~/.config`)
- [x] Steam Deck : plein écran 1280×800 et filtre « lissé » par défaut
- [x] Manette : curseur, clics, menu F12, roulette des verbes, inventaire
- [x] Aide des boutons de la manette (carte, menu F12)
- [ ] Nommer une sauvegarde à la manette : pas de clavier virtuel pour l'instant (choix de l'utilisateur)
- [ ] Essai sur un vrai Steam Deck (modèle de commandes de Steam, mode jeu / gamescope)
- [x] AppImage : `AppRun` et `tools/paquet_appimage.sh` (AppDir essayé)
- [x] AppImage fabriquée par `appimagetool` (essai WSL)
- [ ] AppImage essayée sur un vrai Linux (dialogues zenity) et sur le Deck
- [x] Rendu OpenGL ES 3.0 (GPU ARM), avec repli automatique : images identiques à OpenGL 3.3 (essai WSL)
- [x] Linux ARM64 : scripts, essai sous qemu, archives et AppImage `aarch64` (voir [SUIVI_ARM.md](SUIVI_ARM.md))
- [x] AppImage `aarch64` essayée sur une vraie machine ARM : ClockworkPi, Raspberry Pi Compute Module 5,
      Raspberry Pi OS Bookworm, Wayland. Le jeu marche (AppImage fabriquée en local, commit `f1ba58f`).
      Première compilation en 51 s ; OpenGL ES 3.1 (V3D 7.1) ; Net, Lissé et CRT fluides, xBR un peu lent ;
      pack HD pas encore essayé
- [x] Run GitHub avec la matrice ARM et `dtr-recomp` musl (commit `a143039`). Les 3 jobs ont produit leurs
      fichiers ; les traducteurs sont statiques et donnent un C identique sur les 5 versions ; les AppImage
      x86_64 et aarch64 (sous qemu, GLES) marchent de bout en bout
- [x] Pré-release `v0.2.0-test.2` : tag posé sur `f1b454f` et poussé sur GitHub (accord de l'utilisateur, 2026-12-06)
