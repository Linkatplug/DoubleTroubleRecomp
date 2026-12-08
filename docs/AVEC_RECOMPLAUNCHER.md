# Jouer avec RecompLauncher

🇫🇷 **Français** · 🇺🇸 [English](AVEC_RECOMPLAUNCHER.en.md)

[RecompLauncher](https://recomplauncher.com) (gratuit, GPL-3) réunit les recomps de jeux dans une seule
bibliothèque : installation et mises à jour en un clic, copie des sauvegardes après chaque partie (et dans le
cloud si vous le voulez), mode Big Picture à la manette. DoubleTroubleRecomp s'y installe comme les autres :
vous donnez votre copie du jeu, il prépare tout, et **Jouer** lance directement le jeu.

Notre propre launcher reste disponible pour qui n'utilise pas RecompLauncher : voir le [guide complet](GUIDE.md).

---

## 1. Ce qu'il faut

- **RecompLauncher**, installé depuis [recomplauncher.com](https://recomplauncher.com) (Windows, Linux, Steam Deck).
- **Votre propre copie du jeu** : le jeu n'est plus vendu ; on le trouve sur les sites d'abandonware.
  RecompLauncher accepte :

  | Version | Ce que vous avez | À donner |
  |---|---|---|
  | anglaise (US) | archive `.zip` du CD | le `.zip` tel quel |
  | française | image `.iso` du CD | le `.iso` tel quel |
  | allemande, espagnole | archive `.zip` du CD | le `.zip` tel quel |
  | polonaise | image `.iso` | le `.iso` tel quel |
  | toutes | CD ou dossier déjà décompressé | le dossier du CD, ou son dossier `TUCKER` |

  Les `.rar` et `.7z` ne sont pas lus : décompressez-les d'abord et donnez le dossier. La version française est
  la plus essayée ; les autres sont encore en test (l'espagnole n'a pas de voix : ses répliques restent affichées
  le temps de les lire).
- **Le PC** : Windows 10 ou plus récent, ou Linux (glibc 2.28 ou plus récent) ; OpenGL 3.3 (OpenGL ES 3.0 sur
  les cartes ARM). Sous Linux, SDL2 et OpenGL viennent du système : ils sont déjà là sur le Steam Deck et sur un
  bureau Linux ordinaire.

## 2. Installer

1. **Ajouter le jeu.** Dans le **Catalogue**, cherchez *Bud Tucker in Double Trouble* et installez-le.
   S'il n'y est pas encore : téléchargez la release sur la [page des versions](https://github.com/Linkatplug/DoubleTroubleRecomp/releases)
   (`…zip` sous Windows, `…AppImage` sous Linux), décompressez le zip, puis dans RecompLauncher
   **Importer vos jeux** et choisissez ce dossier.
2. **Donner votre copie.** L'écran de configuration demande *Your Bud Tucker in Double Trouble CD* : déposez
   l'image `.iso`, le `.zip` ou le dossier.
3. **Préparation.** RecompLauncher copie les fichiers du CD, reconnaît la version, puis traduit et compile le jeu :
   **environ une minute la première fois**, avec une barre de progression. Si ce n'est pas le bon fichier, il le
   dit et vous laisse en choisir un autre.
4. **Jouer.** Le jeu s'ouvre directement, en plein écran.

Rien n'est envoyé nulle part : la copie et le jeu compilé restent sur votre PC, dans le dossier du jeu.

## 3. Réglages

La page du jeu dans RecompLauncher montre les principaux réglages (en anglais, la langue de leur catalogue) :

- **Display** : plein écran, taille de la fenêtre, filtre (Sharp, Smooth, xBR, CRT), rapport 4:3, bords flous en
  écran large, V-Sync, pack HD ;
- **Sound** : volume général, musique, voix, bruitages ;
- **Game** : sous-titres, vitesse de marche de Bud, passer les répliques au clic, zones cliquables, sauvegarde
  automatique ; **Afficher les options avancées** : mods activés ou non.

Ce sont les mêmes réglages que le menu **F12** du jeu : un changement d'un côté se voit de l'autre. Le détail
de chaque réglage est dans [Réglages](SETTINGS.md).

## 4. Manette

Le jeu se joue entièrement à la manette (Xbox, PlayStation, Nintendo, Steam Deck). En mode **Big Picture**, il
démarre toujours en plein écran.

| Bouton | En jeu |
|---|---|
| Stick gauche / stick droit | curseur / curseur lent, pour viser |
| A / B | clic gauche (agir) / clic droit (verbe suivant) |
| Y (maintenu) | roulette des verbes |
| X ou gâchette gauche (LT, L2, ZL), maintenus | comme Espace : zones cliquables, réplique passée |
| LB / RB | curseur sur l'inventaire |
| Croix haut / bas / droite | plein écran (F11) / sous-titres (F2) / pack HD (F10) |
| Start | menu F12 |
| Select (appui court / maintenu) | Échap, passe la cinématique / carte d'aide des boutons |

Au clavier : **Espace** montre les zones cliquables et passe la réplique, **Échap** passe toute la cinématique.

## 5. Mods et pack HD

- Bouton **Open Mods Folder** : c'est là que vont les mods et les packs HD (un dossier par mod), comme avec notre
  launcher. Voir [Mods et pack HD](MODS.md).
- **Extraire les images du jeu ou créer un pack HD** : ça se fait dans notre launcher. Bouton **Open Game Folder**,
  puis ouvrez `DoubleTroubleLauncher` (`DoubleTroubleLauncher.exe` sous Windows). Vous pouvez aussi ajouter
  `--launcher` aux options de lancement du jeu dans RecompLauncher : **Jouer** ouvre alors notre launcher au lieu du
  jeu. Tout est expliqué dans [Textures HD](TEXTURES.md).

## 6. Sauvegardes et mises à jour

- **Sauvegardes** : RecompLauncher copie les parties après chaque session (les dix dernières copies restent sur le
  PC) et, si vous êtes connecté, peut les mettre dans le cloud. Cela comprend les sauvegardes du jeu, les parties
  du menu F12 et les réglages. Bouton **Open Saves** pour les voir.
- **Mises à jour** : RecompLauncher installe chaque nouvelle version. Le jeu est alors recompilé tout seul, à partir
  de la copie gardée lors de la première préparation : pas besoin de redonner le CD. Le jeu ne cherche jamais de
  mise à jour lui-même.

## 7. Dépannage

| Message ou souci | Que faire |
|---|---|
| *This file is neither a CD image (.iso) nor a .zip* | donnez l'`.iso`, le `.zip` ou le dossier du CD ; décompressez un `.rar` ou un `.7z` |
| *…has no TUCKER.EXE* / *not a known version* | ce n'est pas le CD de Bud Tucker in Double Trouble, ou il est incomplet |
| *The game isn't built yet* (code 3) | sur la page du jeu, **Configurer** à nouveau et donnez votre copie |
| *The game stopped on an error* (code 99) | un rapport de bug a été écrit : bouton **Open Bug Reports**, puis envoyez-le avec ce que vous faisiez |
| Linux : SDL2 ou OpenGL manque | installez-les avec le gestionnaire de paquets (`libsdl2-2.0-0` sur Debian ou Ubuntu, `sdl2` sur Arch) |
| Le jeu plante | RecompLauncher joint le journal du jeu (`logs/tucker.log`) au rapport qu'il propose d'envoyer ; en jeu, **F12** → *Signaler un bug* écrit un rapport complet |

Pour les curieux et les développeurs : comment le jeu s'intègre à RecompLauncher est expliqué dans
[RECOMPLAUNCHER.md](RECOMPLAUNCHER.md).
