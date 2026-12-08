<p align="center"><img src="images/titre-guide.png" alt="Guide complet : installer, compiler, jouer en 4K"></p>

# Guide complet : installer et jouer

🇫🇷 **Français** · 🇺🇸 [English](GUIDE.en.md) · 🇩🇪 [Deutsch](GUIDE.de.md) · 🇪🇸 [Español](GUIDE.es.md) · 🇵🇱 [Polski](GUIDE.pl.md)

Ce guide va du téléchargement jusqu'au jeu en plein écran, avec les filtres, le pack HD et les mods, sous
Windows, sous Linux, sur le Steam Deck et sur un Raspberry Pi. **Il n'y a rien à installer** : le
compilateur, le traducteur et SDL2 sont fournis avec le jeu. Comptez quelques minutes.

## ⚡ En bref

| Étape | Windows | Linux, Steam Deck, Raspberry Pi |
|:---:|---|---|
| **1** | Télécharger `DoubleTroubleRecomp-<version>.zip` et le décompresser | Télécharger l'AppImage (`x86_64` ou `aarch64`) et la rendre exécutable |
| **2** | Ouvrir `DoubleTroubleLauncher.exe`, choisir le dossier du jeu | Ouvrir l'AppImage : le launcher s'ouvre, choisir le dossier du jeu |
| **3** | **Générer et compiler** (environ 1 min la première fois), puis **JOUER** | **Générer et compiler** (environ 1 min la première fois), puis **JOUER** |

