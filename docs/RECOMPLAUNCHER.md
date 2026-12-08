# DoubleTroubleRecomp dans RecompLauncher

Journal du chantier « RecompLauncher » (branche `recomplauncher`, partie de `main` à `4b5fe95`) : ce que
demande RecompLauncher, ce qui manque chez nous, les choix faits et le travail à faire.
Voir aussi la [feuille de route](ROADMAP.md), section 8.

**But.** Que le jeu s'installe et se lance depuis [RecompLauncher](https://github.com/elripalda/RecompLauncher)
(GPL-3), **sans rien changer pour les joueurs qui ne l'utilisent pas** : Windows, Linux, Steam Deck et ARM
compris. Notre launcher reste.

**Règles du chantier.**

- La branche part de `main`. On ne pousse jamais `main`, ni un tag (un tag publie une Release) sans l'accord de
  l'utilisateur.
- Une correction du moteur utile aux deux branches se fait une fois, puis se reprend dans l'autre.
- Tout ce qui est nouveau ne s'active que si RecompLauncher est là (variable `RECOMPLAUNCHER=1`,
  `RECOMPLAUNCHER_DATA`, ou les nouvelles options `--prepare`, `--play`). Sans elles, le code d'aujourd'hui.
- Rien du jeu dans le dépôt ni dans les releases. Demander avant tout téléchargement ou nouvelle dépendance.

---

## 1. Ce que demande RecompLauncher

