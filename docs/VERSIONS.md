# Autres versions du jeu (EN, ES, PL, DE)

Travail en cours sur la branche `versions`. La version française reste la référence, et `main` n'est pas touché.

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

La version est reconnue par l'empreinte MD5 de `TUCKER.EXE` et de `INTRO.EXE` (`tools/version.py`).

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

`build.bat DOSSIER_DU_JEU` reconnaît la version et compile dans `build\` pour la version française, ou dans `build_xx\` pour les autres. Le dossier `build\` de la version française n'est donc jamais écrasé.

```
build.bat ..\extracted\en\TUCKER
build_en\tucker.exe --cd ..\extracted\en\TUCKER --hd ..\extracted\en\TUCKER --root ..\extracted\en --exe ..\extracted\en\TUCKER\TUCKER.EXE
```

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
| « Regarder » : voix et bulle | ok | ok | bulle de 3 images, pas de voix | ok | ok |
| Sauvegarde du menu F12, puis rechargement | ok | ok | ok | ok | ok |
| Sauvegarde française `SAVEGM.07` chargée | ok | titre « PART TWO » d'abord | ok, cuisine | titre « TEIL II » d'abord | |

## Reste à faire

- **Version espagnole sans voix.** Le jeu fait durer la bulle tant que la voix joue. Sans fichier de voix, la réplique disparaît au bout de 3 images et devient illisible. Il faut chercher comment le jeu d'origine gérait l'absence de voix : l'octet 0 de `TUCKER.CFG` vaut 0 en ES et 1 ou 4 ailleurs. À défaut, il faudra une durée calculée sur la longueur du texte. Ce chantier rejoint « Sous-titres toujours affichés » de la feuille de route.
- **Pack HD.** Les images y sont associées par leur nom. Les images avec du texte (barre d'actions, journaux, notes, carte…) diffèrent selon la langue : le pack français y montrerait du texte en français. Il faut un pack par langue pour ces images, ou une vérification de l'image d'origine avant de la remplacer.
- **Un seul exécutable pour toutes les versions**, plutôt qu'une compilation par version, pour le launcher et le Steam Deck. Il faudrait des adresses variables plutôt que des constantes, et le code généré de chaque version dans le même exécutable.
- **Launcher.** Il doit reconnaître la version et lancer le bon `build_xx`. C'est le domaine de l'autre session.
- **Partie complète dans chaque langue.** Les essais ci-dessus ne couvrent que le début du jeu.
