<p align="center"><img src="docs/images/logo-fr.png" alt="DoubleTroubleRecomp"></p>

🇺🇸 [English](README.md) · 🇫🇷 **Français** · 🇩🇪 [Deutsch](README.de.md) · 🇪🇸 [Español](README.es.md) · 🇵🇱 [Polski](README.pl.md)

**Recompilation statique de *Bud Tucker in Double Trouble* (Merit Studios, DOS, 1996) en C natif.**

Plus de DOSBox : le code x86 d'origine est traduit en C, compilé pour votre machine et branché sur SDL2.
L'objectif est de redonner vie au jeu : beau et fluide sur grand écran, de 1080p à 4K, ouvert aux mods,
sans jamais modifier ni redistribuer les fichiers originaux. **Windows, Linux, Steam Deck et Linux ARM
64 bits** (Raspberry Pi, ClockworkPi).

<p align="center"><a href="https://www.youtube.com/watch?v=989izNoVbEA"><img src="https://img.youtube.com/vi/989izNoVbEA/maxresdefault.jpg" alt="Voir la vidéo" width="640"></a><br>▶️ <b><a href="https://www.youtube.com/watch?v=989izNoVbEA">Voir la vidéo</a></b></p>

> ⚠️ Projet en cours de développement. **Vous devez posséder le jeu original** : ce dépôt ne
> contient aucun fichier du jeu, ni aucun code généré à partir de ses exécutables.

> 💿 **Il faut votre propre copie du jeu.** Versions reconnues : **anglaise (US)**, française, allemande, espagnole et polonaise. Le jeu n'est plus vendu ; on le trouve sur les sites d'abandonware. **Avec notre launcher, une archive (`.zip`, `.rar`, `.7z`) ne fonctionne pas telle quelle : décompressez-la d'abord** (clic droit → *Extraire tout*, ou 7-Zip). RecompLauncher, lui, accepte directement l'image `.iso` ou le `.zip` du CD.