Détails : [section 3](#3-récupérer-le-projet) pour choisir le fichier, [section 4](#4-windows--le-launcher)
pour Windows, [section 6](#6-linux-pc) pour Linux.

- [1. Ce qu'il faut](#1-ce-quil-faut)
- [2. Préparer le jeu original](#2-préparer-le-jeu-original)
- [3. Récupérer le projet](#3-récupérer-le-projet)
- [4. Windows : le launcher](#4-windows--le-launcher)
- [5. Windows sans launcher](#5-windows-sans-launcher)
- [6. Linux (PC)](#6-linux-pc)
- [7. Steam Deck](#7-steam-deck)
- [8. Linux ARM : Raspberry Pi, ClockworkPi](#8-linux-arm--raspberry-pi-clockworkpi)
- [9. En jeu : clavier et manette](#9-en-jeu--clavier-et-manette)
- [10. Une belle image sur grand écran](#10-une-belle-image-sur-grand-écran)
- [11. Pack HD des décors](#11-pack-hd-des-décors)
- [12. Mods](#12-mods)
- [13. Sauvegardes](#13-sauvegardes)
- [14. Compiler depuis les sources](#14-compiler-depuis-les-sources)
- [15. Comment ça marche](#15-comment-ça-marche)
- [16. Dépannage](#16-dépannage)
- [17. Mettre à jour, désinstaller](#17-mettre-à-jour-désinstaller)

---

## 1. Ce qu'il faut

| | |
|---|---|
| **Le jeu original** | *Bud Tucker in Double Trouble* (Merit Studios, 1996) : le CD, son image `.iso`, ou une copie de ses fichiers, **version française** de préférence (voir [§ 2](#2-préparer-le-jeu-original)). Le projet ne fournit **aucun** fichier du jeu. |
| **Système** | **64 bits** : Windows 10 ou 11 ; Linux PC (`x86_64`), Steam Deck compris ; Linux ARM (`aarch64`), par exemple Raspberry Pi OS 64 bits. Pas de système 32 bits. |
| **Carte graphique** | OpenGL 3.3 (toute carte ou puce graphique de moins de dix ans), ou OpenGL ES 3.0 (Raspberry Pi et autres puces ARM). |
| **Linux** | SDL2 (2.0.14 ou plus récente) et OpenGL, déjà présents sur presque tous les bureaux. S'ils manquent, l'AppImage propose de les installer. |
| **Disque** | Environ 300 Mo pour le projet décompressé (dont le compilateur), 100 Mo de plus après la première compilation, et environ 350 Mo par pack HD. |

Le jeu n'est pas émulé : son code est traduit en C puis compilé sur votre machine. C'est pour cela que le
projet livre un compilateur (zig). La traduction se fait **à partir de votre copie** : rien du jeu ne
transite par Internet.

## 2. Préparer le jeu original

> 💿 **Version compatible pour le moment : la version française du CD, en image ISO**, celle de [cette fiche Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (partie « version ISO », tout y est expliqué). Repère : `TUCKER\TUCKER.EXE` fait **284 677 octets**. Les versions anglaise, allemande, espagnole et polonaise sont reconnues et se compilent, mais sont encore en test (l'espagnole n'a pas de voix : ses répliques restent affichées le temps de les lire) ([détails](TECHNIQUE.md#7-les-versions-du-jeu)). Les versions anglaise (US), allemande, espagnole et polonaise se trouvent sur [cette fiche MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Une archive (`.zip`, `.rar`, `.7z`) ne fonctionne pas telle quelle : décompressez-la d'abord** (clic droit → *Extraire tout*, ou 7-Zip).

Le projet a besoin du **dossier `TUCKER`**, celui qui contient **`TUCKER.EXE`** et **`INTRO.EXE`**, avec
les autres fichiers du CD (images, sons, vidéos). On peut aussi donner le dossier qui le contient.

1. **Une copie sur le disque (recommandé, et le plus simple partout)** : décompressez l'image `.iso`
   (clic droit → *Extraire*, 7-Zip, Ark sous Linux) ou copiez le dossier `TUCKER` du CD, par exemple dans
   `C:\Jeux\TUCKER`. Vous n'aurez plus besoin du CD ni de l'image pour jouer.
2. **Le CD dans le lecteur** (Windows) : choisissez le lecteur, par exemple `D:\`. Le launcher trouve
   tout seul le sous-dossier `TUCKER`. Le CD doit rester dans le lecteur pendant la partie.
3. **Une image `.iso`** :
   - avec le launcher Windows, choisissez-la directement : il la monte tout seul à chaque lancement ;
   - sous Linux, montez-la (double-clic dans le gestionnaire de fichiers), puis choisissez son dossier
     `TUCKER`. Le jeu lit ses fichiers à chaque partie : l'image devra être **montée à nouveau avant
     chaque lancement**. Mieux vaut la décompresser (point 1).
4. **Versions anglaise, allemande, espagnole** : elles viennent d'un installateur. Décompressez l'archive,
   puis choisissez le dossier `TUCKER` installé.

*Avancé (launcher Windows)* : si vous avez aussi le dossier `C:\TUCKER` créé par l'installation DOS
d'origine, vous pouvez l'indiquer (« Avancé : dossier d'installation »). C'est facultatif.

## 3. Récupérer le projet

Tout se trouve sur la page des
[versions publiées](https://github.com/Linkatplug/DoubleTroubleRecomp/releases). Prenez le fichier de
votre machine :

| Machine | Fichier |
|---|---|
| Windows 64 bits | **`DoubleTroubleRecomp-<version>.zip`** |
| Linux PC 64 bits, Steam Deck | **`DoubleTroubleRecomp-<version>-x86_64.AppImage`** (ou `…-Linux-x64.tar.xz`, en dossier) |
| Linux ARM 64 bits : Raspberry Pi, ClockworkPi | **`DoubleTroubleRecomp-<version>-aarch64.AppImage`** (ou `…-Linux-arm64.tar.xz`, en dossier) |

Sous Linux, `uname -m` dit laquelle prendre : `x86_64` ou `aarch64`.

Ce guide décrit la **version `v0.2.0`** et les suivantes. Les versions « pré-version » (`…-test…`) servent à
essayer les nouveautés avant leur sortie : leur page dit ce qui a été essayé et ce qui ne l'est pas encore.

> 📜 **Ancienne version `v0.1.0`** : elle ne fonctionnait que sous Windows et demandait d'installer les
> **Visual Studio Build Tools 2022**, **Python 3.12** et le module `capstone`. Depuis la `v0.2.0`, plus
> rien de tout cela : prenez la dernière version.

**Windows** : décompressez le zip **ailleurs que dans OneDrive** (par exemple `C:\Jeux`) : la
compilation dans un dossier synchronisé est lente. Gardez tout le contenu de l'archive : le compilateur
(`third_party\zig`), le traducteur (`bin\`) et SDL2 en font partie.

**Linux** : l'AppImage est un fichier unique, à garder où vous voulez (par exemple `~/Jeux`). L'archive
`.tar.xz` contient la même chose en dossier.

**Développeurs** : le code source se récupère avec Git, voir [section 14](#14-compiler-depuis-les-sources).
Un projet récupéré par `git clone` peut aussi se mettre à jour depuis le launcher
([section 17](#17-mettre-à-jour-désinstaller)).

## 4. Windows : le launcher

Double-cliquez sur **`DoubleTroubleLauncher.exe`**, à la racine du dossier décompressé. Windows peut
afficher « Windows a protégé votre ordinateur » : le fichier n'est pas signé. Cliquez sur **Informations
complémentaires**, puis **Exécuter quand même**.

Le même launcher existe **sous Linux** : l'AppImage l'ouvre ([section 6](#6-linux-pc)). Tout ce qui suit
vaut pour les deux systèmes ; les différences sont dites en passant.

La **version du launcher** s'affiche dans sa barre de titre (`launcher v0.2.0`), et celle du jeu compilé à
côté de « Jeu compilé ». Le jeu affiche aussi la sienne dans le titre de sa fenêtre.

Le launcher parle 5 langues : français, anglais, allemand, espagnol et polonais. La langue se
choisit en haut à droite, dans le menu **Language** (avec drapeau). La musique du launcher suit la langue :
chaque langue a sa version de la chanson-titre.

### Première configuration

Au premier lancement, la configuration s'ouvre en trois étapes. À gauche, les étapes ; à droite,
le jeu, qui ne peut pas encore être lancé :

<p align="center"><img src="images/launcher-fr-1-premier-lancement.jpg" alt="Premier lancement : le jeu n'est pas encore trouvé" width="900"></p>

1. **Jeu original** : **Dossier…** (copie ou lecteur CD) ou **Image ISO…**. Le point vert « Jeu
   trouvé » confirme que `TUCKER.EXE` et `INTRO.EXE` sont là.
2. **Prérequis** : **zig**, le **traducteur** et **SDL2** sont vérifiés (sous Linux, aussi **OpenGL**). Ils
   sont fournis dans le zip et l'AppImage : les points sont verts tout de suite. Sous Windows, un point
   rouge veut dire que l'archive n'a pas été décompressée en entier : recommencez avec tout son contenu.
   Sous Linux, si SDL2 ou OpenGL manquent au système, le launcher affiche la commande d'installation, et
   le bouton **Installer…** la lance après votre mot de passe.
   - *Facultatif : compiler avec MSVC (build.bat)* : pour les développeurs qui ont installé les Build
     Tools, Python et capstone. Le résultat est le même ; laissez la case décochée.
3. **Compilation** :
   - **Version du jeu** : la langue de votre CD, reconnue toute seule d'après `TUCKER.EXE` et
     `INTRO.EXE` (française, anglaise, allemande, espagnole ou polonaise). Chaque version se compile
     dans son propre dossier : `build\` pour la française, `build_en\`, `build_de\`… pour les
     autres, et **JOUER** lance celle du jeu choisi. Un `TUCKER.EXE` inconnu est signalé en rouge.
   - **Générer et compiler** : le launcher traduit `TUCKER.EXE` et `INTRO.EXE` en C
     (environ 1 500 fonctions), puis compile. **Environ une minute la première fois** (le compilateur
     prépare sa bibliothèque C une fois pour toutes), puis 10 à 20 secondes, par exemple pour une autre
     version du jeu. Le **Journal** affiche l'avancement. À la fin : « Jeu compilé ».

**Recompiler seulement** sert après une mise à jour du projet qui ne touche que le runtime : il ne
régénère pas le C.

Tout est en vert quand les trois étapes sont faites :

<p align="center"><img src="images/launcher-fr-2-configuration.jpg" alt="Configuration terminée : jeu trouvé, prérequis présents, jeu compilé" width="900"></p>

> Les captures viennent d'une version précédente du launcher : la carte **Prérequis** y montre Python,
> capstone et MSVC, remplacés aujourd'hui par zig, le traducteur et SDL2.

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

- **Sauvegardes** : voir [section 13](#13-sauvegardes).
- **Mods et décors HD** : voir [sections 11](#11-pack-hd-des-décors) et [12](#12-mods).
- **Mises à jour** : version du projet, et lien vers les versions publiées ([section 17](#17-mettre-à-jour-désinstaller)).

Le launcher enregistre ses propres choix (langue, dossier du jeu, options, taille de sa fenêtre)
dans `%APPDATA%\DoubleTroubleRecomp\launcher.ini` (sous Linux : `~/.config/DoubleTroubleRecomp/launcher.ini`).
Sous Linux, il n'a pas de musique pour le moment.

## 5. Windows sans launcher

Le zip contient aussi **`DoubleTroubleRecomp.bat`**, un lanceur sans interface :

1. double-cliquez dessus ;
2. la première fois, il demande le dossier `TUCKER` (fenêtre de choix), le compile (environ 1 min), puis
   lance le jeu ;
3. les fois suivantes, il lance le jeu directement, avec le même dossier.

Il recompile tout seul quand la version du projet change. On peut aussi lui donner le dossier :
`DoubleTroubleRecomp.bat C:\Jeux\TUCKER`, et `--recompiler` force une nouvelle compilation. Ses messages
suivent la langue de Windows (français, anglais, allemand, espagnol, polonais ; anglais sinon) ;
`--langue en` (ou `fr`, `de`, `es`, `pl`) la force et la retient, `--langue auto` revient à celle de Windows. Les
sauvegardes sont les mêmes qu'avec le launcher (`saves\`, ou `saves_en\`… pour les autres versions). Le
journal de compilation est dans `build\compilation_<version>.log`.

Les réglages se font alors en jeu, avec **F12** ([section 9](#9-en-jeu--clavier-et-manette)).

## 6. Linux (PC)

**Avec l'AppImage** (`…-x86_64.AppImage`) :

1. Rendez-la exécutable : clic droit → *Propriétés* → *Permissions* → « Autoriser l'exécution » (ou « Est
   exécutable »), ou dans un terminal `chmod +x DoubleTroubleRecomp-*.AppImage`.
2. Ouvrez-la (double-clic). **Le launcher s'ouvre** : c'est le même que sous Windows
   ([section 4](#4-windows--le-launcher)). Choisissez le dossier `TUCKER` (**Dossier…**, ou tapez son chemin
   dans la case), puis **Générer et compiler** (environ 1 min la première fois) et **JOUER**.

**Sans le launcher** (mode direct) : `--sans-launcher` (voir le tableau plus bas). L'AppImage demande alors
le dossier `TUCKER` par une fenêtre, compile (barre de progression), puis lance le jeu ; les fois suivantes,
elle le lance directement. C'est aussi ce qu'elle fait si le launcher ne peut pas s'ouvrir, ou dans un
terminal sans écran. Les sauvegardes, le jeu compilé et les mods sont **les mêmes** avec ou sans launcher.

Ce que fait l'AppImage avant tout :
- elle vérifie que le système est en 64 bits et que le fichier correspond à la machine (`x86_64` ou
  `aarch64`), sinon elle dit lequel prendre ;
- si **SDL2 ou OpenGL manquent**, elle propose de les installer, montre la commande (`apt`, `dnf`,
  `zypper` ou `pacman` selon la distribution) et demande votre accord, puis le mot de passe
  administrateur. Sans votre accord, rien n'est installé.

Options, depuis un terminal :

| Commande | Effet |
|---|---|
| `./DoubleTroubleRecomp-…-x86_64.AppImage --sans-launcher` | mode direct : demande le dossier, compile, lance le jeu |
| `… --cd /chemin/TUCKER` | mode direct, avec le dossier du jeu donné (utile sans zenity ni kdialog) |
| `… --recompiler` | mode direct, en forçant une nouvelle compilation |
| `… --langue en` | langue des messages de l'AppImage (`fr`, `en`, `de`, `es`, `pl`, ou `auto` : celle du système), retenue |
| autres options | passées au jeu (`--plein`, `--filtre xbr`, `-v`… voir [SETTINGS.md](SETTINGS.md)) |

Où sont les fichiers :

| Quoi | Où |
|---|---|
| jeu compilé, sauvegardes (`saves/`, `saves_en/`…), mods et packs HD (`mods/`), dossier du jeu retenu (`cd.txt`), journaux (`compilation.log`, `jeu.log`, `launcher.log`) | `~/.local/share/DoubleTroubleRecomp` |
| réglages (`settings.ini`, `launcher.ini`), parties du menu F12, rapports de bug | `~/.config/DoubleTroubleRecomp` |

**Avec l'archive** (`…-Linux-x64.tar.xz`, en dossier, sans AppImage) : `tar -xJf
DoubleTroubleRecomp-…-Linux-x64.tar.xz`, puis `./DoubleTroubleRecomp/DoubleTroubleRecomp.sh`. Il fait la
même chose que l'AppImage (launcher, mêmes options, mêmes dossiers).

## 7. Steam Deck

1. Passez en **mode Bureau** (bouton Steam → *Alimentation* → *Passer au bureau*).
2. Copiez sur le Deck l'AppImage **`x86_64`** et le dossier `TUCKER` du jeu (clé USB, carte SD, réseau).
3. Clic droit sur l'AppImage → *Propriétés* → *Permissions* → cochez **« Est exécutable »**.
4. Double-cliquez sur l'AppImage : le launcher s'ouvre. Choisissez le dossier `TUCKER`, puis **Générer et
   compiler** (environ 1 min) et **JOUER**. Le launcher se pilote au pavé tactile ou à l'écran tactile.
5. Pour le **mode Jeu** : clic droit sur l'AppImage → **« Ajouter à Steam »**. Le jeu apparaît dans la
   bibliothèque, collection « Non-Steam ». Ouvrez-le d'abord une fois en mode Bureau : c'est là qu'on
   choisit le dossier et que le jeu se compile.
6. En mode Jeu, le launcher ne se pilote pas à la manette : pour aller **directement au jeu**, ouvrez les
   propriétés du raccourci dans Steam et mettez `--sans-launcher` dans **Options de lancement**.

Sur le Deck, le jeu démarre **en plein écran (1280 × 800) avec le filtre « lissé »**, tant que vous ne
changez pas ces réglages (F12). Il se joue entièrement à la manette ([section 9](#9-en-jeu--clavier-et-manette)) ;
le pavé tactile droit reste une souris. Pour **nommer une sauvegarde**, **Steam + X** ouvre le clavier de
Steam : le jeu n'a pas de clavier à l'écran.

> 🧪 Le Steam Deck est pris en charge, mais **pas encore essayé sur un vrai Deck** : les réglages et la
> manette ont été vérifiés sur PC. Vos retours sont les bienvenus ([section 16](#16-dépannage)).

## 8. Linux ARM : Raspberry Pi, ClockworkPi

Comme sur un PC Linux ([section 6](#6-linux-pc)), avec l'AppImage **`aarch64`** (ou l'archive
`…-Linux-arm64.tar.xz`).

- **Système 64 bits obligatoire** : `uname -m` doit afficher `aarch64`. Sur Raspberry Pi, prenez
  Raspberry Pi OS **64 bits** (Bullseye ou plus récent). Sur un système 32 bits, l'AppImage le dit et
  conseille la version 64 bits.
- **Rendu** : le jeu passe tout seul en OpenGL ES 3.0 quand OpenGL 3.3 manque, ce qui est le cas des
  Raspberry Pi. Rien à régler.
- **Compilation** : environ une minute la première fois (51 s sur un Raspberry Pi Compute Module 5).
- **Filtres** : « Net », « Lissé » et « CRT » sont fluides ; **xBR** marche, mais un peu lentement sur un
  Pi.

- **Launcher** : l'AppImage l'ouvre comme sur un PC. S'il ne peut pas s'ouvrir, elle passe au mode direct
  (dossier, compilation, jeu).
- **Pack HD** : Upscayl n'existe pas pour ARM. Créez le pack sur un PC, puis copiez-le
  ([Textures HD, par machine](TEXTURES.md#2-selon-votre-machine)).

> 🧪 Le jeu est essayé sur un ClockworkPi (Raspberry Pi Compute Module 5, Raspberry Pi OS Bookworm). Le
> launcher ARM, le pack HD et les autres modèles (Pi 4, Pi 5) ne sont pas encore essayés.

## 9. En jeu : clavier et manette

| Touche | Effet |
|---|---|
| **F12** | menu des réglages, dans la langue de la version du jeu, en trois onglets : **Son** (volume général, musique, voix, bruitages), **Affichage** (plein écran, taille de la fenêtre, filtre, 4:3, bords flous en écran large, synchro, zones cliquables, pack HD : décors, personnages et objets, barre d'actions), **Jeu** (passer les dialogues au clic, vitesse de marche de Bud, sous-titres, sauvegarde automatique, **Sauvegarder la partie**, parties sauvegardées). En bas : **Reprendre**, **Signaler un bug**, **Quitter le jeu** |
| Dans le menu F12 | **Tab** / **Maj+Tab** ou **Page↑** / **Page↓** : onglet ; **flèches** : choisir et régler ; **Entrée** ou **Espace** : valider ; **Échap** : reprendre la partie |
| **Échap** | ferme le menu F12 (sinon, touche du jeu d'origine) |
| **F11** ou **Alt+Entrée** | plein écran / fenêtre |
| **F10** | pack HD activé / désactivé, avec un fondu (pour comparer avec l'image d'origine) ; une bulle confirme |
| **F2** | sous-titres affichés / cachés, dans les versions anglaise, allemande, espagnole et polonaise. La version française n'a pas de F2 : elle affiche toujours le texte des répliques, avec la voix. L'état au démarrage se règle dans F12, onglet Jeu, « Sous-titres (F2) » : *Auto* les affiche quand le jeu n'a pas de voix (version espagnole) |
| **Espace** (maintenu) | montre les zones cliquables du lieu : sorties en cyan, objets en vert, personnages en rose, le reste en jaune (désactivable : launcher ou F12) ; passe aussi la réplique en cours (**Échap** : toute la cinématique) |
| Souris | comme dans le jeu d'origine : verbes en bas, clic pour agir |

**Manette** (Xbox, PlayStation, Nintendo, Steam Deck, branchée à tout moment). Le jeu se joue entièrement
à la manette :

| Bouton (Xbox / Deck) | En jeu | Dans le menu F12 |
|---|---|---|
| Stick gauche | curseur, plus ou moins vite selon l'inclinaison | choisir, régler |
| Stick droit | curseur lent, pour viser | — |
| **A** | clic gauche (agir) | valider |
| **B** | clic droit (verbe suivant) | revenir |
| **Y** (maintenu) | **roulette des verbes** : viser un verbe avec le stick, relâcher Y pour le choisir (B annule) | — |
| **X** ou **LT** (maintenus) | comme Espace : zones cliquables, réplique passée | X : supprimer une partie |
| **LB** / **RB** | curseur sur les cases de l'inventaire et ses flèches | onglet précédent / suivant |
| **Start** (☰) | menu F12 | fermer le menu |
| **Select** (⧉) | Échap ; **maintenu : carte d'aide des boutons** | — |
| Croix haut | plein écran ou fenêtre (F11) | choisir, régler |
| Croix bas | sous-titres (F2, versions EN, DE, ES, PL) | choisir, régler |
| Croix droite | pack HD activé ou non (F10) | régler |

La carte d'aide s'affiche aussi 5 secondes au branchement de la première manette. Les noms des boutons
suivent la manette : Croix, Rond, Carré, Triangle, L1, R1, L2 sur PlayStation ; A, B, X, Y, L, R, ZL, +, − sur
Nintendo.

Le menu F12 enregistre ses changements en se fermant. Le jeu se sauvegarde et se charge par son
propre menu, comme en 1996.

## 10. Une belle image sur grand écran

Le jeu calcule toujours son image en 320×200, puis la carte graphique l'agrandit avec un filtre :

<p align="center"><img src="images/filtres-fr.jpg" alt="Comparaison des filtres Net, Lissé, xBR, CRT et du pack HD" width="900"></p>

| Filtre | Rendu | Conseil |
|---|---|---|
| **Net** (`nearest`) | pixels bruts | fidèle, très « pixel art » |
| **Lissé** (`smooth`) | pixels nets, bords adoucis | le meilleur compromis pour les puristes ; par défaut sur le Steam Deck |
| **xBR** | contours redessinés, aspect « dessin » | beau sur un écran 1440p ou 4K ; un peu lent sur un Raspberry Pi |
| **CRT** | écran cathodique simulé | nostalgie ; n'affiche pas le pack HD |

- **Format 4:3** : l'image d'origine était faite pour un écran 4:3 (pixels plus hauts que larges).
  Laissez-le activé pour des proportions justes ; désactivez-le pour des pixels carrés.
- **Plein écran** : se fait à la résolution du bureau, sans changer de mode vidéo. L'image est
  centrée avec des bandes noires sur les côtés (ou des bords flous, au choix).
- **Synchronisation verticale** : supprime les déchirures d'image si vous en voyez.
- Sur un écran 1080p, 1440p ou 4K, essayez **xBR** ou **Lissé**, avec le **pack HD** activé.

## 11. Pack HD des décors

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

> 🐍 **Créer un pack demande encore Python 3**, en plus d'Upscayl : sous Windows,
> [python.org](https://www.python.org/downloads/) (case « Add python.exe to PATH » cochée) ; sous Linux,
> `python3`, presque toujours déjà là. Sans Python, les boutons **Créer le pack** et **Exporter les images
> d'origine** sont grisés, avec une phrase qui l'explique. **Jouer avec un pack déjà fait ne demande pas
> Python.** Windows, Linux, Steam Deck, Raspberry Pi : comment faire sur chaque machine, dans
> [Textures HD, par machine](TEXTURES.md#2-selon-votre-machine).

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

**Sous Linux**, le dossier des mods est `~/.local/share/DoubleTroubleRecomp/mods/`. Un pack fait sur une
autre machine s'y copie tel quel (le dossier entier, par exemple `hd_upscayl`), s'il vient de la même version
du jeu.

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

## 12. Mods

Un mod est un dossier dans `mods\` à la racine du projet (sous Linux :
`~/.local/share/DoubleTroubleRecomp/mods/`) :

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

## 13. Sauvegardes

Les parties sont dans le dossier `saves\` du projet (`SAVEGM.01`, `SAVEGM.02`… et `NOFILES.DTA`) ;
sous Linux, dans `~/.local/share/DoubleTroubleRecomp/saves/`. La carte **Sauvegardes** du launcher les
liste avec une miniature du lieu et la date :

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
corbeille après confirmation. Elles sont rangées dans `%APPDATA%\DoubleTroubleRecomp\parties` (sous
Linux : `~/.config/DoubleTroubleRecomp/parties`), `parties\en`… pour les autres versions du jeu, à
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

## 14. Compiler depuis les sources

Pour les développeurs, ou pour suivre le projet au jour le jour. Récupérez le code avec Git :

```powershell
git clone https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp.git
cd DoubleTroubleRecomp
```

(Miroir : `https://github.com/Linkatplug/DoubleTroubleRecomp.git`. La branche `portable` contient la
compilation par zig, Linux et le Steam Deck, en attendant d'être fusionnée dans `main`.)

**Windows, avec zig (sans MSVC ni Python)** :

| Quoi | Où | Comment |
|---|---|---|
| zig 0.14.1 | `third_party\zig\zig.exe` | [ziglang.org/download](https://ziglang.org/download/), archive `zig-x86_64-windows-0.14.1.zip`, décompressée et renommée `zig` |
| SDL2 2.32.10 | `third_party\SDL2-2.32.10\` | archive [`SDL2-devel-2.32.10-VC.zip`](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10), décompressée dans `third_party\` |
| le traducteur `dtr-recomp` | `recomp\target\release\dtr-recomp.exe` | [Rust](https://rustup.rs/), puis `cargo build --release` dans `recomp\` |

```powershell
.\build_zig.bat C:\Jeux\TUCKER     # traduit puis compile
.\build_zig.bat nogen [VER]        # recompile sans retraduire (VER : fr par défaut, en, de, es, pl)
```

**Windows, avec MSVC** : Visual Studio Build Tools 2022 (« Développement Desktop en C++ »), Python 3.12
(case PATH cochée) avec `python -m pip install capstone`, et SDL2 comme ci-dessus. Mêmes arguments :
`.\build.bat C:\Jeux\TUCKER`, `.\build.bat nogen [VER]`. Les deux voies donnent les mêmes images, au
pixel près.

**Linux** :

```sh
sh build_zig.sh /chemin/TUCKER     # zig (third_party/zig-linux ou PATH), en-têtes SDL2, dtr-recomp
make gen CD=/chemin/TUCKER         # ou gcc, make, libsdl2-dev, Python et capstone
```

**Résultat** : `build\tucker.exe` (`build/tucker` sous Linux) pour la version française, `build_en\`,
`build_de\`… pour les autres, et `tucker_headless`, sans affichage, pour les essais. Pour jouer :

```powershell
.\build\tucker.exe --cd C:\Jeux\TUCKER --son
```

| Option | Effet |
|---|---|
| `--cd DOSSIER` | fichiers du CD (ou de sa copie) |
| `--hd DOSSIER` | dossier d'installation DOS `TUCKER` (sinon, reprenez le dossier du CD) |
| `--root DOSSIER` | racine du « C: » vu par le jeu (le dossier parent de `--hd`) |
| `--saves DOSSIER` | dossier des sauvegardes (défaut : `saves`) |
| `--son` | active le son |
| `--sans-intro` / `--intro` | saute l'intro / ne joue que l'intro |
| `--charger N` | démarre directement sur la sauvegarde `SAVEGM.N`, sans l'intro |
| `--plein`, `--fenetre` | plein écran, fenêtre |
| `--resolution LxH` | fenêtre de L × H pixels (par exemple `--resolution 1920x1080`) ; `--echelle N` : ancien réglage ×N |
| `--filtre nearest\|smooth\|xbr\|crt` | filtre d'image |
| `--sans-mods`, `--sans-hd` | sans mods, sans pack HD |
| `-v` | journal détaillé |

Les options d'affichage ne valent que pour la session ; les réglages durables sont dans
`settings.ini` (liste complète dans [SETTINGS.md](SETTINGS.md)).

**Le launcher** se compile avec Rust : `cargo build --release` dans `launcher\`, puis
`launcher\target\release\DoubleTroubleLauncher.exe` (sous Linux, `launcher/target/release/DoubleTroubleLauncher`).
Il trouve tout seul zig, le traducteur et SDL2 dans le projet, et MSVC s'il est installé. Sous Linux, pour un
launcher qui tourne aussi sur des systèmes plus anciens (glibc 2.28), liez-le avec zig :
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=$PWD/../tools/zig_linker.sh cargo build --release`.

## 15. Comment ça marche

```
TUCKER.EXE / INTRO.EXE  (votre copie, format LE pour DOS/4GW)
        │  dtr-recomp (Rust) : désassemblage (Capstone), une fonction C par fonction x86
        ▼
build/gen_*/*.c  +  runtime/ (processeur, FPU, DOS, VGA, son, menu, mods, pack HD)
        │  zig (fourni), ou MSVC, gcc
        ▼
build/tucker.exe  ── SDL2 (fenêtre, clavier, souris, manette, son) + OpenGL ou OpenGL ES (filtres, décors HD)
```

- **Recompilation statique** : chaque instruction x86 devient du C qui agit sur un processeur
  émulé (registres, pile, indicateurs). Le comportement d'origine est conservé, à la vitesse d'un
  programme natif.
- **Runtime** : il remplace ce que le jeu attendait de DOS et du PC de 1996 : mémoire DOS/4GW,
  fichiers, minuterie, carte VGA, carte son (pilote AIL émulé).
- **Remplacements** : certaines fonctions du jeu sont réécrites à la main en C
  (`runtime/overrides.c`). C'est par là que passent le son moderne, l'affichage, la manette, les mods et
  le pack HD.
- **Légal** : le dépôt et les fichiers publiés ne contiennent ni fichier du jeu ni code généré à partir
  de ses exécutables. Tout cela est produit sur votre machine, dans `build\` et `mods\`.

Feuille de route : [ROADMAP.md](ROADMAP.md).

## 16. Dépannage

| Problème | Solution |
|---|---|
| **« Jeu introuvable »** | Le dossier choisi doit contenir `TUCKER.EXE` et `INTRO.EXE`, ou un sous-dossier `TUCKER` qui les contient. Une archive `.zip`, `.rar` ou `.7z` se décompresse d'abord. |
| **« Windows a protégé votre ordinateur »** | Le launcher n'est pas signé : **Informations complémentaires**, puis **Exécuter quand même**. |
| **Prérequis en rouge (zig, traducteur ou SDL2)** | L'archive n'a pas été décompressée en entier, ou un antivirus a retiré un fichier. Décompressez de nouveau tout le zip, ailleurs que dans OneDrive. |
| **La compilation échoue** | Ouvrez le **Journal**, puis **Copier**, et joignez le texte à votre signalement (sans launcher : `build\compilation_<version>.log` ; sous Linux : `~/.local/share/DoubleTroubleRecomp/compilation.log`). **Générer et compiler** repart de zéro. |
| **La première compilation est longue** | C'est normal : environ une minute, une seule fois. Les suivantes prennent quelques secondes. |
| **Linux : l'AppImage ne s'ouvre pas** | Rendez-la exécutable ([section 6](#6-linux-pc)). « Erreur de format pour exec » : ce n'est pas le bon fichier pour la machine (`x86_64` ou `aarch64`, voir `uname -m`). |
| **Linux : aucune fenêtre pour choisir le dossier** | Ni zenity ni kdialog ne sont installés : tapez le chemin du dossier dans la case du launcher, ou lancez l'AppImage dans un terminal avec `--cd /chemin/TUCKER`. |
| **Linux : le launcher ne s'ouvre pas** | L'AppImage passe alors au mode direct et lance le jeu. La cause est dans `~/.local/share/DoubleTroubleRecomp/launcher.log`. `--sans-launcher` évite d'essayer. |
| **Messages de l'AppImage ou du `.bat` dans une autre langue** | Ils suivent la langue du système. `--langue fr` (ou `en`, `de`, `es`, `pl`) la change et la retient. |
| **Linux : SDL2 ou OpenGL manquent** | Acceptez l'installation proposée par l'AppImage, ou lancez vous-même la commande qu'elle affiche. |
| **« Ni OpenGL 3.3 ni OpenGL ES 3.0 »** | La carte graphique ou son pilote est trop ancien. Mettez à jour le pilote ; sous Linux, installez les pilotes Mesa de votre distribution. |
| **Pas de son** | Cochez **Son** dans le launcher (option `--son`) et vérifiez les volumes (F12). |
| **Écran noir ou le jeu ne s'ouvre pas** | Mettez à jour le pilote graphique. Cochez **Journal détaillé** et relancez : le journal du launcher montre la cause (sous Linux : `jeu.log`). |
| **« jeu terminé, code 0 »** | C'est une sortie normale (vous avez quitté le jeu). |
| **Pas de décors HD** | Vérifiez **Activer les mods**, **Pack HD**, **Décors** et la case du mod ; le filtre **CRT** affiche toujours les décors d'origine. |
| **« Créer le pack » est grisé** | Il faut Python 3 ([section 11](#11-pack-hd-des-décors)) et Upscayl, et un jeu trouvé. |
| **Image trop petite / trop grande** | Résolution de la fenêtre dans le launcher ou F12, ou plein écran (F11). |
| **Réglages bizarres** | Supprimez `settings.ini` (`%APPDATA%\DoubleTroubleRecomp\`, sous Linux `~/.config/DoubleTroubleRecomp/`) : le jeu repart des valeurs par défaut. |
| **Ancienne version v0.1.0 : Python ou MSVC introuvable** | Passez à la dernière version, qui n'en a pas besoin. |

Pour signaler un problème : en jeu, **F12 → Signaler un bug**. Choisissez le type de bug, ajoutez un
commentaire si vous voulez, puis **Écrire le rapport**. Le jeu crée un dossier avec une capture, la
partie à cet instant et vos réglages (rien n'est envoyé). S'il plante, il écrit un rapport tout seul
(case **Rapport automatique si le jeu plante**). Indiquez votre machine (Windows, Linux, Steam Deck,
Raspberry Pi) et la version du jeu.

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
envois en masse. Sans le launcher (ou sous Linux, où les rapports sont dans
`~/.config/DoubleTroubleRecomp`), ouvrez
[un nouveau ticket](https://github.com/Linkatplug/DoubleTroubleRecomp/issues/new?template=bug.yml),
remplissez le formulaire et glissez-y le zip du rapport (clic droit sur son dossier → *Compresser*).
Le détail du contenu est dans [SETTINGS.md](SETTINGS.md#rapports-de-bug).

## 17. Mettre à jour, désinstaller

**Mettre à jour (zip ou AppImage)** : téléchargez la nouvelle version sur la page des
[versions publiées](https://github.com/Linkatplug/DoubleTroubleRecomp/releases). La carte **Mises à
jour** du launcher affiche la version installée et un lien vers cette page.
- **Windows** : décompressez le nouveau zip dans un nouveau dossier, puis recopiez-y vos dossiers
  `saves\` (et `saves_en\`…) et `mods\`. Le jeu se recompile au premier lancement. Les réglages, dans
  `%APPDATA%\DoubleTroubleRecomp`, sont gardés.
- **Linux** : remplacez l'AppImage. Elle recompile toute seule quand sa version change ; sauvegardes et
  réglages sont gardés (ils sont dans votre dossier personnel).

**Mettre à jour un projet récupéré avec `git clone`** : le launcher regarde au démarrage s'il y a du
nouveau sur la branche `main` du dépôt (carte **Mises à jour**, case **Vérifier au démarrage**). Il dit ce
qui a changé, le launcher, le moteur du jeu, ou seulement la documentation : l'un peut changer sans
l'autre.

1. **Mettre à jour** récupère les nouveautés (`git pull`) ;
2. si le launcher a changé : **Recompiler le launcher** (une à deux minutes, il faut Rust), puis
   **Redémarrer le launcher** ;
3. si le moteur du jeu a changé : **Recompiler le jeu**.

Il faut qu'aucun fichier suivi n'ait été modifié à la main. Sinon, à la main :

```powershell
git pull
cd launcher
cargo build --release
```

Puis, dans le launcher : **Configurer → Générer et compiler**.

**Désinstaller** :
- **Windows** : supprimez le dossier du projet (pensez à garder `saves\` et `mods\` si vous y tenez) et
  le dossier `%APPDATA%\DoubleTroubleRecomp`. Upscayl et Python, si vous les avez installés, se
  désinstallent depuis *Paramètres → Applications*.
- **Linux** : supprimez l'AppImage, puis `~/.local/share/DoubleTroubleRecomp` (jeu compilé et
  sauvegardes) et `~/.config/DoubleTroubleRecomp` (réglages).
