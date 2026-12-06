# Chantier ARM (aarch64) : suivi et passation

Document de passation : il doit suffire pour reprendre le chantier sans relire la conversation. Il est mis à jour
et commité après chaque étape. Le détail technique durable va dans [PORTABLE.md](PORTABLE.md) ; ce que le
launcher devra reprendre va dans [LAUNCHER_A_ADAPTER.md](LAUNCHER_A_ADAPTER.md).

**Liste des essais : [ESSAIS_A_FAIRE.md](ESSAIS_A_FAIRE.md)** (créée le 2026-12-06, à la demande de
l'utilisateur). Elle dit, machine par machine, ce qui est vérifié, ce qui ne l'est qu'en simulation, et ce qui
reste à essayer. **Toute session qui essaie quelque chose la met à jour.** On la relit avant chaque tag :
ce qui n'y est pas coché va dans « Pas encore sûr » des notes de release.

## État

**Étapes 1 à 6 sur 7 terminées** : rendu GLES, scripts, essai sous qemu, matrice de `release.yml`, run
GitHub validé (commit `a143039`), documentation.
**Le jeu marche sur le ClockworkPi de l'utilisateur** (AppImage aarch64 fabriquée en local, 2026-12-06 : « j'ai
test ça marche top »).
**Tag `v0.2.0-test.2` posé** (accord de l'utilisateur, 2026-12-06), annoté, sur `f1b454f`, et poussé sur GitHub
seulement, comme `test.1` (Gitea n'a pas de machine pour fabriquer la release). **`v0.2.0` publiée le 2026-12-06** (accord de l'utilisateur) : `main` avancé de `80e5893` à `ea397f9`
(= `portable`) sur Gitea et GitHub, dossier principal mis à jour ; tag annoté `v0.2.0` sur `ea397f9`, poussé sur
GitHub seulement ; release normale, **« Latest »**, 5 fichiers (zip 96,9 Mo ; Linux-x64 65,7 Mo ; x86_64.AppImage
68,2 Mo ; Linux-arm64 60,8 Mo ; aarch64.AppImage 64,7 Mo), notes complètes ; wiki publié sur Gitea et GitHub
(19 pages, liens vers `main`). Sauvegarde de l'ancien `main` : branche `backup-main-2026-12-06`.

**Pré-release `v0.2.0-test.2` publiée et vérifiée**
(5 fichiers, notes, « Latest » reste `v0.1.0`). **Reste : essayer l'AppImage aarch64 publiée sur le
ClockworkPi**, puis les lignes non cochées de [ESSAIS_A_FAIRE.md](ESSAIS_A_FAIRE.md) (vrai Steam Deck, vrai bureau
Linux, pack HD sur Pi…).

**Origine.** L'utilisateur a essayé la pré-release `v0.2.0-test.1` sur son **ClockworkPi**. L'AppImage x86_64 y
donne « Erreur de format pour exec ».

**Machine de l'utilisateur** (relevé du 2026-12-06) :

| Quoi | Valeur | Conséquence |
|---|---|---|
| Modèle | Raspberry Pi Compute Module 5 Lite Rev 1.0 | GPU V3D 7.1 : OpenGL 3.1 et GLES 3.1, donc le repli GLES servira |
| Mémoire | 7,9 Gio (7,0 Gio disponibles) | le pack HD (949 Mo) tient en mémoire |
| Architecture | `aarch64` | fichiers `aarch64` / `Linux-arm64` |
| glibc | 2.36 (Debian 12, Raspberry Pi OS Bookworm) | sans objet pour `dtr-recomp`, désormais statique (musl) ; le jeu demande `GLIBC_2.17` |
| Session | Wayland | SDL passe par EGL ; fenêtres d'erreur SDL par zenity |
| SDL2 | `libSDL2-2.0.so.0.2600.5` (2.26.5) | suffit : le runtime n'appelle rien de plus récent que SDL 2.0.14 (voir Essais) |
| OpenGL | `libGL.so.1` et `libGLESv2.so.2` présents | `build_zig.sh` trouve `libGL.so.1` ; aucune installation à proposer |

**But.** Une AppImage et un `.tar.xz` pour Linux ARM64, qui compilent et lancent le jeu sur cette machine. Ensuite,
avec l'accord de l'utilisateur, une pré-release `v0.2.0-test.2`.

**Consigne de l'utilisateur** (2026-12-06, transmise par une autre session). Ses mots : « moi je veux que ca soit
compatible au plus grand nombre a condition que les perf soit ok mais pas opti pour mon clock faut que ca
fonctionne quite a installe des truc au besoin avec confirmation ».
- **Compatibilité.** Viser le plus grand nombre de systèmes, pas seulement le ClockworkPi.
- **Réglages.** Pas de réglages propres au ClockworkPi : les défauts restent (filtre « net »).
- **Installation.** Installer ce qui manque chez le joueur, mais toujours avec sa confirmation.

## Règles du chantier (rappel)

- **Où.** Seulement le worktree `H:\Bud Tucker\tucker-portable`, branche `portable`. Jamais `main`.
- **Push.** Sur les deux dépôts :
  - `git push origin portable` (Gitea : la première authentification échoue souvent) ;
  - `git push https://github.com/Linkatplug/DoubleTroubleRecomp.git portable:refs/heads/portable`.
- **Accord.** Rien du jeu dans le dépôt. Demander avant tout téléchargement hors liste, tout tag et toute
  release. Pas de tâche GPU lourde.
- **Fichiers.** Ne pas toucher `launcher/` ; Windows, la version FR et `build.bat` doivent toujours marcher.

## Fait

| Étape | Commit | Résumé |
|---|---|---|
| 1. Rendu OpenGL ES 3.0 | `f1d068a` | repli automatique, `DTR_GLES=1` pour forcer ; images identiques à OpenGL 3.3 |
| 2. Scripts : `build_zig.sh`, `Makefile` | `9be01d8` | cible selon `uname -m`, chemins aarch64, `-fsigned-char` |
| 2. Scripts : paquets | `8f1c967` | `alleger_zig.sh linux-aarch64` ; architecture lue dans l'ELF de zig ; contrôles ; `ARCH` pour appimagetool |
| 3. Essai sous qemu | — | 191 fichiers identiques (headless musl aarch64) ; paquets aarch64 fabriqués et vérifiés |
| 4. `release.yml` | `acc25cc` | job `linux` en matrice x86_64 / aarch64 (`ubuntu-24.04-arm`), SHA-256 en `env` |
| 4. Notes de pré-release | `e20fdb9` | lignes ARM 64 bits (FR, EN) dans `.github/release-notes-test.md` |
| Compatibilité : erreur OpenGL | `3396476` | fenêtre d'erreur traduite sans OpenGL 3.3 ni GLES 3.0 ; marque `fenêtre d'erreur impossible` si SDL ne peut pas l'afficher |
| Compatibilité : `AppRun` | `9694096` | système 32 bits et mauvaise architecture refusés clairement ; SDL2 et libGL proposés à l'installation, après confirmation ; `jeu.log` |
| Compatibilité : `build_zig.sh` | `b14a7ad` | refuse un système 32 bits sur noyau 64 bits |
| Compatibilité : `dtr-recomp` statique | `fdab365` | musl (x86_64, aarch64) dans `release.yml` : plus de glibc demandée ; pas encore lancé en CI |
| Essais locaux musl | `b43598a` | `tools/dtr_recomp_musl.sh` ; C identique sur 5 versions (x86_64, et aarch64 sous qemu) ; paquets x86_64 complets |

## Décisions et raisons

- **`dtr-recomp` en musl statique** (accord de l'utilisateur, 2026-12-06 : « ok on le fait alors »). Il était
  d'abord écarté (« laisse tomber… debi 11 c vieux »), puis repris : peu de travail, et c'est le seul blocage
  pour Debian 11, puisque le jeu demande `GLIBC_2.17` et SDL 2.0.14.
  - **Dans `release.yml`** (commit `fdab365`) :
    - `musl-tools` (apt) ;
    - `rustup target add <arch>-unknown-linux-musl` ;
    - `CC_<cible>=musl-gcc` pour capstone ;
    - `cargo build --target`.
  - **Contrôles.** Le run échoue si le binaire n'est pas statique (`file`), ou s'il ne se lance pas
    (`--version-jeu` sur un dossier absent, code ≥ 126).
  - **Essais en local.** L'utilisateur préfère tout essayer sur son PC, la CI étant trop lente : « install rust
    tampi dans wsl pour faire tout les test en loc ». Rust est installé dans WSL (rustup, profil minimal, 1 Go
    dans `/root/.rustup`), avec les cibles musl x86_64 et aarch64 et `musl-tools`. Le script
    `tools/dtr_recomp_musl.sh` (commit `b43598a`) refait les deux compilations.

- **64 bits seulement** (décision de l'utilisateur, 2026-12-06, transmise par une autre session). Ses mots :
  « ok on reste en 64 Wi, Linux Steam Deck et Arm c deja + que bien pour un jeux dos ».
  - **Cibles.** Windows x64, Linux x86_64 (Steam Deck compris) et Linux aarch64. Pas de version 32 bits
    (armv7l, i686).
  - **Machines 32 bits.** Un message clair suffit, qui conseille l'OS 64 bits. C'est déjà le cas dans
    `AppRun` et `build_zig.sh` (commits `9694096` et `b14a7ad`), y compris pour un système 32 bits sur noyau
    64 bits.
- **Détection du contexte.** `gfx_init` lit `GL_VERSION` : un contexte ES commence par « OpenGL ES ». Ainsi,
  `gfx.h` ne change pas.
- **Fenêtre recréée.** Si le contexte 3.3 core échoue, la fenêtre est détruite et recréée avec les attributs
  ES 3.0 (`SDL_GL_ResetAttributes`). Sous X11, SDL choisit EGL ou GLX au chargement de la bibliothèque GL,
  donc à la création de la première fenêtre OpenGL.
- **Pas de repli si `gfx_init` échoue** après un contexte 3.3 obtenu : ça n'arrive pas avec les pilotes connus,
  et un repli complet demanderait de remettre à zéro tout l'état de `gfx_gl.c`.
- **Swizzle plutôt que conversion.** En GLES, les images ARGB partent en `GL_RGBA`, et la texture échange
  rouge et bleu à la lecture. Aucune copie n'est faite sur le processeur, ce qui compte sur un Pi.
  - **Textures concernées.** `tex_game`, `tex_ovl`, `tex_bg`, les décors et planches HD (`upload_hd`), les
    sprites HD non compressés.
  - **Exclues.** Les cibles de FBO (`tex_xbr`, `tex_snap`) et `tex_mask`, déjà en RGBA.
- **Fonctions GL 1.x.** Elles restent appelées en direct et liées à `-lGL`. Avec GLVND, elles marchent aussi
  sur un contexte EGL : c'est essayé, voir plus bas. Si un système ARM n'avait pas `libGL.so.1` (GLES seul),
  il faudrait les charger par `SDL_GL_GetProcAddress`, comme les fonctions de `GL_FUNCS`.

- **Architecture des paquets lue dans l'ELF de zig** (`od -j 18 -N 2`, 62 = x86_64, 183 = aarch64), plutôt
  qu'un argument de plus. Les appels existants de `release.yml` restent valables, et un mélange (zig ARM,
  traducteur x86) arrête le script au lieu de donner une AppImage cassée.
- **Matrice plutôt que compilation croisée** dans GitHub Actions : `dtr-recomp` (Rust, avec capstone en C) et
  `_real_SDL_config.h` sont ainsi ceux de la machine ARM, sans chaîne croisée à installer.
- **`-fsigned-char` gardé** même si les 191 fichiers sont identiques sans lui : il ne coûte rien, et les
  scénarios ne parcourent pas tout le runtime.
- **Noms de fichiers.** Les fichiers x86 gardent leur nom (cités par les notes et les guides). Les nouveaux :
  `…-Linux-arm64.tar.xz`, `…-aarch64.AppImage`.

- **Installation de SDL2 et libGL** : par le gestionnaire de paquets de la distribution, pas en embarquant
  SDL2 dans l'AppImage. La SDL du système connaît le bureau (Wayland, X11, KMS) et les pilotes, et la licence et
  le poids ne changent pas. Paquets : `apt` (`libsdl2-2.0-0`, `libgl1`). Pour `dnf` et `zypper`, le nom de la
  bibliothèque (`'libSDL2-2.0.so.0()(64bit)'`), ce qui vaut pour `SDL2` comme pour `sdl2-compat`. Pour `pacman` :
  `sdl2`, `libglvnd`.
- **Confirmation obligatoire.** Sans dialogue ni terminal interactif, la commande est seulement affichée.
  `pkexec` sert dans le cas des dialogues, `sudo` dans un terminal.
- **Erreur OpenGL.** SDL affiche lui-même la fenêtre, avec zenity sous Wayland ou sa fenêtre X11. Sinon, le jeu
  écrit le texte suivi de `fenêtre d'erreur impossible`. Avec des dialogues, `AppRun` garde la sortie d'erreur
  dans `jeu.log` et montre ce texte. Le code de sortie seul ne suffit pas : c'est celui du programme DOS.
- **Filtre par défaut.** « net » hors Steam Deck (`runtime/menu.c:34`), le plus léger : rien à changer pour les
  Pi (point 4 de la consigne).

## Essais (résultats chiffrés)

### Étape 1 : rendu GLES (WSL2, Mesa 25.2.8 llvmpipe, 2026-12-06)

- **Méthode.** Un crochet d'essai temporaire, retiré avant le commit, relisait le tampon après N images :
  4 filtres, menu F12 par-dessus, et `gfx_capture`. L'image du jeu était figée, la même pour les deux
  lancements, et la fenêtre faisait 1280×800 sur la partie 3.
- **Shaders.** Ils compilent tels quels en `#version 300 es`, sans erreur de conversion int→float.

| Cas | Résultat |
|---|---|
| Sans pack HD : GLES 3.2 contre GL 4.5 core (GLX) | **0 pixel différent** sur net, lissé, xBR, CRT, menu F12, et les 4 captures |
| Avec pack HD (949 Mo, lu dans `../tucker-recomp/mods`) | CRT et capture CRT identiques. Net, lissé et xBR : 372 à 422 pixels différents, tous dans une zone de 13×12 pixels d'origine, le bras du barman (sprite HD animé, pris à deux instants). Couleurs du décor et des sprites HD justes. |
| Repli : `MESA_GL_VERSION_OVERRIDE=3.1` (comme un Pi) | « OpenGL 3.3 indisponible (GLXBadFBConfig) », puis GLES 3.2 et images |
| X11 forcé en EGL (`SDL_VIDEO_X11_FORCE_EGL=1`), GL et GLES | identiques à la référence (6 images comparées chacun) |
| Wayland (`SDL_VIDEODRIVER=wayland`), GL et GLES | identiques à la référence |
| Windows (NVIDIA RTX 5070) | « OpenGL 3.3.0 NVIDIA » : rien ne change |
| Compilation | MSVC (`build.bat nogen`) et zig (`build_zig.bat nogen`) : code 0, aucun nouvel avertissement |

### Compatibilité (WSL2, 2026-12-06)

AppDir d'essai : l'AppImage x86_64 du premier run (vrai `dtr-recomp` Linux), avec le nouvel `AppRun`,
`build_zig.sh` et `runtime/`. Script : `build/arm/essai_apprun.sh CAS` (hors dépôt).

| Cas | Résultat |
|---|---|
| normal (libs présentes) | aucune question, compilation `x86_64`, jeu lancé (OpenGL 4.5) |
| libGL « absente », sans terminal | `Il manque sur ce système : OpenGL. Installez-le avec : sudo sh -c "apt-get update && apt-get install -y libgl1"` |
| même chose, terminal, réponse « n » | question avec la commande, puis « Installation annulée », commande rappelée |
| même chose, root, réponse « o » | `apt-get` lancé (paquet déjà installé : rien d'installé dans WSL) ; libGL encore « absente » (fausse) : message d'échec avec le journal |
| paquet aarch64 sur x86_64 | « Ce paquet est pour aarch64, mais cette machine est en x86_64. Prenez le fichier …-x86_64.AppImage / Linux-x64.tar.xz. » |
| `getconf LONG_BIT` = 32 | refusé par `AppRun` et `build_zig.sh` |
| GPU sans GL 3.3 ni GLES 3.0, faux zenity | SDL appelle zenity (`--question --switch … --text <message>`) : la fenêtre du jeu suffit |
| même chose, kdialog seul (KDE sans zenity) | SDL échoue, le jeu écrit la marque, `AppRun` appelle `kdialog --error` avec le message |
| Windows | MSVC et zig compilent (`texts.h`, `host_sdl.c`) |

### Fonctions SDL utilisées (2026-12-06)

Méthode : on relève les appels `SDL_*` de `runtime/` (66 fonctions) et, pour chacune, le commentaire
« available since SDL x.y.z » des en-têtes SDL 2.32.10. La plus récente est **`SDL_OpenURL` (2.0.14)**. Le seul
`SDL_VERSION_ATLEAST(2, 24, 0)` porte sur des constantes de manettes, résolues à la compilation. Un binaire
compilé avec les en-têtes SDL 2.30 tourne donc avec une SDL 2.0.14 ou plus récente, dont celle du ClockworkPi
(2.26.5). À refaire si le runtime appelle une nouvelle fonction SDL.

### `dtr-recomp` musl et paquets en local (WSL2, Rust 1.100.1, 2026-12-06)

| Essai | Résultat |
|---|---|
| `dtr-recomp` musl x86_64 (`musl-gcc`, comme la CI) | 10 s ; `static-pie linked`, 3,0 Mo ; se lance (code 1, « TUCKER.EXE introuvable ») |
| `dtr-recomp` musl aarch64, croisé avec zig | 17 s ; `statically linked`, 2,8 Mo. Trois écueils, contournés dans le script : `--target=` de cc-rs, `--fix-cortex-a53-843419`, `_start` en double |
| C produit, comparé au `dtr-recomp` glibc du premier run | **0 différence** sur 158 fichiers (FR, EN, DE, ES, PL), en x86_64 (3 s) comme en aarch64 sous qemu (8 s) |
| Archive et AppImage x86_64, depuis un clone, traducteur musl | 53 Mo et 55 Mo |
| Premier lancement de cette AppImage (données vierges) | traduction, compilation (`OK … x86_64, glibc 2.28`), puis jeu en OpenGL 4.5 ; `appimage.txt` = `fb1d122 fr` ; fermé au bout de 150 s |

### Parcours complet du ClockworkPi, simulé (WSL2, qemu, bibliothèques arm64, 2026-12-06)

**Préparation.** arm64 a été ajouté à apt dans WSL (voir « Pièges »). Les en-têtes SDL2 arm64 viennent de
`libsdl2-dev:arm64` (`HAVE_IMMINTRIN_H` non défini, comme sur la machine ARM de GitHub). Le zig aarch64 est
complet, dans `/root/zig-aarch64`.

**Paquets.** `paquet_release.sh` et `paquet_appimage.sh` tournent depuis `/root/dtr` (commit `f1ba58f`), avec
le `dtr-recomp` musl aarch64 : archive de 49 Mo et AppImage de 52 Mo, les deux en **12 s** (tout dans `/root`).

**Lancement.** Faux `uname` qui répond `aarch64`, données vierges, l'AppImage lancée par `qemu-aarch64`.

| Étape | Résultat |
|---|---|
| contrôles d'`AppRun` | passent : aarch64, 64 bits, `libSDL2` et `libGL` arm64 trouvées, aucune question |
| traduction et compilation, zig aarch64 sous qemu | **76 s** ; `OK : build/tucker et build/tucker_headless (version fr, zig, aarch64, glibc 2.28)` |
| jeu aarch64 | démarre : `[gfx] OpenGL 4.5 (Core Profile) Mesa 25.2.8, llvmpipe` ; fermé au bout du délai |
| relance avec `MESA_GL_VERSION_OVERRIDE=3.1`, comme le CM5 (V3D : OpenGL 3.1) | pas de recompilation ; « OpenGL 3.3 indisponible (GLXBadFBConfig) », puis **`OpenGL ES 3.2`**, shaders compilés sans erreur |

**AppImage d'essai pour le ClockworkPi.**
`build/arm/DoubleTroubleRecomp-local-f1ba58f-aarch64.AppImage` (52 Mo, SHA-256 `57c4a7916de2354d…`), hors dépôt.
Elle diffère de celle de la CI sur un seul point : son `dtr-recomp` a été lié par zig, et non par `musl-gcc`
sur une machine ARM. Le C qu'il produit est identique.

**Piège.** Le noyau ne lance pas une AppImage aarch64 par binfmt. L'AppImage écrit `AI\x02` dans les octets 8
à 10 de l'en-tête ELF, que le motif binfmt de qemu exige nuls. Il faut la lancer par `qemu-aarch64 X.AppImage`.
Ses sous-processus (AppRun, zig, le jeu) passent ensuite par binfmt. Sur un vrai Pi, la question ne se pose pas.

### Run GitHub (lancé à la main sur `portable`, commit `a143039`, 2026-12-06)

Les trois jobs ont produit leurs fichiers (Windows, Linux x86_64, Linux aarch64). Artefacts dans `build/ci`,
inspectés et essayés dans `/root/ci` (WSL), puis supprimés de WSL.

| Contrôle | x86_64 | aarch64 |
|---|---|---|
| Fichiers | `…-Linux-x64.tar.xz` 54 Mo, `…-x86_64.AppImage` 55 Mo | `…-Linux-arm64.tar.xz` 49 Mo, `…-aarch64.AppImage` 52 Mo |
| `dtr-recomp` | `static-pie linked` (musl, `musl-gcc` de la CI) | `statically linked` (musl, machine ARM) |
| Même `dtr-recomp` dans l'archive et l'AppImage | oui | oui |
| zig, en-têtes libc gardés | x86_64 ; `x86_64-linux-gnu`, `x86-linux-any`… | aarch64 ; `aarch64-linux-gnu`, `aarch64-linux-any`… |
| `_real_SDL_config.h` | `HAVE_IMMINTRIN_H 1` | `HAVE_IMMINTRIN_H` non défini |
| `VERSION` | `v0.2.0-test.1-33-ga143039` | idem |
| C produit, 5 versions du jeu | 158 fichiers, **0 différence** | 158 fichiers, **0 différence** (sous qemu) |
| AppImage de bout en bout, données vierges | compilation en 6 s, jeu en OpenGL 4.5 | sous qemu, OpenGL limité à 3.1 : compilation en 74 s, jeu en **OpenGL ES 3.2** |

Zip Windows du même run : launcher, `DoubleTroubleRecomp.bat`, zig, SDL2, `bin/dtr-recomp.exe`, même `VERSION`.
Les craintes d'avant le run sont levées : `rustup` et `cargo` existent sur `ubuntu-24.04-arm`, et capstone
compile avec `musl-gcc`.

## Reste à faire (dans l'ordre)

1. ~~Rendu GLES, essai dans WSL~~ (fait).
2. ~~Scripts~~ (fait).
3. ~~headless aarch64 sous qemu : 191 identiques~~ (fait).
4. ~~Matrice ARM dans `release.yml`~~ (fait).
5. ~~Run lancé à la main, artefacts essayés~~ (fait : voir « Run GitHub » ci-dessus).
6. ~~Documentation~~ (fait).
7. ~~Accord de l'utilisateur, tag `v0.2.0-test.2`~~ (fait : tag sur `f1b454f`, poussé sur GitHub).
   - **Notes de la pré-release.** Réécrites à sa demande : pour chaque machine (Windows, Linux PC, Steam Deck,
     ARM), comment lancer, ce qui marche et ce qui n'est pas encore sûr, d'après
     [ESSAIS_A_FAIRE.md](ESSAIS_A_FAIRE.md). Le jeu se donne par un dossier, pas par l'ISO : mieux vaut
     décompresser l'image, car une image montée doit l'être à chaque lancement.
   - **Tag.** Sur la tête de `portable`, poussé sur GitHub ; le workflow fabrique alors la pré-release, car le
     tag a un tiret.
   - **Après la publication.** Vérifier la page de la pré-release (5 fichiers, notes de test), puis
     l'AppImage aarch64 publiée sur le ClockworkPi.

### Risques à surveiller sur le ClockworkPi

- ~~Compilation musl de `dtr-recomp` en CI~~ : réussie au premier run (voir « Run GitHub »).
- ~~SDL2 du système plus ancienne que les en-têtes~~ : vérifié, sans risque jusqu'à SDL 2.0.14 (voir Essais).
- **`libGL.so.1`.** `build_zig.sh` l'exige pour lier. Le ClockworkPi l'a. Il pourrait manquer sur un système
  GLES seul, sans GLVND ; `AppRun` propose alors d'installer `libgl1`. Autre voie : charger les fonctions
  GL 1.x par `SDL_GL_GetProcAddress` et ne plus lier `-lGL`.
- **Performances.** xBR, CRT et le pack HD (949 Mo) peuvent être lourds sur un GPU de Pi.

### Étapes 2 et 3 : scripts et essais sous qemu (WSL2, qemu-user 8.2.2, 2026-12-06)

| Essai | Résultat |
|---|---|
| `alleger_zig.sh … linux-aarch64` | 315 Mo → 202 Mo (copie du zig x86) ; 302 Mo → 189 Mo (zig aarch64) |
| headless `aarch64-linux-gnu.2.28`, zig allégé, croisé | 5 s ; binaire aarch64, au plus `GLIBC_2.17` |
| `host_sdl.c`, `gfx_gl.c`, `hd_sprites.c`, `dxt.c` pour aarch64 (`-c`) | compilent (`-DSDL_DISABLE_IMMINTRIN_H`) |
| headless `aarch64-linux-musl` statique, zig complet, sous qemu | 40 s de compilation ; **191 fichiers identiques** à `build/essai_msvc`, en 12 s |
| même chose **sans** `-fsigned-char` | 191 identiques aussi |
| `build_zig.sh nogen` en x86_64 (WSL) | inchangé : `OK … (version fr, zig, x86_64, glibc 2.28)` |
| `paquet_release.sh linux` avec zig aarch64, depuis un clone | `architecture : aarch64`, archive de 49 Mo |
| `paquet_appimage.sh` avec zig aarch64, `runtime-aarch64` et appimagetool **x86_64** | AppImage aarch64 de 52 Mo (ELF aarch64 static-pie), extraite sous qemu : zig et `dtr-recomp` aarch64, en-têtes libc aarch64 seulement |
| zig aarch64 de l'AppImage, lancé sous qemu, compile le jeu | compile en 43 s (headless, cache vide), 59 s avec les fichiers SDL ; même taille que le binaire du zig x86 (2 236 360 octets), 62 octets différents : l'heure de compilation (`__TIME__` des rapports de bug) |

Le traducteur de ces essais était factice : le headless aarch64 tenait lieu de `dtr-recomp`, juste pour la
vérification d'architecture. Le vrai `dtr-recomp` aarch64 viendra du run GitHub.

## Pièges rencontrés

- **Lenteur des essais dans WSL** (demande de l'utilisateur, transmise par une autre session). Ce qui coûte,
  ce sont les copies entre WSL et H: : zig fait 300 Mo en milliers de petits fichiers, et sa copie vers
  `/mnt/h` traînait à 5 % du processeur. WSL a 20 cœurs et 14 Go libres. **Règle :**
  - ne pas recopier zig : le lire en place (`third_party/zig-linux`), ou faire l'allègement sur une copie dans
    `/root` ;
  - mettre paquets, AppDir, caches de zig et cibles de cargo dans `/root/…` (clone `/root/dtr`, cache
    `/root/zig-cache`) ;
  - lire le jeu et H: par `/mnt/h/…`, sans les copier ;
  - ne recopier sur H: que ce qu'il faut garder, et supprimer les dossiers d'essai à la fin.
- **arm64 dans apt de WSL** (accord de l'utilisateur, 2026-12-06), pour lier et lancer le jeu ARM sous qemu.
  - **Ce qui a changé.**
    - `dpkg --add-architecture arm64` ;
    - dans `ubuntu.sources` et la source du PPA deadsnakes, `Architectures: amd64` ajouté (originaux dans
      `/root/apt-sauvegarde`) ;
    - nouveau fichier `/etc/apt/sources.list.d/ubuntu-ports-arm64.sources` (ports.ubuntu.com, arm64).
  - **Installé** (111 paquets, 123 Mo) : `libsdl2-2.0-0:arm64`, `libgl1:arm64`, `libgl1-mesa-dri:arm64`,
    `libegl1:arm64`, `libegl-mesa0:arm64`, `libgles2:arm64`.
  - **En-têtes SDL2 arm64.** Ils sont tirés de `libsdl2-dev:arm64` (`apt-get download` puis `dpkg -x`) vers
    `/root/sdl-arm64`, sans installer le paquet.
  - **Marche arrière.**
    1. `apt-get purge '.*:arm64'` ;
    2. `dpkg --remove-architecture arm64` ;
    3. remettre les deux fichiers de `/root/apt-sauvegarde`, et supprimer `ubuntu-ports-arm64.sources`.
  - **Simuler un Pi.** Un faux `uname` (`/root/shim-arm/uname`, qui répond `aarch64` à `-m`) en tête du `PATH`.
    zig, `dtr-recomp` et le jeu aarch64 passent alors par binfmt (qemu).
  - **Ménage du 2026-12-06.** `build/arm` est passé de 1,6 Go à 2,3 Mo. Il reste les scripts d'essai, le
    lanceur qemu et `tucker_headless_musl`. Dans `/root`, il reste `dtr` et `zig-cache`. `usbboot` et `snap`
    ne viennent pas de ce chantier : ne pas y toucher. `build/arm/essai_apprun.sh` pointe vers un AppDir
    supprimé ; il faudra le refaire dans `/root` pour s'en resservir.

- **Heredoc de Git Bash.** Dans un script Python passé par heredoc, `'\\n'` devient un saut de ligne. Écrire
  les scripts dans le scratchpad avec l'outil d'écriture (voir le prompt du chantier).
- **`sed '/A/,/B/d'`** sur un bloc ajouté laisse la ligne vide qui le suivait : contrôler `git diff` avant de
  commiter.
- **Horloge de WSL.** `make` signale « modification time in the future » : c'est sans gravité.
- **binfmt dans WSL.** `qemu-user-binfmt` est installé, mais rien n'est enregistré : il n'y a pas de
  `systemd-binfmt` actif. Un binaire aarch64 donne « Exec format error ». Deux voies :
  - passer par `qemu-aarch64 BINAIRE` (petit lanceur `build/arm/headless_qemu.sh` pour `essai_images.sh`) ;
  - enregistrer à la main, en root : `grep -v '^#' /usr/lib/binfmt.d/qemu-aarch64.conf >
    /proc/sys/fs/binfmt_misc/register`. C'est indispensable pour lancer zig aarch64, qui relance ses
    sous-processus, et ça ne dure que jusqu'au redémarrage de WSL.
- **WSL et git.** Il ne lit pas ce worktree. Pour un essai de paquet : `git bundle create build/portable.bundle
  HEAD`, puis `git clone` dans `~/arm-paquet` (pas `/tmp`, qui peut être vidé).
- **Pack HD.** Il est dans le dossier principal (`../tucker-recomp/mods`). On le lit avec `--mods`, sans rien y
  écrire.

## Questions en attente pour l'utilisateur

- ~~Jeu ARM complet en local~~ : accepté et fait (voir « Parcours complet du ClockworkPi, simulé »).
- **Essai sur le ClockworkPi : réussi.** L'utilisateur a lancé
  `build/arm/DoubleTroubleRecomp-local-f1ba58f-aarch64.AppImage` (commit `f1ba58f`) sur son CM5, et le jeu
  marche (« j'ai test ça marche top »).
  - **Mesures de l'utilisateur** (2026-12-06), avec l'AppImage lancée depuis le gestionnaire de fichiers, puis
    avec `-v` :

    | Quoi | Résultat |
    |---|---|
    | Première compilation (traduction + zig) | **51 s** (`runtime/main.c` 09:38:57, `build/tucker` 09:39:48) |
    | Contexte | `OpenGL 3.3 indisponible (Could not create GL context: GLXBadFBConfig)`, puis **`OpenGL ES 3.1 Mesa 24.2.8-1~bpo12+rpt5, V3D 7.1.10.2`** : le repli GLES sert bien, ici par GLX (XWayland) |
    | Filtres Net, Lissé, CRT | fluides |
    | Filtre xBR | marche, mais **un peu lent** (« XBR c'est un peu trop pour un Pi ») |
    | Pack HD | pas essayé : l'utilisateur n'en a pas sur cette machine ; il le verra avec le launcher |

  - **Décision.** Les réglages par défaut ne changent pas : le filtre « net » reste celui par défaut hors Steam
    Deck, et xBR n'est choisi que par le joueur.
  - **Piste, sans demande de l'utilisateur.** xBR rend une texture ×4 (1280×800), avec 25 lectures par pixel,
    puis une passe « lissé ». Sur un GPU de Pi, un rendu ×2, ou un avertissement dans le menu F12, l'allégerait.
    **Refusé par l'utilisateur** (2026-12-06 : « Non, ça ira ») : xBR reste tel quel.
- ~~Modèle et système du ClockworkPi~~ : reçus (voir « Machine de l'utilisateur »).
- ~~Run GitHub~~ : lancé, artefacts validés.
- ~~Tag `v0.2.0-test.2`~~ : posé et poussé. À vérifier : la page de la pré-release (5 fichiers, notes).
