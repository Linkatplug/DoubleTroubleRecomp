# Autres versions du jeu (EN, ES, PL, DE)

La version française reste la référence : les autres versions s'en déduisent, et ses résultats ne changent pas (C généré, images et son identiques avant et après ce travail).

## Les versions

| Version | Source | `TUCKER.EXE` | `INTRO.EXE` | Voix |
|---|---|---|---|---|
| FR | CD français | référence (26/11/1996) | référence | oui |
| EN | zip « Installer » | code différent (07/06/1996) | identique au FR | oui (4 049 fichiers) |
| ES | zip « Installer » (TopWare) | code différent (28/01/1997) | identique au FR | **non** : dossier `SPEECH` vide |
| PL | ISO (réédition de 2008) | celui de l'ES, à 4 octets près | identique au FR | oui (4 190 fichiers) |
| DE | zip « Installer » | code différent (12/01/1997) | code identique, données décalées de 36 octets | oui (4 155 fichiers) |

Notes :

- Le `TUCKER.EXE` polonais ne diffère de l'espagnol que par deux constantes, des tailles de tampon de texte. Les adresses espagnoles valent donc pour le polonais.
- L'intro allemande ne diffère de la française que par trois constantes et par ses données, décalées de 36 octets.
- Les textes des versions EN, ES, PL et DE sont des `.ENC`, et non des `.C` comme sur le CD français. C'est le jeu qui les lit, le runtime n'a rien à faire. En revanche, un mod qui remplace `PT1TEXT.C` ne vaut que pour la version française.

La version est reconnue par l'empreinte MD5 de `TUCKER.EXE` et de `INTRO.EXE` (`tools/version.py`). Le launcher en a une copie (`launcher/src/version.rs`) : une nouvelle version s'ajoute aux deux endroits.

## Adresses

Les adresses de chaque version sont trouvées par `tools/port_addr.py`, à partir de celles de la version française :

- **Fonctions :** signature d'octets qui masque ce qui change d'une version à l'autre (adresses relogées, déplacements des `call` et des `jmp`). À défaut, la fonction est retrouvée par les appels qui y mènent.
- **Variables :** les instructions qui les citent dans le code français sont retrouvées dans l'autre version, qui donne alors la nouvelle adresse. Toutes ces instructions votent.

Les 103 adresses de `addr_fr.h` sont retrouvées pour les quatre autres versions, sans vote partagé. Deux points ont été vérifiés à la main :

- `FN_VOIX_JOUE` en EN : la version française a 9 octets de plus au début de la fonction ;
- la boucle d'attente `0x12567` de l'intro allemande, à la même adresse.

Pour régénérer les fichiers (après un ajout dans `addr_fr.h`, par exemple) :

```
python -I tools/port_addr.py FR/TUCKER.EXE EN/TUCKER.EXE runtime/addr_fr.h --ecrire en --liste runtime/overrides_tucker.txt
python -I tools/port_addr.py FR/INTRO.EXE DE/INTRO.EXE runtime/addr_fr.h --intro --ecrire de --liste runtime/overrides_intro.txt runtime/attentes_intro.txt
```

Fichiers écrits :

- `runtime/addr_en.h`, `addr_es.h` (sert aussi au polonais), `addr_de.h` ;
- `runtime/overrides_tucker_{en,es,de}.txt` ;
- `runtime/overrides_intro_de.txt` et `runtime/attentes_intro_de.txt`.

## Compilation

