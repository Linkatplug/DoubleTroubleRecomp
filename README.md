<p align="center"><img src="docs/images/logo-fr.png" alt="DoubleTroubleRecomp"></p>

🇫🇷 **Français** · 🇺🇸 [English](README.en.md) · 🇩🇪 [Deutsch](README.de.md) · 🇪🇸 [Español](README.es.md) · 🇵🇱 [Polski](README.pl.md)

**Recompilation statique de *Bud Tucker in Double Trouble* (Merit Studios, DOS, 1996) en C natif.**

Plus de DOSBox : le code x86 d'origine est traduit en C, compilé pour Windows et branché sur SDL2.
L'objectif est de redonner vie au jeu : beau et fluide sur grand écran, de 1080p à 4K, ouvert aux
mods, sans jamais modifier ni redistribuer les fichiers originaux.

> ⚠️ Projet en cours de développement. **Vous devez posséder le jeu original** : ce dépôt ne
> contient aucun fichier du jeu, ni aucun code généré à partir de ses exécutables.

> 💿 **Version compatible pour le moment : la version française du CD, en image ISO**, celle de [cette fiche Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (partie « version ISO », tout y est expliqué). Repère : `TUCKER\TUCKER.EXE` fait **284 677 octets**. Les versions anglaise, allemande, espagnole et polonaise sont reconnues par le launcher et se compilent, mais sont encore en test (l'espagnole n'a pas de voix : ses répliques restent affichées le temps de les lire) ([détails](docs/TECHNIQUE.md#7-les-versions-du-jeu)). Les versions anglaise (US), allemande, espagnole et polonaise se trouvent sur [cette fiche MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Une archive (`.zip`, `.rar`, `.7z`) ne fonctionne pas telle quelle : décompressez-la d'abord** (clic droit → *Extraire tout*, ou 7-Zip). Seule une image `.iso` s'utilise directement.

> 📦 **Version prête à l'emploi** : la [Release v0.1.0](https://github.com/Linkatplug/DoubleTroubleRecomp/releases) contient le projet avec le launcher déjà compilé (pas besoin d'installer Rust). C'est une photo de l'état actuel, stable, mais sans mise à jour automatique : pour les nouveautés, téléchargez la Release suivante. Python, les Build Tools et SDL2 restent nécessaires pour compiler votre jeu (le launcher s'en occupe). 🚧 **En cours** : une installation simplifiée, sans tous ces outils à installer (le traducteur et un compilateur livrés avec le projet), qui servira aussi au portage Linux et Steam Deck ([feuille de route](docs/ROADMAP.md)).

> ⚠️ **Pour le moment : décors HD oui, sprites HD non.** Les décors HD rendent bien, mais les
> personnages et objets HD (sprites) sont encore bogués : images coupées, certains personnages
> n'apparaissent pas. Il est conseillé de jouer avec un pack HD **en décochant « Personnages et
> objets »** (dans le launcher, ou en jeu avec F12).

### 📖 [Guide complet : installer, compiler et jouer](docs/GUIDE.md)

Tout est expliqué pas à pas, d'un PC vide jusqu'au jeu en 4K : outils à installer, launcher,
filtres, pack HD, mods, sauvegardes, dépannage. Aussi sur le [wiki](https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki).

### 🎨 [Textures HD : exporter, agrandir, retoucher](docs/TEXTURES.md)

Pack HD des décors en un clic avec [Upscayl](https://upscayl.org) (gratuit, **à installer à part**),
ou avec l'outil de votre choix : export des décors d'origine, autre IA, retouche à la main, règles et
dépannage.

---

## État

| Partie | État |
|---|---|
| Traduction x86 → C (`TUCKER.EXE` : 960 fonctions, `INTRO.EXE` : 540) | ✅ |
| Runtime : CPU, FPU x87, DOS/4GW, VGA, minuterie PIT | ✅ |
| Intro (logo Merit, titre, labo) | ✅ |
| Jeu : lieux, interface, verbes, déplacements | ✅ jouable, en test |
| Son : mixeur SDL2, émulation du pilote AIL (bruitages, musique, voix) | ✅ |
| Cinématiques | 🚧 |
| Menu de réglages en jeu (F12), `settings.ini` partagé avec le launcher | ✅ |
| Rendu OpenGL, filtres (net, lissé, xBR, CRT), format 4:3 | ✅ |
| Mods et pack HD des décors (Upscayl ou outil au choix) | ✅ |
| Sprites HD : personnages, objets, curseur | ✅ expérimental |
| Versions du jeu : française, anglaise (US), allemande, espagnole, polonaise | ✅ FR ; autres en test |
| Sous-titres (F2) dans les versions EN, DE, ES, PL | ✅ |
| Launcher : compilation, sauvegardes par version, mods, mises à jour | ✅ |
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
        ▼  tools/recomp.py  (Capstone, descente récursive + relocations)
build/gen_*/*.c  ─────────►  une fonction C par fonction x86
        │
        ▼  MSVC
runtime/  ── cpu, fpu, loader, dos, machine, audio, ail
          ── overrides.c   fonctions du jeu réécrites à la main (accroche des mods)
          ── host_sdl.c    fenêtre, clavier, souris, son
        │
        ▼
build/tucker.exe
```

- **Traduction fidèle** : chaque instruction devient du C qui agit sur l'état du processeur émulé
  (registres, pile en mémoire, indicateurs calculés à la demande). Le comportement d'origine est
  conservé.
- **Remplacements** : `runtime/overrides_tucker.txt` et `runtime/overrides_intro.txt` listent les
  adresses des fonctions remplacées par du C écrit à la main (`overrides.c`). La fonction d'origine
  reste disponible sous le nom `F_xxxxxxxx_orig`. Le son, les appels système, puis l'affichage et
  les mods passent par ce mécanisme.

## Launcher (le plus simple)

Le launcher graphique fait tout à votre place : choisir le jeu (dossier, lecteur ou image `.iso`
montée automatiquement), vérifier les prérequis, installer `capstone` ou télécharger SDL2 en un
clic, générer et compiler, puis lancer le jeu. Il règle aussi l'affichage et le son (avec un
aperçu des filtres), gère les sauvegardes, les mods et crée le pack HD. Il est disponible en 5 langues :
français, anglais, allemand, espagnol et polonais.

<p align="center"><img src="docs/images/launcher-fr-3-accueil.jpg" alt="Le launcher" width="800"></p>

```bat
cd launcher
cargo build --release
target\release\DoubleTroubleLauncher.exe
```

Les réglages sont enregistrés dans `%APPDATA%\DoubleTroubleRecomp\launcher.ini`.

## Compiler à la main

### Prérequis

- Windows 10/11 x64
- [Visual Studio Build Tools 2022](https://visualstudio.microsoft.com/downloads/) (outils C++)
- Python 3.12 avec `capstone` 5 : `pip install capstone`
- [SDL2 2.32.10](https://github.com/libsdl-org/SDL/releases) (archive `SDL2-devel-2.32.10-VC.zip`),
  décompressée dans `third_party/SDL2-2.32.10/`
- Le jeu original (CD ou ISO), **version française** (voir plus haut)

### Fichiers du jeu

Par défaut, le projet cherche :

| Option | Défaut | Contenu |
|---|---|---|
| `--cd` | `../extracted/iso/TUCKER` | fichiers du CD (dont `TUCKER.EXE`, `INTRO.EXE`) |
| `--hd` | `../Install/C/TUCKER` | fichiers installés sur le disque |
| `--root` | `../Install/C` | racine du « C: » vu par le jeu |
| `--saves` | `saves` | sauvegardes |

### Compilation

```bat
build.bat          :: génère le C depuis les EXE du joueur, puis compile
build.bat nogen    :: recompile sans régénérer
```

Résultat : `build\tucker.exe` (SDL2) et `build\tucker_headless.exe` (sans affichage, pour les tests).

## Lancer

```bat
build\tucker.exe --son
```

| Option | Effet |
|---|---|
| `--son` | active le son |
| `--sans-intro` | lance directement le jeu |
| `--intro` | ne joue que l'intro |
| `--resolution LxH` | taille de la fenêtre en pixels (par exemple `1920x1080`) |
| `--echelle N` | ancien réglage ×N (défaut 3 : 960×720) |
| `--plein` | démarre en plein écran |
| `--filtre NOM` | `nearest`, `smooth`, `xbr` ou `crt` |
| `--sans-mods`, `--sans-hd` | sans mods, sans pack HD |
| `-v` | journal détaillé |

**F11** ou **Alt+Entrée** : plein écran. **F10** : pack HD activé / désactivé. **Espace** (maintenu) : zones cliquables. **F2** : sous-titres (versions anglaise, allemande, espagnole, polonaise). **F12** : menu des réglages. Toutes les options et
clés de réglage : [docs/SETTINGS.md](docs/SETTINGS.md). Mods et pack HD : [docs/TEXTURES.md](docs/TEXTURES.md) (tutoriel) et [docs/MODS.md](docs/MODS.md) (format).

## Arborescence

```
build.bat            compilation (MSVC)
tools/
  le.py              lecteur du format LE (DOS/4GW)
  recomp.py          traducteur x86 → C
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
fichier n'est fourni. SDL2 (licence zlib) et la police Bangers (SIL Open Font License) gardent leur
propre licence.

☕ Le projet vous plaît ? [Offrez-moi un café](https://buymeacoffee.com/linkatplug).