Sources lues le 2026-12-08 : [DEVELOPERS.md](https://github.com/elripalda/RecompLauncher/blob/main/docs/DEVELOPERS.md),
[ADD-SUPPORT.md](https://github.com/elripalda/RecompLauncher/blob/main/docs/ADD-SUPPORT.md),
[FLATPAK.md](https://github.com/elripalda/RecompLauncher/blob/main/docs/FLATPAK.md), le
[schéma](https://github.com/elripalda/RecompLauncher/blob/main/docs/recomplauncher.schema.json) et leur code
(`src-tauri/src/assets.rs`).

- **Un fichier `recomplauncher.json`** à la racine de chaque archive de release, et à la racine de l'AppImage.
  Un fichier qui n'est que dans le dépôt n'est jamais lu.
- **Un seul programme** : celui qui prépare (`prepare`) est celui qui lance (`start`). Pas de « builder » à part,
  pas de `.bat` seul sans programme Linux.
- **On n'écrit que dans `{install}` (le dossier du jeu) et `{data}` (`{install}/recompdata`)**, passé au jeu
  dans `RECOMPLAUNCHER_DATA`. Rien dans `%APPDATA%`, `~/.config`, `~/.local/share`.
- **Pas de droits administrateur** (pas de `sudo`), **pas d'installateur**, **pas de mise à jour automatique**
  quand `RECOMPLAUNCHER=1`.
- **AppImage** : sous Linux, RecompLauncher ne l'exécute jamais. Il la décompresse et lance `AppRun` avec
  `APPDIR={install}` ; `APPIMAGE` n'est pas défini.
- **Étape `prepare`** : sans fenêtre, sans question ; lignes `progress 0.4 texte` (UTF-8) ; code 0 si réussi ;
  `wrong-input <id> <raison>` si la copie donnée n'est pas la bonne ; `progress 1 Already built` si rien à
  refaire. Elle repasse après chaque nouvelle release.
- **Copie vérifiée** (badge) : seulement avec des empreintes `dumps` (taille, CRC32) **venant de Redump**. Un jeu
  PC n'a pas d'identifiant de disque. Sans `dumps`, le jeu marche, sans badge.

### Le catalogue accepte le DOS

Le catalogue (recomplauncher.com, 2 788 jeux le 2026-12-08) classe 545 jeux dans l'origine « PC », dont des
recomps DOS : *Quarantine (DOS) Recomp*, *Grand Prix Circuit (1988) recomp*, *F-15 Strike Eagle II
(reconstruction)*. Pas besoin de leur demander.

### Nos fichiers de release conviennent tels quels

RecompLauncher note chaque fichier d'après les mots de son nom (`assets.rs`, fonction `score`) : mot du
système +50, bon processeur +20, type d'archive +8 à +14 ; ce qui ne peut pas tourner est écarté.

| Machine du joueur | Fichier choisi (noms de la v0.2.0) |
|---|---|
| Windows | `DoubleTroubleRecomp-vX.Y.Z.zip` (seul fichier utilisable sous Windows) |
| Linux x64, Steam Deck | `…-x86_64.AppImage` (1084 points, devant `…-Linux-x64.tar.xz` à 1082) |
| Linux ARM | `…-aarch64.AppImage` |

**Pas de renommage, pas de fichier en plus** : on ajoute seulement `recomplauncher.json` dans les archives.

### SDL2 sous Linux : pas besoin de la livrer

Hors Flatpak, le jeu prend la SDL2 du système, comme aujourd'hui. Le Flatpak de RecompLauncher (pas encore sur
Flathub) utilise le runtime GNOME 51, bâti sur Freedesktop 26.08, dont `elements/platform.bst` contient
`sdl3` et `sdl2-compat` : `libSDL2-2.0.so.0` y est, dans `/usr/lib/<arch>-linux-gnu`, là où `build_zig.sh`
la cherche. À essayer : c'est SDL2 posée sur SDL3. Décision de l'utilisateur : on ne livre pas SDL2.

---

## 2. Ce que voit le joueur

1. Il installe le jeu dans RecompLauncher, puis donne sa copie : une image `.iso`, une archive `.zip`, le
   dossier du CD ou le dossier `TUCKER`.
2. RecompLauncher lance `DoubleTroubleLauncher --prepare` **sans fenêtre** : copie du dossier `TUCKER`,
   reconnaissance de la version, traduction et compilation. Le joueur voit leur barre de progression avec nos
   textes.
3. Jouer lance `DoubleTroubleLauncher --play`, sans fenêtre, qui démarre aussitôt le jeu.

**Notre launcher ne s'ouvre pas** (choix de l'utilisateur, conseillé par leur guide et nécessaire au mode
Big Picture, à la manette). Il s'ouvre quand même :

- si le joueur choisit « Skip Easy Setup » dans RecompLauncher ;
- si le joueur ajoute `--launcher` dans ses options de lancement ;
- s'il le lance à la main depuis le dossier du jeu.

**Pack HD.** L'extraction des images et la création d'un pack HD se font dans notre launcher. Il faut le
dire partout (aide du bouton des mods, README, wiki) : *pour extraire les images ou créer un pack HD, ouvrez
DoubleTroubleLauncher dans le dossier du jeu, ou voyez le wiki.*

### Les copies du jeu selon la langue

| Version | Ce qu'a le joueur (copies de l'utilisateur) |
|---|---|
| FR | image `.iso` du CD |
| PL | image `.iso` |
| EN, ES | `.zip` qui contient le dossier `TUCKER/` du CD et un `INSTALL.BAT` |
| DE | `.zip` qui contient tout le CD, dont `TUCKER/` |

L'étape `prepare` cherche `TUCKER/TUCKER.EXE` (à la casse près) dans ce qu'on lui donne, et copie ce dossier
dans `{data}/cd`. `.7z` et `.rar` ne sont pas acceptés au début (il faudrait des bibliothèques en plus) : le
joueur décompresse et donne le dossier.

---

## 3. Ce qui manque chez nous

| Sujet | Aujourd'hui (`main`) | À faire |
|---|---|---|
| Réglages | `settings.ini` dans `%APPDATA%\DoubleTroubleRecomp` ou `~/.config/DoubleTroubleRecomp` (`runtime/menu.c`, `settings_default_path`) | **Fait** : `$RECOMPLAUNCHER_DATA/settings.ini` quand la variable existe |
| Parties F12, rapports de bug | `parties/` et `rapports/` à côté de `settings.ini` (`saves.c`, `report.c`, qui partent de `settings_default_path`) | **Fait** : ils suivent `settings_default_path` |
| Programme unique | Le launcher a une fenêtre ; `DoubleTroubleRecomp.bat` et `AppRun` posent des questions | **Fait** : modes sans fenêtre `--prepare` et `--play` dans `DoubleTroubleLauncher` (`launcher/src/recomp.rs`) |
| Lire la copie | Il faut monter l'ISO et donner le dossier | **Fait** : lecteurs ISO 9660 et zip (`launcher/src/copie.rs`) |
| `AppRun` (Linux) | Données dans `XDG_DATA_HOME`, installe SDL2 avec `sudo`, ouvre le launcher s'il y a un écran | **Fait** : `--prepare` et `--play` (avec `--launcher`) vont au launcher ; données dans `RECOMPLAUNCHER_DATA` ; pas de `sudo` si `RECOMPLAUNCHER=1` |
| Launcher ouvert sous RecompLauncher | Réglages, mods, musique dans `%APPDATA%` | **Fait** : `plat::config_dir` et les sauvegardes suivent `RECOMPLAUNCHER_DATA` ; sous RecompLauncher, « Installé par RecompLauncher, qui le tient à jour » au lieu des mises à jour |
| Release | Pas de JSON | `recomplauncher.json` dans le zip, les tar.xz et les AppImage (`release.yml`, `tools/paquet_release.sh`, `tools/paquet_appimage.sh`) |

---

## 4. Le `recomplauncher.json` (fait)

Le fichier est à la racine du dépôt : [recomplauncher.json](../recomplauncher.json). Le zip Windows et le tar.xz le
reprennent tout seuls (`tools/paquet_release.sh` part de `git archive`) ; `tools/paquet_appimage.sh` le copie à la
racine de l'AppDir, où RecompLauncher le lit sans lancer l'AppImage.

- **Entrée `game`** : fichier `.iso` ou `.zip`, ou dossier. Pas de `check` : aucun des contrôles de RecompLauncher ne
  sait chercher `TUCKER/TUCKER.EXE` (son `iso9660` ne regarde que la racine du disque) ; c'est `--prepare` qui
  vérifie et répond `wrong-input`. Pas de `dumps` : seulement si Redump a le jeu.
- **`prepare`** : `--prepare --game={input:game} --data {data}` (la copie en un seul argument, pour `keeps_copy`),
  `done` : `{data}/prepared.txt`, `keeps_copy` avec `folders.game` = `{data}/cd`.
- **`start`** : `--play --data {data}`. Programmes essayés dans l'ordre : `DoubleTroubleLauncher.exe` (Windows),
  `DoubleTroubleRecomp.AppImage` (n'importe quelle AppImage installée, dont RecompLauncher lance l'`AppRun`),
  `DoubleTroubleRecomp.sh` (tar.xz).
- **`saves`** : `saves` et `saves_xx` de chaque version, `parties` (menu F12), `settings.ini`. Leur ordre ne doit
  plus changer : les copies de sauvegarde se retrouvent par position.
- **Réglages** (`config` INI, clés `section/clé`) : plein écran, taille de la fenêtre (curseur, grisé en plein
  écran), filtre, rapport 4:3, bords flous, V-Sync, pack HD ; quatre volumes ; sous-titres, vitesse de marche,
  passer les répliques, zones cliquables, sauvegarde automatique ; mods (avancé). Valeurs par défaut de
  [SETTINGS.md](SETTINGS.md). Sur le Steam Deck, le jeu prend plein écran et « Smooth » quand la clé manque :
  la page de RecompLauncher montre alors les valeurs par défaut du PC jusqu'au premier changement.
- **Dossiers et boutons** : mods (`{install}/mods`, avec l'aide sur le pack HD et le lien du wiki), dossier du
  jeu (où est `DoubleTroubleLauncher`), rapports de bug, sauvegardes ; `logs` = `{data}/logs`.
- **`exit_codes`** : 2 (fichiers du jeu absents), 3 (pas encore préparé). **`looks`** désactivés : le jeu a ses
  propres filtres, et ReShade irait à côté du launcher, pas du jeu. **`system`** : Windows 10, glibc 2.28,
  OpenGL 3.3.

Vérifié avec un petit vérificateur de schéma maison (sans dépendance) contre le schéma du 2026-12-08 : aucune
erreur, et il repère bien les erreurs volontaires.

## 5. L'étape `--prepare` (fait, `launcher/src/recomp.rs`)

```
DoubleTroubleLauncher --prepare [--game=COPIE] [--data DOSSIER]
```

DOSSIER : `--data`, sinon `RECOMPLAUNCHER_DATA`. Les textes sont en anglais : RecompLauncher ne dit pas au jeu la
langue du joueur.

1. Efface une copie interrompue (`{data}/cd.tmp`).
2. Si `{data}/prepared.txt` correspond à cette release (`VERSION`, sinon `git describe`), à la même copie
   (chemin, taille, date) et que le jeu compilé est là : `progress 1.00 Already built`, code 0.
3. Sinon, efface le témoin. Avec `--game` : copie le dossier qui contient `TUCKER.EXE` (ISO 9660 en secteurs de
   2048 ou 2352 octets, zip « stocké » ou « deflate », dossier du CD ou dossier `TUCKER`) dans `{data}/cd.tmp`,
   puis le renomme en `{data}/cd` (`progress 0.02 … 0.30`). La même copie donnée à nouveau n'est pas recopiée.
   Sans `--game` (nouvelle release, `keeps_copy`) : repart de `{data}/cd`. Copie introuvable ou qui n'est pas le
   jeu : `wrong-input game <raison>`, code 1.
4. Reconnaît la version par MD5 (`launcher/src/version.rs`) ; inconnue : `wrong-input game`.
5. Lance `build_zig.bat "{data}/cd"` (Windows) ou `sh build_zig.sh '{data}/cd'` (Linux) **dans le dossier du
   jeu**, comme la fenêtre du launcher : le jeu compilé est dans `{install}/build` (`build_xx` pour les autres
   versions). Le guide de RecompLauncher l'autorise (on écrit dans `{install}` ou `{data}`) ; les fichiers de la
   release n'y sont pas, une mise à jour ne les touche donc pas, et la préparation recompile après chaque release.
   Chaque ligne du script est recopiée (journal complet) et fait avancer la barre jusqu'à 0.95.
6. Écrit `{data}/prepared.txt` (release, version du jeu, empreinte de la copie) en dernier :
   `progress 1.00 Ready to play`.

## 6. L'étape `--play` (fait)

```
DoubleTroubleLauncher --play [--data DOSSIER] [--launcher] [options du joueur…]
```

Lance `{install}/build[_xx]/tucker(.exe)` avec `--cd {data}/cd --exe {data}/cd/TUCKER.EXE --hd {data}/cd
--root {data} --saves {data}/saves[_xx] --config {data}/settings.ini --son`, puis les options du joueur, et
attend la fin du jeu (RecompLauncher sauvegarde les parties à ce moment). La sortie d'erreur du jeu va dans
`{data}/logs/tucker.log` (la précédente dans `tucker.1.log`) : RecompLauncher joint ce journal à un rapport de
plantage. Pas préparé : message et code 3.

Avec `--launcher`, ouvre la fenêtre du launcher : `RECOMPLAUNCHER_DATA` est défini, `launcher.ini`,
`settings.ini`, parties, rapports et musique vont dans `{data}` (`plat::config_dir`), les sauvegardes dans
`{data}/saves`, et la copie `{data}/cd` est choisie la première fois.

## 7. Travail à faire

| Partie | Quoi | Taille |
|---|---|---|
| runtime | ~~`settings_default_path` lit `RECOMPLAUNCHER_DATA` en premier (parties et rapports suivent)~~ **fait** (voir section 9) | petit |
| launcher | ~~`--prepare` : copie, version, compilation, progression, témoin, `wrong-input`~~ **fait** | moyen |
| launcher | ~~lecteurs ISO 9660 et zip (`flate2`, déjà présent par `png`)~~ **fait** | moyen |
| launcher | ~~`--play`, `--launcher`, chemins sous `RECOMPLAUNCHER_DATA`, pas de mise à jour~~ **fait** | petit |
| `AppRun` | ~~transmettre les modes ; pas de `sudo` sous RecompLauncher~~ **fait** | petit |
| `recomplauncher.json` | ~~le fichier complet, validé par le schéma~~ **fait** | petit |
| CI | ~~copier le JSON dans les archives et les AppImage~~ **fait** (`paquet_appimage.sh`) | petit |
| docs | README « Avec RecompLauncher », wiki, ROADMAP | petit |
| essais | Windows (RecompLauncher de l'utilisateur, « Add a build »), Linux (WSL), Flatpak plus tard | le plus long |

Plus tard : `RECOMPLAUNCHER_MODE=bigpicture` (plein écran, menus à la manette) et `RECOMPLAUNCHER_PAD`
(icônes Xbox ou PlayStation) ; peut-être une ligne « Ouvrir le launcher » dans le menu F12.

## 8. Essais

RecompLauncher 0.90.0-beta.70 est installé sur le PC de l'utilisateur. **Ses outils développeur (« Add a build »)
sont cachés** : d'après leur code (`ui/app.js`, `devAllowed`), la section Développeurs n'apparaît que pour un compte
de **développeur vérifié** connecté au launcher (compte gratuit sur recomplauncher.com, connexion GitHub, puis
validation par leur équipe), ou si la bibliothèque a déjà un build local. Créer ce compte revient à l'utilisateur.

Autres moyens d'essayer, sans ce compte :

- **« Importer vos jeux »** (Bring Your Recomps) avec un dossier de release préparé en local (zip décompressé avec
  `recomplauncher.json`) : RecompLauncher lit le fichier du dossier de la release ; à vérifier qu'il propose bien
  la configuration automatique pour un jeu importé (ce n'est pas un « build local » : les outils restent cachés) ;
- une **pré-release** sur GitHub contenant le JSON : RecompLauncher ne la propose qu'en bêta ouverte par eux ;
- leur « Test control » (variable `RECOMPLAUNCHER_TEST_CONTROL`, serveur MCP local) pour piloter le launcher.

Chaque essai se note dans [ESSAIS_A_FAIRE.md](ESSAIS_A_FAIRE.md).

## 9. Journal

- **2026-12-08, runtime.** `settings_default_path` (`runtime/menu.c`) prend `$RECOMPLAUNCHER_DATA/settings.ini` quand
  la variable existe (avec ou sans barre finale) ; `parties/` et `rapports/` suivent. Le jeu n'écrit ailleurs que dans
  `--saves` (sauvegardes, `NOFILES.DTA`, `SAVEGM.*`), que `--play` mettra sous `{data}`. Essayé sous Windows (build
  zig, version fr, `-v`) : avec la variable, `[réglages] <data>\settings.ini` ; sans,
  `%APPDATA%\DoubleTroubleRecomp\settings.ini` comme avant. `menu.c`, `saves.c`, `report.c` compilent sous Linux (gcc, WSL).
- **2026-12-08, launcher.** Modes `--prepare`, `--play` et `--launcher` (`recomp.rs`), lecteurs ISO 9660 et zip
  (`copie.rs`, `flate2` devenu dépendance directe : il était déjà là par `png`, rien de téléchargé),
  `plat::config_dir` et les sauvegardes sous `RECOMPLAUNCHER_DATA`, message « Installé par RecompLauncher » à la
  place des mises à jour, console reprise quand on tape la commande dans un terminal Windows. Essais Windows, dossier
  de données avec une espace : ISO FR (5 840 fichiers copiés, identiques au CD monté, 12 s en tout), zip EN, ES, DE,
  ISO PL, dossier du CD : tous reconnus et compilés ; deuxième passage avec ou sans `--game` : « Already built » ;
  mauvais fichier, mauvais dossier, pas de copie : `wrong-input game`, code 1 ; `--play` : jeu lancé, launcher qui
  attend sa fin, réglages dans le dossier de données ; `--play --launcher` : fenêtre ouverte, `launcher.ini` dans
  le dossier de données. Linux (WSL, copie dans /root, effacée ensuite) : launcher compilé sans avertissement,
  `--prepare` depuis l'ISO FR et le zip EN réussi, deuxième passage « Already built ». Tests : 24 réussis.
- **2026-12-08, AppRun.** `--prepare` et `--play` passent tels quels à `DoubleTroubleLauncher` avant tout le reste
  (pas de dialogue, pas d'écriture dans `~/.local/share`) ; sans le launcher dans le paquet : message et code 2.
  Sous RecompLauncher, les données du mode direct et du launcher en fenêtre (« Skip Easy Setup ») vont dans
  `RECOMPLAUNCHER_DATA`, et SDL2 ou OpenGL manquants ne s'installent jamais avec `sudo` ou `pkexec` : seule la
  commande est donnée. Même fichier pour le tar.xz (`DoubleTroubleRecomp.sh`). Essai dans WSL comme RecompLauncher
  le fait (AppDir fabriqué par `tools/paquet_appimage.sh … aucun`, lancé depuis `/tmp` avec `APPDIR`,
  `RECOMPLAUNCHER=1`, `RECOMPLAUNCHER_DATA`, sans `APPIMAGE`) : ISO polonaise préparée et compilée, deuxième passage
  « Already built », `--play` lance le jeu avec `settings.ini` et `saves_pl` dans le dossier de données, rien
  écrit dans `~/.local/share`. Non essayé : le cas SDL2 absent sous RecompLauncher.
- **2026-12-08, recomplauncher.json.** Fichier complet à la racine (section 4), vérifié contre le schéma ; zip et
  tar.xz le contiennent par `git archive` ; `paquet_appimage.sh` le met à la racine de l'AppDir (essayé dans WSL :
  `essai.AppDir/recomplauncher.json` présent). Outils développeur de RecompLauncher introuvables chez
  l'utilisateur : réservés aux développeurs vérifiés (section 8).
- **2026-12-08, premier essai dans RecompLauncher (utilisateur).** Dossier de release importé par « Importer vos
  jeux » : configuration automatique, préparation et lancement fonctionnent. Retours : le jeu ne démarrait pas en
  plein écran, et il manquait Espace, F2, F10 et F11 à la manette. Corrigé : `settings.ini` créé par
  RecompLauncher démarre en plein écran (`config.new`, réglage par défaut « On »), plein écran forcé pour la
  session en mode Big Picture ; gâchette gauche (LT, L2, ZL) = zones cliquables, croix haut = F11, bas = F2,
  droite = F10 (la croix ne déplace plus le curseur) ; carte d'aide, guides (5 langues) et `PORTABLE.md` à jour.