`.\build.bat DOSSIER_DU_JEU` reconnaît la version et compile dans `build\` pour la version française, ou dans `build_xx\` pour les autres. Le dossier `build\` de la version française n'est donc jamais écrasé.

```
.\build.bat ..\extracted\en\TUCKER
build_en\tucker.exe --cd ..\extracted\en\TUCKER --hd ..\extracted\en\TUCKER --root ..\extracted\en --exe ..\extracted\en\TUCKER\TUCKER.EXE
```

Toujours `.\build.bat`, pas `build.bat` : avec `NoDefaultCurrentDirectoryInExePath=1`, cmd ne cherche pas dans le dossier courant et ne trouve pas le script.

Une compilation ne vaut que pour une version : `addr.h` choisit `addr_xx.h` selon `DTR_ADDR_EN`, `DTR_ADDR_ES` ou `DTR_ADDR_DE`.

Rapport du traducteur, mêmes chiffres partout sauf les instructions non traduites :

| Version | Fonctions | Tables de saut | Boucles d'attente | Instructions non traduites |
|---|---|---|---|---|
| FR | 960 | 10 | 7 | 41 |
| EN | 960 | 10 | 7 | 42 |
| ES / PL | 960 | 10 | 7 | 23 |
| DE | 960 | 10 | 7 | 34 |

## Essais sans fenêtre (5 décembre 2026)

| Essai | FR | EN | ES | PL | DE |
|---|---|---|---|---|---|
| Démarrage, chambre de Bud (lieu 1), textes dans la langue | ok | ok | ok | ok | ok |
| Zones cliquables lues (13 dans la chambre) | ok | ok | ok | ok | ok |
| « Regarder » : voix et bulle | ok | ok | pas de voix ; texte affiché (réglage Sous-titres) | ok | ok |
| Sauvegarde du menu F12, puis rechargement | ok | ok | ok | ok | ok |
| Sauvegarde française `SAVEGM.07` chargée | ok | titre « PART TWO » d'abord | ok, cuisine | titre « TEIL II » d'abord | |

## Menu F12 et bulles dans la langue du jeu

Le menu F12 (réglages, parties sauvegardées, rapport de bug) et les bulles en bas à droite (« F12 : réglages » au démarrage, pack HD avec F10, sous-titres avec F2) sont dans la langue de la version du jeu. Chaque texte passe par la macro TR(fr, en, es, de, pl) de runtime/texts.h, qui garde à la compilation celui de la version, comme pour les adresses. La police du menu (tools/gen_font.py) couvre les lettres de ces cinq langues. Le contenu de rapport.txt reste en français : c'est un fichier technique, lu aussi par le launcher (ligne « Version »).

Pour ajouter un texte au menu : l'écrire avec TR(...) dans ses cinq langues, puis vérifier les pages avec tucker_headless --menu-bmp dans chaque version.

## Reste à faire

- **Sous-titres (EN, ES, PL, DE) : fait.** Ces quatre versions ont une touche F2, absente de la version française, qui affiche ou cache le texte des répliques. Au démarrage, le texte est caché : seule la voix passe. F2 l'affiche, au moins 70 tours de jeu (environ 3 secondes), et tant que la voix dure. Sans voix, la version espagnole n'affichait donc rien avant F2. Le réglage `game.subtitles` (menu F12, onglet Jeu, « Sous-titres (F2) » ; absent de la version française) fixe l'état de départ : `auto` affiche le texte quand il n'y a pas de voix (`SPEECH\SAM0000.WAV` introuvable) ou que le volume des voix est nul. Adresses dans `runtime/addr.h` : drapeau `0x467b8` et durée `0x420b8` en ES et PL, `0x46698` et `0x420b0` en EN, `0x46838` et `0x42138` en DE. Essai sans fenêtre de la touche : `--touche 300,0x3c`.
- **Pack HD.** Les images y sont associées par leur nom. Les images avec du texte (barre d'actions, journaux, notes, carte…) diffèrent selon la langue : le pack français y montrerait du texte en français. Il faut un pack par langue pour ces images, ou une vérification de l'image d'origine avant de la remplacer.
- **Un seul exécutable pour toutes les versions**, plutôt qu'une compilation par version, pour le launcher et le Steam Deck. Il faudrait des adresses variables plutôt que des constantes, et le code généré de chaque version dans le même exécutable.
- **Launcher.** Il doit reconnaître la version et lancer le bon `build_xx`. C'est le domaine de l'autre session.
- **Partie complète dans chaque langue.** Les essais ci-dessus ne couvrent que le début du jeu.
