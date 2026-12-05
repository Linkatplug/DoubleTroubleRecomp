# DoubleTroubleRecomp : feuille de route

🇫🇷 **Français** · 🇺🇸 [English](ROADMAP.en.md)

Recompilation statique de *Bud Tucker in Double Trouble* (DOS, 1996) en C, pour redonner vie au jeu
sur les machines et les écrans d'aujourd'hui.

**Objectif :** un jeu beau et fluide sur grand écran, de 1080p à 4K (1440p minimum visé), à la cadence
d'origine (pas de course aux FPS).

**Règle d'or :** le dépôt ne contient aucun fichier du jeu. Tout ce qui est généré à partir de
TUCKER.EXE et INTRO.EXE reste local (`build/`). Les mods remplacent les fichiers à l'exécution, sans
jamais modifier les originaux.

---

## État actuel (2026-12-05)

- [x] Traducteur x86 vers C (`tools/recomp.py`) : 960 fonctions pour TUCKER.EXE, 540 pour INTRO.EXE
- [x] Runtime : CPU, FPU, DOS/DOS4GW, VGA, PIT, hôtes SDL2 et headless
- [x] L'intro (Merit, titre, labo) tourne entièrement
- [x] Le jeu tourne : chambre de Bud, interface, verbes, déplacements
- [x] Son : mixeur SDL2, remplacement des fonctions AIL (bruitages, musique, voix)
- [ ] Cinématiques : son en flux de l'intro, séquences *(en cours)*
- [ ] Menu de réglages (volumes, affichage)
- [ ] Mod graphique : upscale

---

## 1. Visuel : « beau sur grand écran »

- [ ] **Mise à l'échelle propre** : correction du format 4:3 (×1,2 en hauteur), image centrée,
      synchronisation verticale ; logique à 46 Hz et affichage au rythme de l'écran
- [ ] **Filtres au choix** : pixels nets (facteur entier), lissé (xBRZ, ScaleFX), shader CRT
- [ ] **Pack HD** : décors et sprites agrandis par IA puis retouchés, chargés à la place des
      originaux
- [ ] **Basculement original ↔ HD** sur une touche (F1), avec un fondu
- [ ] **Écran large sans bandes noires** : bords remplis par le décor flouté ou une illustration
- [ ] **Cinématiques FLC agrandies**
- [ ] Police HD pour les textes et les sous-titres

## 2. Son

- [ ] Musique MIDI en haute qualité : banque de sons (SoundFont), mode Roland MT-32 en option
- [ ] Pack de musiques réenregistrées, chargées à la place des originales
- [ ] Voix nettoyées (débruitage, agrandissement)
- [ ] Volumes séparés : musique, voix, bruitages

## 3. Confort de jeu moderne

- [ ] Afficher les zones cliquables en maintenant Espace
- [ ] Double-clic sur une sortie pour changer de lieu instantanément
- [ ] Passer les dialogues au clic ; accélérer les déplacements de Bud
- [ ] Sauvegarde automatique ; emplacements illimités avec miniature
- [ ] Manette : curseur au joystick, roue des verbes
- [ ] Sous-titres toujours affichés

## 4. Langues et accessibilité

- [ ] Choix de la langue au lancement (français, anglais selon la version possédée)
- [ ] Traductions de la communauté (textes des fichiers `.C`)
- [ ] Polices agrandies, mode contraste élevé

## 5. Ouvert aux mods

- [ ] Dossier `mods/` : chaque mod remplace des images, des sons ou des textes ; empilés par
      ordre de priorité
- [ ] Mode développeur (F12) : zones et chemins de marche, variables, saut vers un lieu, captures
      (repartir de `tucker-viewer`)
- [ ] Accès aux fonctions du jeu en C, sur le modèle de `overrides.txt` et `overrides.c`
- [ ] Documentation du format des mods

## 6. Préservation et diffusion

- [ ] Installation légale : au premier lancement, le moteur demande le CD ou l'ISO, vérifie les
      empreintes, puis génère et compile
- [ ] `.gitignore` strict : `build/`, `frames*/`, `saves/`, `third_party/dl/`, tout ce qui vient de
      l'ISO
- [ ] Version web (Emscripten), jouable avec les fichiers du joueur
- [ ] Wiki technique tiré de `ANALYSE_TUCKER.md` (formats, langage des cinématiques, structures)
- [ ] README avec une galerie avant/après (curseur glissant, GIF ou vidéo)

---

## Top 5 pour la première version publique

1. Basculement original ↔ HD sur une touche
2. Affichage des zones cliquables
3. Musique en haute qualité
4. Installation à partir du CD de l'utilisateur, sans fichiers du jeu dans le dépôt
5. README avec une galerie avant/après
