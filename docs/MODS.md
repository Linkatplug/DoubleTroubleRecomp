# Mods et pack HD

Les mods ajoutent ou remplacent du contenu **sans modifier les fichiers du jeu** : le moteur lit les fichiers d'un mod à la place des originaux pendant la partie. Rien n'est redistribué avec le projet. Le dossier `mods/` est exclu du dépôt git, parce que les images HD sont dérivées des fichiers du jeu de chaque joueur.

## Emplacement

Par défaut, le jeu cherche `mods/` à côté de l'exécutable, puis dans le dossier parent (cas de `build\tucker.exe` : `mods/` à la racine du projet), puis dans le dossier courant. La clé `[mods] dir` de `settings.ini` ou l'option `--mods DOSSIER` donnent un autre dossier (voir [SETTINGS.md](SETTINGS.md)).

```
mods/
  hd_upscayl/              un mod = un dossier (son nom sert d'identifiant)
    mod.ini                facultatif : nom, auteur, description (lu par le launcher)
    hd/
      LOC01.png            décor HD de LOC01.PCX
      LOC03A.png           pièce en plusieurs morceaux : un PNG par morceau
      LOC03B.png
  voix_fr/
    files/
      SPEECH/SAM0001.WAV   remplace le fichier du jeu de même chemin
```

- `files/` : chaque fichier remplace celui du jeu qui a le même chemin relatif. La casse est indifférente. Tout fichier que le jeu ouvre en lecture peut être remplacé : images, sons, textes, etc.
- `hd/` : images HD des décors (voir plus bas). Le nom est celui du PCX d'origine, avec l'extension `.png`.
- Les mods sont appliqués dans l'ordre alphabétique de leur nom de dossier. Pour un même fichier, **le dernier l'emporte**. Préfixez par exemple `10_`, `20_` pour fixer l'ordre.
- Un dossier dont le nom commence par `_` ou `.` est ignoré, ce qui permet de mettre un mod de côté.
- `[mods] disabled=nom1,nom2` désactive des mods sans les déplacer. `[mods] enabled=0` ou `--sans-mods` les désactive tous.

Le journal (sortie d'erreur) liste les mods trouvés :

```
[mods] hd_upscayl : actif
[mods] 0 fichier(s) remplacé(s), 122 image(s) HD
```

### `mod.ini` (facultatif)

Le jeu ne lit pas ce fichier. Il est réservé au launcher, pour afficher les mods :

```ini
[mod]
name=Décors HD (Upscayl)
author=…
description=Décors agrandis ×4 avec Real-ESRGAN
```

## Pack HD

Le pack HD remplace à l'écran les **décors** du jeu par des images haute définition, à n'importe quelle résolution. Le jeu continue de tourner en 320×200 : personnages, objets animés, curseur, panneau d'actions et textes restent les siens et sont posés par-dessus le décor HD.

### Fonctionnement

1. Quand le jeu ouvre un décor `LOCxx.PCX` pour lequel un mod fournit `hd/LOCxx.png`, le moteur décode le PCX d'origine. Les pièces en plusieurs morceaux (`LOC03A`, `LOC03B`…), ouverts à la suite, forment une bande de 640, 960 ou 1280 pixels de large.
2. À chaque image, le moteur cherche ce décor, et son décalage de défilement, dans l'écran 320×200 du jeu.
3. Chaque pixel de l'écran identique au pixel du décor d'origine laisse voir l'image HD. Les autres pixels (personnages, objets, panneau) restent ceux du jeu.
4. Les fondus de palette (entrée et sortie de pièce, nuit…) sont appliqués à l'image HD.

Le moteur n'a besoin d'aucune connaissance du jeu, et un pack incomplet fonctionne : un décor sans PNG reste en 320×200. Les filtres `nearest`, `smooth` et `xbr` s'appliquent à la couche du jeu. Le filtre `crt` affiche l'image d'origine, sans le pack HD. L'option « Décors HD (mods) » du menu F12 (clé `hd_pack`) active ou coupe le pack en cours de partie.

### Règles pour les images

- Une image par PCX, **même cadrage** que l'original : toute l'image 320×200, y compris la partie basse.
- Taille libre, ratio 16:10 : 1280×800 (×4) est un bon choix, 2560×1600 fonctionne aussi. Toutes les images d'une même pièce doivent avoir la même taille.
- PNG 8 ou 16 bits : RVB, RVBA, niveaux de gris ou palette, non entrelacé. Le canal alpha est ignoré.
- Si un mod remplace un PCX par `files/`, l'image HD de même nom est calée sur le PCX remplacé : un mod qui redessine un décor doit fournir aussi son PNG HD, ou être utilisé sans pack HD.
- Les zones où le jeu dessine des objets animés avec leur propre fond (horloge, lampe…) restent en basse résolution : c'est le jeu qui y dessine.

### Créer un pack avec Upscayl

[Upscayl](https://upscayl.org) (Real-ESRGAN) agrandit les décors ×4 en quelques secondes. Si Upscayl est installé, une commande crée un pack complet à partir des fichiers du jeu :

```
python tools/hd_export.py ..\extracted\iso\TUCKER mods\hd_upscayl\hd --upscayl
```

- `--upscayl MODELE` choisit le modèle. Par défaut `digital-art-4x`, adapté aux décors dessinés. Autres modèles : `ultrasharp-4x`, `remacri-4x`, `high-fidelity-4x`, `upscayl-standard-4x`, `upscayl-lite-4x`, `ultramix-balanced-4x`.
- Upscayl est cherché dans `Program Files`, dans `%LOCALAPPDATA%\Programs`, ou à l'emplacement donné par `UPSCAYL_BIN` ou `--upscayl-bin CHEMIN`.
- Pour comparer deux modèles, générez-les dans deux mods et désactivez-en un avec `[mods] disabled=`.

### Créer un pack avec un autre outil

```
python tools/hd_export.py ..\extracted\iso\TUCKER export_png
```

Cette commande exporte les décors en PNG 320×200. Agrandissez-les avec l'outil de votre choix (retouche à la main, waifu2x, ESRGAN…), puis déposez-les dans `mods/<nom>/hd/` sous le même nom. `--echelle 2` ou `--echelle 4` produit directement un agrandissement Scale2x, sans flou, pour essayer un pack tout de suite. `--motif` choisit les fichiers (par défaut `LOC*`).

## Pour le launcher

- Lister les mods : sous-dossiers de `mods/` dont le nom ne commence ni par `_` ni par `.`, avec `mod.ini` pour le nom affiché. Un mod a des décors HD s'il contient `hd/*.png`.
- Activer ou désactiver un mod : écrire la liste dans `[mods] disabled` de `settings.ini`. La liste est prise en compte au lancement suivant.
- Pack HD on/off : clé `[display] hd_pack`, également réglable en jeu (F12).
- Options pour une seule session : `--mods DOSSIER`, `--sans-mods`, `--sans-hd`.
