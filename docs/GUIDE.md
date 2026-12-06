<p align="center"><img src="images/titre-guide.png" alt="Guide complet : installer, compiler, jouer en 4K"></p>

# Guide complet : installer, compiler et jouer

🇫🇷 **Français** · 🇺🇸 [English](GUIDE.en.md) · 🇩🇪 [Deutsch](GUIDE.de.md) · 🇪🇸 [Español](GUIDE.es.md) · 🇵🇱 [Polski](GUIDE.pl.md)

Ce guide part d'un PC Windows sur lequel rien n'est installé et va jusqu'au jeu en plein écran, avec
les filtres, le pack HD et les mods. Comptez une demi-heure, surtout pour les téléchargements.

## ⚡ En bref

| Étape | Quoi | Détails |
|:---:|---|---|
| **1** | Installer Build Tools 2022 (C++), Python 3.12 (case PATH) et Rust | [section 2](#2-installer-les-outils) |
| **2** | Récupérer le projet : `git clone` ou ZIP | [section 3](#3-récupérer-le-projet) |
| **3** | Compiler et ouvrir le launcher : `cargo build --release` | [section 5](#5-avec-le-launcher-recommandé) |
| **4** | Dans le launcher : choisir le jeu, puis **Générer et compiler** | [section 5](#première-configuration) |
| **5** | **JOUER** ! Puis, si vous voulez, créer le pack HD | [sections 8 et 9](#8-une-belle-image-sur-grand-écran) |

- [1. Ce qu'il faut](#1-ce-quil-faut)
- [2. Installer les outils](#2-installer-les-outils)
- [3. Récupérer le projet](#3-récupérer-le-projet)
- [4. Préparer le jeu original](#4-préparer-le-jeu-original)
- [5. Avec le launcher (recommandé)](#5-avec-le-launcher-recommandé)
- [6. Sans launcher (ligne de commande)](#6-sans-launcher-ligne-de-commande)
- [7. En jeu](#7-en-jeu)
- [8. Une belle image sur grand écran](#8-une-belle-image-sur-grand-écran)
- [9. Pack HD des décors](#9-pack-hd-des-décors)
- [10. Mods](#10-mods)
- [11. Sauvegardes](#11-sauvegardes)
- [12. Comment ça marche](#12-comment-ça-marche)
- [13. Dépannage](#13-dépannage)
- [14. Mettre à jour, désinstaller](#14-mettre-à-jour-désinstaller)

---

## 1. Ce qu'il faut

| | |
|---|---|
| **Le jeu original** | *Bud Tucker in Double Trouble* (Merit Studios, 1996) : le CD, son image `.iso`, ou une copie de ses fichiers, **version française** (voir [§ 4](#4-préparer-le-jeu-original)). Le projet ne fournit **aucun** fichier du jeu. |
| **Système** | Windows 10 ou 11, 64 bits. |
| **Carte graphique** | Compatible OpenGL 3.3 : toute carte ou puce graphique de moins de dix ans convient. |
| **Disque** | Environ 8 Go pour les outils (surtout Visual Studio Build Tools), 700 Mo pour le projet compilé avec le launcher, et environ 350 Mo par pack HD. |

Le jeu n'est pas émulé : son code est traduit en C puis compilé sur votre PC. C'est pour cela qu'il
faut un compilateur. La traduction se fait **à partir de votre copie** : rien du jeu ne transite par
Internet.

## 2. Installer les outils

Installez-les dans cet ordre. Chaque installateur se lance en double-cliquant, avec les options par
défaut sauf mention contraire.

| Outil | Pourquoi | Où le trouver |
|---|---|---|
| **Visual Studio Build Tools 2022** | Le compilateur C de Microsoft (MSVC). Rust s'en sert aussi. | [visualstudio.microsoft.com/downloads](https://visualstudio.microsoft.com/downloads/), section « Outils pour Visual Studio » |
| **Python 3.12** | Lance le traducteur x86 → C (`tools/recomp.py`). | [python.org/downloads](https://www.python.org/downloads/) |
| **Rust** | Pour compiler le launcher. | [rustup.rs](https://rustup.rs/) (`rustup-init.exe`) |
| **Git** *(facultatif)* | Pour récupérer le projet et le mettre à jour. | [git-scm.com](https://git-scm.com/download/win) |
| **Upscayl** *(facultatif)* | Pour créer le pack HD (décors, personnages et objets) en un clic. Pas fourni avec le projet : installez-le si vous voulez le pack HD ([détails](TEXTURES.md#1-installer-upscayl)). | [upscayl.org](https://upscayl.org) |

Points d'attention :

- **Build Tools** : dans l'installateur, cochez la charge de travail **« Développement Desktop en
  C++ »** (*Desktop development with C++*). Elle contient MSVC v143 et le SDK Windows. C'est la
  seule chose à cocher.
- **Python** : sur le premier écran, cochez **« Add python.exe to PATH »**. Sans cela, ni le
  launcher ni `build.bat` ne trouvent Python. Le module `capstone` s'installera ensuite en un clic
  depuis le launcher (ou avec `python -m pip install capstone`).
- **Rust** : `rustup-init.exe` propose l'installation par défaut (touche **1**, Entrée). Il
  vérifie que les Build Tools sont là : installez-les d'abord.
- **SDL2** (la bibliothèque de fenêtre, clavier et son) n'a pas besoin d'être installée à la main :
  le launcher la télécharge dans le projet.

Après les installations, **fermez et rouvrez** vos fenêtres PowerShell pour qu'elles voient les
nouveaux programmes.

## 3. Récupérer le projet

Avec Git, dans PowerShell, à l'endroit de votre choix :

```powershell
git clone https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp.git
cd DoubleTroubleRecomp
```

Sans Git : sur la page du dépôt, bouton **Télécharger** (ou *Code → ZIP*), puis décompressez
l'archive. Évitez les dossiers synchronisés (OneDrive) : la compilation y est lente.

## 4. Préparer le jeu original

> 💿 **Version compatible pour le moment : la version française du CD, en image ISO**, celle de [cette fiche Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (partie « version ISO », tout y est expliqué). Repère : `TUCKER\TUCKER.EXE` fait **284 677 octets**. Les versions anglaise, allemande, espagnole et polonaise sont reconnues par le launcher et se compilent, mais sont encore en test (l'espagnole n'a pas de voix : ses répliques restent affichées le temps de les lire) ([détails](TECHNIQUE.md#7-les-versions-du-jeu)). Les versions anglaise (US), allemande, espagnole et polonaise se trouvent sur [cette fiche MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Une archive (`.zip`, `.rar`, `.7z`) ne fonctionne pas telle quelle : décompressez-la d'abord** (clic droit → *Extraire tout*, ou 7-Zip). Seule une image `.iso` s'utilise directement.

Le projet a besoin du dossier qui contient **`TUCKER.EXE`** et **`INTRO.EXE`**, avec les autres
fichiers du CD (images, sons, vidéos). Trois possibilités :

1. **Une copie sur le disque (recommandé)** : copiez le dossier `TUCKER` du CD, par exemple dans
   `C:\Jeux\TUCKER`. Vous n'aurez plus besoin du CD pour jouer.
2. **Le CD dans le lecteur** : choisissez le lecteur, par exemple `D:\`. Le launcher trouve tout
   seul le sous-dossier `TUCKER`. Le CD doit rester dans le lecteur pendant la partie.
3. **Une image `.iso`** : le launcher la monte automatiquement à chaque lancement (Windows sait le
   faire sans logiciel supplémentaire). Une archive `.zip`, `.rar` ou `.7z` ne s'ouvre pas ainsi :
   décompressez-la d'abord, puis choisissez l'image `.iso` ou le dossier `TUCKER` qu'elle contient.

*Avancé* : si vous avez aussi le dossier `C:\TUCKER` créé par l'installation DOS d'origine, vous
pouvez l'indiquer dans le launcher (« Avancé : dossier d'installation »). C'est facultatif : sinon
le jeu lit tout sur le CD ou sa copie.

## 5. Avec le launcher (recommandé)

### Compiler et ouvrir le launcher

Une seule fois, dans PowerShell, depuis le dossier du projet :

```powershell
cd launcher
cargo build --release
.\target\release\DoubleTroubleLauncher.exe
```

La première compilation télécharge les bibliothèques Rust et prend quelques minutes. Ensuite,
lancez directement `launcher\target\release\DoubleTroubleLauncher.exe` (vous pouvez créer un
raccourci sur le bureau).

Le launcher parle 5 langues : français, anglais, allemand, espagnol et polonais. La langue se
choisit en haut à droite, dans le menu **Language** (avec drapeau). La musique du launcher suit la langue :
chaque langue a sa version de la chanson-titre.

### Première configuration

Au premier lancement, la configuration s'ouvre en trois étapes. À gauche, les étapes ; à droite,
le jeu, qui ne peut pas encore être lancé :

<p align="center"><img src="images/launcher-fr-1-premier-lancement.jpg" alt="Premier lancement : le jeu n'est pas encore trouvé" width="900"></p>

1. **Jeu original** : **Dossier…** (copie ou lecteur CD) ou **Image ISO…**. Le point vert « Jeu
   trouvé » confirme que `TUCKER.EXE` et `INTRO.EXE` sont là.
2. **Prérequis** : Python, capstone, MSVC et SDL2 sont vérifiés.
   - capstone manquant : **Installer (pip)** ;
   - SDL2 absent : **Télécharger** (archive officielle de SDL 2.32.10, décompressée dans
     `third_party\`) ;
   - Python ou MSVC introuvable : revenez à l'[étape 2](#2-installer-les-outils), puis **Vérifier**.
3. **Compilation** :
   - **Version du jeu** : la langue de votre CD, reconnue toute seule d'après `TUCKER.EXE` et
     `INTRO.EXE` (française, anglaise, allemande, espagnole ou polonaise). Chaque version se compile
     dans son propre dossier : `build\` pour la française, `build_en\`, `build_de\`… pour les
     autres, et **JOUER** lance celle du jeu choisi. Un `TUCKER.EXE` inconnu est signalé en rouge.
   - **Générer et compiler** : le launcher traduit `TUCKER.EXE` et `INTRO.EXE` en C
     (environ 1 500 fonctions), puis compile. Comptez de une à cinq minutes ; le **Journal**
     affiche l'avancement. À la fin : « Jeu compilé ».

**Recompiler seulement** sert après une mise à jour du projet qui ne touche que le runtime : il ne
régénère pas le C.

Tout est en vert quand les trois étapes sont faites :

<p align="center"><img src="images/launcher-fr-2-configuration.jpg" alt="Configuration terminée : jeu trouvé, prérequis présents, jeu compilé" width="900"></p>

Cliquez alors sur **Replier la configuration** (en bas à droite) : la page principale s'affiche.
**Configurer** la rouvre à tout moment.

<p align="center"><img src="images/launcher-fr-3-accueil.jpg" alt="Page principale du launcher" width="900"></p>

### Jouer

<p align="center"><img src="images/launcher-fr-carte-jouer.jpg" alt="Carte Prêt à jouer" width="900"></p>

- **Son**, **Passer l'intro**, **Journal détaillé** : options du lancement.
- **Reprendre ma partie** : démarre directement sur une sauvegarde, sans l'intro ni le menu du jeu.
  Par défaut la dernière jouée ; la liste en dessous permet d'en choisir une autre (avec sa
  miniature), et le launcher affiche sous **JOUER** la partie qui sera chargée.
- **Affichage** : plein écran, filtre, format 4:3, synchronisation verticale, résolution de la fenêtre (1280 × 960, 1920 × 1080…).
- **Jeu** : passer les dialogues au clic (un clic gauche coupe la réplique en cours), vitesse de marche de Bud
  (normale, × 1,5 ou × 2, seulement quand il marche à votre demande).
- **Volumes** : général, musique, voix, bruitages.
- **JOUER** lance le jeu. Le launcher reste ouvert et se met à jour quand vous quittez la partie.

Les réglages d'affichage et de volume sont **les mêmes que ceux du menu F12 en jeu** : ce que vous
changez d'un côté se retrouve de l'autre (fichier `%APPDATA%\DoubleTroubleRecomp\settings.ini`).

Autres cartes de la page principale :

- **Aperçu** : aperçu d'un décor avec le filtre choisi, calculé comme dans le jeu.
  Avec un pack HD actif, l'aperçu montre le décor HD (badge « HD »). Les décors défilent toutes les
  7 secondes.
  - **Zoom ×4** : coché, un détail à la taille d'une fenêtre de 1280 pixels ; décoché, l'image entière.
  - **Comparer** : l'original (pixels bruts) à gauche, l'image du jeu (filtre ou HD) à droite.
    Faites glisser le séparateur jaune, ou cliquez dans l'image pour le placer.

<p align="center"><img src="images/launcher-fr-carte-apercu.jpg" alt="Aperçu des filtres" width="900"></p>

- **Sauvegardes** : voir [section 11](#11-sauvegardes).
- **Mods et décors HD** : voir [sections 9](#9-pack-hd-des-décors) et [10](#10-mods).

Le launcher enregistre ses propres choix (langue, dossier du jeu, options, taille de sa fenêtre)
dans `%APPDATA%\DoubleTroubleRecomp\launcher.ini`.

## 6. Sans launcher (ligne de commande)

Pour ceux qui préfèrent le terminal. Prérequis identiques ; installez SDL2 à la main : archive
[`SDL2-devel-2.32.10-VC.zip`](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10),
décompressée pour obtenir `third_party\SDL2-2.32.10\include\SDL.h`.

```powershell
python -m pip install capstone
.\build.bat C:\Jeux\TUCKER
```

`build.bat` trouve seul les Build Tools 2022 installés à l'emplacement par défaut. Variantes :

| Commande | Effet |
|---|---|
| `build.bat DOSSIER` | génère le C depuis `DOSSIER\TUCKER.EXE` et `INTRO.EXE`, puis compile |
| `build.bat` | idem avec la variable `TUCKER_CD`, sinon `..\extracted\iso\TUCKER` |
| `build.bat nogen` | recompile sans régénérer le C |

Résultat : `build\tucker.exe`. Pour jouer :

```powershell
.\build\tucker.exe --cd C:\Jeux\TUCKER --hd C:\Jeux\TUCKER --root C:\Jeux --son
```

Options principales (liste complète dans [SETTINGS.md](SETTINGS.md)) :

| Option | Effet |
|---|---|
| `--cd DOSSIER` | fichiers du CD (ou de sa copie) |
| `--hd DOSSIER` | dossier d'installation DOS `TUCKER` (sinon, reprenez le dossier du CD) |
| `--root DOSSIER` | racine du « C: » vu par le jeu (le dossier parent de `--hd`) |
| `--saves DOSSIER` | dossier des sauvegardes (défaut : `saves`) |
| `--son` | active le son |
| `--sans-intro` / `--intro` | saute l'intro / ne joue que l'intro |
| `--charger N` | démarre directement sur la sauvegarde `SAVEGM.N`, sans l'intro (moteur récent, voir section 11) |
| `--plein`, `--fenetre` | plein écran, fenêtre |
| `--resolution LxH` | fenêtre de L × H pixels (par exemple `--resolution 1920x1080`) ; `--echelle N` : ancien réglage ×N |
| `--filtre nearest\|smooth\|xbr\|crt` | filtre d'image |
| `--sans-mods`, `--sans-hd` | sans mods, sans pack HD |
| `-v` | journal détaillé |

Les options d'affichage ne valent que pour la session ; les réglages durables sont dans
`settings.ini`.

## 7. En jeu

| Touche | Effet |
|---|---|
| **F12** | menu des réglages, dans la langue de la version du jeu, en trois onglets : **Son** (volume général, musique, voix, bruitages), **Affichage** (plein écran, taille de la fenêtre, filtre, 4:3, bords flous en écran large, synchro, zones cliquables, pack HD : décors, personnages et objets, barre d'actions), **Jeu** (passer les dialogues au clic, vitesse de marche de Bud, sous-titres, sauvegarde automatique, **Sauvegarder la partie**, parties sauvegardées). En bas : **Reprendre**, **Signaler un bug**, **Quitter le jeu** |
| Dans le menu F12 | **Tab** / **Maj+Tab** ou **Page↑** / **Page↓** : onglet ; **flèches** : choisir et régler ; **Entrée** ou **Espace** : valider ; **Échap** : reprendre la partie |
| **Échap** | ferme le menu F12 (sinon, touche du jeu d'origine) |
| **F11** ou **Alt+Entrée** | plein écran / fenêtre |
| **F10** | pack HD activé / désactivé, avec un fondu (pour comparer avec l'image d'origine) ; une bulle confirme |
| **F2** | sous-titres affichés / cachés, dans les versions anglaise, allemande, espagnole et polonaise (la française les affiche toujours) ; une bulle confirme. L'état au démarrage se règle dans F12, onglet Jeu, « Sous-titres (F2) » : *Auto* les affiche quand le jeu n'a pas de voix (version espagnole) |
| **Espace** (maintenu) | montre les zones cliquables du lieu : sorties en cyan, objets en vert, personnages en rose, le reste en jaune (désactivable : launcher ou F12) |
| Souris | comme dans le jeu d'origine : verbes en bas, clic pour agir |

Le menu F12 enregistre ses changements en se fermant. Le jeu se sauvegarde et se charge par son
propre menu, comme en 1996.

## 8. Une belle image sur grand écran

Le jeu calcule toujours son image en 320×200, puis la carte graphique l'agrandit avec un filtre :

<p align="center"><img src="images/filtres-fr.jpg" alt="Comparaison des filtres Net, Lissé, xBR, CRT et du pack HD" width="900"></p>

| Filtre | Rendu | Conseil |
|---|---|---|
| **Net** (`nearest`) | pixels bruts | fidèle, très « pixel art » |
| **Lissé** (`smooth`) | pixels nets, bords adoucis | le meilleur compromis pour les puristes |
| **xBR** | contours redessinés, aspect « dessin » | beau sur un écran 1440p ou 4K |
| **CRT** | écran cathodique simulé | nostalgie ; n'affiche pas le pack HD |

- **Format 4:3** : l'image d'origine était faite pour un écran 4:3 (pixels plus hauts que larges).
  Laissez-le activé pour des proportions justes ; désactivez-le pour des pixels carrés.
- **Plein écran** : se fait à la résolution du bureau, sans changer de mode vidéo. L'image est
  centrée avec des bandes noires sur les côtés.
- **Synchronisation verticale** : supprime les déchirures d'image si vous en voyez.
- Sur un écran 1080p, 1440p ou 4K, essayez **xBR** ou **Lissé**, avec le **pack HD** activé.

## 9. Pack HD des décors

> 🎨 **Tutoriel complet : [Textures HD](TEXTURES.md)** : installer Upscayl, exporter les décors,
> les agrandir avec l'outil de votre choix, les retoucher à la main, dépannage.

Le pack HD remplace à l'écran les décors des pièces (320×200) par des images haute définition, et, si
le pack les contient, Bud, les personnages, les objets et le curseur ([sprites HD](TEXTURES.md#i-personnages-et-objets-hd-sprites)).
La barre d'actions (verbes et fond) passe aussi en HD ; les textes restent ceux du jeu. Les images sont
créées **sur votre PC à partir de votre copie** : rien n'est téléchargé ni distribué.

> ⚠️ **Pour le moment : décors HD oui, sprites HD non.** Les décors HD rendent bien, mais les
> personnages et objets HD (sprites) sont encore bogués : images coupées, certains personnages
> n'apparaissent pas. Il est conseillé de jouer avec un pack HD **en décochant « Personnages et
> objets »** (dans le launcher, ou en jeu avec F12).

<p align="center"><img src="images/launcher-fr-carte-mods.jpg" alt="Carte Mods et décors HD" width="900"></p>

### Avec Upscayl (le plus simple)

1. Installez [Upscayl](https://upscayl.org) ([pas à pas](TEXTURES.md#1-installer-upscayl)). Tant
   qu'il manque, le launcher affiche un encadré jaune « Upscayl n'est pas installé ».
2. Dans le launcher, carte **Mods et décors HD**, section « Créer un pack HD avec Upscayl » :
   choisissez un modèle, laissez **Décors**, **Cinématiques** et **Barre d'actions** cochés, puis **Créer le pack**.
   Les 148 images (122 décors, 24 images de cinématique, la barre d'actions) sont agrandies ×4 en
   quelques minutes. **Personnages et objets** (expérimental, décoché par défaut) ajoute plusieurs
   milliers d'images et prend nettement plus longtemps. Le tout va dans `mods\hd_upscayl` (ou
   `mods\hd_upscayl_<modèle>`), avec **un seul modèle pour tout le pack**. Décochez **Même modèle pour
   tout** pour choisir un modèle par partie (pack composé, dans `mods\hd_perso`). Le bouton **Arrêter**
   (à côté, ou dans la barre du bas) interrompt la création ; **Réparer** reprend ensuite les images vides.
   Pour un pack de décors déjà fait : bouton **+ sprites HD** sur sa ligne. Les 24 images fixes des
   cinématiques (pyramide, cartes, journaux…) sont faites avec les décors.
   **Fermez les jeux et applications 3D pendant la création** : Upscayl sollicite fortement la carte
   graphique. Si des images manquent après un plantage, bouton **Réparer** sur la ligne du pack.
3. Vérifiez que **Activer les mods**, **Pack HD** et **Décors** sont cochés (pour le moment,
   décochez **Personnages et objets** : voir l'encadré ci-dessus), puis jouez. Chaque case se coupe à part, aussi en jeu avec F12.

**Un pack par version du jeu** : les images ne sont pas les mêmes d'une version à l'autre (textes
dessinés dans les décors, journaux, cartes, barre d'actions : de 28 images en anglais à près de 80 en
allemand et en polonais). Un pack ne sert donc qu'à la version dont il vient : le launcher le grise
avec un autre jeu (« autre version du jeu »), et crée les packs des autres versions dans leur propre
dossier (`hd_upscayl_en`…).

Les modèles donnent des rendus différents ; vous pouvez en créer plusieurs et basculer avec les
cases de chaque mod :

| Modèle | Rendu |
|---|---|
| `digital-art-4x` (défaut) | aplats propres, contours nets : adapté au style cartoon du jeu |
| `high-fidelity-4x` | proche de l'original, garde la trame de pixels |
| `remacri-4x` | net et détaillé, plutôt pensé pour les photos |
| `ultrasharp-4x` | très net, peut accentuer les défauts |
| `ultramix-balanced-4x` | compromis plus doux |
| `upscayl-lite-4x`, `upscayl-standard-4x` | polyvalents ; « lite » est plus rapide |

En ligne de commande : `python tools\hd_export.py C:\Jeux\TUCKER mods\hd_upscayl\hd --upscayl [MODELE]`.

### Avec l'outil de votre choix

1. Launcher : **Exporter les images d'origine** (une fenêtre résume ce qui va se passer ; **Arrêter**
   interrompt l'export). Les décors (PNG 320×200) arrivent dans
   `mods\_decors_originaux` (le `_` fait que le jeu ignore ce dossier), puis les personnages et objets
   dans ses sous-dossiers `SHEETS` et `SPRITES` (2 à 3 minutes). Le dossier s'ouvre à la fin.
2. Agrandissez-les avec ce que vous voulez : Upscayl, chaiNNer, waifu2x, Topaz, retouche à la main…
3. Launcher : tapez un nom, puis **Nouveau mod**. Le dossier `mods\<nom>\hd\` est créé et s'ouvre.
4. Déposez-y les images agrandies, **sous le même nom et dans le même sous-dossier** (`LOC01.png`,
   `SHEETS\BUD_1.png`, `SPRITES\A01_04.png`), puis **Actualiser**.

Règles pour les images :

- même cadrage que l'original : l'image 320×200 entière, partie basse comprise ;
- taille libre au ratio 16:10 : 1280×800 (×4) est un bon choix, 2560×1600 fonctionne aussi ;
- les morceaux d'une même pièce (`LOC03A`, `LOC03B`…) ont tous la même taille ;
- PNG RVB ou RVBA (l'alpha est ignoré), non entrelacé ;
- un pack incomplet fonctionne : un décor sans PNG reste en 320×200.

Pas à pas, retouche et dépannage : [TEXTURES.md](TEXTURES.md). Détails techniques : [MODS.md](MODS.md).

## 10. Mods

Un mod est un dossier dans `mods\` à la racine du projet :

```
mods\
  mon_mod\
    mod.ini        nom, auteur, description (affichés par le launcher)
    hd\            décors HD (LOC01.png…), sprites HD (SHEETS\, SPRITES\)
    files\         fichiers du jeu remplacés (même nom et même chemin que sur le CD)
```

- Les mods s'appliquent par ordre alphabétique ; pour un même fichier, le dernier l'emporte.
  Préfixez par `10_`, `20_` pour fixer l'ordre.
- Un dossier qui commence par `_` ou `.` est ignoré.
- Dans le launcher, chaque mod a sa case ; **Activer les mods** les coupe tous. Les changements de
  mods prennent effet au lancement suivant ; le pack HD se règle aussi en jeu avec F12, et F10 l'active ou le coupe.

`mod.ini` :

```ini
[mod]
name=Mon mod
author=Moi
description=Ce que fait le mod
```

Format complet : [MODS.md](MODS.md).

## 11. Sauvegardes

Les parties sont dans le dossier `saves\` du projet (`SAVEGM.01`, `SAVEGM.02`… et `NOFILES.DTA`).
La carte **Sauvegardes** du launcher les liste avec une miniature du lieu et la date :

<p align="center"><img src="images/launcher-fr-carte-sauvegardes.jpg" alt="Carte Sauvegardes" width="900"></p>

Elle permet aussi de :

- **supprimer** une partie : une copie est gardée, et les parties suivantes sont renumérotées comme
  le jeu les attend ;
- créer une **copie de sécurité** de toutes les parties (`saves\backups\`) ;
- **restaurer** une copie : les sauvegardes du moment sont elles-mêmes copiées avant ;
- **ouvrir le dossier** ;
- **jouer** une partie : le bouton jaune lance le jeu directement sur cette sauvegarde.

**Sauvegarde automatique** : le jeu sauvegarde aussi tout seul en quittant chaque lieu, dans
`SAVEGM.99`, à part de vos parties (il ne les remplace jamais). Elle apparaît en haut de la carte,
encadrée de jaune, avec son bouton **Jouer**. **Reprendre ma partie** la choisit quand elle est plus
récente que votre dernière partie. Une case de la carte (ou F12, onglet Jeu) la désactive.
L'emplacement `SAVEGM.98` sert au bouton **Rejouer** des rapports de bug.

**Parties du menu F12** : en jeu, F12, onglet Jeu, **Sauvegarder la partie** crée une nouvelle
partie à chaque appui, sans limite et sans rien écraser, avec l'image du jeu au moment de la
sauvegarde. La carte **Parties du menu F12** du launcher les liste (les plus récentes d'abord) avec
cette image, le lieu et la date : **Jouer** lance le jeu dessus, **Supprimer** met le fichier à la
corbeille après confirmation. Elles sont rangées dans `%APPDATA%\DoubleTroubleRecomp\parties` (`parties\en`… pour les autres versions du jeu), à
part des sauvegardes du jeu d'origine ; pour en charger une, le launcher (comme le menu F12) passe
par l'emplacement réservé `SAVEGM.97`.

**Une version du jeu, ses sauvegardes** : chaque version a son dossier, pour qu'aucune n'écrase les
parties d'une autre : `saves\` pour la française, `saves_en\`, `saves_de\`, `saves_es\`, `saves_pl\`
pour les autres. Le launcher montre celles du jeu choisi. Celles des autres versions sont dans la
section repliée **Sauvegardes des autres versions** : **Jouer** lance le jeu dessus sans la copier,
**Copier ici** l'ajoute à vos parties sous un nouveau numéro (rien n'est écrasé). Une sauvegarde d'une
autre version se charge, le jeu peut seulement afficher d'abord le titre du chapitre.

Le chargement au démarrage (ce bouton et **Reprendre ma partie**) demande un moteur qui connaît
l'option `--charger` : si le jeu compilé est plus ancien, le launcher le signale, et il suffit de le
recompiler après la mise à jour du projet.

Ces actions sont bloquées pendant que le jeu tourne. Pour garder vos parties, sauvegardez le
dossier `saves\`.

## 12. Comment ça marche

```
TUCKER.EXE / INTRO.EXE  (votre copie, format LE pour DOS/4GW)
        │  tools/recomp.py : désassemblage (Capstone), une fonction C par fonction x86
        ▼
build/gen_*/*.c  +  runtime/ (processeur, FPU, DOS, VGA, son, menu, mods, pack HD)
        │  MSVC
        ▼
build/tucker.exe  ── SDL2 (fenêtre, clavier, souris, son) + OpenGL (filtres, décors HD)
```

- **Recompilation statique** : chaque instruction x86 devient du C qui agit sur un processeur
  émulé (registres, pile, indicateurs). Le comportement d'origine est conservé, à la vitesse d'un
  programme natif.
- **Runtime** : il remplace ce que le jeu attendait de DOS et du PC de 1996 : mémoire DOS/4GW,
  fichiers, minuterie, carte VGA, carte son (pilote AIL émulé).
- **Remplacements** : certaines fonctions du jeu sont réécrites à la main en C
  (`runtime/overrides.c`). C'est par là que passent le son moderne, l'affichage, les mods et le
  pack HD.
- **Légal** : le dépôt ne contient ni fichier du jeu ni code généré à partir de ses exécutables.
  Tout cela est produit sur votre PC, dans `build\` et `mods\`, exclus du dépôt.

Feuille de route : [ROADMAP.md](ROADMAP.md).

## 13. Dépannage

| Problème | Solution |
|---|---|
| **« Jeu introuvable »** | Le dossier choisi doit contenir `TUCKER.EXE` et `INTRO.EXE`, ou un sous-dossier `TUCKER` qui les contient. |
| **Python « absent de PATH »**, ou `python` ouvre le Microsoft Store | Réinstallez Python depuis python.org en cochant « Add python.exe to PATH ». Ou désactivez les alias dans *Paramètres → Applications → Paramètres d'applications avancés → Alias d'exécution d'application* (python.exe, python3.exe). Rouvrez le launcher. |
| **MSVC introuvable** | Installez les Build Tools 2022 avec « Développement Desktop en C++ ». Si vous l'avez ajouté après coup, relancez l'installateur Visual Studio → **Modifier**. |
| **`cargo build` : `link.exe` introuvable** | Même cause : Build Tools manquants. |
| **`cargo` introuvable** | Rust n'est pas installé, ou le terminal a été ouvert avant l'installation : rouvrez-le. |
| **Échec du téléchargement de SDL2** | Téléchargez `SDL2-devel-2.32.10-VC.zip` à la main et décompressez-le dans `third_party\` (il faut `third_party\SDL2-2.32.10\include\SDL.h`), puis **Vérifier**. |
| **La compilation échoue** | Ouvrez le **Journal**, puis **Copier**, et joignez le texte à votre signalement. **Générer et compiler** repart de zéro. |
| **Pas de son** | Cochez **Son** dans le launcher (option `--son`) et vérifiez les volumes (F12). |
| **Écran noir ou le jeu ne s'ouvre pas** | Mettez à jour le pilote graphique (OpenGL 3.3 requis). Cochez **Journal détaillé** et relancez : le journal du launcher montre la cause. |
| **« jeu terminé, code 0 »** | C'est une sortie normale (vous avez quitté le jeu). |
| **Pas de décors HD** | Vérifiez **Activer les mods**, **Pack HD**, **Décors** et la case du mod ; le filtre **CRT** affiche toujours les décors d'origine. |
| **Image trop petite / trop grande** | Résolution de la fenêtre dans le launcher ou F12, ou plein écran (F11). |
| **Réglages bizarres** | Supprimez `%APPDATA%\DoubleTroubleRecomp\settings.ini` : le jeu repart des valeurs par défaut. |

Pour signaler un problème : en jeu, **F12 → Signaler un bug**. Choisissez le type de bug, ajoutez un
commentaire si vous voulez, puis **Écrire le rapport**. Le jeu crée un dossier avec une capture, la
partie à cet instant et vos réglages (rien n'est envoyé). S'il plante, il écrit un rapport tout seul
(case **Rapport automatique si le jeu plante**).

Dans le launcher, la carte **Rapports de bug** (sous Sauvegardes) liste les derniers rapports :

<p align="center"><img src="images/launcher-fr-carte-rapports.jpg" alt="Carte Rapports de bug" width="720"></p>

- **Rejouer** relance le jeu sur la partie du rapport, au moment du bug ;
- **Signaler** ouvre le formulaire de bug du projet sur GitHub, déjà rempli avec le rapport (type,
  commentaire, lieu, version), et montre son zip dans l'Explorateur : glissez le zip dans le
  formulaire, relisez, ajoutez votre version de Windows et votre carte graphique, puis publiez ;
- **Zip** prépare un zip à joindre à votre message ;
- **Ouvrir** montre le dossier ;
- **Supprimer** met le rapport à la corbeille.

Rien n'est envoyé tout seul : publier le ticket demande un compte GitHub (gratuit), ce qui évite les
envois en masse. Sans le launcher, ouvrez
[un nouveau ticket](https://github.com/Linkatplug/DoubleTroubleRecomp/issues/new?template=bug.yml),
remplissez le formulaire et glissez-y le zip du rapport (clic droit sur son dossier → *Compresser*).
Le détail du contenu est dans [SETTINGS.md](SETTINGS.md#rapports-de-bug).

## 14. Mettre à jour, désinstaller

**Mettre à jour** : le launcher regarde au démarrage s'il y a du nouveau sur la branche `main` du
dépôt (carte **Mises à jour**, case **Vérifier au démarrage**). Il dit ce qui a changé, le launcher,
le moteur du jeu, ou seulement la documentation : l'un peut changer sans l'autre.

1. **Mettre à jour** récupère les nouveautés (`git pull`) ;
2. si le launcher a changé : **Recompiler le launcher** (une à deux minutes), puis **Redémarrer le
   launcher** ;
3. si le moteur du jeu a changé : **Recompiler le jeu**.

Il faut que le projet ait été récupéré avec `git clone` (section 3) et qu'aucun fichier n'ait été
modifié à la main. Sinon, à la main :

```powershell
git pull
cd launcher
cargo build --release
```

Puis, dans le launcher : **Configurer → Générer et compiler**.

**Désinstaller** : supprimez le dossier du projet (pensez à garder `saves\` et `mods\` si vous y
tenez) et le dossier `%APPDATA%\DoubleTroubleRecomp`. Les outils (Build Tools, Python, Rust,
Upscayl) se désinstallent depuis *Paramètres → Applications*.
