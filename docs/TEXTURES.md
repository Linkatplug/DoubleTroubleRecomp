# Textures HD : exporter, agrandir, retoucher

🇫🇷 **Français** · 🇺🇸 [English](TEXTURES.en.md)

Ce tutoriel explique comment remplacer les décors du jeu (320×200), et aussi ses personnages et objets
([section I](#i-personnages-et-objets-hd-sprites)), par vos propres images haute définition : automatiquement avec Upscayl, ou à la main avec l'outil de votre choix (autre IA,
logiciel de dessin, retouche pièce par pièce). Les images sont créées **sur votre PC, à partir de
votre copie du jeu** : rien n'est téléchargé ni distribué par le projet.

<p align="center"><img src="images/textures-fr.jpg" alt="Le même coin de la chambre de Bud : original, Scale2x, Upscayl digital-art-4x, Upscayl high-fidelity-4x" width="900"></p>

## ⚡ En bref

| Je veux… | Chemin | Temps |
|---|---|---|
| Savoir quoi faire sur ma machine (Windows, Linux, Steam Deck, Raspberry Pi) | [2. Selon votre machine](#2-selon-votre-machine) | 2 min |
| Un pack HD tout de suite, sans rien régler | [A. Tout automatique (launcher + Upscayl)](#a-tout-automatique-launcher--upscayl) | 5 min |
| Choisir moi-même l'outil ou les réglages d'Upscayl | [B. Exporter](#b-exporter-les-décors-dorigine) puis [C. Upscayl à la main](#c-agrandir-avec-upscayl-à-la-main) | 15 min |
| Utiliser une autre IA (chaiNNer, waifu2x, Topaz…) | [B](#b-exporter-les-décors-dorigine) puis [D. Autre outil](#d-agrandir-avec-un-autre-outil) | variable |
| Redessiner ou corriger certaines pièces | [E. Retoucher à la main](#e-retoucher-à-la-main) | à votre rythme |
| Bud, les personnages et les objets en HD aussi (⚠️ encore bogué) | [I. Personnages et objets HD](#i-personnages-et-objets-hd-sprites) | long |

Sommaire :

- [0. Ce qu'on peut remplacer (et ce qu'on ne peut pas encore)](#0-ce-quon-peut-remplacer-et-ce-quon-ne-peut-pas-encore)
- [1. Installer Upscayl](#1-installer-upscayl)
- [2. Selon votre machine](#2-selon-votre-machine)
- [A. Tout automatique (launcher + Upscayl)](#a-tout-automatique-launcher--upscayl)
- [B. Exporter les décors d'origine](#b-exporter-les-décors-dorigine)
- [C. Agrandir avec Upscayl à la main](#c-agrandir-avec-upscayl-à-la-main)
- [D. Agrandir avec un autre outil](#d-agrandir-avec-un-autre-outil)
- [E. Retoucher à la main](#e-retoucher-à-la-main)
- [F. Ranger les images dans un mod](#f-ranger-les-images-dans-un-mod)
- [G. Vérifier en jeu](#g-vérifier-en-jeu)
- [H. Combiner plusieurs packs](#h-combiner-plusieurs-packs)
- [I. Personnages et objets HD (sprites)](#i-personnages-et-objets-hd-sprites)
- [Les règles, en un tableau](#les-règles-en-un-tableau)
- [Dépannage](#dépannage)
- [Partager son pack ?](#partager-son-pack-)

---

## 0. Ce qu'on peut remplacer (et ce qu'on ne peut pas encore)

| Élément | En HD ? |
|---|---|
| **Décors des pièces** (`LOC01` à `LOC82`, 122 images) | ✅ oui, c'est l'objet de ce tutoriel |
| Images fixes des cinématiques et écrans de partie (pyramide, cartes, journaux, « PART ONE »…, 24 images) | ✅ oui, exportées et agrandies avec les décors |
| Personnages (Bud, Fester…), objets animés, curseur, inventaire | ✅ oui : [section I](#i-personnages-et-objets-hd-sprites) |
| Barre d'actions (fond, verbes) et panneau d'options (`PANEL1`, `PANEL2`) | ✅ oui, exportés et agrandis avec les décors (case **Barre d'actions**) |
| Textes, bulles de dialogue, texte de l'action en cours | ❌ non (restent ceux du jeu) |

Comment ça marche, en une phrase : le jeu tourne toujours en 320×200 ; à chaque image, le moteur
repère le décor affiché et montre à sa place votre image HD, partout où le jeu n'a rien dessiné
par-dessus. C'est pour ça que **l'image HD doit garder exactement le même cadrage que l'originale**.

> Sur l'image du haut, le carré noir sous la pendule n'est pas un défaut de l'agrandissement : c'est
> l'endroit où le jeu dessine lui-même le balancier animé. En jeu, il est recouvert.

---

## 1. Installer Upscayl

[Upscayl](https://upscayl.org) est un logiciel **gratuit et libre** qui agrandit les images avec une
IA (Real-ESRGAN). Le launcher s'en sert pour créer un pack HD en un clic. Il n'est **pas** fourni avec
le projet : installez-le vous-même.

Créer un pack demande aussi **Python 3** (le launcher lance `tools/hd_export.py`) : sous Windows,
[python.org](https://www.python.org/downloads/), case « Add python.exe to PATH » cochée ; sous Linux,
`python3`, presque toujours déjà installé. Sans Python, les boutons de création et d'export sont grisés.
**Jouer avec un pack déjà fait ne demande ni Upscayl ni Python.**

**Il faut :** une carte graphique compatible **Vulkan** (NVIDIA, AMD ou Intel des dix dernières
années, pilotes à jour) et environ 500 Mo d'espace disque.

### Windows

1. Ouvrez [upscayl.org](https://upscayl.org) → **Download** → **Windows**.
2. Lancez l'installateur `upscayl-…-win.exe` et laissez le dossier proposé.
3. Ouvrez une fois Upscayl pour vérifier qu'il démarre, puis fermez-le.
4. Dans le launcher, carte **Mods et décors HD**, cliquez sur **Actualiser** : l'encadré jaune
   « Upscayl n'est pas installé » laisse place à la ligne « Créer un pack HD avec Upscayl », avec la
   liste des modèles.

Le launcher cherche Upscayl ici, dans l'ordre :

| Emplacement | Quand |
|---|---|
| variable d'environnement `UPSCAYL_BIN` | chemin complet de `upscayl-bin.exe`, si vous l'avez mis ailleurs |
| `C:\Program Files\Upscayl\` | installation « pour tous les utilisateurs » |
| `C:\Program Files (x86)\Upscayl\` | idem, ancien emplacement |
| `%LOCALAPPDATA%\Programs\Upscayl\` | installation « pour moi seulement » (le cas le plus courant) |

Le fichier recherché est `resources\bin\upscayl-bin.exe` dans ce dossier.

> Upscayl installé ailleurs (Microsoft Store, version portable, autre disque) : créez la variable
> d'environnement `UPSCAYL_BIN` avec le chemin complet de `upscayl-bin.exe`
> (Démarrer → « variables d'environnement » → Variables utilisateur → Nouvelle), puis redémarrez le
> launcher.

### Linux (PC)

Upscayl existe pour Linux en `.deb`, en AppImage et sur Flathub. Le launcher (ouvert par l'AppImage du jeu)
et `tools/hd_export.py` le cherchent ici, dans l'ordre :

| Emplacement | Quand |
|---|---|
| variable d'environnement `UPSCAYL_BIN` | chemin complet de `upscayl-bin` |
| `/opt/Upscayl/resources/bin/upscayl-bin` | paquet `.deb` d'Upscayl (Debian, Ubuntu, Mint…) : **le plus simple** |
| `upscayl-bin` dans le `PATH` | installé ou lié à la main (`~/.local/bin`, `/usr/local/bin`…) |

**AppImage ou Flatpak d'Upscayl** : leur `upscayl-bin` est enfermé dedans. Pour l'AppImage, extrayez-la une
fois, puis donnez le chemin au jeu :

```sh
./Upscayl-*-linux.AppImage --appimage-extract            # crée squashfs-root/
UPSCAYL_BIN="$PWD/squashfs-root/resources/bin/upscayl-bin" ./DoubleTroubleRecomp-*-x86_64.AppImage
```

(La variable doit être donnée à chaque lancement : faites-en un petit script, ou installez plutôt le `.deb`.)

### Steam Deck

Le Deck a une carte graphique Vulkan : Upscayl y marche, en **mode Bureau**. SteamOS n'installe pas de `.deb` :
prenez l'**AppImage d'Upscayl** et suivez la méthode ci-dessus (extraction, puis `UPSCAYL_BIN`), dans la
Konsole. **Pas encore essayé sur un vrai Deck.** Le plus simple reste de créer le pack sur un PC et de le
copier ([section 2](#2-selon-votre-machine)).

### Raspberry Pi, ClockworkPi (ARM)

Upscayl n'existe pas pour ARM. Dans le launcher, choisissez la méthode **Processeur** en **×2** (Scale2x
intégré, sans IA ni carte graphique), ou créez le pack **×2** sur un PC (Windows ou Linux) et copiez-le. ×2
prend 4 fois moins de mémoire que ×4 : c'est la bonne taille pour un Pi.

### Sans carte graphique compatible

Upscayl ne marchera pas, mais vous pouvez :

- utiliser l'agrandissement **Scale2x** intégré, sans IA (image n°2 en haut de la page), en Python seul :
  `python tools\hd_export.py CHEMIN_DU_JEU mods\scale2x\hd --echelle 4` (sous Linux :
  `python3 tools/hd_export.py CHEMIN_DU_JEU ~/.local/share/DoubleTroubleRecomp/mods/scale2x/hd --echelle 4`) ;
- agrandir avec un autre outil (section D) ou un service en ligne, en respectant les règles.

---

## 2. Selon votre machine

| Machine | Créer le pack | Où vont les mods |
|---|---|---|
| **Windows** | Launcher + Upscayl + Python : [A](#a-tout-automatique-launcher--upscayl) (automatique) ou [B à F](#b-exporter-les-décors-dorigine) (outil au choix) | `mods\` dans le dossier du jeu décompressé |
| **Linux PC** | Pareil : l'AppImage ouvre le même launcher ; Upscayl pour Linux ([section 1](#linux-pc)) et `python3` | `~/.local/share/DoubleTroubleRecomp/mods/` |
| **Steam Deck** | En mode Bureau, comme sur un PC Linux ([section 1](#steam-deck), pas encore essayé) ; ou sur un PC, puis copie | `~/.local/share/DoubleTroubleRecomp/mods/` |
| **Raspberry Pi, ClockworkPi** | Launcher, méthode Processeur ×2 ; ou sur un PC en ×2, puis copie | `~/.local/share/DoubleTroubleRecomp/mods/` |

**Copier un pack d'une machine à l'autre.** Un pack est un dossier : copiez-le **en entier** (par exemple
`hd_upscayl`, avec son `mod.ini` et son dossier `hd`) dans le dossier des mods de l'autre machine (clé USB,
réseau, carte SD), puis **Actualiser** dans le launcher. Il doit venir de la **même version du jeu** : un
pack de la version française ne sert qu'à la version française. Sous Linux, le dossier `~/.local` est caché
: dans le gestionnaire de fichiers, **Ctrl+H** l'affiche.

**Sans launcher**, tout se fait en ligne de commande avec `tools/hd_export.py` (Python 3), dans le dossier
du jeu décompressé (Windows), dans l'archive `.tar.xz`, ou dans `~/.local/share/DoubleTroubleRecomp/` (Linux,
une fois que l'AppImage a ouvert le launcher) :

| But | Windows | Linux, Steam Deck, Raspberry Pi |
|---|---|---|
| Pack automatique (Upscayl) | `python tools\hd_export.py C:\Jeux\TUCKER mods\hd_upscayl\hd --upscayl digital-art-4x` | `python3 tools/hd_export.py ~/Jeux/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/hd_upscayl/hd --upscayl digital-art-4x` |
| Exporter les images d'origine | `python tools\hd_export.py C:\Jeux\TUCKER mods\_decors_originaux` | `python3 tools/hd_export.py ~/Jeux/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/_decors_originaux` |
| Scale2x, sans IA | `python tools\hd_export.py C:\Jeux\TUCKER mods\scale2x\hd --echelle 4` | `python3 tools/hd_export.py ~/Jeux/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/scale2x/hd --echelle 4` |

Ajoutez `--sans-decors --planches --sprites` pour les personnages et objets ([section I](#i-personnages-et-objets-hd-sprites),
il faut aussi `numpy`). Le jeu sans launcher prend les mods dans ce même dossier, et le pack se règle en jeu
avec **F12** (onglet Affichage) et **F10**.

---

## A. Tout automatique (launcher + Upscayl)

1. Installez Upscayl ([section 1](#1-installer-upscayl)).
2. Launcher → carte **Mods et décors HD** → « Créer un pack HD ».
3. **Méthode** :
   - **Upscayl (carte graphique)** : le plus beau rendu (réseau de neurones), mais la carte graphique
     travaille à fond ;
   - **Processeur (Scale2x)** : sans carte graphique, aucun risque pour le pilote, convient au Raspberry Pi et
     aux petites machines ; contours adoucis, moins fins qu'avec Upscayl. Pas besoin d'Upscayl.
4. **Taille** : ×2, ×3 (Upscayl seulement) ou ×4. **×2 prend 4 fois moins de mémoire** que ×4 pendant le jeu :
   conseillé pour un Raspberry Pi ou une petite carte graphique. Le jeu accepte n'importe quelle taille.
5. Avec Upscayl : choisissez un **modèle** (voir le tableau ; tous les modèles installés dans Upscayl sont
   proposés). Décochez **Même modèle pour tout** pour choisir un modèle par partie (pack composé dans
   `mods\hd_perso`). Cochez **Carte graphique modeste** si l'écran se coupe ou si la carte est petite : morceaux
   de 256 px au lieu de 384, pauses de 1,5 s au lieu de 0,5 s.
6. Laissez **Décors**, **Cinématiques** et **Barre d'actions** cochés ; **Personnages et objets** (expérimental,
   décoché par défaut) ajoute les sprites HD (beaucoup plus long, voir [section I](#i-personnages-et-objets-hd-sprites)).
   Puis **Créer le pack**.
7. Patientez. La **barre de progression** avance morceau par morceau (le journal, bouton **Journal**, donne
   le détail). **Fermez les jeux, vidéos et applications 3D pendant ce temps** : Upscayl sollicite fortement
   la carte graphique (voir « Pourquoi par morceaux » ci-dessous et le [dépannage](#dépannage)).
8. Le pack apparaît dans la liste des mods : `hd_upscayl` pour le modèle par défaut, `hd_upscayl_<modèle>`
   pour les autres, avec `_x2` ou `_x3` pour une autre taille que ×4 ; `hd_processeur_x2` ou `_x4` pour la
   méthode Processeur. « + sprites HD », « + barre d'actions » et « Réparer » reprennent la méthode et la
   taille du pack.
6. Vérifiez que **Activer les mods**, **Pack HD** et **Décors** (et **Personnages et objets**) sont
   cochés, puis **JOUER**.

<p align="center"><img src="images/launcher-fr-carte-mods.jpg" alt="Carte Mods et décors HD du launcher" width="900"></p>

| Modèle | Rendu | Pour qui |
|---|---|---|
| `digital-art-4x` (défaut) | aplats propres, contours nets, look « dessin animé » | la plupart des joueurs |
| `high-fidelity-4x` | très proche de l'original, garde la trame des pixels | les puristes |
| `ultramix-balanced-4x` | compromis plus doux | entre les deux |
| `ultrasharp-4x` | très net, peut accentuer les défauts | essais |
| `remacri-4x` | détaillé, pensé pour les photos | essais |
| `upscayl-standard-4x`, `upscayl-lite-4x` | polyvalents ; « lite » va plus vite | PC modestes |

**Pourquoi par morceaux.** Upscayl n'a ni pause ni bridage : une fois une image commencée, il enchaîne
toutes ses tuiles sans rendre la main. Une planche de personnages de 1024×1024 occupait ainsi la carte
graphique de longues secondes d'affilée, assez pour que le pilote se réinitialise (écrans noirs, erreur de
la carte), même sur une carte récente. Le launcher découpe donc chaque grande image en morceaux, avec une
marge recouverte qu'il retire au recollage (aucune couture), et les envoie **par paquets** (16 morceaux par
lancement d'Upscayl, 8 en « Carte graphique modeste »), en priorité basse, avec une pause après chaque paquet.
Les paquets comptent : chaque lancement d'Upscayl coûte une dizaine de cœurs du processeur pendant 1,5 s
(préparation de ses programmes pour la carte, chargement du modèle) ; un lancement par morceau faisait
chauffer le processeur et durer le pack des heures.

**Arrêt au premier problème, puis reprise.** Sur certaines cartes récentes (essai sur une RTX 5070), Upscayl
peut provoquer des erreurs mémoire de la carte : le pilote se réinitialise (écrans noirs), parfois sans
revenir. Le launcher s'arrête donc **dès le premier morceau raté**, ou **dès que le journal de Windows signale
une erreur du pilote graphique** (`nvlddmkm`, `Display`), vérifié après chaque paquet. Il ne relance alors
rien sur la carte. Les images déjà faites sont gardées : relancer **Créer le pack** (mêmes réglages) ou
**Compléter les sprites HD** reprend à la première image manquante. Si ça recommence : **Carte graphique
modeste**, un autre modèle (`upscayl-lite-4x`), un pilote graphique à jour, ou la méthode **Processeur**.

**Images qui font tomber le pilote.** Sur une RTX 5070, Upscayl faisait tomber le pilote d'un coup (écrans
noirs, rien dans le journal de Windows), toujours sur les mêmes planches de personnages (`A35_03`, `A35_05`,
`A35_06`, des bandes de 1024×135 environ). Avant chaque paquet, le launcher note ses images dans le pack
(`hd\.upscayl_en_cours`) et efface la note après. S'il la retrouve au lancement suivant, le passage précédent
s'est arrêté net pendant ces images : elles sont alors agrandies **par le processeur** (Scale2x), et la suite
continue avec Upscayl. Un tel plantage ne coûte donc qu'**un redémarrage par image en cause**, jamais deux.

**Modèles ×2 (à ajouter soi-même).** Les modèles fournis avec Upscayl sont tous des ×4. Pour un pack ×2,
Upscayl calcule en ×4 puis réduit : la carte graphique travaille autant qu'en ×4 (seul le pack final est plus
léger). Un vrai modèle ×2 calcule environ 4 fois moins : par exemple `realesr-animevideov3-x2`, fourni avec
[Real-ESRGAN-ncnn-vulkan](https://github.com/xinntao/Real-ESRGAN-ncnn-vulkan/releases) (licence BSD-3). Un
modèle ncnn, ce sont deux fichiers, `.param` et `.bin` : déposez-les dans le dossier `models` d'Upscayl (à
côté de `digital-art-4x.param`), puis **Actualiser** dans le launcher. Il apparaît dans la liste, et le
launcher le reconnaît à son nom (« x2 », « x3 ») pour le faire calculer à la bonne échelle. Rendu non
garanti : ces modèles visent l'animation, essayez sur les décors d'abord.

Vous pouvez créer plusieurs packs et passer de l'un à l'autre avec leur case dans la liste des mods
(un seul coché à la fois, sinon c'est le dernier par ordre alphabétique qui s'affiche).

Sans launcher, en ligne de commande, c'est la même chose :

```
python tools\hd_export.py "C:\Jeux\TUCKER" mods\hd_upscayl\hd --upscayl digital-art-4x
python3 tools/hd_export.py ~/Jeux/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/hd_upscayl/hd --upscayl digital-art-4x
```

(la première ligne sous Windows, la seconde sous Linux.)

---

## B. Exporter les décors d'origine

Pour travailler avec votre propre outil, il faut d'abord les décors d'origine en PNG.

**Avec le launcher** (Windows ou Linux) : carte **Mods et décors HD** → **Exporter les images d'origine**. Les 122
décors et les 24 images de cinématique arrivent dans `mods\_decors_originaux\`, puis les personnages et objets dans ses sous-dossiers
`SHEETS\` et `SPRITES\` (2 à 3 minutes, voir la section I) ; le dossier s'ouvre tout seul à la fin.

**Sans launcher**, en ligne de commande :

```
python tools\hd_export.py "C:\Jeux\TUCKER" mods\_decors_originaux
python3 tools/hd_export.py ~/Jeux/TUCKER ~/.local/share/DoubleTroubleRecomp/mods/_decors_originaux
```

(Windows, puis Linux.) Ajoutez `--sans-decors --planches --sprites` pour les personnages et objets (il faut
`numpy`).

Ce que vous obtenez :

- 122 fichiers PNG en **320×200**, nommés comme les décors du jeu : `LOC01.png`, `LOC02.png`…
- Les pièces plus larges que l'écran sont en **plusieurs morceaux** : `LOC03A` + `LOC03B`,
  `LOC15A` à `LOC15D`, etc. Le jeu les met bout à bout et fait défiler l'écran ; traitez-les comme des
  images séparées, mais avec **le même outil et les mêmes réglages** pour éviter une couture visible.
- Le bas de l'image (la bande sous le décor, souvent noire ou unie) fait partie de l'image : gardez-le.

Le dossier commence par `_` : le jeu l'ignore, il ne s'affichera jamais par erreur. Ne travaillez pas
directement dedans : il sera écrasé au prochain export.

---

## C. Agrandir avec Upscayl à la main

Utile pour régler Upscayl vous-même (modèle personnalisé, autre échelle, carte graphique choisie…).

1. Ouvrez Upscayl.
2. Activez **Batch Upscayl** (traitement d'un dossier entier).
3. **Étape 1** : choisissez le dossier `mods\_decors_originaux`.
4. **Étape 2** : choisissez un modèle (voir le tableau de la section A).
5. Dans les réglages (**Settings**) :
   - **Image Scale** : `4` (320×200 → 1280×800) ;
   - **Save Image As** : `PNG` ;
   - laissez la compression à `0`.
6. **Étape 3** : dossier de sortie, par exemple un nouveau dossier `mods\mon_pack\hd`
   (voir [section F](#f-ranger-les-images-dans-un-mod) pour le créer depuis le launcher).
7. **Upscayl** et patientez.

### ⚠️ Remettre les noms d'origine

Selon sa version, Upscayl ajoute l'échelle et le modèle au nom des fichiers
(`LOC01_upscayl_4x_digital-art-4x.png`). Le jeu, lui, cherche **exactement** `LOC01.png`. Si vos
fichiers ont déjà le bon nom, passez cette étape. Sinon, dans le dossier de sortie, faites clic droit → **Ouvrir dans le
terminal** (PowerShell), puis :

```powershell
Get-ChildItem *.png | Rename-Item -NewName { $_.Name -replace '_upscayl.*\.png$', '.png' }
```

Sous Linux, dans un terminal ouvert dans ce dossier :

```sh
for f in *_upscayl*.png; do mv "$f" "${f%%_upscayl*}.png"; done
```

Vérifiez ensuite qu'il ne reste que des noms du type `LOC01.png`, `LOC03A.png`…

---

## D. Agrandir avec un autre outil

Tout outil qui sort des PNG convient : [chaiNNer](https://chainner.app), waifu2x, Real-ESRGAN en ligne
de commande, Topaz Gigapixel, Photoshop « Super résolution », un service en ligne… Partez du dossier
exporté en [B](#b-exporter-les-décors-dorigine) et respectez ces points :

- **facteur ×4** de préférence (1280×800). ×2 (640×400) ou ×8 (2560×1600) marchent aussi : ce qui
  compte, c'est de garder le **ratio 16:10** ;
- **pas de recadrage**, pas de bordure ajoutée, pas de « remplissage » sur les côtés ;
- les morceaux d'une même pièce (`A`, `B`, `C`, `D`) à **la même taille** ;
- sortie en **PNG** (pas de JPG ni de WebP) ;
- **les mêmes noms** que les fichiers d'origine (voir l'astuce de renommage en C si votre outil ajoute
  un suffixe ; adaptez le motif `_upscayl.*` à votre outil).

> Astuce : les décors du jeu sont dessinés (pas des photos). Les modèles pensés pour l'anime, le
> dessin ou le pixel art donnent en général de meilleurs résultats que ceux pensés pour les photos.

---

## E. Retoucher à la main

Vous pouvez corriger une image agrandie (un visage raté, un texte flou, une couture) ou redessiner
complètement une pièce dans [GIMP](https://www.gimp.org), [Krita](https://krita.org), Photoshop,
Affinity, Aseprite…

**Partir d'une image agrandie** (la plus simple) : ouvrez le PNG de votre pack, retouchez, puis
exportez-le **au même nom et à la même taille**.

**Partir de l'original** pour redessiner :

1. Ouvrez `mods\_decors_originaux\LOCxx.png` (320×200).
2. Agrandissez-le ×4 **sans lissage** pour avoir un calque guide net :
   - GIMP : *Image → Échelle et taille de l'image* → 1280×800, interpolation **Aucune** ;
   - Krita : *Image → Redimensionner* → filtre **Boîte** (*Box*) ;
   - Photoshop : *Image → Taille de l'image* → **Au plus proche**.
3. Dessinez sur un calque au-dessus, en gardant les objets **à leur place exacte**.
4. Exportez en PNG (RVB, 8 bits, **non entrelacé**) sous le nom d'origine, dans le dossier `hd\` de
   votre mod.

Ce qu'il faut respecter en retouchant :

- **Ne déplacez rien** : portes, objets, sol et murs restent où ils sont. Le jeu continue à calculer
  les déplacements de Bud, les zones cliquables et les objets animés sur le décor d'origine ; un
  élément déplacé dans l'image HD ne serait plus là où le jeu le croit.
- **Ne cachez pas les zones animées** : là où le jeu dessine un objet animé avec son propre fond
  (pendule, lampe, eau…), c'est lui qui a le dernier mot.
- Les couleurs sont libres : retouches de lumière, d'ambiance, de saturation, tout est permis. Les
  fondus du jeu (entrée dans une pièce, nuit) s'appliquent automatiquement à votre image.

Un mod ne doit pas forcément contenir les 122 images : **une seule image retouchée suffit**. Les
décors absents restent en 320×200 (ou viennent d'un autre pack, voir [H](#h-combiner-plusieurs-packs)).

---

## F. Ranger les images dans un mod

Le jeu ne lit que les images rangées dans un **mod** :

```
mods\
  mon_pack\
    mod.ini          nom, auteur, description (affichés dans le launcher)
    hd\
      LOC01.png
      LOC02.png
      LOC03A.png
      …
```

**Avec le launcher** (Windows ou Linux) : carte **Mods et décors HD** → tapez un nom dans « Nom du mod » →
**Nouveau mod**. Le dossier `mods\<nom>\hd\` et son `mod.ini` sont créés, et le dossier `hd` s'ouvre.
Déposez-y vos images, puis **Actualiser** : le mod apparaît avec le nombre d'images HD trouvées.

**Sans launcher**, à la main : créez les dossiers comme ci-dessus, dans le dossier des mods de votre machine
([section 2](#2-selon-votre-machine)). Sous Linux, par exemple :

```sh
mkdir -p ~/.local/share/DoubleTroubleRecomp/mods/mon_pack/hd
cp ~/mes_images/*.png ~/.local/share/DoubleTroubleRecomp/mods/mon_pack/hd/
```

Sous Windows, dans l'Explorateur : `mods` → nouveau dossier `mon_pack` → nouveau dossier `hd` dedans.
`mod.ini` est facultatif :

```ini
[mod]
name=Mon pack retouché
author=Moi
description=Décors agrandis avec chaiNNer, chambre de Bud redessinée
```

Le nom du dossier ne doit pas commencer par `_` ou `.` (sinon il est ignoré : pratique pour mettre un
pack de côté sans le supprimer).

---

## G. Vérifier en jeu

1. Launcher : **Actualiser**, puis vérifiez que votre mod est coché, ainsi que **Activer les mods**,
   **Pack HD** et **Décors**.
2. Carte **Aperçu** : elle affiche une pièce avec votre pack, avec les
   mêmes filtres que le jeu. Cochez **Comparer** pour voir l'original et votre pack côte à côte, et
   décochez **Zoom ×4** pour l'image entière.
3. **JOUER**. En jeu, **F12** ouvre les réglages : « Pack HD (mods) » active ou coupe tout le pack,
   « Décors HD » et « Personnages et objets HD » une partie seulement : pratique pour comparer avec
   l'original sur la même pièce. La touche **F10** bascule directement entre l'image d'origine et le
   pack HD, avec un fondu.
4. Pour voir ce que le moteur a trouvé, cochez **Journal détaillé** avant de jouer, puis ouvrez le
   **Journal** : une ligne du type `[mods] 0 fichier(s) remplacé(s), 122 image(s) HD` résume le
   chargement.

Le filtre **CRT** affiche toujours l'image d'origine (il simule un écran de 1996) : passez sur
**Net**, **Lissé** ou **xBR** pour voir le pack.

---

## H. Combiner plusieurs packs

- Plusieurs mods avec des images HD peuvent être actifs en même temps. Pour un même décor, **le
  dernier par ordre alphabétique l'emporte**.
- Exemple : un pack complet `10_hd_upscayl` + vos retouches `20_mes_retouches` (quelques pièces
  seulement). Les pièces retouchées viennent de `20_…`, toutes les autres de `10_…`.
- Pour comparer deux packs complets, n'en cochez qu'un à la fois.

## I. Personnages et objets HD (sprites)

> ⚠️ **Pour le moment : décors HD oui, sprites HD non.** Les décors HD rendent bien, mais les
> personnages et objets HD (sprites) sont encore bogués : images coupées, certains personnages
> n'apparaissent pas. Il est conseillé de jouer avec un pack HD **en décochant « Personnages et
> objets »** (dans le launcher, ou en jeu avec F12).

Le pack peut aussi contenir **Bud, les autres personnages, les objets et le curseur** en HD. Le moteur
les reconnaît au moment où le jeu les dessine, et leur donne à chaque image les couleurs du jeu :
fondus, nuit, palette propre à chaque pièce.

**Avec le launcher :**

- **Nouveau pack** : à côté du modèle, laissez cochés **Décors** et **Personnages et objets**, puis
  **Créer le pack**.
- **Pack de décors déjà fait** : sur sa ligne, cliquez **+ sprites HD** (ou **Compléter les sprites
  HD** s'il en manque). Le launcher reprend **le modèle de ce pack**.
- C'est **bien plus long** que les décors : plusieurs milliers d'images (environ 55 millions de
  pixels), la durée dépend surtout de la carte graphique. Le jeu reste
  jouable pendant ce temps avec ce qui est déjà fait : un sprite sans image HD reste celui du jeu.

> ⚠️ **Un seul modèle par pack.** Deux modèles Upscayl n'agrandissent pas les couleurs de la même
> façon : un objet agrandi avec `digital-art-4x` posé sur un décor `ultramix-balanced-4x` se verrait,
> avec un rectangle autour. Le launcher met toujours décors et sprites du même modèle dans le même
> mod ; à la main, faites pareil.

**En ligne de commande** (il faut `numpy` : `pip install numpy`) :

```powershell
python tools\hd_export.py CHEMIN_DU_JEU mods\hd_upscayl\hd --sans-decors --planches --sprites --upscayl digital-art-4x
```

- `--planches` : les planches PCX (Bud, objets des pièces, icônes d'inventaire `PANOBJS1` à `3` : ordinateur,
  carte, carnet et objets ramassés, curseur) ;
- `--sprites` : les fichiers `.SPR` (animations des personnages). Pour essayer sur une seule pièce
  d'abord : `--sprites A01_*` ;
- `--sans-decors` : ne refait pas les décors.

**Où vont les images, et ce qu'on peut retoucher :**

| Dossier | Contenu | Retouche à la main |
|---|---|---|
| `hd\SHEETS\BUD_1.png`… | planches découpées par le jeu, même cadrage que la planche 320×200 (1280×800 en ×4) | oui, comme un décor : même taille, et garder la transparence (canal alpha) |
| `hd\SPRITES\A01_04.png`… | images d'un fichier `.SPR`, rangées selon une mise en page propre au moteur | seulement sans rien déplacer ni redimensionner ; une image de mauvaise taille est ignorée (« à réexporter » dans le journal) |

**Couper les sprites HD sans couper les décors** : launcher, case **Personnages et objets** sous
**Pack HD** ; ou en jeu, **F12** → « Personnages et objets HD ».

Limites connues : la lampe du plafond et le balancier de l'horloge de la chambre gardent un
rectangle : le décor d'origine a un trou à ces endroits, que le jeu remplit avec le fond de l'objet,
et le moteur ne peut pas deviner le décor qui manque. Pour un pack retouché à la main, la clé
`png_alpha=1` de `mod.ini` laisse la transparence de vos PNG décider ([MODS.md](MODS.md), « Détourer
les objets à la main ») : effacez le fond de l'objet dans la planche, et bouchez le trou dans l'image
HD du décor. Les contours de certains objets sont un peu moins fins que ceux des décors, parce que la
planche d'objets a sa propre palette. Le contour des sprites HD suit la forme du sprite d'origine, adoucie
(pas l'alpha du PNG, souvent en escalier après agrandissement) : il reste donc à la précision des pixels
d'origine ; pour un contour plus fin dessiné à la main, `png_alpha=1`.

---

## Les règles, en un tableau

| Règle | Pourquoi |
|---|---|
| Nom identique à l'original : `LOC01.png`, `LOC03A.png` | c'est par le nom que le jeu trouve l'image |
| Même cadrage, image entière (bas compris) | le moteur superpose l'image HD pixel à pixel |
| Ratio **16:10** (1280×800 conseillé, 2560×1600 possible) | 320×200 agrandi sans déformation |
| Morceaux d'une même pièce à la même taille | ils sont mis bout à bout |
| PNG RVB ou RVBA, 8 ou 16 bits, **non entrelacé** | format lu par le moteur ; l'alpha est ignoré |
| Rien de déplacé | zones cliquables et déplacements restent ceux du décor d'origine |
| Dans `mods\<nom>\hd\`, dossier sans `_` au début | sinon le jeu l'ignore |

---

## Dépannage

| Problème | Solution |
|---|---|
| Le launcher affiche « Upscayl n'est pas installé » alors qu'il l'est | Cliquez **Actualiser**. Sinon Upscayl est à un emplacement non standard : variable `UPSCAYL_BIN` ([section 1](#1-installer-upscayl)). Sous Linux, l'AppImage et le Flatpak d'Upscayl ne sont pas trouvés seuls : `.deb`, ou `UPSCAYL_BIN` ([Linux](#linux-pc)). |
| « Créer le pack » et « Exporter » sont grisés | Il faut Python 3 (Windows : python.org ; Linux : `python3`) et un jeu trouvé. |
| Un pack copié depuis une autre machine n'apparaît pas | Dossier entier copié dans le bon dossier des mods ([section 2](#2-selon-votre-machine)) ; **Actualiser** ; même version du jeu (le launcher grise un pack d'une autre version). |
| Écrans noirs ou qui clignotent pendant la création du pack, voire PC figé | Le pilote de la carte graphique a décroché sous la charge d'Upscayl. Fermez les jeux et applis 3D, mettez à jour le pilote, puis reprenez avec **Réparer** (ci-dessous) ; l'export s'arrête de lui-même après trois échecs de suite. Sur un petit PC, choisissez `upscayl-lite-4x`. |
| Des images manquent après un plantage ou un export interrompu | Les images ratées sont retirées du pack (le jeu garde l'original). Bouton **Réparer** sur la ligne du pack, ou : `python tools\hd_export.py "C:\Jeux\TUCKER" mods\hd_upscayl\hd --reparer --upscayl <modèle du pack>`. |
| Le pack se crée mais reste vide / erreur Vulkan dans le journal | Mettez à jour le pilote de la carte graphique ; ouvrez Upscayl seul pour vérifier qu'il fonctionne. Sur un PC portable à deux cartes, choisissez la carte dédiée dans les réglages d'Upscayl. |
| La barre d'actions ou les cinématiques restent pixelisées | Le pack date d'avant leur ajout (5 décembre 2026) : recréez-le avec **Décors**, **Cinématiques** et **Barre d'actions** cochés (même modèle) ; pour la barre seule, bouton **+ barre d'actions** sur la ligne du pack. Vérifiez aussi la case **Barre d'actions**. |
| Mon image n'apparaît pas en jeu | Nom exact (`LOC01.png`, pas `LOC01_upscayl…png`) ; dossier `mods\<nom>\hd\` ; mod coché ; **Pack HD** et **Décors** cochés ; filtre autre que CRT ; image en 16:10. |
| L'image est décalée ou « bave » autour des personnages | Le cadrage a changé (recadrage, bordure, ratio). Repartez de l'export et gardez l'image entière. |
| Une couture verticale au milieu d'une pièce qui défile | Les morceaux `A`/`B`… n'ont pas été traités pareil ; refaites-les avec le même outil et la même taille. |
| Rectangle autour d'un objet (lampe, balancier de l'horloge…) | Le décor d'origine a un trou sous l'objet, ou l'objet remplace un morceau du décor. Pack retouché à la main : `png_alpha=1` dans `mod.ini`, fond de l'objet effacé dans la planche HD, trou bouché dans le décor HD ([section I](#i-personnages-et-objets-hd-sprites), « Limites connues »). |
| Personnages et objets restent pixelisés | Le pack n'a pas (encore) les sprites HD : bouton **+ sprites HD** sur sa ligne ([section I](#i-personnages-et-objets-hd-sprites)) ; vérifiez **Personnages et objets**. Les textes restent toujours ceux du jeu. |
| Un rectangle ou une teinte différente autour d'un objet | Décors et sprites faits avec deux modèles différents : refaites les sprites avec le modèle des décors, dans le même mod. |
| Le chargement des pièces est lent, le jeu prend beaucoup de mémoire | Les images au-delà de 2560×1600 coûtent de la mémoire sans gain visible : restez en ×4 (1280×800) ou ×8. |
| Je veux revenir à l'original | Décochez **Pack HD** (ou F10 / F12 en jeu) ; ou renommez le dossier du mod avec un `_` devant. |

Pour tout le reste : [guide complet, section Dépannage](GUIDE.md#16-dépannage) et [détails
techniques des mods](MODS.md).

---

## Partager son pack ?

Les images agrandies sont **dérivées des décors du jeu**, qui restent la propriété de leurs auteurs.
C'est pour ça que le projet ne distribue aucune image et que tout est fabriqué à partir de **votre**
copie. Gardez vos packs pour vous ; pour en faire profiter quelqu'un, partagez plutôt **la méthode**
(outil, modèle, réglages) : chacun le refera en quelques minutes avec sa propre copie.
