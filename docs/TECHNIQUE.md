# Documentation technique : ce qu'on sait du jeu, comment marche la recomp

🇫🇷 Français · 🇺🇸 [English](TECHNIQUE.en.md) · Pour jouer : [guide complet](GUIDE.md)

Cette page rassemble ce que l'étude du jeu et la recompilation ont appris de *Bud Tucker in Double
Trouble* : son exécutable, ses fichiers, sa boucle de jeu, et la façon dont le projet le fait tourner
nativement. Elle sert de porte d'entrée : le détail complet des formats et des routines est dans
**[l'analyse du jeu](ANALYSE.md)** (le carnet de rétro-ingénierie), le détail du code dans les
commentaires de `runtime/` et `tools/`.

> Aucun code, aucune image ni aucun son du jeu n'est publié : seulement des adresses, des formats et des
> comportements. Le C traduit est généré sur le PC du joueur, à partir de **sa** copie, et reste dans
> `build/`.

## Sommaire

- [1. Où trouver quoi](#1-où-trouver-quoi)
- [2. L'exécutable](#2-lexécutable)
- [3. Le jeu tourne comment ?](#3-le-jeu-tourne-comment-)
- [4. Les fichiers du jeu](#4-les-fichiers-du-jeu)
- [5. Comment marche la recompilation](#5-comment-marche-la-recompilation)
- [6. Les adresses nommées](#6-les-adresses-nommées)
- [7. Les versions du jeu](#7-les-versions-du-jeu)
- [8. Ce que le projet ajoute par-dessus](#8-ce-que-le-projet-ajoute-par-dessus)
- [9. Curiosités trouvées en chemin](#9-curiosités-trouvées-en-chemin)
- [10. Ce qui reste à comprendre](#10-ce-qui-reste-à-comprendre)

---

## 1. Où trouver quoi

| Je cherche… | Où |
|---|---|
| Le format d'un fichier (PCX, SPR, `.C`, sauvegardes, sons) | [ANALYSE.md, § 4](ANALYSE.md#4-lecture-des-fichiers-et-formats) |
| Le langage des cinématiques (`CSDATA.C`, 42 instructions) | [ANALYSE.md, § 4.8](ANALYSE.md#48-jeu-dinstructions-des-cinématiques-csdatac-0x20a00) |
| Ce que fait une adresse du jeu | [ANALYSE.md](ANALYSE.md) (recherche par adresse) et `runtime/addr_fr.h` |
| Comment le x86 devient du C | `tools/recomp.py` (en-tête), [§ 5](#5-comment-marche-la-recompilation) |
| Le processeur, DOS, le son émulés | `runtime/cpu.h`, `dos.c`, `machine.c`, `ail.c`, `audio.c` |
| Le pack HD et les mods | [MODS.md](MODS.md), [TEXTURES.md](TEXTURES.md), `runtime/hd.h`, `runtime/sprites.h` |
| `settings.ini`, options de ligne de commande | [SETTINGS.md](SETTINGS.md) |
| Ce qui est prévu | [Feuille de route](ROADMAP.md) |

---

## 2. L'exécutable

| | |
|---|---|
| Fichier | `TUCKER\TUCKER.EXE`, 284 677 octets (version française) ; `INTRO.EXE` pour l'intro |
| Format | MZ + **LE** (*Linear Executable*) : programme 32 bits en mode protégé, lancé par l'extendeur **DOS/4GW** |
| Compilateur | **Watcom C/C++32** (bibliothèque 1988-1994) ; arguments passés dans EAX, EDX, EBX, ECX |
| Mémoire | modèle plat : code à `0x10000` (objet 1), données à `0x40000` (objet 2), écran VGA à `0xA0000` |
| Point d'entrée | `0x2E318` (`_cstart_` de Watcom) → `main` à `0x12300` |
| Relocations | 8 389, toutes « offset 32 bits interne » : toute adresse de code absolue est une relocation |
| Bibliothèques | C Watcom et **Miles AIL 3.02** (son), au-delà de `0x27200` ; le code du jeu n'a aucune instruction `int` |
| Taille traduite | `TUCKER.EXE` : 960 fonctions ; `INTRO.EXE` : 540 |

Le jeu demande la VGA 320×200 en 256 couleurs (mode 13h), une souris (int 33h), et lit ses voix
directement sur le CD (`X:\tucker\speech\`).

Détails : [ANALYSE.md, § 2 et 3](ANALYSE.md#2-format-binaire-et-connexion-reaghidra).

---

## 3. Le jeu tourne comment ?

```
main 0x12300
 ├─ souris, un seul malloc de 5,6 Mo découpé en ~18 zones fixes
 ├─ son (Miles AIL) + minuteur à 46 Hz (rappel 0x12250 : compteur de tics)
 ├─ tucker.cfg, infobar.txt, textes .c/.enc, nofiles.dta
 ├─ mode VGA 13h (320×200×256)
 ├─ boucle de jeu 0x129DC  ◄── tout se passe ici
 └─ arrêt du minuteur, du son, retour au mode texte
```

Une image de jeu, dans la boucle `0x129DC` :

1. **Cadence** : la boucle attend que le minuteur à 46 Hz ait avancé d'assez de tics (attente active
   dans l'original : voir [§ 5](#attentes-actives--le-jeu-dort-au-lieu-de-tourner)).
2. **Entrées** : souris (int 33h), clavier.
3. **Logique** : fondus, cinématique en cours (interpréteur `0x20A00`), Bud (`0x17B80`), personnages
   (`0x200E4`), objets animés, changement de lieu, code propre au lieu (`0x24C8C`).
4. **Rendu** dans un tampon de **640 pixels de large** (la pièce entière) : décor, objets, personnages,
   Bud, curseur, textes ; puis copie d'une fenêtre 320×200 vers l'écran, défilement compris.

Quelques mécanismes à connaître :

- **Profondeur par la palette** : Bud passe derrière un élément du décor quand le pixel du décor
  dessous a un indice de couleur ≥ `0xF8` (ou ≥ `0xE0` sous une ligne propre à chaque lieu). Les
  couleurs hautes de la palette servent de calque de profondeur. ([§ 4.13](ANALYSE.md#413-bud))
- **Masques de marche** : `pathNN.pcx`, même taille que le décor ; un octet > 0 = marchable.
- **Pièces larges** : deux décors côte à côte (`LOCxxA` + `LOCxxB`, 640 px) avec défilement ; les
  lieux à **4 images** (`A` à `D`) sont des décors **animés**, pas des pièces larges.
  ([§ 4.3](ANALYSE.md#43-décors--0x1383c-et-0x13a28xeax-typeedx))
- **300 drapeaux de jeu** (`0x47800`) : tout l'état de l'aventure, sauvegardé tel quel.
- **Trois parties** : lieux 1–23 ; puis 24–40, 70–72 et 79–82 ; puis 41–69 et 73–78. Chaque partie a
  ses fichiers de textes, d'objets et d'actions.

---

## 4. Les fichiers du jeu

| Fichiers | Ce que c'est | Détails |
|---|---|---|
| `LOCnn[a-d].PCX` (122) | décors des pièces, 320×200, 8 bits, RLE PCX | [§ 4.2, 4.3](ANALYSE.md#42-pcx---loadpcx--0x10864desteax-modeedx) |
| `PATHnn.PCX` | masques de marche | [§ 4.3](ANALYSE.md#43-décors--0x1383c-et-0x13a28xeax-typeedx) |
| `SPRITES\*.SPR` (654, 17 022 images) | animations : `Ann_nn` (Bud, scènes), `Cnn_nn` (personnages) ; RLE, position absolue | [§ 4.4](ANALYSE.md#44-sprites-spr) |
| `BUD_n`, `PEG_n`, `MAC_n.PCX` | planches de la marche de Bud (découpées par `CTABLE01.C`) | [§ 4.13](ANALYSE.md#413-bud) |
| `SCROBJnn.PCX`, `PANOBJSn.PCX` | objets du décor, icônes d'inventaire | [§ 4.11](ANALYSE.md#411-objets-de-décor-et-inventaire) |
| `*.C` (28) / `*.ENC` | **pas du C** : tables à **colonnes fixes** (`!!NN`, `dw …`) et textes CP437 | [§ 4.5, 4.9](ANALYSE.md#45-fichiers-texte-c--enc) |
| `CSDATA.C` | toutes les cinématiques et dialogues, dans un petit langage de script | [§ 4.8](ANALYSE.md#48-jeu-dinstructions-des-cinématiques-csdatac-0x20a00) |
| `PTnTEXT.C`, `OBJTXTn.C`, `BGTEXT.C`, `INFOBAR.TXT` | répliques, noms d'objets, verbes | [§ 4.5, 4.10](ANALYSE.md#410-interface--panneau-verbes-police-phrase) |
| `ACTIONn.C` | règles « verbe + cible → résultat » | [§ 4.14](ANALYSE.md#414-actions-actionnc-sorties-animations-spéciales-de-bud) |
| `SPEECH\SAMnnnn.WAV` (4 196) | voix ; n° = (partie − 1) × 3000 + base `tpo` + n° de réplique − 1 | [§ 4.7](ANALYSE.md#47-sons) |
| `MUSIC\`, `FX\`, `FX.C` | musiques, bruitages, ambiance sonore par lieu (7 types d'effets) | [§ 4.7](ANALYSE.md#47-sons) |
| `SAVEGM.nn`, `NOFILES.DTA` | sauvegardes : 2 000 octets (drapeaux, inventaire, lieu, position de Bud) | [§ 4.6](ANALYSE.md#46-sauvegardes--0x25424sloteax) |
| `CHARSET.PCX`, `CHARSIZE.DTA` | police 10×10 et largeurs des caractères | [§ 4.10](ANALYSE.md#410-interface--panneau-verbes-police-phrase) |

Le piège des fichiers `.C` : le jeu les lit **par colonnes de largeur fixe** et ignore le séparateur.
`dw 04-178,040` et `bus,014;wa+;` sont donc valides. Un outil qui découpe sur les virgules se trompe.

---

## 5. Comment marche la recompilation

Le jeu n'est **pas émulé** ni réécrit : son code x86 est **traduit en C**, puis compilé pour Windows ou
Linux (x86_64 et ARM 64 bits).

```
TUCKER.EXE (du joueur) ──► dtr-recomp (Rust, recomp/) ou tools/le.py + tools/recomp.py (Python) :
                           lecture du LE, relocations, désassemblage (Capstone), une fonction C par fonction x86
                       ──► build/gen_*/*.c  (jamais distribué)
                       ──► zig (fourni), MSVC ou gcc + runtime/  ──► build/tucker.exe
```

### Le traducteur (`recomp/`, `tools/recomp.py`)

Le traducteur existe en deux versions qui produisent **le même C**, octet pour octet, pour les cinq
versions du jeu : `dtr-recomp` en Rust (livré dans les versions publiées, sans Python) et
`tools/recomp.py` en Python (voie MSVC).

- **Découverte du code** par descente récursive depuis le point d'entrée, les cibles d'appel et
  **toutes les adresses de code relogées**. Dans un LE, un pointeur de fonction est forcément une
  relocation : la couverture est donc complète, sans heuristique.
- **Une fonction C par fonction x86**. Un saut vers une autre fonction devient un appel terminal ; un
  bloc partagé par deux fonctions est recopié dans chacune.
- **Fidélité** : chaque instruction devient du C qui agit sur l'état du processeur émulé. `call` empile
  vraiment l'adresse de retour, `ret` la dépile : la pile du jeu est la vraie.
- **Indicateurs paresseux** : une instruction qui modifie CF, ZF… note seulement (opération, taille,
  opérandes, résultat) ; les indicateurs ne sont calculés que si une instruction les lit.

### Le runtime (`runtime/`)

| Fichier | Rôle |
|---|---|
| `cpu.h`, `cpu.c`, `fpu.c` | registres, mémoire plate unique, indicateurs, x87 (sous-ensemble utilisé par Watcom) |
| `loader.c` | charge le LE du joueur en mémoire et applique les relocations |
| `dos.c` | DOS/4GW (int 21h), DPMI (31h), BIOS (10h, 16h), souris (33h), CD (2Fh) ; redirige les fichiers vers le jeu, les mods et `saves/` |
| `machine.c` | VGA, minuteur PIT, PIC, clavier ; interruptions matérielles |
| `ail.c`, `audio.c` | Miles AIL remplacé par un mixeur moderne |
| `overrides.c` | fonctions du jeu réécrites à la main (son, minuteur, `int386x`, dessin intercepté) |
| `host_sdl.c`, `gfx_gl.c` | fenêtre SDL2, rendu OpenGL 3.3 et filtres (net, lissé, xBR, CRT) |
| `menu.c` | menu F12 et `settings.ini` |
| `mods.c`, `hd.c`, `sprites.c`, `hd_sprites.c`, `png.c` | mods, pack HD des décors, sprites HD (en cours) |
| `main.c` | enchaîne `INTRO.EXE` puis `TUCKER.EXE`, comme le `BUD.BAT` d'origine |

### Les remplacements (*overrides*)

`runtime/overrides_tucker.txt` et `overrides_intro.txt` listent les fonctions du jeu remplacées par du
C écrit à la main. L'original reste appelable (`ORIG(FN_xxx)`). C'est ainsi qu'on branche le son
moderne à la place de Miles AIL, qu'on intercepte le dessin des sprites pour le HD, et c'est le futur
point d'accroche des mods de code.

### Attentes actives : le jeu dort au lieu de tourner

En 1996, un jeu DOS attendait en boucle : `while (tics < tics_par_image) ;`. Traduite telle quelle,
cette boucle occupait un cœur de processeur pour rien (environ 20 % d'un cœur pour le jeu, 55 % pour
l'intro).

- Le traducteur **reconnaît seul les boucles d'attente pures** (qui ne font que relire la mémoire,
  sans rien modifier) : 7 dans `TUCKER.EXE`, toutes sur le compteur de tics.
- Celles qui appellent une fonction à chaque tour (l'intro entretient le son en attendant) sont listées
  à la main dans `runtime/attentes_intro.txt` (14 boucles).
- À chaque tour, le runtime **dort jusqu'au prochain évènement** (horloge, minuteur, image) : la seule
  chose qui peut faire sortir la boucle. Le rythme du jeu ne change pas.
- Résultat : 1 à 3 % d'un cœur pour le jeu, 1,1 % pour l'intro. Rien n'est redessiné quand l'écran ne
  change pas ou que la fenêtre est réduite.

---

## 6. Les adresses nommées

Toutes les adresses de la version française que le runtime utilise sont dans **`runtime/addr_fr.h`**,
avec un nom et un commentaire. Ailleurs dans `runtime/`, on n'écrit jamais d'adresse brute.

| Préfixe | Sens | Exemples |
|---|---|---|
| `FN_` | fonction de `TUCKER.EXE` (nom généré `F_` + adresse) | `FN_VOIX_JOUE` (`0x11F64`), `FN_SPR_DESSINE` (`0x10F18`), `FN_COPIE_ECRAN` (`0x10D88`) |
| `ADR_` | variable ou point du code | `ADR_SOUND_ON` (`0x41F90`), `ADR_TICS` (`0x46634`), `ADR_LECTEUR_CD` (`0x4671C`), `ADR_DEFILEMENT` (`0x46854`) |
| `INTRO_` | même chose pour `INTRO.EXE` | les 18 fonctions de l'API Miles AIL émulées, les canaux son de l'intro |

C'est ce qui rendra possibles les autres versions du jeu : écrire un `addr_xx.h` avec les mêmes noms,
sans toucher au reste du code.

---

## 7. Les versions du jeu

> 💿 **Pour jouer aujourd'hui** : la version française en image ISO, celle de [cette fiche Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (partie « version ISO »). C'est la version de référence du tableau ci-dessous.

Relevé du 2026-12-05 sur les versions disponibles :

| Version | `TUCKER.EXE` | Textes | Voix | État |
|---|---|---|---|---|
| **Française** (référence) | 284 677 octets | `.C` en clair ; traduction partielle : verbes, objets et voix en français, ~80 % des lignes de dialogue en anglais | 4 196 | ✅ prise en charge |
| Anglaise | 283 861 octets | `.ENC` | 4 048 | à faire |
| Allemande | 285 277 octets | `.ENC`, noms en `…GR` (`PT1TXTGR.ENC`) | 4 154 | à faire |
| Espagnole | 285 149 octets | `.ENC` | **aucune** (texte seul) | à faire |
| Polonaise | (image ISO) | non étudiée | | à faire |

- **`.ENC`** = le même texte que `.C`, chaque octet augmenté de `0x80` (le jeu essaie `.enc` puis `.c`,
  et retire `0x80` à la lecture). Format identique.
- **Chaque langue a son propre `TUCKER.EXE`**, recompilé par l'éditeur : le code est décalé, donc les
  adresses changent. `DOS4GW.EXE` et `SETSOUND.EXE` sont identiques partout ; `INTRO.EXE` est identique
  entre la française, l'anglaise et l'espagnole, différent pour l'allemande.
- Plan : une table d'adresses par version (`addr_xx.h`), retrouvée par signature d'octets, et la
  détection de la version à l'installation. Pas de fork. Voir la [feuille de route](ROADMAP.md).

---

## 8. Ce que le projet ajoute par-dessus

| Ajout | Comment | Doc |
|---|---|---|
| Rendu moderne et filtres | l'écran 320×200 du jeu devient une texture OpenGL, filtrée par shader | [Guide § 8](GUIDE.md#10-une-belle-image-sur-grand-écran) |
| Pack HD des décors | le moteur reconnaît le décor affiché (et son défilement) dans l'écran du jeu, et montre l'image HD partout où le jeu n'a rien dessiné par-dessus ; fondus reportés | [TEXTURES.md](TEXTURES.md), [MODS.md](MODS.md) |
| Sprites HD (en cours) | les 3 routines de dessin RLE et la découpe des planches sont interceptées : on sait, pour chaque image, quel sprite est dessiné, d'où il vient et où | `runtime/sprites.h` |
| Mods | `dos.c` sert les fichiers d'un mod à la place des originaux (`files/`) | [MODS.md](MODS.md) |
| Son | mixeur SDL2 à la place de Miles AIL, volumes séparés | `runtime/audio.c` |
| Réglages | menu F12, `settings.ini` partagé avec le launcher | [SETTINGS.md](SETTINGS.md) |

---

## 9. Curiosités trouvées en chemin

- **Un mode débogage** existe (`[0x46714]` ≠ 0, réglé par l'en-tête de `DATA4.C`) : F1 lieu suivant,
  F3 n° d'objet, F5 à F10 animations de Bud. La version livrée l'a désactivé.
- **Une aide F3** est codée (étapes, « Appuyez sur F3 » après 1 000 tics d'inactivité) mais coupée
  dans la version livrée (`dw 00,00`).
- **La pause (P)** permet de réécouter les 5 dernières répliques de Bud avec les touches 1 à 5.
- **Des fichiers jamais lus** : `ACTION.C`, `DATA2.C`, `EXIT.C`, `COMMON.C`, `PT1.C`, `TEST.C`,
  `OBJTXT.C`, `CSDATA1.C` : restes de développement.
- **Des erreurs dans les données**, conservées telles quelles : `bud,004` dans `CSDATA.C` (argument trop
  long, « Instruction not recognised »), un bruitage `fx226.wav` absent, une case FX qui renvoie à une
  case pas encore chargée.
- **Les champs `ax`/`ay` des sprites** sont lus puis jamais utilisés : le moteur prend la position
  absolue. Restes de l'outil de découpe.
- **Une seule image sur 17 022** déborde (image 19 de `C24_09.SPR`, 3 octets) : sans effet visible.
- **Le terminal du lieu 70** compare la saisie à une ligne d'`INFOBAR.TXT` : le mot de passe dépend
  donc de la langue.

Tout cela est détaillé, avec les adresses, dans [ANALYSE.md](ANALYSE.md).

---

## 10. Ce qui reste à comprendre

- La **carte de la ville** et la **marche de Bud** sont comprises, mais seulement relues dans le code :
  la recomp les exécute telles quelles, sans les avoir reproduites.
- Les **cinématiques de `INTRO.EXE`** (FLC) : traduites et exécutées, peu documentées.
- Les **autres versions** : seuls les écarts de fichiers sont relevés ([§ 7](#7-les-versions-du-jeu)).
- Les **sprites HD** : la capture est faite et vérifiée au pixel ; le rendu est en cours.

Une question, une découverte ? Ouvrez un ticket sur le dépôt.
