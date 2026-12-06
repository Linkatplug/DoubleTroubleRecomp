# Suivi : launcher Windows « rien à installer » (branche `portable`)

Passation pour une session qui reprendrait le chantier. Le cahier des charges est
[LAUNCHER_A_ADAPTER.md](LAUNCHER_A_ADAPTER.md) (section 2 pour Windows), les essais par machine sont dans
[ESSAIS_A_FAIRE.md](ESSAIS_A_FAIRE.md), le journal technique dans [PORTABLE.md](PORTABLE.md), section « Launcher ».

**Règles.** Travail dans le worktree `tucker-portable`, branche `portable` seulement ; `main` est gelé pour
`launcher/` (base de `portable` : `80e5893`). Push sur `origin` (Gitea) et sur GitHub. Tag et release : seulement
avec l'accord de l'utilisateur.

## État

Étape 1 (launcher Windows « zig d'abord ») : **commencée** (2026-12-06).

## Décisions

| Date | Décision | Raison |
|---|---|---|
| 2026-12-06 | **zig par défaut, MSVC en option.** Le launcher compile avec `build_zig.bat`. Une case « Compiler avec MSVC (build.bat) » n'apparaît que si MSVC 2022, Python et capstone sont présents. Sans zig ni traducteur, MSVC sert de repli s'il est complet. | Choix de l'utilisateur. Les deux voies donnent les mêmes 191 fichiers ; zig est la seule voie du zip de release. |
| 2026-12-06 | **Mise à jour désactivée dans une archive** (pas de `.git`) : version lue dans `VERSION`, lien vers la page des releases GitHub. Pas de téléchargement automatique. | Choix de l'utilisateur : aucune nouvelle fonction ni dépendance. |
| 2026-12-06 | **Après le launcher Windows : pré-release `v0.2.0-test.3`** (pas encore `v0.2.0`). Le tag reste à confirmer au moment de le poser. | Choix de l'utilisateur : faire essayer le zip sur d'autres PC d'abord. |
| 2026-12-06 | **Version du jeu : la table MD5 du launcher reste**, et un test (`cargo test`) vérifie qu'elle a les mêmes empreintes que `recomp/src/version.rs`. | Reconnaissance immédiate à chaque vérification, sans lancer de processus, et même quand le traducteur manque (l'écran peut alors dire ce qui manque). Le test empêche les deux tables de diverger. |

## Fait

(rien encore)

## Essais

(rien encore)

## Reste à faire, dans l'ordre

1. Prérequis : lignes zig, traducteur, SDL2 ; Python, capstone et MSVC en « facultatifs » ; plus de bouton pip.
2. Racine du projet : accepter `build_zig.bat` sans `tools\recomp.py`.
3. Compilation par `.\build_zig.bat ARG` ; case MSVC ; message « environ 1 min la première fois ».
4. `VERSION` affichée hors git ; carte « Mises à jour » sans git : lien vers les releases.
5. Pack HD : « Créer un pack » et l'export grisés sans Python, avec une phrase.
6. Essais : disposition du zip sans Python ni MSVC dans le `PATH`, puis avec MSVC ; FR, US, DE ; 191 fichiers.
7. Release : run manuel de `release.yml` par l'utilisateur, essai des artefacts, puis accord pour `v0.2.0-test.3`.
8. Plus tard, avec accord : porter `tools/hd_export.py` en Rust ; launcher Linux.

## Pièges

- `.bat` en CRLF et ASCII ; depuis PowerShell, `.\fichier.bat`.
- Heredoc de Git Bash : il transforme `\\` et `\t` ; écrire les scripts avec l'outil d'écriture.

## Questions en attente pour l'utilisateur

(aucune)
