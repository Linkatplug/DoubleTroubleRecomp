# Réglages : `settings.ini` et options de ligne de commande

Le jeu (`build\tucker.exe`), son menu en jeu (touche **F12**) et le launcher lisent et écrivent **le même fichier**.

## Emplacement du fichier

| Système | Chemin par défaut |
|---|---|
| Windows | `%APPDATA%\DoubleTroubleRecomp\settings.ini` |
| Linux / macOS | `$XDG_CONFIG_HOME/DoubleTroubleRecomp/settings.ini`, sinon `~/.config/DoubleTroubleRecomp/settings.ini` |

`--config FICHIER` remplace ce chemin. Le dossier est créé au premier enregistrement.

**Sous [RecompLauncher](RECOMPLAUNCHER.md)**, la variable `RECOMPLAUNCHER_DATA` (le dossier `recompdata` du jeu)
passe devant : le fichier est `$RECOMPLAUNCHER_DATA/settings.ini`, et les dossiers `parties` et `rapports` vont à
côté de lui. Sans cette variable, rien ne change.

## Format

- Texte UTF-8, une clé par ligne : `cle=valeur`.
- Sections : `[display]`, `[audio]`, `[mods]`. Une clé n'est reconnue que dans sa section. En ligne de commande (`--set`), on peut écrire `cle` ou `section.cle` (par exemple `mods.dir`).
- Les lignes qui commencent par `#` ou `;` sont des commentaires.
- Quand le jeu enregistre, il ne réécrit que la valeur de ses propres clés. L'ordre, les commentaires et les clés qu'il ne connaît pas restent intacts. Le launcher peut donc ajouter les siennes sans qu'elles soient effacées.
- Une clé absente ou invalide prend sa valeur par défaut. Une valeur numérique hors limites est ramenée dans les limites.
- Le jeu enregistre à la fermeture du menu F12, après un passage en plein écran avec F11 et après F10 (pack HD activé / désactivé).
- Le menu F12 a trois onglets, Son, Affichage et Jeu. On passe de l'un à l'autre avec Tab et Maj+Tab, Page préc. et Page suiv., les flèches depuis la rangée des onglets, ou la souris.

Exemple :

```ini
[display]
fullscreen=0
window_scale=3
window_width=0
window_height=0
filter=xbr
aspect_43=1
vsync=0
wide_fill=1
hotspots=1
hd_pack=1
hd_decors=1
hd_sprites=1
hd_panel=1

[audio]
master_volume=100
music_volume=80
voice_volume=100
sfx_volume=90

[mods]
enabled=1
dir=
disabled=

[game]
autosave=1
skip_speech=0
walk_speed=normal
subtitles=auto

[debug]
crash_report=1
```

## Clés

### `[display]`

| Clé | Valeurs | Défaut | Effet |
|---|---|---|---|
| `fullscreen` | `0` / `1` | `0` | Plein écran en résolution du bureau (sans changer de mode vidéo) |
| `window_scale` | `1` à `16` | `3` | Fenêtre de `320 × N` sur `240 × N` (ou `200 × N`) pixels, si `window_width` vaut `0`. Ramenée à la plus grande taille qui tient sur l'écran |
| `window_width`, `window_height` | `0` à `16384` | `0` | Taille de la fenêtre en pixels (par exemple `1280` et `960`) ; `0` : `window_scale` est utilisé. Réduite, format gardé, si elle ne tient pas à l'écran. L'image est mise à l'échelle dans la fenêtre comme en plein écran (format 4:3 ou pixels carrés respecté, bandes noires sinon). Le menu F12 propose les résolutions courantes qui tiennent à l'écran, et celle de l'écran |
| `filter` | `nearest`, `smooth`, `xbr`, `crt` | `nearest` | Filtre d'image (voir ci-dessous) |
| `aspect_43` | `0` / `1` | `1` | `1` : image 320×200 étirée en 4:3, comme sur un écran VGA. `0` : pixels carrés (16:10) |
| `vsync` | `0` / `1` | `0` | Synchronisation verticale |
| `wide_fill` | `0` / `1` | `1` | Écran large : les bords autour de l'image sont remplis par l'image du jeu floutée et assombrie au lieu de bandes noires (menu F12 : « Bords flous (écran large) ») |
| `hotspots` | `0` / `1` | `1` | Maintenir Espace montre les zones cliquables du lieu : sorties en cyan, objets en vert, personnages en rose, autres zones en jaune (menu F12 : « Zones cliquables (Espace) »). Espace va aussi au jeu, qui s'en sert pour passer la réplique en cours ; à `0`, elle ne sert plus qu'à ça |
| `hd_pack` | `0` / `1` | `1` | Pack HD fourni par les mods (voir [MODS.md](MODS.md)) : interrupteur général des trois clés suivantes. Sans effet si aucun mod ne fournit d'images HD, et avec le filtre `crt` |
| `hd_decors` | `0` / `1` | `1` | Décors HD du pack |
| `hd_sprites` | `0` / `1` | `1` | Personnages, objets et curseur HD du pack (sprites) |
| `hd_panel` | `0` / `1` | `1` | Barre d'actions et panneau d'options du jeu HD (`PANEL1`, `PANEL2` du pack) |

