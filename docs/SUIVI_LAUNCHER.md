# Suivi : launcher Windows « rien à installer » (branche `portable`)

Passation pour une session qui reprendrait le chantier. Le cahier des charges est
[LAUNCHER_A_ADAPTER.md](LAUNCHER_A_ADAPTER.md) (section 2 pour Windows), les essais par machine sont dans
[ESSAIS_A_FAIRE.md](ESSAIS_A_FAIRE.md), le journal technique dans [PORTABLE.md](PORTABLE.md), section « Launcher ».

**Règles.** Travail dans le worktree `tucker-portable`, branche `portable` seulement ; `main` est gelé pour
`launcher/` (base de `portable` : `80e5893`). Push sur `origin` (Gitea) et sur GitHub. Tag et release : seulement
avec l'accord de l'utilisateur.

## État

Étape 1 (launcher Windows « zig d'abord ») : **faite et essayée**, sur un zip local puis sur le zip **de la CI**
(run manuel sur `portable`, commit `35e29f6`), 2026-12-06. Notes de pré-release à jour (le launcher est la voie
conseillée sous Windows). **Pré-release `v0.2.0-test.3` publiée** (accord de l'utilisateur ; tag annoté sur
`4fcd33a`, GitHub seulement) et vérifiée : 5 fichiers, « Latest » reste `v0.1.0`.
**Cap sur une vraie `v0.2.0` publiée depuis `main`** (demande de l'utilisateur), avec, avant : version visible
(launcher et jeu, fait), **launcher sous Linux** (fait et essayé dans WSL, dans l'AppImage et l'archive), notes
de release avec le détail des changements depuis `v0.1.0`, doc réécrite (FR fait, puis EN, DE, ES, PL) et
wiki. Fait aussi : messages hors launcher en 5 langues (`--langue`), doc réécrite dans les 5 langues (README, guides,
textures HD par machine, notes de release v0.2.0 avec tout le détail depuis v0.1.0), wiki régénéré mais **pas
publié** (à publier avec la release, liens vers `main`).
**Run CI `af33f42` : launcher aarch64 en échec à l'édition de liens** (`-Wl,--fix-cortex-a53-843419`), corrigé
par une autre session (`4337dbe`). Run `4337dbe` vert, artefacts essayés (2026-12-06). 
**`v0.2.0` publiée le 2026-12-06** (accord de l'utilisateur) : `main` avancé de `80e5893` à `ea397f9`
(= `portable`) sur Gitea et GitHub, dossier principal mis à jour ; tag annoté `v0.2.0` sur `ea397f9`, poussé sur
GitHub seulement ; release normale, **« Latest »**, 5 fichiers (zip 96,9 Mo ; Linux-x64 65,7 Mo ; x86_64.AppImage
68,2 Mo ; Linux-arm64 60,8 Mo ; aarch64.AppImage 64,7 Mo), notes complètes ; wiki publié sur Gitea et GitHub
(19 pages, liens vers `main`). Sauvegarde de l'ancien `main` : branche `backup-main-2026-12-06`.
**Reste** : les essais non cochés de `ESSAIS_A_FAIRE.md` (vrai Steam Deck, vrai bureau Linux,
Windows vierge, launcher sur le Pi) et, plus tard, avec accord : `hd_export.py` en Rust, musique du launcher sous Linux.
Sauvegarde de `main` : branche `backup-main-2026-12-06` (= `80e5893`), sur Gitea et GitHub, à ne jamais toucher.

## Décisions

| Date | Décision | Raison |
|---|---|---|
| 2026-12-06 | **zig par défaut, MSVC en option.** Le launcher compile avec `build_zig.bat`. Une case « Compiler avec MSVC (build.bat) » n'est active que si MSVC 2022, Python et capstone sont présents. Sans zig ni traducteur, MSVC sert de repli s'il est complet. | Choix de l'utilisateur. Les deux voies donnent les mêmes 191 fichiers ; zig est la seule voie du zip de release. |
| 2026-12-06 | **Mise à jour désactivée dans une archive** (pas de `.git`) : version lue dans `VERSION`, lien vers la page des releases GitHub. Pas de téléchargement automatique. | Choix de l'utilisateur : aucune nouvelle fonction ni dépendance. |
| 2026-12-06 | **Après le launcher Windows : pré-release `v0.2.0-test.3`** (pas encore `v0.2.0`). Le tag reste à confirmer au moment de le poser. | Choix de l'utilisateur : faire essayer le zip sur d'autres PC d'abord. |
| 2026-12-06 | **Version du jeu : la table MD5 du launcher reste**, et un test (`cargo test`) vérifie qu'elle a les mêmes empreintes que `recomp/src/version.rs`. | Reconnaissance immédiate à chaque vérification, sans lancer de processus, et même quand le traducteur manque (l'écran peut alors dire ce qui manque). Le test empêche les deux tables de diverger. |
| 2026-12-06 | **Pas de launcher Linux pour `v0.2.0-test.3`** : on finit Windows d'abord. Sous Linux, l'AppImage (`AppRun`) compile et lance le jeu sans launcher. Le launcher Linux (`LAUNCHER_A_ADAPTER.md`, section 3) sera rediscuté après la pré-release. | Choix de l'utilisateur. |
| 2026-12-06 | **Vraie `v0.2.0` depuis `main`**, après la test.3. La doc présente la release comme la version normale ; notes de release avec tout le détail des changements depuis `v0.1.0`. | Demande de l'utilisateur. |
| 2026-12-06 | **Version visible** : launcher `v0.2.0` dans sa barre de titre (`Cargo.toml`) ; jeu : `DTR_COMMIT` (VERSION de la release, sinon le commit) dans le titre de sa fenêtre ; version du jeu compilé dans le launcher (`build\version.txt`). | Demande de l'utilisateur. |
| 2026-12-06 | **Launcher sous Linux avant `v0.2.0`**, livré dans l'AppImage et l'archive ; AppRun l'ouvre s'il y a un écran (mode direct gardé : `--sans-launcher`, `--cd`, terminal, ou si le launcher ne s'ouvre pas). Crates X11/Wayland d'eframe validées (MIT/Apache). **Pas de musique sous Linux** pour l'instant. | Choix de l'utilisateur. |
| 2026-12-06 | **Launcher Linux lié par zig avec la glibc 2.28** (`tools/zig_linker.sh`) : lié sur Ubuntu 24.04, il demandait la glibc 2.39 (pas de Debian 12, Pi OS Bookworm…). Même cible que le jeu (`build_zig.sh`). | Compatibilité « au plus grand nombre » (consigne de l'utilisateur). |
| 2026-12-06 | **Runtime C statique sous Windows** (`+crt-static`) pour le launcher et `dtr-recomp` : plus de `VCRUNTIME140.dll`. | Accord de l'utilisateur. |

## Fait

| Commit | Quoi |
|---|---|
| `f78192e` | ce document |
| `eced0b8` | prérequis zig, traducteur, SDL2 ; MSVC, Python, capstone en « Facultatif », sans pip ; case « Compiler avec MSVC » (`use_msvc` dans `launcher.ini`) ; racine avec `build_zig.bat` ; message « environ une minute » ; traductions DE, ES, PL |
| `b1a299e` | hors git : `VERSION` affichée, lien vers les releases ; `build_zig.bat` et `recomp/src` dans les fichiers du moteur |
| `c526512` | pack HD grisé sans Python, avec une phrase et le lien python.org |
| `b49ad72` | test : table MD5 du launcher = celle de `recomp/src/version.rs` |
| `4634c84` | runtime C statique (launcher, `dtr-recomp`) ; `release.yml` vérifie l'absence de `VCRUNTIME140.dll` |
| `3d0fb72` | `tools/wiki_sync.py` : branche des liens en argument, accueil « rien à installer » |
| `98f3186`, `90569fd` | version dans le titre du jeu et du launcher, version du jeu compilé dans le launcher |
| `f20f390`, `2fca7af` | launcher sous Linux (`plat.rs`), lié par zig (glibc 2.28) |
| `8b4064f` | AppImage et archive Linux avec le launcher ; `AppRun` l'ouvre |

`cargo test --release` dans `launcher/` : 20 tests, tous verts.

## Pack HD doux et barres de progression (2026-12-06, après la v0.2.0, branche `portable`)

L'utilisateur : la création du pack faisait couper ses écrans et planter sa carte (RTX 5070), surtout sur les
sprites ; on croyait que c'était planté faute de vraie barre. Fait (commits `283e94f`, `cf93ccc`, `9f2405b`) :
- **`launcher/src/upscale.rs`** : agrandissement par morceaux (384 px, ou 256 en « carte graphique modeste »),
  marge recouverte, priorité basse, pause (0,5 s ou 1,5 s), tuiles 128 puis 64 puis 32, arrêt après 3 images
  ratées. Étapes internes de tâche : `@vider` et `@agrandir` (lignes séparées par des tabulations).
- **Création du pack** : Python exporte les originaux dans `<pack>/.source`, le launcher agrandit. Méthode
  Processeur (`hd_export.py --echelle 2|4`). Taille ×2/×3/×4 : dossiers `_x2`, `_x3`, `mod.ini` `scale=` et
  `method=cpu`. Tous les modèles d'Upscayl sont proposés ; un modèle ×2 ou ×3 est reconnu par son nom (`-z`).
- **Barres** : `@progression FAIT TOTAL` (pack), `@fichiers N` + lignes de zig `--verbose-cc` (compilation,
  `DTR_PROGRESSION=1` posé par le launcher), temps écoulé pendant la préparation ; lignes techniques cachées.
- **Réparer** passe encore par `hd_export.py --upscayl` (avec `--upscayl-echelle`, tuiles 64/32, pause 1 s).
- **Paquets** (après un premier essai réel : processeur à 136 W) : un lancement d'Upscayl coûte ≈ 16 s de temps
  processeur ; les morceaux partent donc par paquets de 16 (8 en carte modeste), `@agrandir` a un 9e champ (LOT).
  Le faux Upscayl de test traite aussi un dossier et note ses lancements (`FAUX_UPSCAYL_JOURNAL`).
- **Arrêt au premier problème, reprise** (après un 2e essai réel : écrans noirs, Reset, MMU Fault nvlddmkm 13/153 sur
  la RTX 5070 ; le launcher reprenait seul un morceau raté) : `upscale.rs` s'arrête au premier morceau raté ou à la
  première erreur du pilote dans le journal Windows (`erreur_pilote`, wevtutil), sans rien relancer ; une image
  déjà présente à la bonne taille est sautée (reprise). `hd_export.py` (Réparer) : arrêt à la première image ratée.
- **Note du paquet en cours** (après un 3e essai : écrans noirs au même endroit, sans trace dans le journal) :
  `hd/.upscayl_en_cours` liste les images du paquet pendant chaque lancement d'Upscayl ; retrouvée au démarrage,
  ces images passent par le processeur (`agrandir_processeur`, Scale2x en Rust). Planches en cause sur la RTX 5070 :
  A35_03, A35_05, A35_06 (1024 × ~135).
- Pas encore essayé jusqu'au bout avec le vrai Upscayl (règle : ne jamais lancer soi-même un calcul GPU lourd) : c'est à
  l'utilisateur. Voir `ESSAIS_A_FAIRE.md`, section « Pack HD ».

## Essais

Zip fabriqué par `sh tools/paquet_release.sh windows build/essai_launcher essai third_party/zig
third_party/SDL2-2.32.10 recomp/target/release/dtr-recomp.exe launcher/target/release/DoubleTroubleLauncher.exe`
(99 Mo, `VERSION` = `v0.2.0-test.2-7-gb49ad72`), décompressé dans `build\essai_launcher\x`. Launcher lancé par
un script qui met `APPDATA` dans `build\essai_launcher\appdata` (les réglages de l'utilisateur ne sont pas
touchés) et, pour l'essai « sans outils », `PATH` = `System32;Windows;WindowsPowerShell` (ni Python, ni git).

| Essai | Résultat |
|---|---|
| Sans Python ni git, FR | prérequis verts ; MSVC 2022 trouvé (par `vswhere`, hors `PATH`) mais Python absent : case MSVC grisée ; « Générer et compiler » par zig, ~1 min cache vide, `OK … (version fr, zig)` ; jeu lancé puis fermé |
| Sans Python, US | « English (reconnue) », `build_en\`, ~20 s ; jeu lancé puis fermé |
| Sans Python, DE | « Deutsch (reconnue) », `build_de\` ; « Recompiler seulement » = `build_zig.bat nogen de`, OK |
| Pack HD sans Python | boutons grisés, phrase et lien affichés |
| Avec Python 3.12.8, capstone 5.0.6, MSVC | zig reste la voie par défaut ; case cochée → `build.bat` FR, OK |
| Non-régression | FR par zig et FR par MSVC, compilés par le launcher : 191 fichiers identiques à `build/essai_msvc` |

Pas essayé : la fenêtre de choix du dossier et l'image `.iso` (inchangées), ES et PL, un PC sans MSVC du tout.

**Zip de la CI** (run manuel de `release.yml` sur `portable`, commit `35e29f6`, artefact
`DoubleTroubleRecomp-35e29f6-windows.zip` dans `build\ci`, zip intérieur 101 Mo, `VERSION` =
`v0.2.0-test.2-8-g35e29f6`). Décompressé dans `build\essai_ci\x`, même script de lancement (`APPDATA` dans
`build\essai_ci\appdata`, `PATH` sans Python ni git).

| Essai | Résultat |
|---|---|
| Launcher de la CI | contient les nouveaux textes, plus aucune trace de `pip install` |
| FR | prérequis verts ; « Générer et compiler » par zig, cache vide, ~1 min ; jeu lancé puis fermé ; **191 fichiers identiques** |
| US | « English (reconnue) », `build_en\`, ~20 s ; jeu lancé puis fermé |
| DE | « Deutsch (reconnue) », `build_de\` ; jeu lancé puis fermé |

**Launcher Linux** (WSL2, Ubuntu 24.04, WSLg ; jeu FR copié dans `/root`) :

| Essai | Résultat |
|---|---|
| Compilation (cargo, lié par zig) | 21,5 Mo ; demande au plus `GLIBC_2.28` ; seulement libc, libm, libdl, libpthread ; X11, Wayland, libGL chargés à l'exécution ; 20 tests verts |
| Dossier comme l'archive Linux (CI `35e29f6` + ce launcher) | prérequis verts (zig-linux, `bin/dtr-recomp`, libSDL2, libGL) ; message « ni zenity ni kdialog » ; FR reconnu ; `sh build_zig.sh` ; `build/tucker · v0.2.0-test.2-8-g35e29f6` ; jeu lancé puis quitté (« jeu terminé, code 0 ») ; `saves/` créé |
| AppDir (`paquet_appimage.sh … aucun "" LAUNCHER`), HOME d'essai | `AppRun` prépare `~/.local/share/DoubleTroubleRecomp` et ouvre le launcher ; zig et traducteur pris dans le paquet ; le dossier du jeu de `cd.txt` passe dans `launcher.ini` ; compilation (~1 min, cache vide) ; jeu lancé, titre `recomp 8b4064f` ; sauvegardes dans `~/.local/share/DoubleTroubleRecomp/saves` |
| Launcher tué (code ≠ 0) | `AppRun` passe au mode direct et lance le jeu (repli voulu) |
| Arrêter | `kill -TERM -- -PGID` arrête l'étape et tous ses enfants (essai sur un groupe de `sleep`) |

Pas essayé : zenity et kdialog (absents de WSL), montage d'une `.iso` par `udisksctl`, corbeille (`gio`),
installation par `pkexec`, vrai bureau, Steam Deck, aarch64.

## Reste à faire, dans l'ordre

1. ~~Prérequis, racine, compilation, `VERSION`, pack HD, essais locaux~~ : faits (voir plus haut).
2. ~~Release : run manuel, essai du zip de la CI~~ : fait (`35e29f6`).
3. ~~Notes de pré-release~~ : faites, le launcher devient la voie conseillée sous Windows.
4. ~~Tag `v0.2.0-test.3`~~ : posé et publié (2026-12-06).
5. ~~Run manuel de `release.yml`, essai des artefacts~~ : fait le 2026-12-06 par une autre session (la session
   launcher était à court de crédits). Run `4337dbe` vert : 3 jobs, launcher Linux x86_64 et aarch64. Essais :
   - zip Windows sans `VCRUNTIME140` ; FR compilé depuis le zip en 53 s ; 191 fichiers identiques ;
   - launchers Linux au plus `GLIBC_2.28`, même binaire dans l'archive et l'AppImage ;
   - les deux AppImage ouvrent le launcher (aarch64 sous qemu).
   Détail dans `ESSAIS_A_FAIRE.md`.
6. **Documentation** : FR à mettre à jour pour la `v0.2.0` (release normale, launcher Linux), puis traductions
   EN, DE, ES, PL, puis wiki (`python tools/wiki_sync.py WIKI portable`, Gitea et GitHub).
7. **Notes de release `v0.2.0`** (`.github/release-notes.md`) : tout le détail des changements depuis `v0.1.0`.
8. ~~Fusion de `portable` dans `main`, tag `v0.2.0`, wiki~~ : faits le 2026-12-06 (voir « État »).
9. Plus tard, avec accord : porter `tools/hd_export.py` en Rust ; musique du launcher sous Linux.

## Pièges

- `.bat` en CRLF et ASCII ; depuis PowerShell, `.\fichier.bat`.
- Heredoc de Git Bash : il transforme `\\` et `\t` ; écrire les scripts avec l'outil d'écriture.
- `build_zig.bat` ne met pas `%ZIG%` ni `%RECOMP%` entre guillemets : ne pas lui passer `DTR_ZIG` /
  `DTR_RECOMP` avec un chemin absolu qui contient des espaces (`H:\Bud Tucker\…`). Le launcher ne les passe pas.
- Le launcher lit et écrit `%APPDATA%\DoubleTroubleRecomp\launcher.ini` : pour un essai, mettre `APPDATA`
  ailleurs, sinon on change les réglages de l'utilisateur.
- `i18n.tsv` est en CRLF ; un test (`every_text_translated`) exige la traduction DE, ES, PL de chaque texte.
- L'essai de la case MSVC sur ce PC : MSVC est trouvé par `vswhere` même sans `PATH` ; c'est Python qui manque.
- Launcher Linux dans WSL : la fenêtre WSLg appartient à `msrdc.exe` (accès computer-use à demander pour
  lui) ; la ramener devant avec `AppActivate` sur le PID de `msrdc` dont le titre contient « DoubleTrouble ».
  La saisie au clavier passe mal (presse-papiers) : préparer `launcher.ini` ou `cd.txt` à la place.
- `pkill -f` dans `wsl.exe bash -c '…'` tue aussi ce bash : viser le nom exact (`pkill -x tucker`).
- Pilotage du launcher par computer-use : `request_access` avec le chemin complet de l'exécutable. **Ne pas**
  utiliser `open_application` pour le ramener devant : il a lancé un autre launcher (celui du premier essai,
  avec le vrai `APPDATA`). Ramener la fenêtre avec `WScript.Shell.AppActivate(PID)` dans PowerShell.

## Questions en attente pour l'utilisateur

(aucune)