> 🎮 **Compatible avec [RecompLauncher](https://recomplauncher.com)** : installer et jouer en un clic, à partir de l'`.iso` ou du `.zip` de votre CD. **[Tuto : jouer avec RecompLauncher](https://github.com/Linkatplug/DoubleTroubleRecomp/wiki/RecompLauncher)**

[![Get it on RecompLauncher](https://recomplauncher.com/assets/press/launcher/badge-dark.svg)](https://recomplauncher.com/game/doubletroublerecomp)

## Télécharger

Tout se trouve sur la page des [versions publiées](https://github.com/Linkatplug/DoubleTroubleRecomp/releases).
**Rien à installer** : le compilateur (zig), le traducteur et SDL2 sont fournis, et le launcher est dedans.

| Machine | Release **v0.3.1** |
|---|---|
| **Windows 64 bits** | `DoubleTroubleRecomp-v0.3.1.zip` : décompresser, puis ouvrir `DoubleTroubleLauncher.exe` |
| **Linux PC, Steam Deck** | `DoubleTroubleRecomp-v0.3.1-x86_64.AppImage` (ou `…-Linux-x64.tar.xz`, en dossier) : elle ouvre le launcher |
| **Linux ARM 64 bits** (Raspberry Pi, ClockworkPi) | `DoubleTroubleRecomp-v0.3.1-aarch64.AppImage` (ou `…-Linux-arm64.tar.xz`) |

Le jeu est **traduit et compilé chez vous, à partir de votre copie**, en une minute environ, la première fois
seulement. Les « pré-versions » (`…-test…`) servent à essayer les nouveautés avant leur sortie. L'ancienne
`v0.1.0` demandait d'installer Python, capstone et les Build Tools : ce n'est plus le cas.

### 🎮 Avec [RecompLauncher](https://recomplauncher.com)

Le jeu s'installe aussi depuis RecompLauncher, qui réunit les recomps de jeux : installation et mises à jour en un clic, sauvegardes copiées après chaque partie, mode Big Picture à la manette. Donnez-lui votre copie (image `.iso`, `.zip` du CD ou dossier) : il prépare et compile le jeu une fois, puis **Jouer** le lance directement, en plein écran. Les réglages sont sur la page du jeu. Pour extraire les images ou créer un pack HD, ouvrez `DoubleTroubleLauncher` dans le dossier du jeu. **[Jouer avec RecompLauncher](docs/AVEC_RECOMPLAUNCHER.md)**

> ⚠️ **Pour le moment : décors HD oui, sprites HD non.** Les décors HD rendent bien, mais les
> personnages et objets HD (sprites) sont encore bogués : images coupées, certains personnages
> n'apparaissent pas. Il est conseillé de jouer avec un pack HD **en décochant « Personnages et
> objets »** (dans le launcher, ou en jeu avec F12).

### 📖 [Guide complet : installer et jouer](docs/GUIDE.md)

Tout est expliqué pas à pas : quel fichier prendre, le launcher sous Windows, l'AppImage sous Linux, le
Steam Deck et la manette, les filtres, le pack HD, les mods, les sauvegardes, le dépannage. Aussi sur le
[wiki](https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki).

### 🎨 [Textures HD : exporter, agrandir, retoucher](docs/TEXTURES.md)

Pack HD des décors en un clic avec [Upscayl](https://upscayl.org) (gratuit, **à installer à part**),
ou avec l'outil de votre choix : export des décors d'origine, autre IA, retouche à la main, règles et
dépannage. Sous Windows, Linux, sur le Steam Deck et le Raspberry Pi.

---

## État

| Partie | État |
|---|---|
| Traduction x86 → C (`TUCKER.EXE` : 960 fonctions, `INTRO.EXE` : 540) | ✅ |
| Runtime : CPU, FPU x87, DOS/4GW, VGA, minuterie PIT | ✅ |
| Intro (logo Merit, titre, labo) | ✅ |
| Jeu : lieux, interface, verbes, déplacements | ✅ jouable |
| Son : mixeur SDL2, émulation du pilote AIL (bruitages, musique, voix) | ✅ |
| Cinématiques | 🚧 |
| Menu de réglages en jeu (F12), `settings.ini` partagé avec le launcher | ✅ |
| Rendu OpenGL 3.3, ou OpenGL ES 3.0 (Raspberry Pi) ; filtres net, lissé, xBR, CRT ; format 4:3 | ✅ |
| Mods et pack HD des décors (Upscayl ou outil au choix) | ✅ |
| Sprites HD : personnages, objets, curseur | ✅ expérimental |
| Versions du jeu : anglaise (US), française, allemande, espagnole, polonaise | ✅ |
| Sous-titres (F2) dans les versions EN, DE, ES, PL | ✅ |
| Compilation sans rien installer : traducteur en Rust, compilateur zig fourni | ✅ |
| Launcher Windows et Linux : compilation, sauvegardes par version, mods, pack HD, mises à jour | ✅ |
| Linux PC et Linux ARM 64 bits (AppImage, launcher compris) | ✅ |
| Messages hors launcher en 5 langues (`--langue`) | ✅ |
| Steam Deck : plein écran, manette (roulette des verbes, carte d'aide) | ✅ essayé sur un vrai Deck |
| Rapports de bug (F12 ou plantage), signalement sur GitHub | ✅ |

La feuille de route complète est dans [docs/ROADMAP.md](docs/ROADMAP.md).

### 🔍 [Documentation technique : ce qu'on sait du jeu](docs/TECHNIQUE.md)

L'exécutable, la boucle de jeu, les formats de fichiers, le langage des cinématiques, les versions du
jeu et le fonctionnement de la recompilation. Le carnet de rétro-ingénierie complet :
[docs/ANALYSE.md](docs/ANALYSE.md). 🇺🇸 Toute la documentation technique existe aussi en anglais.

## Fonctionnement

```
TUCKER.EXE / INTRO.EXE  (LE, DOS/4GW, du joueur)
        │
        ▼  dtr-recomp  (traducteur en Rust, Capstone ; ou tools/recomp.py en Python)
build/gen_*/*.c  ─────────►  une fonction C par fonction x86
        │
        ▼  zig cc (fourni) ; ou MSVC, gcc
runtime/  ── cpu, fpu, loader, dos, machine, audio, ail
          ── overrides.c   fonctions du jeu réécrites à la main (accroche des mods)
          ── host_sdl.c    fenêtre, clavier, souris, manette, son
        │
        ▼
build/tucker.exe  (build/tucker sous Linux)
```

- **Traduction fidèle** : chaque instruction devient du C qui agit sur l'état du processeur émulé
  (registres, pile en mémoire, indicateurs calculés à la demande). Le comportement d'origine est
  conservé.
- **Remplacements** : `runtime/overrides_tucker.txt` et `runtime/overrides_intro.txt` listent les
  adresses des fonctions remplacées par du C écrit à la main (`overrides.c`). La fonction d'origine
  reste disponible sous le nom `F_xxxxxxxx_orig`. Le son, les appels système, puis l'affichage et
  les mods passent par ce mécanisme.

## Launcher (Windows et Linux)

Le launcher graphique fait tout à votre place : choisir le jeu (dossier, lecteur ou image `.iso`
montée automatiquement), vérifier les prérequis, générer et compiler, puis lancer le jeu. Il règle aussi
l'affichage et le son (avec un aperçu des filtres), gère les sauvegardes, les mods et crée le pack HD. Il
est disponible en 5 langues : français, anglais, allemand, espagnol et polonais.

<p align="center"><img src="docs/images/launcher-fr-3-accueil.jpg" alt="Le launcher" width="800"></p>

Il est prêt dans la release : sous Windows, double-cliquez sur `DoubleTroubleLauncher.exe` ; sous Linux et sur
le Steam Deck, ouvrez l'AppImage, qui l'ouvre. Il compile avec le zig fourni ; MSVC reste possible en option,
pour les développeurs. Sa version s'affiche dans sa barre de titre. Sans launcher, `DoubleTroubleRecomp.bat`
(Windows) et l'AppImage avec `--sans-launcher` (Linux) demandent le dossier du jeu, compilent et lancent le
jeu ; leurs messages suivent la langue du système (`--langue en` pour la forcer).

## Compiler depuis les sources

Pour les développeurs. Le détail est dans le [guide, section 14](docs/GUIDE.md#14-compiler-depuis-les-sources).

| Système | Commande | Il faut |
|---|---|---|
| Windows | `build_zig.bat DOSSIER_DU_JEU` | zig 0.14.1 dans `third_party\zig`, SDL2 2.32.10 dans `third_party\SDL2-2.32.10`, le traducteur (`cargo build --release` dans `recomp\`) |
| Windows | `build.bat DOSSIER_DU_JEU` | Build Tools 2022 (MSVC), Python 3.12 avec `capstone`, SDL2 |
| Linux | `sh build_zig.sh DOSSIER_DU_JEU` | zig, en-têtes SDL2, le traducteur ; ou `make gen CD=DOSSIER` avec gcc, `libsdl2-dev`, Python et `capstone` |

`… nogen [VER]` recompile sans retraduire. Résultat : `build\tucker.exe` (ou `build_<ver>\` pour les
autres versions du jeu) et `build\tucker_headless.exe`, sans affichage, pour les essais. Le launcher se
compile avec `cargo build --release` dans `launcher\`.

## Lancer à la main

```bat
build\tucker.exe --cd C:\Jeux\TUCKER --son
```

| Option | Effet |
|---|---|
| `--cd DOSSIER` | fichiers du CD (dont `TUCKER.EXE`, `INTRO.EXE`) |
| `--saves DOSSIER` | sauvegardes (défaut : `saves`) |
| `--son` | active le son |
| `--sans-intro` | lance directement le jeu |
| `--intro` | ne joue que l'intro |
| `--resolution LxH` | taille de la fenêtre en pixels (par exemple `1920x1080`) |
| `--plein` | démarre en plein écran |
| `--filtre NOM` | `nearest`, `smooth`, `xbr` ou `crt` |
| `--sans-mods`, `--sans-hd` | sans mods, sans pack HD |
| `-v` | journal détaillé |

**F11** ou **Alt+Entrée** : plein écran. **F10** : pack HD activé / désactivé. **Espace** (maintenu) : zones cliquables. **F2** : sous-titres (versions anglaise, allemande, espagnole, polonaise). **F12** : menu des réglages. La manette est gérée (voir le guide). Toutes les options et
clés de réglage : [docs/SETTINGS.md](docs/SETTINGS.md). Mods et pack HD : [docs/TEXTURES.md](docs/TEXTURES.md) (tutoriel) et [docs/MODS.md](docs/MODS.md) (format).

## Arborescence

```
build_zig.bat        compilation sous Windows avec zig (sans MSVC ni Python)
build_zig.sh         compilation sous Linux avec zig (Steam Deck, ARM)
build.bat            compilation sous Windows avec MSVC
Makefile             compilation sous Linux avec make et gcc
DoubleTroubleRecomp.bat / .sh   lanceurs sans interface (zip Windows, archive Linux)
recomp/              traducteur x86 → C en Rust (dtr-recomp)
tools/
  le.py, recomp.py   lecteur du format LE et traducteur en Python (voie MSVC)
  appimage/          AppRun de l'AppImage Linux
runtime/             runtime C (CPU, DOS, matériel, son, hôtes, remplacements)
launcher/            launcher graphique (Rust, egui)
assets/icon/         icône du projet (tools/make_icon.py)
docs/                guide, réglages, mods, feuille de route
mods/                vos mods et packs HD (créés chez vous, exclus du dépôt)
```

## Cadre légal

*Bud Tucker in Double Trouble* © 1996 Merit Studios. Ce projet n'est affilié à aucun ayant droit.
Il ne contient et ne distribue aucun fichier du jeu, ni aucun code dérivé de ses exécutables : le C
est généré localement, à partir de la copie du joueur, dans `build/` (exclu du dépôt).

## Licence

Projet **open source**, sous [licence MIT](LICENSE) : vous pouvez reprendre le code, le modifier, le
redistribuer ou repartir de zéro avec, librement, **à condition de mentionner l'auteur** (LinkAtPlug)
en gardant la notice de copyright du fichier `LICENSE`.

La licence couvre le code et la documentation du projet, pas le jeu (© 1996 Merit Studios), dont aucun
fichier n'est fourni. Les outils livrés dans les versions publiées gardent leur propre licence : SDL2
(zlib), zig (MIT), Capstone, intégré au traducteur (BSD), et la police Bangers (SIL Open Font License).

☕ Le projet vous plaît ? [Offrez-moi un café](https://buymeacoffee.com/linkatplug).