Filtres :

- `nearest` : « Net » dans le menu. Pixels bruts, agrandis sans interpolation.
- `smooth` : « Lissé ». Agrandissement entier, puis interpolation limitée à la bordure entre deux pixels. L'image reste nette, sans pixels de tailles inégales.
- `xbr` : « xBR ». Contours adoucis par détection de contours façon xBR (shader écrit pour ce projet, rendu ×4 puis mis à l'échelle).
- `crt` : « CRT ». Écran cathodique simulé : lignes de balayage, masque à grille, légère courbure.

Les booléens acceptent aussi `true`/`false` et `on`/`off`. Le jeu réécrit toujours `0`/`1`.

### `[audio]`

| Clé | Valeurs | Défaut | Effet |
|---|---|---|---|
| `master_volume` | `0` à `100` | `100` | Volume général |
| `music_volume` | `0` à `100` | `100` | Musique |
| `voice_volume` | `0` à `100` | `100` | Voix (dialogues, narration de l'intro) |
| `sfx_volume` | `0` à `100` | `100` | Bruitages et ambiances |

Les volumes sont des pourcentages de curseur. Le mixeur applique une courbe quadratique pour que le curseur paraisse régulier à l'oreille.

### `[mods]`

| Clé | Valeurs | Défaut | Effet |
|---|---|---|---|
| `enabled` | `0` / `1` | `1` | `0` : aucun mod n'est chargé (ni fichiers remplacés, ni décors HD) |
| `dir` | chemin | vide | Dossier des mods. Vide : `mods` à côté de l'exécutable, sinon `mods` dans le dossier parent (cas de `build\tucker.exe`), sinon `mods` dans le dossier courant |
| `disabled` | noms séparés par des virgules | vide | Mods (noms de dossiers) à ignorer, par exemple `disabled=hd_upscayl,voix_fr` |

Les mods sont lus au démarrage : un changement de `[mods]` prend effet au lancement suivant. `hd_pack`, `hd_decors`, `hd_sprites` et `hd_panel`, eux, s'appliquent tout de suite depuis le menu F12 ; la touche F10 bascule `hd_pack` en cours de partie, avec un fondu. Le format des mods est décrit dans [MODS.md](MODS.md).

### `[game]`

| Clé | Valeurs | Défaut | Effet |
|---|---|---|---|
| `autosave` | `0` / `1` | `1` | Sauvegarde automatique à chaque changement de lieu, juste avant de quitter la pièce (menu F12, onglet Jeu : « Sauvegarde automatique ») |
| `skip_speech` | `0` / `1` | `0` | Un clic gauche pendant une réplique la passe : la voix est coupée et la bulle disparaît. Ce clic n'est pas transmis au jeu, et ne lance donc pas d'action. Dans le jeu d'origine, un clic pendant une réplique ne fait rien (menu F12, onglet Jeu : « Passer les dialogues au clic ») |
| `walk_speed` | `normal`, `fast`, `faster` | `normal` | Vitesse de marche de Bud : normale, × 1,5 ou × 2. Elle ne s'applique qu'aux déplacements demandés par le joueur, pas aux scènes. Pendant la marche, toute la logique du jeu avance plus vite ; la musique et les voix ne changent pas (menu F12, onglet Jeu : « Vitesse de marche de Bud ») |
| `subtitles` | `auto`, `on`, `off` | `auto` | Texte des répliques, dans les versions anglaise, espagnole, polonaise et allemande seulement : la version française l'affiche toujours et ignore cette clé. Dans ces versions, le jeu d'origine démarre texte caché et la touche F2 l'affiche. `auto` l'affiche quand le jeu n'a pas de voix (version espagnole) ou quand le volume des voix est nul, `on` l'affiche toujours, `off` garde le comportement d'origine. F2 marche toujours en cours de partie, et une bulle en bas à droite annonce le nouvel état (menu F12, onglet Jeu : « Sous-titres (F2) ») |

La sauvegarde automatique va dans `SAVEGM.99`, dans le dossier des sauvegardes, et dans `parties\auto.sav` avec une miniature (voir « Parties sauvegardées » ci-dessous). Elle est au format du jeu et passe par un fichier temporaire, pour qu'un plantage ne la laisse pas à moitié écrite. Elle n'est pas comptée dans `NOFILES.DTA` : le panneau Charger du jeu ne la montre pas, et elle ne remplace aucune partie du joueur. Pour la recharger :

- en cours de partie : menu F12, onglet Jeu, « Parties sauvegardées ». Elle est la première de la liste ;
- au lancement : `--charger 99`.

## Parties sauvegardées

Le jeu d'origine garde ses parties dans `SAVEGM.01` à `SAVEGM.NN`, par son panneau d'options. Ces parties restent à leur place et rien n'y change. Le menu F12 ajoute ses propres parties, en nombre illimité, chacune avec une miniature :

- **Sauvegarder la partie** (onglet Jeu) écrit une nouvelle partie à chaque appui ; rien n'est écrasé. Ce n'est pas possible pendant une scène ou une réplique, ni avant le début de la partie ;
- **Parties sauvegardées** ouvre la liste : la sauvegarde automatique d'abord, puis les plus récentes. Chaque case montre l'image du jeu au moment de la sauvegarde, la date et le lieu. **Charger** reprend la partie choisie (Entrée fait de même) : le jeu quitte le lieu courant comme par une sortie. **Supprimer** (ou Retour arrière) demande une confirmation, puis efface le fichier. La sauvegarde automatique ne se supprime pas d'ici.

Les fichiers sont dans le dossier `parties` à côté de `settings.ini` (sous Windows : `%APPDATA%\DoubleTroubleRecomp\parties`). Ce dossier est celui de la version française ; les autres versions ont chacune le leur, `parties\en`, `parties\es`, `parties\pl` et `parties\de`, car une partie ne se charge que dans sa version :

| Fichier | Contenu |
|---|---|
| `partie-AAAAMMJJ-HHMMSS.sav` | Partie sauvegardée par le joueur (`-2`, `-3`… si deux le sont dans la même seconde) |
| `auto.sav` | Sauvegarde automatique, réécrite à chaque changement de lieu |

Format d'un `.sav` (66 832 octets, entiers petit-boutistes) :

| Octets | Contenu |
|---|---|
| 0–7 | `DTRSAVE1` |
| 8 | Taille de l'en-tête : 64 |
| 12 | Lieu |
| 16 | Date (secondes depuis 1970, sur 64 bits) |
| 24 | Taille de la partie : 2000 |
| 28, 32 | Taille de l'image : 320, 200 |
| 36 | Version du jeu sur 4 octets : `fr`, `en`, `es`, `pl` ou `de`, complétée par des zéros (vide : `fr`). Une partie d'une autre version n'est ni listée ni chargée |
| 64 | La partie : les 2000 octets d'un `SAVEGM.NN` |
| 2064 | Palette de l'image : 256 couleurs RVB sur 8 bits |
| 2832 | Image du jeu : 320 × 200 pixels, un octet par pixel |

L'image est la dernière vue bien visible du jeu, pas une image prise pendant un fondu au noir. Elle est en 320 × 200 d'origine, même avec le pack HD. Au chargement, les 2000 octets de la partie sont copiés dans `SAVEGM.97`, et le jeu les charge comme ses propres sauvegardes : la logique de chargement reste la sienne. `SAVEGM.97` n'est pas compté dans `NOFILES.DTA`.

### `[debug]`

| Clé | Valeurs | Défaut | Effet |
|---|---|---|---|
| `crash_report` | `0` / `1` | `1` | Rapport de bug écrit tout seul si le jeu plante (voir « Rapports de bug » ci-dessous). Menu F12 : « Signaler un bug », puis « Rapport automatique si le jeu plante » |

## Rapports de bug

Le bouton **Signaler un bug** du menu F12 ouvre une page où l'on choisit le type de bug :

- graphismes d'origine ;
- graphismes HD ;
- son ;
- texte ;
- zone ou clic ;
- blocage ;
- plantage ;
- autre.

Un commentaire peut être ajouté. **Écrire le rapport** crée un dossier `rapports\AAAA-MM-JJ_HHMMSS` à côté de `settings.ini` (sous Windows : `%APPDATA%\DoubleTroubleRecomp\rapports`). Le bouton **Ouvrir le dossier** l'affiche ensuite. Rien n'est envoyé : pour signaler le bug, il faut joindre le dossier, ou un zip du dossier, au message.

Contenu du dossier :

| Fichier | Contenu |
|---|---|
| `rapport.txt` | Type, commentaire, date et version, puis :<br>- l'endroit : lieu, défilement, position de Bud, souris, zones cliquables du lieu ;<br>- les réglages d'affichage ;<br>- les mods actifs |
| `jeu.bmp` | Image du jeu, 320 × 200, telle qu'avant l'ouverture du menu |
| `ecran.bmp` | Capture de la fenêtre, décors et sprites HD compris. Réduite de moitié au-delà de 2560 pixels de large |
| `SAVEGM.98` | La partie à cet instant, au format des sauvegardes du jeu. Pour retrouver le bug : la copier dans le dossier des sauvegardes, puis lancer avec `--charger 98` |
| `settings.ini` | Réglages au moment du rapport |
| `memoire.bin` | Variables du jeu (128 Ko), pour l'analyse |
| `plantage.dmp` | Plantage seulement : minidump Windows |

Avec `crash_report=1`, un rapport du type « Plantage ou gel » est écrit dans deux cas :

- une exception non gérée : le rapport donne le code, l'adresse et le module ;
- un arrêt du jeu recompilé.

Un plantage interne au pilote graphique échappe à Windows et ne laisse pas de rapport. Il reste visible dans l'Observateur d'événements.

## Ligne de commande

Les options d'affichage valent **pour la session seulement**. Elles ne sont pas écrites dans le fichier, sauf si le joueur change ensuite ce réglage dans le menu F12. Le launcher peut donc imposer une valeur au lancement sans écraser le choix fait en jeu. Pour changer un réglage durablement, il doit écrire dans `settings.ini`.

| Option | Équivaut à |
|---|---|
| `--config FICHIER` | Utiliser ce fichier de réglages |
| `--plein` | `fullscreen=1` |
| `--fenetre` | `fullscreen=0` |
| `--resolution LxH` | `window_width=L`, `window_height=H` (par exemple `--resolution 1920x1080`) |
| `--echelle N` | `window_scale=N`, `window_width=0`, `window_height=0` |
| `--filtre NOM` | `filter=NOM` |
| `--format43 0\|1` | `aspect_43=0\|1` |
| `--vsync 0\|1` | `vsync=0\|1` |
| `--mods DOSSIER` | `[mods] dir=DOSSIER` (`--mods ""` : détection automatique) |
| `--sans-mods` | `[mods] enabled=0` |
| `--sans-hd` | `hd_pack=0` |
| `--set cle=valeur` | N'importe quelle clé du tableau, par exemple `--set music_volume=50` ou `--set mods.disabled=hd_upscayl` |

Une option avec une valeur invalide est ignorée, et un message part sur la sortie d'erreur.

Autres options du jeu, inchangées :

- `--cd`, `--exe`, `--hd`, `--root`, `--saves` : dossiers et fichiers du jeu (`--hd` est le dossier d'installation du jeu, sans rapport avec le pack HD) ;
- `--son` ;
- `--sans-intro` ;
- `--intro` ;
- `--charger N` : démarre directement sur la partie sauvegardée `SAVEGM.NN` du dossier `--saves`, sans intro ni menu (comme le panneau Charger du jeu ; `NOFILES.DTA` retient cette partie comme la dernière utilisée). Si la sauvegarde manque ou est invalide, message sur la sortie d'erreur et démarrage normal ;
- `-v` : journal détaillé sur la sortie d'erreur, y compris le chemin du fichier de réglages utilisé.

## Compilation

`build_zig.bat` (zig fourni, sans MSVC ni Python), `build.bat` (MSVC et Python) et, sous Linux,
`sh build_zig.sh` acceptent les mêmes arguments : le dossier qui contient `TUCKER.EXE` et `INTRO.EXE`.

```
build_zig.bat                  dossier pris dans TUCKER_CD, sinon ..\extracted\iso\TUCKER
build_zig.bat D:\TUCKER        dossier donné en paramètre
build_zig.bat nogen [VER]      compile le C déjà généré (build\gen_tucker et build\gen_intro, ou build_VER\)
```

`DTR_ZIG` et `DTR_RECOMP` remplacent le compilateur et le traducteur trouvés dans le projet. Détails :
[guide, section 14](GUIDE.md#14-compiler-depuis-les-sources).
