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
      SHEETS/BUD_1.png     planche de sprites HD (personnages, objets, curseur)
      SPRITES/A01_04.png   sprites HD d'un fichier SPR
  voix_fr/
    files/
      SPEECH/SAM0001.WAV   remplace le fichier du jeu de même chemin
```

- `files/` : chaque fichier remplace celui du jeu qui a le même chemin relatif. La casse est indifférente. Tout fichier que le jeu ouvre en lecture peut être remplacé : images, sons, textes, etc.
- `hd/` : images HD des décors (voir plus bas). Le nom est celui du PCX d'origine, avec l'extension `.png`. `hd/SHEETS/` et `hd/SPRITES/` : sprites HD (voir « Sprites HD »).
- Les mods sont appliqués dans l'ordre alphabétique de leur nom de dossier. Pour un même fichier, **le dernier l'emporte**. Préfixez par exemple `10_`, `20_` pour fixer l'ordre.
- Un dossier dont le nom commence par `_` ou `.` est ignoré, ce qui permet de mettre un mod de côté.
- `[mods] disabled=nom1,nom2` désactive des mods sans les déplacer. `[mods] enabled=0` ou `--sans-mods` les désactive tous.

Le journal (sortie d'erreur) liste les mods trouvés :

```
[mods] hd_upscayl : actif
[mods] 0 fichier(s) remplacé(s), 122 image(s) HD
```

### `mod.ini` (facultatif)

Le launcher s'en sert pour afficher les mods. Le moteur n'en lit que la clé `game=` :

```ini
[mod]
name=Décors HD (Upscayl)
author=…
game=fr
description=Décors agrandis ×4 avec Real-ESRGAN
```

`game=` est la version du jeu d'où viennent les fichiers du mod : `fr`, `en`, `de`, `es` ou `pl`. Sans cette ligne, c'est `fr`, pour les mods faits avant les autres versions. Les images diffèrent d'une version à l'autre : texte dessiné dans les décors, journaux, carte, barre d'actions. Le moteur ignore donc un mod fait pour une autre version, même s'il n'est pas dans `[mods] disabled` (message `[mods] … : fait pour la version …, pas … : ignoré`), et le launcher ne le propose pas.

## Pack HD

Le pack HD remplace à l'écran les **décors** du jeu par des images haute définition, à n'importe quelle résolution, et, si le pack en fournit, les **sprites** : personnages, objets animés, curseur (voir « Sprites HD »). Le jeu continue de tourner en 320×200 : le panneau d'actions, les textes et ce que le pack ne fournit pas restent les siens et sont posés par-dessus.

### Fonctionnement

1. Quand le jeu ouvre un décor `LOCxx.PCX` pour lequel un mod fournit `hd/LOCxx.png`, le moteur décode le PCX d'origine. Les pièces en plusieurs morceaux (`LOC03A`, `LOC03B`…), ouverts à la suite, forment une bande de 640, 960 ou 1280 pixels de large.
2. À chaque image, le moteur cherche ce décor, et son décalage de défilement, dans l'écran 320×200 du jeu.
3. Chaque pixel de l'écran identique au pixel du décor d'origine laisse voir l'image HD. Les autres pixels (personnages, objets, panneau) restent ceux du jeu.
4. Les fondus de palette (entrée et sortie de pièce, nuit…) sont appliqués à l'image HD.

Le moteur n'a besoin d'aucune connaissance du jeu, et un pack incomplet fonctionne : un décor sans PNG reste en 320×200. Les filtres `nearest`, `smooth` et `xbr` s'appliquent à la couche du jeu. Le filtre `crt` affiche l'image d'origine, sans le pack HD. La touche **F10** active ou coupe tout le pack en cours de partie, avec un fondu (clé `hd_pack`, enregistrée). Dans le menu F12, « Pack HD (mods) » fait la même chose ; en dessous, « Décors HD » (`hd_decors`), « Personnages et objets HD » (`hd_sprites`) et « Barre d'actions HD » (`hd_panel`) coupent une partie seulement, par exemple pour garder les décors HD avec les sprites d'origine.

### Règles pour les images

- Une image par PCX, **même cadrage** que l'original : toute l'image 320×200, y compris la partie basse.
- Taille libre, ratio 16:10 : 1280×800 (×4) est un bon choix, 2560×1600 fonctionne aussi. Toutes les images d'une même pièce doivent avoir la même taille.
- PNG 8 ou 16 bits : RVB, RVBA, niveaux de gris ou palette, non entrelacé. Le canal alpha est ignoré.
- Si un mod remplace un PCX par `files/`, l'image HD de même nom est calée sur le PCX remplacé : un mod qui redessine un décor doit fournir aussi son PNG HD, ou être utilisé sans pack HD.
- Les zones où le jeu dessine des objets animés avec leur propre fond (horloge, lampe…) restent en basse résolution sans sprites HD : c'est le jeu qui y dessine.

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

Cette commande exporte les décors en PNG 320×200. Agrandissez-les avec l'outil de votre choix (retouche à la main, waifu2x, ESRGAN…), puis déposez-les dans `mods/<nom>/hd/` sous le même nom. `--echelle 2` ou `--echelle 4` produit directement un agrandissement Scale2x, sans flou, pour essayer un pack tout de suite. `--motif` choisit les fichiers, en liste séparée par des virgules (par défaut `LOC*` et les 24 images fixes des cinématiques et des écrans de partie : `CLIO1`, `MAP1`, `NEWS1`, `PT1BAK`… ; liste complète : `CINEMATIQUES` dans `tools/hd_export.py` ; plus la barre d'actions `PANEL1`, `PANEL2`). Le moteur les affiche en HD comme les décors.

## Barre d'actions HD

La barre d'actions (verbes et inventaire) et le panneau d'options du jeu viennent de deux planches 320×200 : `PANEL1.PCX` (verbes en texte) et `PANEL2.PCX` (verbes en icônes). Le jeu en copie des bandes de lignes sous le décor, sur les 60 lignes du bas de l'écran ; le panneau d'options en superpose plusieurs, des deux planches. Avec `hd/PANEL1.png` et `hd/PANEL2.png` (même cadrage que la planche, 1280×800 pour ×4), le moteur rapproche chaque ligne d'écran de sa ligne de planche et dessine les bandes HD correspondantes ; ce que le jeu dessine par-dessus (objets d'inventaire, texte de l'action, curseur) reste au jeu ou passe par les sprites HD. `hd_export.py` les exporte par défaut avec les décors. Réglage : « Barre d'actions HD » dans F12 (`hd_panel`).

## Sprites HD

Les sprites (personnages, objets, curseur) sont dessinés par le jeu à partir de deux sortes d'images, que le moteur reconnaît au moment du dessin :

- les **planches PCX** découpées par le jeu (`BUD_1.PCX` à `BUD_6.PCX` pour Bud, `SCROBJ*.PCX` pour les objets des pièces, `PANOBJS1.PCX` à `PANOBJS3.PCX` pour les icônes d'inventaire de la barre d'actions (ordinateur, carte, carnet, objets ramassés), `POINTER.PCX` pour le curseur…) : image HD `hd/SHEETS/NOM.png`, même cadrage que la planche 320×200 (1280×800 pour ×4) ;
- les **fichiers SPR** (animations des autres personnages, `A01_04.SPR`…) : leurs images sont rangées dans une planche dont la mise en page est fixée par le moteur, `hd/SPRITES/NOM.png` (et `NOM_P1.png`, `NOM_P2.png`… si elle dépasse une page de 1024×1024). Seul `hd_export.py` sait produire cette mise en page.

### Fonctionnement

1. Chaque sprite dessiné par le jeu est noté avec sa planche et son rectangle d'origine.
2. À chaque image, le moteur cherche, pixel par pixel, le dernier sprite encore visible : ce qui a été dessiné par-dessus ensuite (premier plan, autre sprite, texte) reste au jeu.
3. Le sprite HD est dessiné sur le décor HD à la place du sprite d'origine. Un sprite que le jeu dessine en miroir (Bud tourné vers la gauche : le jeu n'a que les images vers la droite, et les retourne au dessin) est retourné de même en HD. Ses couleurs suivent la palette du jeu à cet instant : les planches d'objets servent à toutes les pièces d'une partie, chacune avec sa palette, et les fondus changent la palette. L'écart entre la palette de l'export et celle du jeu est corrigé par indice d'origine, et lissé sur l'image HD.
4. Un objet dessiné avec son propre fond (rectangle opaque) rend au décor HD la partie de ce fond qui a la couleur du décor d'origine.
5. La transparence d'un sprite HD vient de la **forme du sprite d'origine**, lissée, plutôt que de l'alpha du PNG : opaque à l'intérieur, transparente au-dehors, contour adouci sur un demi-pixel d'origine. Les outils d'agrandissement rendent à moitié transparents les bords coupés des morceaux (trait en travers de Bud, à la jonction de la tête et du corps), laissent un léger voile dans les zones vides, et gardent les marches de pixels de la transparence (contours en escalier : 60 à 76 % des bords alignés sur les blocs de 4 pixels, Upscayl compris). Au bord du rectangle d'un morceau, l'image HD est lue un demi-pixel d'origine plus à l'intérieur : l'agrandisseur y assombrit souvent la dernière ligne. `png_alpha=1` (plus bas) garde l'alpha du PNG tel quel.
6. Les icônes d'inventaire sont dessinées dans la barre d'actions seulement quand l'inventaire change, puis recopiées à chaque image : le moteur garde chaque icône notée tant qu'au moins 90 % de ses pixels sont encore à l'écran (inventaire qui défile, case vidée, barre qui s'ouvre : elle repasse en basse résolution d'elle-même).
7. Les images HD sont lues et compressées (DXT5) par un fil de chargement : un sprite qui apparaît est dessiné en basse résolution le temps du chargement (quelques dizaines de millisecondes), sans à-coup. Les planches d'un même personnage (`BUD_1` à `BUD_6`, `BUDL00_n`, `PEG_n`, `MAC_n`) sont chargées ensemble, dès que l'une apparaît : Bud qui se met à marcher ou se retourne est tout de suite en HD. Les planches les moins récemment vues sont libérées au-delà de 48 Mo de textures.

Un sprite sans image HD reste tel que le jeu l'a dessiné. Une image HD dont la taille ne correspond pas à l'export (autre mise en page) est ignorée, avec un message « à réexporter » dans le journal. Une image HD entièrement transparente (Upscayl en produit parfois sans signaler d'erreur) est ignorée de même, et un sprite dont la région HD est vide à plus de 40 % garde son image d'origine : un personnage ne disparaît plus.

### Détourer les objets à la main : `png_alpha=1`

Le point 4 ne marche pas partout : sous certains objets, le décor d'origine a un **trou** (rectangle noir, indice 0) que le jeu remplit avec le fond de l'objet (balancier de l'horloge et lampe du plafond de la chambre) ; ailleurs, l'objet remplace un morceau du décor par un autre dessin (fenêtre de la chambre). Le fond agrandi de l'objet se voit alors en rectangle, surtout si décors et sprites viennent de deux modèles différents.

Pour un pack retouché à la main, ajoutez dans `mod.ini` :

```ini
[mod]
png_alpha=1
```

Pour les images HD de **ce mod** (planches `SHEETS` et `SPRITES`), la transparence du PNG fait alors foi : le moteur ne rend plus le fond au décor d'après les couleurs, ne vérifie plus que l'image HD couvre 60 % du sprite, et n'en recalcule plus la transparence d'après la forme d'origine (point 5) : soignez vos contours. Là où votre PNG est transparent, on voit le décor HD. Il faut donc :

1. effacer le fond de l'objet dans la planche HD (toutes les images de son animation : la lampe en a 4, le balancier 4) ;
2. là où le décor d'origine a un trou, le boucher dans l'image HD du décor (`LOC01.png` pour la chambre), sinon on voit un rectangle noir.

Sans la clé (ou `png_alpha=0`), rien ne change. Le journal indique `png_alpha` à côté du mod actif.

### Créer les sprites HD

```
python tools/hd_export.py ..\extracted\iso\TUCKER mods\hd_upscayl\hd --sans-decors --planches --sprites --upscayl
```

- `--planches [MOTIF]` exporte les planches PCX dans `SHEETS/`. Motif par défaut : `BUD_*,BUDL00_*,PEG_*,MAC_*,SCROBJ*,PANOBJS*,POINTER,CHARSET*,CHAR2,CLIO*,COGS*`.
- `--sprites [MOTIF]` exporte les fichiers SPR dans `SPRITES/` (par défaut tous).
- `--sans-decors` n'exporte pas les décors (déjà faits).
- Les pixels transparents sont exportés avec la couleur de leurs voisins, pour que l'agrandissement ne fasse pas de liseré sombre ; le canal alpha garde la transparence.
- Il faut `numpy` (`pip install numpy`).
- **Utilisez le même modèle Upscayl que pour les décors**, dans le même mod : deux modèles différents n'agrandissent pas les couleurs de la même façon, et le fond des objets se verrait en rectangle sur le décor.
- Upscayl sollicite fortement la carte graphique : sur un gros lot, le pilote peut se réinitialiser (écrans noirs, et dans le pire cas un PC à redémarrer), et les images calculées à ce moment-là ressortent vides. `hd_export.py` le ménage donc : une image à la fois, petites tuiles (128 px, puis 64 en reprise), une courte pause entre deux images, priorité basse ; une image rendue vide est reprise puis retirée du pack (le jeu garde l'original), et l'export s'arrête si trois images de suite échouent. Fermez les jeux et applications 3D pendant l'export.
- Pour un pack créé avant ces vérifications, `--reparer` refait seulement les images vides, et reprend aussi un export interrompu : `python tools/hd_export.py ..\extracted\iso\TUCKER mods\hd_upscayl\hd --reparer --upscayl` (même modèle que le pack).
- Les planches d'objets ont leur propre palette, différente de celle des pièces : l'agrandissement est fait avec cette palette, puis corrigé en jeu. Le résultat est fidèle pour les couleurs, un peu moins pour les contours des objets dont la palette diffère beaucoup.

## Pour le launcher

- Lister les mods : sous-dossiers de `mods/` dont le nom ne commence ni par `_` ni par `.`, avec `mod.ini` pour le nom affiché. Un mod a des décors HD s'il contient `hd/*.png`.
- Activer ou désactiver un mod : écrire la liste dans `[mods] disabled` de `settings.ini`. La liste est prise en compte au lancement suivant.
- Pack HD on/off : clé `[display] hd_pack`, également réglable en jeu (F10, ou F12). Sous-réglages : `hd_decors` (décors HD), `hd_sprites` (personnages et objets HD) et `hd_panel` (barre d'actions HD), sans effet si `hd_pack=0`.
- Un mod a des sprites HD s'il contient `hd/SHEETS/*.png` ou `hd/SPRITES/*.png`.
- Options pour une seule session : `--mods DOSSIER`, `--sans-mods`, `--sans-hd`.
