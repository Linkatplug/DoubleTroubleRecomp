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
**Chantier en cours : réécrire README, guides et wiki** (demande de l'utilisateur) : français d'abord, relu par
l'utilisateur, puis EN, DE, ES, PL ; wiki publié tout de suite, avec deux voies (version de test sans outils,
et v0.1.0 stable).
Sauvegarde de `main` : branche `backup-main-2026-12-06` (= `80e5893`), sur Gitea et GitHub, à ne jamais toucher.

## Décisions

| Date | Décision | Raison |
|---|---|---|
| 2026-12-06 | **zig par défaut, MSVC en option.** Le launcher compile avec `build_zig.bat`. Une case « Compiler avec MSVC (build.bat) » n'est active que si MSVC 2022, Python et capstone sont présents. Sans zig ni traducteur, MSVC sert de repli s'il est complet. | Choix de l'utilisateur. Les deux voies donnent les mêmes 191 fichiers ; zig est la seule voie du zip de release. |
| 2026-12-06 | **Mise à jour désactivée dans une archive** (pas de `.git`) : version lue dans `VERSION`, lien vers la page des releases GitHub. Pas de téléchargement automatique. | Choix de l'utilisateur : aucune nouvelle fonction ni dépendance. |
| 2026-12-06 | **Après le launcher Windows : pré-release `v0.2.0-test.3`** (pas encore `v0.2.0`). Le tag reste à confirmer au moment de le poser. | Choix de l'utilisateur : faire essayer le zip sur d'autres PC d'abord. |
| 2026-12-06 | **Version du jeu : la table MD5 du launcher reste**, et un test (`cargo test`) vérifie qu'elle a les mêmes empreintes que `recomp/src/version.rs`. | Reconnaissance immédiate à chaque vérification, sans lancer de processus, et même quand le traducteur manque (l'écran peut alors dire ce qui manque). Le test empêche les deux tables de diverger. |
| 2026-12-06 | **Pas de launcher Linux pour `v0.2.0-test.3`** : on finit Windows d'abord. Sous Linux, l'AppImage (`AppRun`) compile et lance le jeu sans launcher. Le launcher Linux (`LAUNCHER_A_ADAPTER.md`, section 3) sera rediscuté après la pré-release. | Choix de l'utilisateur. |

## Fait

| Commit | Quoi |
|---|---|
| `f78192e` | ce document |
| `eced0b8` | prérequis zig, traducteur, SDL2 ; MSVC, Python, capstone en « Facultatif », sans pip ; case « Compiler avec MSVC » (`use_msvc` dans `launcher.ini`) ; racine avec `build_zig.bat` ; message « environ une minute » ; traductions DE, ES, PL |
| `b1a299e` | hors git : `VERSION` affichée, lien vers les releases ; `build_zig.bat` et `recomp/src` dans les fichiers du moteur |
| `c526512` | pack HD grisé sans Python, avec une phrase et le lien python.org |
| `b49ad72` | test : table MD5 du launcher = celle de `recomp/src/version.rs` |

`cargo test --release` dans `launcher/` : 20 tests, tous verts.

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

## Reste à faire, dans l'ordre

1. ~~Prérequis, racine, compilation, `VERSION`, pack HD, essais locaux~~ : faits (voir plus haut).
2. ~~Release : run manuel, essai du zip de la CI~~ : fait (`35e29f6`).
3. ~~Notes de pré-release~~ : faites, le launcher devient la voie conseillée sous Windows.
4. ~~Tag `v0.2.0-test.3`~~ : posé et publié (2026-12-06).
5. **Documentation** : README et guide FR réécrits (relecture de l'utilisateur en attente), puis traductions,
   puis wiki (`tools/wiki_sync.py`, Gitea et GitHub).
6. Plus tard, avec accord : porter `tools/hd_export.py` en Rust (crates à demander avec leurs licences) ;
   launcher Linux (`LAUNCHER_A_ADAPTER.md`, section 3).

## Pièges

- `.bat` en CRLF et ASCII ; depuis PowerShell, `.\fichier.bat`.
- Heredoc de Git Bash : il transforme `\\` et `\t` ; écrire les scripts avec l'outil d'écriture.
- `build_zig.bat` ne met pas `%ZIG%` ni `%RECOMP%` entre guillemets : ne pas lui passer `DTR_ZIG` /
  `DTR_RECOMP` avec un chemin absolu qui contient des espaces (`H:\Bud Tucker\…`). Le launcher ne les passe pas.
- Le launcher lit et écrit `%APPDATA%\DoubleTroubleRecomp\launcher.ini` : pour un essai, mettre `APPDATA`
  ailleurs, sinon on change les réglages de l'utilisateur.
- `i18n.tsv` est en CRLF ; un test (`every_text_translated`) exige la traduction DE, ES, PL de chaque texte.
- L'essai de la case MSVC sur ce PC : MSVC est trouvé par `vswhere` même sans `PATH` ; c'est Python qui manque.
- Pilotage du launcher par computer-use : `request_access` avec le chemin complet de l'exécutable. **Ne pas**
  utiliser `open_application` pour le ramener devant : il a lancé un autre launcher (celui du premier essai,
  avec le vrai `APPDATA`). Ramener la fenêtre avec `WScript.Shell.AppActivate(PID)` dans PowerShell.

## Questions en attente pour l'utilisateur

(aucune)
