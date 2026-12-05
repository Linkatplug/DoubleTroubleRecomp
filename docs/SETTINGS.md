# Réglages : `settings.ini` et options de ligne de commande

Le jeu (`build\tucker.exe`), son menu en jeu (touche **F12**) et le launcher lisent et écrivent **le même fichier**.

## Emplacement du fichier

| Système | Chemin par défaut |
|---|---|
| Windows | `%APPDATA%\DoubleTroubleRecomp\settings.ini` |
| Linux / macOS | `$XDG_CONFIG_HOME/DoubleTroubleRecomp/settings.ini`, sinon `~/.config/DoubleTroubleRecomp/settings.ini` |

`--config FICHIER` remplace ce chemin. Le dossier est créé au premier enregistrement.

## Format

- Texte UTF-8, une clé par ligne : `cle=valeur`.
- Les sections `[display]` et `[audio]` servent seulement à ranger. Les noms de clés sont uniques, quelle que soit la section.
- Les lignes qui commencent par `#` ou `;` sont des commentaires.
- Quand le jeu enregistre, il ne réécrit que la valeur de ses propres clés. L'ordre, les commentaires et les clés qu'il ne connaît pas restent intacts. Le launcher peut donc ajouter les siennes (par exemple `hd_pack`, ou une section `[mods]`) sans qu'elles soient effacées.
- Une clé absente ou invalide prend sa valeur par défaut. Une valeur numérique hors limites est ramenée dans les limites.
- Le jeu enregistre à la fermeture du menu F12 et après un passage en plein écran avec F11.

Exemple :

```ini
[display]
fullscreen=0
window_scale=3
filter=xbr
aspect_43=1
vsync=0

[audio]
master_volume=100
music_volume=80
voice_volume=100
sfx_volume=90
```

## Clés

### `[display]`

| Clé | Valeurs | Défaut | Effet |
|---|---|---|---|
| `fullscreen` | `0` / `1` | `0` | Plein écran en résolution du bureau (sans changer de mode vidéo) |
| `window_scale` | `1` à `16` | `3` | Fenêtre de `320 × N` sur `240 × N` (ou `200 × N`) pixels. Ramenée à la plus grande taille qui tient sur l'écran |
| `filter` | `nearest`, `smooth`, `xbr`, `crt` | `nearest` | Filtre d'image (voir ci-dessous) |
| `aspect_43` | `0` / `1` | `1` | `1` : image 320×200 étirée en 4:3, comme sur un écran VGA. `0` : pixels carrés (16:10) |
| `vsync` | `0` / `1` | `0` | Synchronisation verticale |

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

## Ligne de commande

Les options d'affichage valent **pour la session seulement**. Elles ne sont pas écrites dans le fichier, sauf si le joueur change ensuite ce réglage dans le menu F12. Le launcher peut donc imposer une valeur au lancement sans écraser le choix fait en jeu. Pour changer un réglage durablement, il doit écrire dans `settings.ini`.

| Option | Équivaut à |
|---|---|
| `--config FICHIER` | Utiliser ce fichier de réglages |
| `--plein` | `fullscreen=1` |
| `--fenetre` | `fullscreen=0` |
| `--echelle N` | `window_scale=N` |
| `--filtre NOM` | `filter=NOM` |
| `--format43 0\|1` | `aspect_43=0\|1` |
| `--vsync 0\|1` | `vsync=0\|1` |
| `--set cle=valeur` | N'importe quelle clé du tableau, par exemple `--set music_volume=50` |

Une option avec une valeur invalide est ignorée, et un message part sur la sortie d'erreur.

Autres options du jeu, inchangées :

- `--cd`, `--exe`, `--hd`, `--root`, `--saves` : dossiers et fichiers du jeu ;
- `--son` ;
- `--sans-intro` ;
- `--intro` ;
- `-v` : journal détaillé sur la sortie d'erreur, y compris le chemin du fichier de réglages utilisé.

## Compilation

`build.bat` accepte le dossier qui contient `TUCKER.EXE` et `INTRO.EXE` :

```
build.bat                  dossier pris dans TUCKER_CD, sinon ..\extracted\iso\TUCKER
build.bat D:\TUCKER        dossier donné en paramètre
build.bat nogen            compile le C déjà généré dans build\gen_tucker et build\gen_intro
```
