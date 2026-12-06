# Analyse du jeu : TUCKER.EXE et ses fichiers

🇫🇷 Français · 🇺🇸 [English](ANALYSE.en.md) · Vue d'ensemble : [documentation technique](TECHNIQUE.md)

> **D'où vient ce document.** C'est le carnet de rétro-ingénierie tenu pendant l'étude du jeu, avant et
> pendant la recompilation : désassemblage de `TUCKER.EXE` (Ghidra, désassembleur maison), lecture des
> fichiers de données, comparaison avec le jeu original sous DOSBox. Il est publié tel quel, à
> quelques corrections près.
>
> - Quand il parle **du « moteur »** (marche de Bud, interpréteur x86 en Python, `tucker/core/…`), il
>   s'agit du **prototype `tucker-viewer`**, une réimplémentation en Python écrite d'abord pour comprendre
>   le jeu. La recompilation actuelle, elle, **exécute le code d'origine** : elle n'a pas besoin de
>   reproduire ces comportements, ils viennent tels quels de `TUCKER.EXE`.
> - Les adresses sont celles de la **version française** du CD. Les autres versions ont un `TUCKER.EXE`
>   au code décalé (voir [documentation technique, § Versions](TECHNIQUE.md#7-les-versions-du-jeu)).
> - Les fichiers cités dans `extracted\pe\` (désassemblage, graphe d'appels, outils) sont des
>   fichiers de travail locaux, **non publiés** : ils dérivent de l'exécutable du jeu.
> - Aucun code du jeu, aucune image ni aucun son n'est reproduit ici : seulement des adresses, des
>   formats, des comportements et de courtes citations de textes, utiles à l'interopérabilité et à la
>   préservation.

Les adresses sont des **adresses linéaires LE** : l'objet 1 (code) est à 0x10000 et l'objet 2 (données) à 0x40000. Ce sont aussi les adresses de `extracted\pe\TUCKER_flat.exe` dans Ghidra.
Conventions : les noms entre guillemets (« loadFile ») sont donnés par moi. Les arguments suivent la convention Watcom **EAX, EDX, EBX, ECX**. Ghidra les affiche à tort en `param_n` et `extraout_ECX`.

## 1. Contenu du CD

Le CD (image ISO de 591 Mo) contient 5 841 fichiers, rangés surtout dans `TUCKER\`.

| Ext. | Nombre | Rôle |
|---|---|---|
| WAV | 4 758 | voix `SPEECH\SAM####.WAV` (4 196), musiques `MUSIC\`, effets `FX\` |
| SPR | 654 | sprites `SPRITES\A##_##` (Bud), `C##_##` (personnages), autres |
| PCX | 317 | décors, masques de déplacement, interface : tous en 320×200, 8 bits |
| C | 28 | **pas du C** : tables et scripts texte (voir §5) |
| FLC/FLR/PIC | 16 | animations de l'intro (`INTRO.EXE`) |
| DIG | 9 | pilotes son Miles AIL 3.02 (SB, SB Pro, SB16, GUS…) |
| EXE | 5 | `TUCKER.EXE` (le jeu), `INTRO.EXE`, `SETSOUND.EXE`, `INSTALL.EXE`, `DOS4GW.EXE` |
| DTA/DAT/CFG/INI/TXT | 7 | `CHARSIZE.DTA`, `TUCKER.CFG`, `DIG.INI`, `INFOBAR.TXT`… |

L'exécutable principal est **`TUCKER\TUCKER.EXE`** (284 677 octets). `TUCK.BAT` et `BUD.BAT` le lancent après `INTRO.EXE`.

## 2. Format binaire et connexion REA/Ghidra

- Il commence par un en-tête MZ dont `e_lfanew` vaut 0x2A50. À cet offset se trouve un en-tête **LE (Linear Executable)** : 32 bits protégé, lancé par l'extendeur **DOS/4GW**. Le compilateur est **Watcom C/C++32** : la chaîne « WATCOM C/C++32 Run-Time system … 1988-1994 » suit le point d'entrée.
- L'en-tête LE décrit 53 pages de 4 Ko, sans table de noms ni infos de débogage.
  - Objet 1 : code, base 0x10000, taille 0x2DA9A, 32 bits.
  - Objet 2 : données, base 0x40000, taille 0x12330. La pile est en haut de cet objet (ESP = obj2:0x12330).
  - **Point d'entrée : obj1:0x1E318, soit 0x2E318** (`_cstart_` de Watcom).
  - 8 389 relocations, toutes de type « offset 32 bits interne ».
- **REA refuse le LE** (`unsupported LE executable in MZ image`), alors que Ghidra 12.2 est disponible dans REA. J'ai donc écrit `extracted\pe\outils\le2pe.py`. Il reconstruit l'image mémoire, applique les relocations et emballe le tout dans un PE32 plat. REA/Ghidra le chargent toujours à la base 0x1000, ce qui m'a amené à placer les sections à RVA = base LE − 0x1000 : les adresses Ghidra sont ainsi égales aux adresses LE.

## 3. Architecture

```
_cstart_ 0x2E318 ──► __CMain 0x37474 ──► main 0x12300 (EAX=argc, EDX=argv) ──► exit 0x28892
main 0x12300
 ├─ souris(0) 0x113E0 ............ int386(0x33) fn 0 : absent → « NO MOUSE DRIVER DETECTED »
 ├─ malloc(0x563650) 0x10010 ..... un seul bloc de 5,6 Mo, découpé en ~18 zones fixes
 │                                 (+0x15E00 tampon de chargement [0x46858], tampons décor, sprites…)
 ├─ initSon 0x114D4 / timer 0x12274 : AIL_register_timer(0x12250) + AIL_set_timer_frequency(46 Hz)
 ├─ getVideoMode 0x10098 ......... int386(0x10) AH=0Fh, mémorisé dans [0x4FD0C]
 ├─ initJeu 0x12528 .............. tucker.cfg, infobar.txt, textes .enc/.c, nofiles.dta
 ├─ setVideoMode(0x13) 0x10064 ... int386(0x10) AH=0 : VGA 320×200×256
 ├─ boucleJeu 0x129DC
 └─ arrêt du timer 0x122C8, restauration du mode vidéo, arrêt du son 0x11598, free 0x10040
```

Le **code du jeu** occupe environ 0x10010–0x27200. Au-delà se trouvent la bibliothèque C Watcom et **Miles AIL 3.02**. Tous les `int 21h` (48 sites) et `int 31h` (DPMI, 30 sites) en dur sont **dans ces bibliothèques** (adresses ≥ 0x27D98). Le code du jeu ne contient aucune instruction `int` : il passe par **`int386(n, &in, &out)` à 0x27D03**, qui aboutit au répartiteur `_DoINTR` (0x377CC, une instruction `int` pour chacune des 256 valeurs), ou par la bibliothèque C.

| Service | Fonction | Détail |
|---|---|---|
| Souris int 33h | `0x113E0`(fn=EAX, &x=EDX, &y=EBX, &boutons=ECX) | fn 0 = reset/détection, 3 = position+boutons, 4 = placer le curseur. `0x113A8` vérifie le vecteur 33h (int 21h AX=3533h). |
| Clavier | `0x10D30` → `_bios_keybrd` 0x28B43 (int 16h) | renvoie le *scancode* (AX>>8) |
| Vidéo int 10h | `0x10064` (mode), `0x10098` (lecture du mode) | |
| Palette VGA | `0x10204` | `outp(0x3C6,0xFF)`, `outp(0x3C8,i)`, `outp(0x3C9,r/g/b)` |
| Palette entière | `0x10CCC` | 256 entrées depuis R `0x46010`, G `0x46210`, B `0x46410` |
| Fondus | `0x1053C` (entrée), `0x1062C` (sortie) | ±5 par pas et par composante |
| Mémoire vidéo 0xA0000 | `0x10D88` (affichage), `0x10820` (effacement) | copie 200 lignes × 320 depuis un **tampon de travail large de 640 px** (pas de 0x280) |
| Copie de rectangle | `0x112DC`, `0x1133C` | destination ou source de pas 640 |
| Sprite RLE | `0x10F18`(dst=EAX, src=EDX, w=EBX, h=ECX) | voir §4.3 |
| Timer | callback `0x12250` | `[0x46634]++` (rythme des images), `[0x46804]++` |

### Boucle principale `0x129DC`

Une boucle interne s'exécute une fois par « tick » logique, et une boucle externe gère le rendu et les entrées :

1. **Rythme** : `[0x46808]` compte les ticks. Après `[0x4228C]` ticks, la boucle attend que le timer à 46 Hz `[0x46634]` rattrape son retard.
2. **Entrées** : souris `0x13560` (int 33h fn 3), défilement et curseur.
3. **Logique** :
   - fondus d'ouverture (`[0x4ECB8]`) ;
   - script de cinématique si `[0x4FB34]` (`0x21BA8` puis l'interpréteur `0x20A00`) ;
   - animation de Bud `0x17B80`, personnages `0x19200` et `0x19100`, objets `0x200E4` et `0x16C78` ;
   - changement de lieu `0x178C4` si `[0x47A24]` a changé ;
   - panneau d'interface en mode 0x8C (hauteur de jeu de 140 lignes).
4. **Rendu** : copie du décor (`[0x46890]`, image animée si `[0x42290+lieu*4]` ≥ 4), objets `0x16DE0`, sprites `0x1A4A8` dans le tampon de 640 px, curseur, textes, puis `0x10D88` qui envoie le tout vers 0xA0000.
5. **Clavier** `0x10D30` :
   - P (0x19) → pause (`0x25CC0` et `0x25D20`). Elle s'arrête sur un nouvel appui de P ; les touches 1 à 5 y sont lues.
   - En mode débogage (`[0x46714]` ≠ 0) :
     - F1 « next location » ;
     - F2 : affichages ;
     - F3 « object number » ;
     - F4 : quitter ;
     - F5 à F10 : force l'animation de Bud n° 1 à 6 ;
     - Échap : `0x2693C`, puis sortie.
6. Fin quand `[0x4681C]` vaut 1 (quitter) ou `[0x47990]` vaut 1 (victoire : `congrat.pcx`).

## 4. Lecture des fichiers et formats

### 4.1 Chargement générique : « loadFile » `0x100CC`(dest=EAX, niveau=EDX)

- Le nom est préparé à l'avance dans le tampon global **`0x41F68`** par `strcpy` (0x27D1E). Les chiffres y sont souvent réécrits octet par octet.
- Si `niveau > [0x46718]` (le premier octet de `tucker.cfg`), le chemin est préfixé par celui du CD `[0x46720]` = « X:\tucker\ », avec X = `tucker.cfg[1]` + 0x40.
- La fonction enchaîne `open(O_BINARY)` 0x27D74, `read` 0x27FC2 (int 21h) et `close` 0x280D5. Elle renvoie la taille lue, aussi rangée dans `[0x46614]`.
- L'écriture est `0x10184`(src=EAX, taille=EDX).

### 4.2 PCX : « loadPCX » `0x10864`(dest=EAX, mode=EDX)

- `fopen(nom,"rb")`, puis les **128 octets d'en-tête sont sautés sans être lus**. Le format est ZSoft v5, 8 bits, 1 plan, **toujours 320×200** (vérifié sur les 317 PCX).
- RLE PCX : un octet ≥ 0xC0 donne `n = octet − 0xC0` répétitions de l'octet suivant, sinon c'est un pixel littéral. Le décodage s'arrête à 64 001 octets (0xFA01).
- Si `mode ≠ 0` : `fseek(-768, SEEK_END)`, puis lecture de 256 × RGB sur 8 bits, ramenés à 6 bits (`>>2`) pour le DAC dans `0x46010/0x46210/0x46410`. Le marqueur 0x0C qui précède la palette est ignoré. Avec `mode = 2`, le son est entretenu pendant la lecture (`0x12208`).
- En cas d'échec : écran noir, puis « READ ERROR READING FILE: » suivi du nom, puis `exit`.

### 4.3 Décors : `0x1383C` et `0x13A28`(x=EAX, type=EDX)

- `[0x42290 + lieu*4]` donne le nombre d'images du lieu (1 à 4). Les noms sont **`locNN.pcx`** ou **`locNNa/b/c/d.pcx`**, plus les masques **`pathNN[a|b].pcx`**.
- Chaque PCX est décodé dans le tampon de chargement, puis copié ligne par ligne (`[0x4FD04]` = 140 lignes, ou 200 au-delà du lieu 0x48) dans le **tampon de travail de 640 px** `[0x4685C]` en x = 0 ou 320. Les masques `path` vont dans `[0x4689C]`.
- Chaque panneau de 320×140 (0xAF00 octets) est ensuite archivé dans `[0x4688C]` aux positions +0, +0xAF00, +0x15E00 et +0x20D00. Ce sont les images que la boucle fait alterner pour les décors animés.
- **Rôle des calques (vérifié dans `0x1383C` et `0x129DC`)** :
  - 1 image : `locNN.pcx` + `pathNN.pcx`, pièce de 320 px ;
  - 2 images : `a` en x=0 et `b` en x=320, pièce de 640 px, avec `pathNNa/b`. Le défilement n'est autorisé que dans ce cas (`0x19100`) ;
  - 4 images (lieux 15, 22, 40, 46, 52, 63, 64, 70) : pièce de 320 px ; un compteur 0..39 `[0x4FCE0]` choisit l'image `compteur/10`, donc a→b→c→d toutes les 10 images ;
  - aucun lieu n'a 3 images. `LOC15.PCX` existe à côté de `LOC15A..D` mais n'est jamais chargé.
- **Masque `path` : `0x17310`(x, y)** répond « marchable » si l'octet du masque est > 0, ou si un script force la marche (`[0x4F050]`, `[0x4FBA4]`). Aux lieux 0x1A et 0x20, il teste y−3.
  - Les valeurs 1, 2 et 255 sont donc équivalentes pour la marche.
  - Les 150 pixels à 255 de `PATH09B.PCX` (x 307–319, y 116–135) forment une bande marchable au bord droit, sans traitement particulier.
- **`ROCHPATH.PCX`** (lieu 1 seulement) est chargé à la place du 3e panneau (`[0x46800]`). Il ne sert pas à Bud : `0x221A8` déplace de petites bêtes sur ses pixels > 0, en essayant 8 directions (`0x2206C`) et en évitant les autres positions de `0x420E4…`. Le code ne distingue jamais 2 de 1.

### 4.4 Sprites `.SPR`

- Chargement des animations de Bud : `0x19F98`. Pour `aLL_NN.spr` (lieu LL, animation NN = 1..`[0x44414+lieu]`), tous les fichiers sont mis bout à bout dans `[0x4ED14]`, avec leurs offsets dans `0x4ECC4[]`.
- Les personnages utilisent `cLL_NN.spr`.
- Le format a été **vérifié sur les 654 fichiers : 17 021 images sur 17 022 se décodent exactement**. La seule exception est l'image 19 de `C24_09.SPR` : une plage transparente finale déborde de 51 pixels (2 781 au lieu de 2 730) et empiète de 3 octets sur l'image suivante. C'est sans effet visible.

```
uint32  nbImages
uint32  offset[nbImages]          ; depuis le début du fichier, offset[0] = 4 + 4*n
pour chaque image, à offset[i] :
  +0  uint16 largeur  (w)
  +2  uint16 hauteur  (h)
  +4  int16  ax       ; décalage par rapport au point d'ancrage de l'animation : IGNORÉ par le moteur
  +6  int16  ay       ; idem, IGNORÉ
  +8  int16  x        ; position absolue du coin haut-gauche (0..319, ou x dans la pièce de 640 px)
  +10 int16  y        ; position absolue du coin haut-gauche (0..199)
  +12 données RLE : 0x00, n  → n pixels transparents
                    autre b  → 1 pixel de couleur b
```

- **Rôle des 4 champs (vérifié)** :
  - Le moteur ne lit `x`/`y` (+8/+10) que dans les deux routines de dessin.
  - `0x1A4A8` (personnages, `cLL_NN.spr`) : destination = `y*640 + x + 0x4F1A8[i]`, où `0x4F1A8[i]` est un décalage par personnage, avancé à chaque image de `0x4F228[i]` (vitesse). Le découpage tient compte du défilement `[0x46854]`.
  - `0x1A0A4` (animations spéciales de Bud, `aLL_NN.spr`) : destination = `[0x4685C] + y*640 + x + [0x4ED24]`. On ajoute 320 si Bud est dans la moitié droite, plus trois corrections codées en dur : lieu 0x1D, lieu 0x3A et lieu 0x16 (pour ce dernier, y += `[0x4B558]`).
  - `ax`/`ay` (+4/+6) sont lus dans des variables locales (`[ebp-0x10]`/`[ebp-0xC]` dans 0x1A0A4, `[ebp-0x20]`/`[ebp-0x1C]` dans 0x1A4A8) puis **jamais relus**. Aucun autre code ne lit les octets +4..+7.
  - Vérification sur les données : dans les 455 fichiers où `ax`/`ay` ne sont pas nuls, `(x − ax, y − ay)` est **constant sur toutes les images du fichier**. Ce sont donc des décalages par rapport à un point d'ancrage propre à l'animation, laissés par l'outil de découpe, et le moteur se sert directement des positions absolues.
  - Aucune boîte de collision n'est stockée dans les SPR. Les zones cliquables viennent de `CHARPOS.C` et `DATA4.C`.
  - Sur les 17 022 images, `x + w ≤ 320` et `y + h ≤ 200`.
- Affichage : `0x10F18`(dst, src = image + 12, w, h) en copie simple. On utilise la variante `0x11038` si `0x4F94C[i] == 99`, et la version miroir `0x11168` sinon (retournement `0x4F96C[i]`).
- La marche de Bud **n'utilise pas de SPR**. Elle découpe des rectangles dans `bud_N.pcx`, `peg_N.pcx` ou `mac_N.pcx`, décrits par `CTABLE01.C` (voir 4.9). `0x17B80` est la machine d'état de Bud : direction, séquence CTABLE ou animation spéciale.

### 4.5 Fichiers texte `.C` / `.ENC`

- Pour chaque fichier, le jeu essaie d'abord `xxx.enc`, puis `xxx.c`. Le déchiffrement `0x124E0`(buf=EAX, len=EDX) retire 0x80 à chaque octet si `[0x41FBC]` est actif. Le CD français ne contient que des `.c`, donc du texte en clair ; les versions anglaise, allemande et espagnole livrent des `.enc` (même texte, chaque octet + 0x80).
- Structure commune :
  - des sections **`!!NN`** (numéro de lieu), repérées par `0x15ED8` ;
  - des lignes **`dw a,b,c,…`**, repérées par `0x15F70`, qui cherche « dw » jusqu'à 110 000 octets ;
  - des nombres décimaux à largeur fixe lus par `0x15DC0`(buf=EAX, offset=EDX, nbChiffres=BX). La fonction lit exactement 2, 3 ou 4 caractères :
    - un `-` donne −1 ;
    - une espace en dernière position compte comme 9 ;
    - un résultat hors de 0..10000 donne −2.
  - Les loaders **avancent d'un nombre fixe de caractères** (largeur + 1) sans regarder le séparateur. `,`, `-`, `.` ou `;` sont donc équivalents : le fichier contient `dw 04-178,040` ou `bus,014;wa+;`. Un parseur moderne doit lire **par colonnes fixes**, pas avec `split(',')`.
  - Tout ce qui suit le dernier champ lu est ignoré (commentaires `;`, `//`, texte libre).
  - Le texte est en **CP437** (é = 0x82, à = 0x85…).

Chargeurs, retrouvés par les références aux noms de fichiers :

| Fichier | Loader | Contenu |
|---|---|---|
| `INFOBAR.TXT`, `DATA5.C`, `BGTEXT.C`, `CHARNAME.C`, `CSDATA.C` | `0x12528` (init) | chargés bruts en mémoire |
| `OBJTXTn.C`, `PTnTEXT.C` | `0x12858` | textes de la partie n (le chiffre est remplacé dans le nom) |
| `DATA.C` | `0x16654` | rectangles des objets de décor dans `scrobjNN.pcx` |
| `DATA3.C` | `0x168F4` | objets ramassables par lieu |
| `DATA4.C` | `0x15FDC` | zones cliquables sans objet, et sorties |
| `CTABLE01.C` | `0x17690` | rectangles des images de Bud dans `bud/peg/mac_N.pcx` |
| `CTABLE02.C` | `0x17A00` | séquences d'animation standard de Bud |
| `ACTION1/2/3.C` | `0x18594` | règles « verbe + cible → résultat » |
| `CHARPOS.C` | `0x20354` | personnages par lieu, plus leurs listes d'animation |
| `FX.C` (nommé `fx.enc`) | `0x2578C` | ambiance sonore par lieu |
| `CHARSIZE.DTA` | `0x270EC` | 256 largeurs de caractères, vers `0x42408[]` |
| `CREDITS.TXT` | `0x2693C` | générique |

- Fichiers **non référencés** par l'exécutable : `ACTION.C`, `DATA2.C`, `EXIT.C`, `COMMON.C`, `PT1.C`, `TEST.C`, `OBJTXT.C`, `CSDATA1.C`. Ce sont des restes de développement ou des versions antérieures. Le moteur ne charge que `csdata.c`.
- Fichiers de texte libre, une entrée par ligne `\r\n` : `0x140A4`(n, buf) renvoie le début de la n-ième ligne. Les répliques sont repérées par `tpo` (base) + numéro (voir 4.8). La voix associée est `SPEECH\SAMxxxx.WAV`, avec xxxx = `(partie−1)*3000 + base + n − 1`.
- `INFOBAR.TXT` contient les verbes de la barre (Aller, Regarder, Parler, Ouvrir, Fermer, Donner, Prendre, Déplacer, Utiliser, « avec », « à »), suivis des noms de lieux.
- L'interpréteur des cinématiques est **`0x20A00`** (voir 4.8). `0x21BA8` trouve la table `!!NN`, avance jusqu'à la n-ième ligne `dw` (n = `[0x4FB34]`), puis appelle `0x20A00` tant qu'il renvoie 0. Il affiche « Table not found », « dw not found » ou « Instruction not recognised » en cas d'erreur.

### 4.6 Sauvegardes : `0x25424`(slot=EAX)

- **`savegm.NN`** fait 2 000 octets, soit 500 dwords :
  - [0..299] : drapeaux de jeu `0x47800[300]` ;
  - [300..339] : copie de `0x4B5E8` (40 dwords) ;
  - [340..459] : copie de `0x4B3C8` (120 dwords) ;
  - +0x730 : n° de lieu `[0x4680C]` ;
  - +0x734 et +0x738 : position de Bud `[0x43F0C]` et `[0x43F10]` ;
  - +0x73C et +0x740 : `[0x4B688]`.
- **`nofiles.dta`** fait 10 octets : l'octet 0 est le plus grand n° de sauvegarde, l'octet 4 la dernière utilisée.
- Relecture `0x255D0` puis `0x2572E` : drapeaux, inventaire, état des objets, lieu `[0x468C8]` et position de Bud, puis chargement du lieu. Le format est repris tel quel par `tucker/core/savegame.py`, et les fichiers restent lisibles par le jeu sous DOS.
- Menu : clic sur l'objet 30 de l'inventaire (`0x15C56`, `[0x468D4] = 2`), puis CHARGER / SAUVEGARDER / jouer / QUITTER et choix du n° (mode 3, `0x1524C`). Détail des zones dans `tucker/core/savemenu.py`.

### 4.7 Sons

- Voix : `0x11F64`(n=EAX). Le fichier est `X:\tucker\speech\samNNNN.wav`, où X est le lecteur CD et NNNN est écrit en positions 0x14 à 0x17. Il est ouvert en binaire, son en-tête WAV est lu, puis il est joué en flux par AIL.
- Musiques `music\musN.wav` (`0x11AE8`), effets `fx\fxN.wav` (`0x11784`), pilote choisi dans `DIG.INI` (Miles AIL 3.02). Volumes AIL de 0 à 127.
- **`FX.C`, lu par `0x2578E`** à chaque changement de lieu. Section `!!NN`, première ligne `dw` :
  - `nb(2)`, puis nb entrées `fx(3) volume(3) type(2)` vers `0x46CE4`, `0x46D5C`, `0x46DD4`, plus des champs selon le type :
    - type 5 : `x(3) pente(3)` vers `0x46838`, `0x4683C` (la case est notée dans `0x46830`) ;
    - types 6 et 8 : `anim(2) image(3) source(2)` vers `0x46F3C`, `0x46FB4`, `0x46EC4` ;
    - type 7 : comme 6, puis `drapeau(3) valeur(2) anim2(2) image2(3) valeur2(2)` vers `0x4702C`, `0x470A4`, `0x47194`, `0x4711C`, `0x4720C`.
  - Entre deux entrées, les caractères de contrôle sont sautés (`0x25AA4`) : la liste peut continuer sur les lignes suivantes (lieu 40 : 26 effets sur 13 lignes).
  - Type 8 : pas de fichier ; la case réutilise le son de la case n° `fx` déjà chargée, puis devient un type 6.
  - Ligne `dw` suivante (`0x25B56`), **musiques** : `nb(2)`, puis nb entrées `drapeau(3) valeur(2) musique(3) volume(3) type(2)`. Seules celles dont `0x47800[drapeau] == valeur` sont chargées, vers `0x47288`, `0x47298`, `0x472A8` (nombre dans `0x47284`). Exemple au lieu 2 : `mus9` une fois tant que le drapeau 195 vaut 0, puis `mus51` en boucle.
  - Erreurs de données conservées telles quelles : lieu 40, case 12 de type 8 qui renvoie à la case 16, pas encore chargée ; lieu 68, `///122` ; `fx226.wav` absent (lieu 54).
- **Types d'effet** :
  - lecture `0x118B0`(son, case, volume) : en boucle pour les types 2, 5 et 7 (type de la case jouée), une fois sinon ;
  - à l'arrivée (`0x25D20`, 29 premières cases) : types 1, 2, 5, et 7 si `drapeau == valeur` ; puis les musiques chargées de type > 0 (`0x11C14`, en boucle si type 2) ;
  - types 3 et 4, à chaque tick (`0x25E28`), si la case 0 ne joue pas (`[0x46644]`) : chaque effet de type 3 (ou 4) joue dans la case 0 si `rand() > 0x7E2C` (ou `> 0x7FFB`), un seul par tick. Ces tirages utilisent le même `rand()` que les personnages ;
  - type 5, à chaque tick (`0x25EEC`) : volume = volume − |x de Bud − x| × pente / 10, au moins 0 ;
  - types 6 et 7 : son lié à une image d'animation. Source 0 : animation spéciale de Bud (`[0x4ED18]` = n°, `[0x4ED1C]` = image, `0x25F74`) ; source 1 : n'importe quel personnage (`0x4F104[j]` = état, `0x4F144[j]` = image, `0x260C4`). Le type 7 met `drapeau := valeur` au départ du son, et sur `(anim2, image2)` met `drapeau := valeur2` et l'arrête (lieu 8 : `fx186` en boucle jusqu'à l'image 22 de l'animation spéciale 2). L'EXE relance le son à chaque tick tant que l'image reste affichée ; le moteur ne le déclenche qu'une fois par arrivée sur l'image ;
  - type 0 : joué seulement à la demande (`fx,NN` des scripts, colonne `fx` d'`ACTIONn.C`).
- Changement de lieu : `0x25CC0` arrête tous les effets (`0x11614`) et toutes les musiques (`0x115DC`).
- Ordre dans un tick : personnages (`0x200E4`), sons des personnages (`0x260C4`), caméra (`0x19100`), sons de Bud (`0x25F74`), …, ambiance aléatoire (`0x25E28`), volume du type 5 (`0x25EEC`).

### 4.8 Jeu d'instructions des cinématiques (`CSDATA.C`, `0x20A00`)

Mécanisme :
- Le décodage teste `P[0]`, puis `P[1]` ou `P[2]`, contre la table de lettres `0x44790` (`a b c d e f g h l m n o p r s t v w x +`).
- `N` est un chiffre de personnage (0 à 5), `NNN` un nombre à 3 chiffres, `NN` à 2 chiffres. La largeur est imposée par l'avance du pointeur `[0x4FB40]`.
- Code de retour :
  - 0 : instruction suivante dans le même tick ;
  - 1 : rend la main jusqu'au prochain tick, ou jusqu'à la fin de l'attente ;
  - 2 : fin ;
  - 3 : saut (`sse`).

| Instr. | Format | Effet | Var. |
|---|---|---|---|
| `pan` | `pan,NN` | mode du panneau d'interface (00 = barre masquée pendant la scène) | `0x468D4`, `0x468D8=1` |
| `bua` | `bua,NNN` | Bud joue l'animation spéciale NNN (`aLL_NNN.spr`) depuis la 1re image | `0x4ED18` |
| `bub` | `bub,NNN` | Bud joue la séquence standard NNN de `CTABLE02` | `0x4D7D4=0x4CE04[NNN]` |
| `buc` | `buc,NNN` | joue la liste NNN (comptée à partir de 0) des listes de Bud de `CHARPOS` : 1er nombre = fichier `aLL_NN.spr`, puis les images (à partir de 1), 99 = fin | `0x2084C` |
| `b?d` | `bsd,NN` (`bcd`) | direction de Bud : 1 = image 0x11, 2 = 0x10, 4 = 0xF, autre = 0x10 en miroir | `0x4D7D8` |
| `bof` / `bon` | — | cache / réaffiche Bud | `0x4FB48=1/0` |
| `buh` | `buh,NN` | si ≠ 0, gèle l'avance de l'animation spéciale | `0x4FCE8` |
| `bso` | `bso,NNN` | décalage X de l'animation spéciale (utilisé par `0x1A0A4`) | `0x4ED24` |
| `bus` | `bus,NNN` | Bud dit la ligne `tpo+NNN−1` de `PTnTEXT.C` (couleur 1) ; voix `samMMMM.wav` avec MMMM = (partie−1)·3000 + tpo + NNN − 1 ; bulle en (xBud, yBud−64) | `0x11F64`, `0x4EC98` (durée) |
| `buv` | `buv,NNN` | volume de la voix de Bud (127 par défaut, 2e argument de `0x11F64`) | `0x4214C` |
| `buw` | `buw,XXX,YYY` | Bud marche jusqu'à (X,Y) | `0x4B564/68`, `0x4B56C=1` |
| `bux` | `bux,XXX,YYY` | place Bud en (X,Y) sans marcher | `0x43F0C/10` |
| `cNa` | `c0a,NNN` | personnage N : liste d'animation NNN, 999 = aucune (−1). Sans `cNa`, la liste active est fixée par le code propre à chaque lieu (`0x1A78F`…) | `0x4F104[N]` |
| `cNc` | `c0c,NNN` | personnage N : redémarre sa liste d'animation (`CHARPOS`, terminée par 99) | `0x208B8` |
| `cNs` | `c0s,NNN` | personnage N dit la ligne `tpo+NNN−1`, en couleur 0xB5+N ; bulle en `ssp`, ou en `sNp` si `[0x4FBA8]` ≠ 0 | `0x4FBEC`, `0x4FBF0=N` |
| `cNv` | `c0v,NNN` | volume de la voix du personnage N | `0x42150[N]` |
| `end` | — | fin du script | retour 2 |
| `fad` | `fad,NN` | compteur de fondu : 20 = fondu au noir en 14 pas, 00 = fondu d'ouverture (voir 4.18) | `0x4ECB8` |
| `fx` | `fx,NN` | joue la case NN (comptée à partir de 0) de la liste `FX.C` du lieu : `fxF.wav`, F = `0x46CE4[NN]` | `0x118B0`, `0x4FD08` |
| `flx` | `flx,NN` | effet NN en boucle (type 2) | `0x46DD4[NN]=2` |
| `f?x` | `fsx,NN` | arrête l'effet NN s'il joue | `0x11614` |
| `fm` | — | fait clignoter l'inventaire | `0x4FBE0=50` |
| `fw` | `fw,NN` | Bud va à la zone NN du lieu (`0x14798`) ; si c'est une sortie, il la prend | `0x477F8` |
| `gfg` | `gfg,NNN,VV` | drapeau de jeu `[NNN] = VV` (300 drapeaux, sauvegardés) | `0x47800[]` |
| `gv` | `gv,NN` | enchaîne la séquence `CTABLE02` NN à la fin de la séquence courante | `0x467DC` |
| `loc` | `loc,NN` | change de lieu au tick suivant ; le script **continue** dans le nouveau lieu (le chargement `0x136DC` ne remet pas `[0x4FB34]` à 0), ex. `bof,loc,70` puis `loc,36,bon,…` | `0x468C8`, retour 1 |
| `ofg` | `ofg,NNN,VV` | VV ≠ 0 : ajoute l'objet NNN à l'inventaire (`0x16F94`) ; VV = 0 : le retire (`0x17008`) | `0x4B5E8[]` |
| `opt` | `opt,NN,{TTT,EEE}×NN` | menu de dialogue : NN choix ; texte = ligne `tpo+TTT−1` ; mène à l'entrée `dw` EEE (comptée à partir de 1) | `0x4FB64/68/84` |
| `opf` | `opf,NN,{FFF,VV,TTT,EEE}×NN` | idem, mais un choix n'apparaît que si le drapeau FFF vaut VV | idem |
| `sse` | `sse,NNN` | saute à l'entrée `dw` NNN de la table courante | `0x4FB34`, retour 3 |
| `ssp` | `ssp,XXX,YYY` | position des bulles de tous les personnages | `0x4FB5C/60` |
| `sNp` | `s0p,XXX,YYY` | position de la bulle du personnage N | `0x4FBAC/C4[N]` |
| `sp` | — | pose spéciale de Bud : tant que sa séquence a 2 parties, un compteur va jusqu'à 121 puis repart à 0 et choisit les images 0x77 à 0x7A selon la direction (`0x17B80`) | `0x467D4=1` |
| `s?c` | — | `0x4F2E8=0` ; jamais utilisé | — |
| `tpo` | `tpo,NNNN` | base des répliques (n° de ligne dans `PTnTEXT`) | `0x4FCD0` |
| `wa+` | — | attend la fin de la réplique, puis 20 ticks | `0x4FB4C`, `0x4FB44=20` |
| `was` | — | attend la fin de la réplique | `0x4FB4C` |
| `wat` | `wat,NNN` | attend NNN ticks | `0x4FB44` |
| `wsm` | — | attend que Bud ait fini de marcher | `0x4FBA0` |
| `wfx` | — | attend la fin de la dernière case jouée par `fx` (`[0x4FD08]`) | `0x467D8` |
| `wNa`/`wba` | — | attend la fin de l'animation du personnage N ou de Bud. Le pointeur n'avance pas, donc l'instruction est inutilisable et absente des données | `0x4FB54` |
| `xhr` / `xhm` | — | la caméra suit Bud (défilement = xBud − 200) / caméra normale | `0x4FCE4` |

Fréquences relevées dans `CSDATA.C` (42 mnémoniques différents) : `wa+` 1 866, `bus` 1 054, `c0s` 796, `sse` 271, `was` 247, `c1s` 174, `gfg` 147, `opt` 146, `wat` 124… Toutes ces instructions sont couvertes par le tableau.

Anomalies dans les données :
- `CSDATA.C` ligne 500 contient `bud,004`. Le nom est reconnu comme `b?d`, mais l'argument fait 3 chiffres au lieu de 2 : le pointeur tombe sur `,` et le moteur affiche « Instruction not recognised ».
- `CSDATA1.C`, non chargé, contient en plus `c0+` et `cos`.
- Un moteur moderne doit signaler ces cas sans planter.

### 4.9 Structure des tables `!!NN` (largeurs en chiffres)

- **`DATA.C`** (`!!NN` = n° de `scrobjNN.pcx`) : `id(3) xs(3) ys(3) w(3) h(3) xd(3) yd(3)`.
  - Destinations : `0x4AB94[id] = ys*320+xs`, `0x49424 = w`, `0x49BF4 = h`, `0x48484 = xd`, `0x48C54 = yd`.
  - Les deux `0` de fin sont ignorés.
- **`DATA3.C`** (`!!NN` = lieu) : `graphique(3) séquence(3) prenable(2) n°inventaire(2) drapeau(3) valeur(2) n°texte(3) xStand(3) yStand(3)`.
  - Destinations : `0x474D4`, local, `0x475C4`, `0x47614`, `0x47664`, `0x476B4`, `0x4B378`, `0x47758`, `0x477A8`.
  - La séquence (0 = aucune) désigne une suite de la table d'animation de l'EXE `0x4260C` (§4.11). Le code ne traite ni retournement ni valeur 999 : le commentaire du fichier « High=Flip, Low=Seq » ne correspond à rien dans l'EXE.
  - « Au plus 19 objets » : le chargeur s'arrête quand l'index atteint 0x13 (`0x16B8A`).
  - Les lignes mal tapées (`w 220,…`, `d 007,…`) sont sautées, car `0x15F70` cherche « dw ».
- **`DATA4.C`** :
  - En tête : `dw NN,NN`, vers `0x46714` et `0x46798`.
  - Puis, par lieu, jusqu'à 10 zones terminées par `dw -1` : `x(3) y(3) w(3) h(3) xStand(3) yStand(3) n°texte(3) curseur(2) lieuDest(2) x1(3) y1(3) x2(3) y2(3) xMarche2(3) ?(3)`.
  - Tableaux de 10 entrées, de `0x472F4` à `0x474AC`.
- **`CTABLE01.C`** (`!!00`) :
  - `dw 999,fichier,lieu` choisit la planche `bud_N.pcx` ;
  - puis `xs(3) ys(3) w(3) h(3) xOff(3) yOff(3)`, vers `0x4B694 = ys*320+xs`, `0x4B9B4`, `0x4BCD4`, `0x4BFF4`, `0x4C314`. Une valeur > 300 vaut `valeur − 500`.
- **`CTABLE02.C`** (sans section, une ligne par séquence) :
  - `nbParties(2) rotation(2) lieu(2)`, puis les n° d'image sur 4 colonnes, terminés par 999 ;
  - destinations : `0x4D124`, `0x4D444`, puis la liste `0x4C634[]` ; le début de chaque séquence est dans `0x4CE04[seq]`.
- **`ACTION1/2/3.C`** (`!!NN` = lieu), en deux parties :
  - clé : `verbe(2) typeCible1(2) cible1(3) typeCible2(2) cible2(3)`, codée en `type*1000 + n°` ;
  - résultat : `drap1(3) val1(2) drap2(3) val2(2) séqBud(3) ?(2) réplique(3) durée(2) drapÀMettre(3) valeur(2) fx(2) délaiFx(2)`, vers `0x4D9A4 … 0x4EAD4` (tableaux de 100 entrées).
- **`CHARPOS.C`** (`!!NN` = lieu) :
  - jusqu'à 8 personnages : `x(3) y(3) w(3) h(3) xMarche(3) yMarche(3) drapeau(3) valeur(2) direction(2) n°nom(3) n°description(2)`, vers `0x4F9D0 … 0x4FB10` ;
  - puis deux blocs de listes d'animation, chacun terminé par `dw -1` (loader `0x20354`) :
    - les animations spéciales de Bud vont, à plat, dans `0x4ED2C[]` (une liste par ligne, fin = 99) ;
    - celles des personnages vont dans `0x4F2EC[]`. Une ligne se termine par 99 (fin de liste) ou par **98, qui signifie « la liste continue à la ligne suivante »** : la valeur 98 est écrasée (index décrémenté), puis la lecture reprend à la ligne `dw` suivante. Exemple : le dentiste du lieu 13 a une liste de 91 images sur 4 lignes.
    - Format d'une liste : `nSPR, image1, image2, …`, avec les n° d'images comptés à partir de 1.
- **`FX.C`** (`!!NN` = lieu) : voir §4.7 (lu par `0x2578E`).

### 4.10 Interface : panneau, verbes, police, phrase

- **Police** :
  - `0x13FC0` découpe `CHARSET.PCX` en cellules de 10×10 (32 par rangée, 7 rangées, codes 0x20..0xFF dans l'ordre CP437 : é = 0x82, à = 0x85, ç = 0x87…). Chaque glyphe est compressé (`0x10DF0`) vers `[0x46868]`, avec les offsets dans `0x468DC[]`.
  - Dessin d'un caractère `0x141B0`(dst, code, pas, couleur) : 0 = transparent, 0x80 = contour conservé tel quel, toute autre valeur prend la couleur demandée.
  - `0x14384` dessine une ligne de texte avec une avance de `largeur[code]`. `CHARSIZE.DTA` contient 256 largeurs de 2 chiffres, lues par `0x270EC` vers `0x42408[]` ; `0x14144` mesure une ligne.
- **Panneau** : `0x13BCC` charge `PANEL1.PCX` (verbes écrits) si `[0x468D0]` = 0, sinon `PANEL2.PCX` (icônes). L'initialisation (`0x12554`) met `[0x468D0]` à 1 : le jeu démarre donc avec les icônes. F1 (code 0x3B, `0x18FED`) bascule entre les deux. `0x13D8C` remplit la barre de 320×60 `[0x46864]`, affichée en y = 140, selon le mode `pan` `[0x468D4]` :
  - 0 : lignes 0..49 vers 10..59, puis l'inventaire (`0x1716C`) ;
  - 1 : lignes 51..110 vers 0..59 ;
  - 2 : comme 1, plus les lignes 172..187 vers 20..35 (CHARGER / SAUVER / JOUER / QUITTER) ;
  - 3 : lignes 110..169 vers 0..59 (OK / ANNULER).
- **Verbe sous la souris** (`0x15A14`, coordonnées écran) :
  - y < 150 : 0 (Aller) ; x > 195 : 1 ;
  - avec `PANEL1`, `((y−150) div 17)·3 + x div 67`, ce qui donne la grille Aller vers / Regarder / Parler à // Ouvrir / Fermer / Donner // Prendre / Bouger / Utiliser ;
  - `PANEL2` a des zones irrégulières.
- **Phrase** (`0x14404`) sur les lignes 0..9 de la barre, couleur 1 :
  - verbe = ligne `verbe+1` d'`INFOBAR.TXT` ;
  - puis le nom de l'objet = ligne `n+1` du fichier choisi par `[0x472DC]` : 0 = `DATA5.C` (zones DATA4), 1 = `BGTEXT.C` (objets de décor), 2 = `CHARNAME.C` (personnages), 3 = `OBJTXTn.C` (inventaire) ;
  - le cas échéant, « avec » ou « à » (ligne 11, ou ligne 12 pour Donner), puis le second objet ;
  - mots séparés de 4 px, l'ensemble centré : `x = 0x9F − largeur/2`.

### 4.11 Objets de décor et inventaire

- **Partie du jeu** `[0x46814]` (`0x12858`) :
  - lieux 1–23 → 1 ;
  - 24–40, 70–72 et 79–82 → 2 ;
  - 41–69 et 73–78 → 3.
  - Elle choisit les sections de `DATA.C`, les fichiers `OBJTXTn.C`, `PTnTEXT.C` et `PANOBJSn.PCX`, ainsi que la base des descriptions d'objets `[0x4FD00]` (0xA4F, 0xA77 ou 0xA9F).
- **`DATA.C`** (`0x16654`) :
  - sections `!!P0`, `!!P1`… lues jusqu'à la première absente ; la section k décrit la planche `scrobjPk.pcx` ;
  - l'id est global à la partie, et `0x4A3C4[id]` donne sa planche ;
  - `0x16598` recompresse chaque rectangle en RLE (0 = transparent).
- **Inventaire de départ** (`0x2624C`, à chaque changement de partie `0x128EF`) : si le drapeau 219 vaut 1 (nouvelle partie `0x1280E`, ou `gfg,219,01` des scripts), il le remet à 0, vide l'inventaire et `0x4B3C8[0..49]`, donne la disquette (objet 30), puis en partie 1 ou 3 la carte (1) et les allumettes (0). La nouvelle partie met aussi le drapeau 105 à 1.
- **Visibilité** (`0x16BA8`) :
  - masqué si `drapeau > 0` et `flags[drapeau] ≠ valeur` ;
  - sinon, un objet prenable n'est visible que si `0x4B3C8[n°inventaire] = 0` ;
  - sinon visible.
- **Animation** (`0x16C78`, une fois par passage dans la boucle) :
  - la table `0x4260C` de l'EXE contient 169 suites terminées par 999 (1 323 dwords) ;
  - à chaque tick, la position avance de 1 et revient au début après la fin ;
  - la valeur **998, f, v** fait `flags[f] = v`, revient au début et masque l'objet ;
  - toute autre valeur lue devient le graphique de l'objet.
- **Dessin** (`0x16DE0`) : copie transparente dans la pièce (pas de 640) en (xdest, ydest), après le décor et avant les personnages.
- **Survol** (`0x16450`) :
  - les objets sont testés du dernier au premier ;
  - si la souris est dans le rectangle d'un objet visible, on obtient son n° de texte (`BGTEXT.C`, ligne n+1) ;
  - un objet de texte 0 arrête la recherche parmi les objets, mais les zones `DATA4` restent testées.
  - Ordre complet dans `0x15670` : personnages `0x206DC`, objets `0x16450`, zones `0x1631C`, inventaire `0x15BA0`.
- **Règles de verbe** (`0x15670`) :
  - le bouton droit passe au verbe suivant (0..8) et le verrouille ; sinon, le verbe suit la souris (`0x15A14`) ;
  - « Parler » n'accepte que les personnages ; « Donner » n'accepte que l'inventaire pour le premier objet ;
  - verbe non verrouillé et souris sur un personnage (sauf n° 0x15) → « Parler » ;
  - au lieu 63, « Aller » devient « Utiliser ».
- **Inventaire** :
  - liste `0x4B5E8`, nombre `0x4B688`, défilement `0x4B68C` (un mot) par pas de 3. Les flèches sont en x 200–211 : clic en haut si y < 175, en bas sinon ;
  - au départ : l'objet 30 (la disquette des options), plus les objets 1 et 0 en partie 3 (`0x2629D`) ;
  - icônes de 32×24 dans `PANOBJSn.PCX`, 10 par ligne (`0x16EB4`, découpées par `0x10DF0`) ;
  - elles sont dessinées par `0x170A8` (RLE, comme `0x10F18` mais avec un pas de 320) dans le tampon de la barre
    `[0x46864]` (320 de large), seulement quand la barre est redessinée (`0x13D8C`, qui appelle `0x1716C`) ; ce tampon
    est recopié à chaque image dans le tampon de la pièce à partir de la ligne 140 (`0x13C18` : 10 lignes de texte,
    puis 50 lignes, resserrées pendant l'ouverture de la barre `[0x4EC84]`) ;
  - 2 × 3 cases dessinées en (212 + 34c, 150 + 26r) (`0x1716C`) ; la zone cliquable a un pas de 36 × 25 (`0x15BA0`).
- **« Regarder »** (`0x18920`, `0x150F0`) : la réplique est dite par Bud, et sa voix porte le même numéro.
  - Zone `DATA4` : ligne 0x749 + n°texte. Si cette ligne commence par `*E`, `*M` ou `*R`, Bud dit une réplique générique 0x749 + 0x106 (resp. 0x10C, 0x119) + k, avec un compteur commun `0x47B20` (1..6 ou 1..10).
  - Objet prenable ou objet d'inventaire : `[0x4FD00]` + n°inventaire.
  - Personnage : 0x87F + n° de description `CHARPOS` (0 = pas de réplique).
  - Autres cas : table `ACTIONn.C`.

### 4.12 Bulles, voix et menu d'options

- **Voix** `0x11F64`(n, volume) : `speech\samNNNN.wav`. La bulle dure `[0x4EC98]` = `[0x420E0]` = 1 tick, prolongé tant que la voix joue (`0x19056` → `0x12208`).
- **Coupure** `0x19C8C`(texte, début, largeurMax) :
  - on ajoute des caractères tant que `largeur ≤ max`, et chaque espace mémorise (nb, largeur) ;
  - CR ou LF termine le texte ;
  - si le texte déborde, on coupe au dernier espace, et la ligne suivante commence après lui.
- **Placement** `0x19D74`(x, y, texte, couleur) :
  - largeur max = 2·min(x − défil., défil. + 320 − x), remplacée par 220 hors de [150, 180] ;
  - au plus 4 lignes, chacune centrée sur x et bornée à l'écran ; si 10·nb > y, alors y = 10·nb ; la ligne i est à y − 10·(nb − i) ;
  - couleurs : 1 pour Bud, 0xB5 + N pour le personnage N.
- **Menu d'options** `0x21EB4`, actif quand `[0x4FB64]` > 0 :
  - dessiné sur la barre, après la copie du panneau ;
  - options à partir de y = 141, x = 0, largeur max 319, lignes vers le bas ;
  - couleur 0x6C, et 0x6A pour l'option survolée ;
  - un clic saute à l'entrée `0x4FB84[i]` (`0x21DFB`).

### 4.13 Bud

- **`CTABLE01.C`** (`0x176A0`, section `!!00`) : 172 images. `dw 999,FF,LL` ouvre la planche `bud_FF.pcx`.
- **`CTABLE02.C`** (`0x17A00`) : n° d'image lus sur 3 chiffres tous les 5 caractères. Les quelques lignes coupées du fichier donnent des valeurs −2.
  - Séquences de base : 0 marche à droite, 1 debout à droite, 2 marche vers le haut, 3 debout de dos, 4 marche vers le bas, 5 debout de face.
  - La gauche est la droite en miroir (`[0x4D7F0]`).
- **Dessin** `0x12E74` → `0x11168` :
  - position x + xOff − 14, ou en miroir x − w − xOff + 14 ; ligne y − 54 + yOff (+ `[0x4B558]`) ; deux images superposées pour les séquences en 2 parties ;
  - un pixel n'est pas écrit si le décor dessous vaut ≥ 0xF8, ni s'il vaut ≥ 0xE0 sur les lignes où `ligne + yOff ≥ 0x442D4[lieu]` (le haut de Bud passe devant, le bas derrière ; test en `0x11293`) (60 aux lieux 2, 3, 9, 16, 18, 51, 54 ; 28 au lieu 1 ; 48 au lieu 64) ;
  - les couleurs hautes de la palette servent donc de calque de profondeur.
- **Pose quand Bud ne marche pas** (`0x17B80`) : `[0x4D7E4]` vaut 0 à l'arrêt, 1..4 en marche, 5 pendant une action, 6 quand Bud parle ; l'orientation est `[0x4D7D8]` (1 haut, 2 droite, 3 gauche, 4 bas). La pose est rechoisie quand `[0x4D7E4]` change ou quand la séquence se termine (999). `[0x4D7DC]` vaut 1 pendant un script CSDATA (`0x21CB6`, remis à 0 en `0x21E80`) :
  - à l'arrêt hors script, pose de face tirée au hasard : `rand() < 2000` → 0xD ; sinon `rand() < 3000` → 0xE (0x12 au lieu 57) ; sinon `rand() < 20000` → 0x12 ; sinon 6. Vérifié sous DOSBox : Bud se tourne de face dès qu'il s'arrête, même après une marche de profil ;
  - à l'arrêt dans un script, pose selon l'orientation : 3 (haut), 1 (droite), 1 en miroir (gauche), 5 (bas) ;
  - quand Bud parle : 0xF hors script ; dans un script 0x11 (haut), 0x10 (droite), 0xF (bas), 0x10 en miroir (gauche).
- La marche d'origine (`0x17B80` : vitesses, choix de direction, détours) n'est pas reproduite. Le moteur cherche un chemin en largeur sur le masque (grille de 2 px, sans couper les coins), le lisse par lignes de vue, puis Bud suit les segments (au plus 4 px en x et 2 px en y par tick).

### 4.14 Actions (ACTIONn.C), sorties, animations spéciales de Bud

- **Caméra** (`0x19100`, appelée à chaque image en `0x12B8D` ; défilement `[0x46854]`, remis à 0 à l'entrée d'un lieu en `0x194FF`) :
  - pièce à un seul décor (`0x42290[lieu]` ≠ 2) : défilement 0 ;
  - `xhr` (`[0x4FCE4]` = 1) : défilement = x de Bud − 200, sans bornes ;
  - lieu 16 avec l'animation spéciale 6 : +1 px par image tant que défilement + 200 < x, au plus 320 ;
  - sinon zone morte : si défilement + 120 > x, défilement = x − 120 (au moins 0) ; si défilement + 200 < x, défilement = x − 200 (au plus 320). Le recalage est immédiat. Exemple vérifié sous DOSBox : arrivée au lieu 3 en x = 496, défilement 296.

- **Chargement** `0x18594` : `ACTIONn.C` (n = partie), section `!!LL` du lieu, au plus 100 lignes, dans les tableaux `0x4D9A4…0x4EAD4`.
  - Une ligne contient : verbe(2) type1(2) cible1(3) type2(2) cible2(3), puis drap1(3) val1(2) drap2(3) val2(2) séqBud(3) miroir(2) entréeCSDATA(3) délai(2) drapeau(3) valeur(2) fx(2) délaiFx(2).
  - Clé : `type1·1000 + cible1 + verbe·10000 + type2·100000 + cible2·1000000`.
  - Types de cible : 0 = zone DATA4 (n° de texte), 1 = objet DATA3 (n° de texte), 2 = personnage (n° de nom CHARPOS), 3 = objet d'inventaire.
- **Exécution** `0x18BC4` : on retient la première ligne de même clé dont les deux conditions tiennent. Une condition `d < 500` exige `flags[d] == v`, une condition `d ≥ 500` exige `0x4B3C8[d − 500] == v`, et `d = 0` n'exige rien.
  - séqBud 6 : rien ;
  - séqBud < 100 : séquence CTABLE02, le champ suivant donnant le miroir ;
  - séqBud ≥ 100 : animation spéciale `[0x4ED18] = séqBud − 100`.
  - Le résultat différé est rangé en `0x4EC68…0x4EC80`.
- **Aucune ligne** : réponse par défaut `0x14B94(verbe)`.
  - Les premières répliques sont en `0x447E0` (0, 2235, 2235, 2251, 2261, 2276, 2294, 2312, 2235) et le nombre de variantes en `0x423E4`.
  - Un compteur par verbe tourne : la réplique dite est `base + compteur`.
  - « Utiliser » sur l'objet d'inventaire 6 donne 0x95B.
- **Résultat différé** `0x18EDC`, appelé quand `[0x4D7E0] == 0`, c'est-à-dire un passage de boucle sur 4 :
  - après « délai » passages, les verbes 2, 3, 4 et 8 font `flags[d] = v` ; le verbe 6 avec v = 1 ajoute l'objet `d` à l'inventaire (`0x16F94`) ;
  - puis, si l'entrée CSDATA est > 0, `[0x4FB34]` lance le script.
  - **FX** `0x18E84` : après « délaiFx » passages (0 = jamais), joue la case `fx` de `FX.C` (mêmes tableaux `0x46D5C` et `0x46E4C` que l'instruction `fx` des scripts).
- **Déroulement d'un clic** (`0x14B20`, `0x14798`, `0x14FC4`) :
  - Sur une cible du décor, Bud marche d'abord jusqu'au point de la cible : `stand` de la zone (le point cliqué si son texte vaut 0), `stand_x/y` de l'objet, `walk_x/y` du personnage, ou le point cliqué si y = 0.
  - « Aller » ne fait que marcher.
  - Sur l'inventaire, il n'y a pas de marche : « Regarder » décrit, « Donner » et « Utiliser » ouvrent la phrase à deux objets, et les autres verbes donnent la réponse par défaut.
  - « Regarder » (`0x18920`) répond sans marcher : description de zone, d'objet prenable, d'inventaire ou de personnage ; à défaut, la table ACTION (verbe 1).
- **Personnages** : un personnage CHARPOS n'est survolable que si `flags[drapeau] == valeur` (`0x206DC`).
- **Sorties** `0x14864` / `0x19299` : « Aller » (ou « Utiliser ») sur une zone dont `dest_loc > 0`. Bud rejoint `stand`, puis :
  1. il marche jusqu'à (`walk_x2`, `unk`), ou joue l'animation spéciale `walk_x2 − 900` si la valeur dépasse 800 ;
  2. le lieu `dest_loc` est chargé et Bud est placé en (`to_x`, `to_y`) ;
  3. il marche jusqu'à (`to_x2`, `to_y2`), ou joue l'animation `to_x2 − 900` ;
  4. la destination 99 est la carte (`0x195C4`, non reproduite).
- **Animations spéciales** :
  - `0x19F98` charge `aLL_01.SPR … aLL_nn.SPR` (n = octet `0x44414[lieu]`) dans une banque ; `0x4ECC4[k]` donne le décalage du fichier k, et k = 0 tombe sur le premier fichier ;
  - `0x17B80` / `0x1A0A4` jouent toutes les images du fichier une fois, à la place de Bud. Les coordonnées sont celles du sprite, avec +320 si `320 < x de Bud < 640` (exceptions codées en dur aux lieux 22, 29 et 58) ;
  - exemples : lieu 1, `A01_02` (Bud enjambe la fenêtre) ; lieu 2, `A02_01` (il descend la gouttière).

### 4.15 Personnages animés (routines propres à chaque lieu)

- **Champs par personnage i** (tableaux de dwords) :
  - `0x4F104` état = n° du fichier `CLL_ss.SPR` joué (−1 : aucun), `0x4F188` état précédent ;
  - `0x4F144` image courante (1..n), `0x4F124` nombre d'images (premier mot du fichier) ;
  - `0x4F1C8` attente avant décision, `0x4F268` ticks par image, `0x4F1E8` lecture à l'envers, `0x4F208` aller-retour ;
  - `0x4F248` « à changer quand la parole commence ou finit », `0x4F92C` position dans les listes CHARPOS, `0x4F1A8` décalage x (0 ou 320).
- **`0x200E4`, chaque tick**, pour chaque personnage :
  - une liste CHARPOS en cours avance, et 99 la termine ;
  - sinon, on appelle `0x1F594` si l'état vaut −1, si le personnage se met à parler (`[0x4EC98] > 0` et `[0x4FBF0] == i`) ou si la parole est finie alors que `0x4F248 > 0` ;
  - sinon, l'image avance (attente, vitesse, aller-retour) et `0x1F594` est appelé en fin d'animation.
- **`0x1F594`** remet ces champs à zéro, puis appelle la routine du lieu et du personnage :
  - lieu 2 : `0x1A770` ;
  - lieu 3 : `0x1AA60` (Vera, la videuse), `0x1AB58` (Tony, décalage 320), `0x1C160` (Dave) ;
  - ces routines choisissent l'état suivant d'après les drapeaux, `rand()` (`0x2E2E2`, Watcom) et la parole.
- **Lien avec les scripts** :
  - `cNa,NNN` (`0x20F05`) fixe l'état NNN (999 = aucun) ;
  - `cNc,NNN` (`0x20FA9` → `0x208B8`) joue la liste NNN de `CHARPOS.C` (fichier, images…, 99).
  - Les listes CHARPOS ne sont donc pas l'animation par défaut. Le moteur ne savait pas dessiner Vera, la videuse du lieu 3 (`C03_01…05`), qui n’y figure pas.
- **Particularités** :
  - `[0x4D7DC]` = conversation en cours, mis à 1 et à 0 par le menu d'options ;
  - `0x47B1C…0x47B3C` sont des drapeaux (199, 203, 205, 207) ;
  - le drapeau `0x4F98C` fait écrire par l'EXE le nombre d'images dans l'*état* (`0x200A3`). Le moteur reproduit ce comportement tel quel.
- **Nombre de personnages animés** : `0x44600[lieu]` (`0x1A3E5`). Les champs sont remis à zéro au chargement (`0x1A3F0`, y compris `0x4F228`, `0x4F94C` et `0x4F9B0`).
- **Exécution plutôt que traduction** : le répartiteur `0x1F594` et la centaine de routines de `0x1A770` à `0x1F594` sont exécutés tels quels.
  - `tucker/core/x86.py` est un interpréteur 32 bits limité aux instructions de ce code Watcom. Le décodage a été comparé au désassemblage : même longueur pour les 4 898 instructions de la zone.
  - Le code vient de l'EXE de l'utilisateur, relogé au lancement par `LEImage.relocated()`.
  - `tucker/core/exe_routines.py` recopie l'état du moteur dans la mémoire émulée avant l'appel, puis le relit après :
    - recopiés : drapeaux `0x47800[300]`, inventaire `0x4B3C8`, lieu, position de Bud, parole `0x4EC98`/`0x4FBF0`, script en cours `0x4D7DC`, animation spéciale `0x4ED18`, champs des personnages ;
    - relus : les mêmes, plus `0x4FCD8`, `0x4F98C` et le script demandé `0x4FB34`.
  - Appels interceptés : `0x208B8` (liste CHARPOS, en Python) et le pilote son (`0x118B0` jouer, `0x11614` arrêter, `0x11D78` volume), changés en événements. `[0x41F90] = 0` neutralise la partie native.
  - `rand()` (`0x2E2E2`) s'exécute nativement (LCG Watcom ×0x41C64E6D + 0x3039).
- **Validation** : les routines des lieux 2 et 3 traduites à la main donnent exactement les mêmes états que l'exécution émulée sur 1 000 ticks, à graine égale. Les 82 lieux s'exécutent sans erreur.
  - Les personnages absents en début de partie le sont d'après leurs drapeaux (exemple : lieu 4, Mr Pastry seulement si le drapeau 9 vaut 2).
- **Comparaison avec le jeu sous DOSBox (lieux 1 à 3)** : partie jouée de la chambre jusqu'à Seedy street. Les captures natives de DOSBox (Ctrl+F5, PNG indexé 320×200) sont comparées au rendu du moteur, pixel par pixel. Les personnages sont identifiés en ne comptant que les pixels du sprite qui diffèrent du décor nu (certaines images, comme `C03_14` n° 2, sont déjà peintes dans le décor).
  - Lieu 1 : même départ (160, 125) et mêmes points d'arrêt (« Aller lit » ; lavabo en 115, 101). Écarts corrigés : la pose à l'arrêt (4.13) et le panneau de départ (4.10).
  - Lieu 2 : arrivée en (220, 112) ; décor, linge animé et Mr Pastry (`C02_01`) identiques au pixel. Les images 7 = 1 et 5 = 3 de `C02_01` sont les mêmes : l'image 7 n'est jamais affichée (fin d'animation à `num_frames − 1`, 0x200E4).
  - Lieu 3 : arrivée de Bud en x = 496, pieds en y = 120 dans les deux versions. Écart corrigé : la caméra (4.14). Vera (`C03_01…05`, surtout l'état 5), Tony (+320, états 6, 10 et 11) et Dave (`C03_14` / `C03_15`, environ 60/40) ont les mêmes états et les mêmes proportions que l'exécution émulée.
  - Souris de DOSBox (souris non capturée, `autolock=false`) : position absolue, x_jeu = 10 + 1,754·(x − 170) et y_jeu = 3 + 0,882·(y − 182), en coordonnées d'écran de l'outil. Un clic doit durer environ 0,25 s pour être vu par le jeu.

### 4.16 Carte de la ville (`0x195C4`)

- Ouverture :
  - sortie vers le lieu 99 (`0x19411`, avec `[0x4FCF8] = 1` : « depuis une sortie ») ; lieux 3, 9, 16, 19, 20 et leurs équivalents 65, 66, 61, 62, 68 ;
  - « Utiliser » l'objet 1 (la carte) dans l'inventaire (`0x15CE8`), si la table `0x42170[lieu]` vaut 1. Les lieux 41 à 52 s'y ajoutent quand le drapeau 223 est mis (`0x23F95`, et au chargement d'une sauvegarde). Sinon Bud répond la réplique `0x8BB` (2235).
- Image : `map2.pcx` (carte vierge), où `0x19530`(x, y, l, h) recopie des rectangles de `map1.pcx` :
  - drapeau 7 > 0 : (0, 0, 140, 86) ; > 1 : (0, 60, 122, 120) ; > 2 : (122, 114, 97, 86) ; = 4 : (140, 0, 88, 125) ;
  - drapeau 120 = 1 : (220, 0, 100, 180).
- Zones (bornes strictes, coordonnées écran), nom = ligne d'`INFOBAR.TXT` en couleur 0x60, placé comme une bulle (`0x19D74`) à (souris x + 8, souris y − 10) :

  | Zone | Condition | Ligne | Lieu (partie 1 / 2-3) | Bud |
  |---|---|---|---|---|
  | 30 < x < 86, 36 < y < 86 | drapeau 7 > 0 | 13 Seedy street | 3 / 65 | (620, 130) |
  | 60 < x < 120, 120 < y < 170 | drapeau 7 > 1 | 14 centre commercial | 9 / 66 | (344, 120) |
  | 160 < x < 210, 110 < y < 160 | drapeau 7 > 2 | 15 Parc | 16 / 61 | (590, 130) |
  | 150 < x < 200, 20 < y < 70 | drapeau 7 = 4 ou 6 | 16 Musée | 20 / 68 | (20, 130) |
  | 240 < x < 290, 35 < y < 90 | drapeau 120 = 1 | 17 Quais | 19 / 62 | (20, 124) |
  | 135 < x < 185, 170 < y < 200 | toujours | 18 Retourner | lieu actuel | voir dessous |

- « Retourner » : depuis une sortie, Bud se place selon le lieu quitté (3/65 : (620, 130) ; 9/66 : (344, 120) ; 16/61 : (590, 130) ; 20/68 : (20, 130) ; sinon (20, 124)). Depuis l'inventaire, il garde sa position. Dans les deux cas le lieu est rechargé (`[0x468C8]`).
- Arrivée depuis une sortie au lieu 9 : animation spéciale 2 de Bud ; au lieu 66 : animation 1 (`0x19B7E`).
- Pendant la carte le jeu ne tourne plus : fondu d'ouverture en 14 pas (`0x1053C`), boucle jusqu'au clic sur une zone, fondu de fermeture.

### 4.17 Code propre à chaque lieu (`0x24C8C`)

- Appelé à chaque tick depuis la boucle (`0x12DF7`) : une suite de `cmp [0x4680C], n` mène à 46 routines, pour les lieux 1-6, 9-16, 19, 21, 22, 24-36, 38, 41-44, 49, 52, 53, 57, 58, 61, 63-66 et 70. Le lieu 14 est appelé sous condition.
- Ces routines lisent et écrivent directement les variables du jeu :
  - drapeaux `0x47800 + 4n` (beaucoup de « globales » sont des drapeaux : `0x47A3C` = drapeau 143) ;
  - zones (`0x472F4`…, 10 par lieu) ;
  - cases FX (volume `0x46D5C`, type `0x46DD4`) ;
  - table de profondeur de Bud `0x442D4` et table de la carte `0x42170` ;
  - but de marche `[0x4B56C]` ; script demandé `[0x4FB34]` ;
  - DAC (`0x10270`, `0x103F8`) et masque de marche (`0x13A28`, ex. `PATH02B` au lieu 2) ;
  - init du lieu `[0x4FBF4]`, remis à 0 au chargement.
- Certaines dessinent directement dans le tampon 640 `[0x4685C]` à partir des graphiques de `DATA.C` :
  - tampon `[0x48480]` rempli par `0x16598`, planche par planche et id croissant ; chaque rectangle est compressé par `0x10DF0` (octet ≠ 0 copié, suite de 0 → `0, n`, coupée au-delà de 200) ;
  - tables par id (`0x16654`) : décalage `0x4AB94`, x `0x48484`, y `0x48C54`, largeur `0x49424`, hauteur `0x49BF4`, planche `0x4A3C4` ;
  - lieu 6 : le rideau de la scène (graphique 238, 8 × 51 sans pixel transparent) est recopié bande par bande par `0x2279C` et `0x22880` selon le drapeau 27.
- Le moteur moderne les exécute telles quelles dans son émulateur x86 (`tucker/core/x86.py`, mémoire partagée avec les personnages `0x1F594`) ; les appels graphiques et sonores sont interceptés et renvoyés au moteur.
- Lieu 70, terminal :
  - scancode `[0x4EC8C]` traduit par la table `0x41FF8`, 19 caractères au plus, Retour arrière `0x0E`/`0x53`, Entrée `0x1C` ;
  - les 16 premiers caractères sont comparés à la ligne 24 d'`INFOBAR.TXT` (« GRAND PANTALON JAUNE ») ;
  - résultat dans le drapeau 143 (1 = juste, lignes 25-26 ; 2 = faux, lignes 27-28), puis script 1.

### 4.18 Fondus, pause et aide

- Fondus (`0x12A5B`, pas `0x1053C` / `0x1062C`) : compteur `[0x4ECB8]`, + 1 par tick.
  - c < 16 et c > 1 : chaque composante du DAC + 5 (6 bits) vers la couleur voulue ; le chargement d'un lieu met c = 0, soit 14 pas.
  - 19 < c < 34 : − 5 par composante. Une sortie fait un fondu au noir avant le chargement ; la carte s'ouvre et se ferme de même.
- Pause : touche P (sauf au lieu 70), `[0x467B0]`.
  - Tous les sons s'arrêtent et la barre affiche la ligne 36 « EN PAUSE ».
  - Les touches 1 à 5 rejouent les 5 dernières répliques `bus` de Bud (historique `0x467B8`…).
  - P relance le jeu et les sons.
- Aide F3 (`0x26ECC`) : active seulement si le 2e nombre de l'en-tête de `DATA4.C` est ≠ 0. La version livrée a `dw 00,00`, donc pas d'aide.
  - Étapes : 0 → 1 (drapeau 3), → 2 (12), → 3 (20), → 4 (9), → 5 (23) ; drapeau 19 → 6 (fin).
  - L'aide est prête après 1 500 ticks dans l'étape. Si la souris ne bouge plus depuis 1 000 ticks, la barre affiche la ligne 29 (« Appuyez sur F3 »).
  - F3 affiche la ligne 30 + étape.

## 5. Limites

- La décompilation Ghidra ne connaît pas la convention Watcom : les arguments ont été relus dans l'assembleur, fourni dans `extracted\pe\dis.txt`. REA est en lecture seule sous Windows, donc aucune fonction n'a pu être renommée dans Ghidra.
- `fw` et `sp` sont maintenant décrits ; le comportement de `sp` a été relu dans `0x17B80`, celui de `fw` dans `0x14798`.

Fichiers de travail produits localement dans `extracted\pe\` (non publiés) : `TUCKER_flat.exe`, `dis.txt` (désassemblage complet), `callgraph.txt`, `procs.txt`, `strings.txt`, `decompile\*.c` (sortie Ghidra via REA), `rea_evidence.json` (preuves REA), `outils\` (le2pe.py, dis.py, show.py, pseudo.py).
