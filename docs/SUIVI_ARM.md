# Chantier ARM (aarch64) : suivi et passation

Document de passation : il doit suffire pour reprendre le chantier sans relire la conversation. Il est mis à jour
et commité après chaque étape. Le détail technique durable va dans [PORTABLE.md](PORTABLE.md) ; ce que le
launcher devra reprendre va dans [LAUNCHER_A_ADAPTER.md](LAUNCHER_A_ADAPTER.md).

## État

**Étape 1 sur 7 terminée** (rendu OpenGL ES). Prochaine : l'architecture aarch64 dans les scripts.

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
2. **Scripts.**
   - **`build_zig.sh`.**
     - `-fsigned-char` ;
     - cible `aarch64-linux-gnu.2.28` selon `uname -m` ;
     - chemins `/usr/lib/aarch64-linux-gnu` et `/lib/aarch64-linux-gnu` dans `find_lib`, et dans le repli
       `pkg-config` (`-idirafter`).
   - **`tools/alleger_zig.sh`.** Une cible `linux-aarch64`.
   - **`tools/paquet_release.sh` et `tools/paquet_appimage.sh`.**
     - l'architecture en argument ou détectée ;
     - `ARCH=aarch64` pour appimagetool ;
     - les noms `…-Linux-arm64.tar.xz` et `…-aarch64.AppImage`.
3. **`tucker_headless` aarch64-linux-musl** (zig complet), sous `qemu-aarch64` dans WSL. Il faut installer
   `qemu-user` (accepté). Attendu : 191 fichiers identiques à `build/essai_msvc`.
4. **`release.yml`.** Le job `linux` en matrice : x86_64 sur `ubuntu-latest`, aarch64 sur `ubuntu-24.04-arm`.
   Les SHA-256 aarch64 de zig, d'appimagetool et du runtime vont dans `env`.
5. **Run lancé à la main** par l'utilisateur (Actions → Release → Run workflow → `portable`). Les artefacts vont
   dans `build/ci`, puis on les essaie sous qemu, ou c'est l'utilisateur qui les essaie sur le ClockworkPi.
6. **Documentation.** PORTABLE.md, LAUNCHER_A_ADAPTER.md, notes de release.
7. **Accord de l'utilisateur** avant le tag `v0.2.0-test.2`.

## Pièges rencontrés

- **Heredoc de Git Bash.** Dans un script Python passé par heredoc, `'\\n'` devient un saut de ligne. Écrire
  les scripts dans le scratchpad avec l'outil d'écriture (voir le prompt du chantier).
- **`sed '/A/,/B/d'`** sur un bloc ajouté laisse la ligne vide qui le suivait : contrôler `git diff` avant de
  commiter.
- **Horloge de WSL.** `make` signale « modification time in the future » : c'est sans gravité.
- **Pack HD.** Il est dans le dossier principal (`../tucker-recomp/mods`). On le lit avec `--mods`, sans rien y
  écrire.

## Questions en attente pour l'utilisateur

- **Modèle du ClockworkPi.** La sortie de `cat /proc/device-tree/model; free -h` donnerait le module (CM4, CM5,
  A06…), donc le GPU et la mémoire.
- **Système du ClockworkPi.** La sortie de `uname -m; ldd --version | head -1; echo $XDG_SESSION_TYPE`
  donnerait l'architecture, la version de glibc et la session (X11 ou Wayland).
