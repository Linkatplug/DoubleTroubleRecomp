# Chantier ARM (aarch64) : suivi et passation

Document de passation : il doit suffire pour reprendre le chantier sans relire la conversation. Il est mis à jour
et commité après chaque étape. Le détail technique durable va dans [PORTABLE.md](PORTABLE.md) ; ce que le
launcher devra reprendre va dans [LAUNCHER_A_ADAPTER.md](LAUNCHER_A_ADAPTER.md).

## État

**Étapes 1 à 4 sur 7 terminées** : rendu GLES, scripts, essai sous qemu, matrice de `release.yml`.
**Prochaine : le run GitHub**, que l'utilisateur doit lancer à la main (voir « Questions en attente »).

**Origine.** L'utilisateur a essayé la pré-release `v0.2.0-test.1` sur son **ClockworkPi** (aarch64, modèle
exact inconnu). L'AppImage x86_64 y donne « Erreur de format pour exec ».

**But.** Une AppImage et un `.tar.xz` pour Linux ARM64, qui compilent et lancent le jeu sur cette machine. Ensuite,
avec l'accord de l'utilisateur, une pré-release `v0.2.0-test.2`.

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

## Décisions et raisons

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

## Reste à faire (dans l'ordre)

1. ~~Rendu GLES, essai dans WSL~~ (fait).
2. ~~Scripts~~ (fait).
3. ~~headless aarch64 sous qemu : 191 identiques~~ (fait).
4. ~~Matrice ARM dans `release.yml`~~ (fait, pas encore lancée).
5. **Run lancé à la main** par l'utilisateur : Actions → Release → *Run workflow* → branche `portable`.
   - **Artefacts.** Il les dépose dans `build/ci`.
   - **Contrôles.**
     - le job aarch64 est vert ;
     - `cargo` existe bien sur `ubuntu-24.04-arm` (à vérifier dans le journal) ;
     - la glibc demandée par `dtr-recomp` aarch64 est affichée dans le journal ;
     - les fichiers sont aarch64 (`file`), et l'AppImage s'extrait sous qemu.
   - **Essai réel.** C'est l'utilisateur qui le fait, sur le ClockworkPi.
6. **Documentation.** PORTABLE.md et LAUNCHER_A_ADAPTER.md sont à jour jusqu'à l'étape 4. Il restera à y
   noter les résultats du run et du ClockworkPi.
7. **Accord de l'utilisateur** avant le tag `v0.2.0-test.2`.

### Risques à surveiller sur le ClockworkPi

- **glibc de `dtr-recomp`.** Compilé sur Ubuntu 24.04 ARM, il demandera sans doute `GLIBC_2.34` ou plus,
  comme sur x86. Une image ClockworkPi plus ancienne (Debian 11, glibc 2.31) le refuserait. Le jeu, lui, ne
  demande que `GLIBC_2.17`.
  - **Remède possible.** Compiler `dtr-recomp` en musl statique, avec la cible Rust
    `aarch64-unknown-linux-musl` et `musl-tools`. C'est une nouvelle dépendance de CI : à demander.
- **SDL2 du système.** Les en-têtes livrés sont ceux d'Ubuntu 24.04 (SDL 2.30). Si la SDL du ClockworkPi est
  plus ancienne, une fonction récente appelée par le runtime manquerait au lancement (« undefined symbol »).
- **`libGL.so.1`.** `build_zig.sh` l'exige pour lier. Sur un système GLES seul, sans GLVND, il manquerait. Il
  faudrait alors charger les fonctions GL 1.x par `SDL_GL_GetProcAddress` et ne plus lier `-lGL`.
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

- **Modèle du ClockworkPi.** La sortie de `cat /proc/device-tree/model; free -h` donnerait le module (CM4, CM5,
  A06…), donc le GPU et la mémoire.
- **Système du ClockworkPi.** La sortie de `uname -m; ldd --version | head -1; echo $XDG_SESSION_TYPE;
  ls /usr/lib/aarch64-linux-gnu/ | grep -E 'libSDL2-2|libGL.so|libGLESv2'` donnerait l'architecture, la glibc,
  la session (X11 ou Wayland), et la présence de SDL2, libGL et GLES.
- **Run GitHub.** L'utilisateur doit le lancer à la main : Actions → Release → *Run workflow* → `portable`.
  Il dépose ensuite les artefacts dans `build/ci`.
