# Essais : ce qui est vérifié, ce qui reste à essayer

Liste à tenir à jour par **chaque session** qui essaie quelque chose, et par l'utilisateur. Elle sert à ne rien
oublier avant une release et à écrire des notes de release honnêtes (`.github/release-notes-test.md`).

**Règles.**
- **Après un essai**, cocher la ligne et y ajouter la date, la machine et le résultat (court, avec les chiffres).
  Le détail va dans [PORTABLE.md](PORTABLE.md) ou [SUIVI_ARM.md](SUIVI_ARM.md).
- **Après un changement** de code ou de paquet qui touche une ligne déjà cochée, la décocher, avec la raison.
- **Nouvel essai à prévoir** : l'ajouter dans la bonne section.
- **Avant un tag**, relire la liste. Ce qui n'est pas coché va dans « Pas encore sûr » des notes de release.

Légende : `[x]` vérifié · `[ ]` à essayer · `[~]` vérifié en partie ou seulement en simulation (dire comment).

---

## Toutes machines

- [x] Le C traduit est identique pour les 5 versions (FR, EN, DE, ES, PL), quel que soit le traducteur : Python,
      Rust Windows, Rust Linux glibc et musl, x86_64 et aarch64. 158 fichiers, 0 différence (2026-12-06).
- [x] Images et son identiques à la référence MSVC, sur les 6 scénarios de `tools/essai_images.sh` (191
      fichiers). Vérifié pour zig Windows, gcc et zig Linux, et aarch64 sous qemu (2026-12-06).
- [x] Rendu OpenGL ES 3.0 identique au rendu OpenGL 3.3 : 4 filtres, menu F12, capture (WSL, Mesa llvmpipe,
      2026-12-06).
- [ ] Pack HD avec le rendu OpenGL ES sur un vrai GPU ARM.

## Windows (zip `DoubleTroubleRecomp-<tag>.zip`)

- [x] `DoubleTroubleRecomp.bat` : FR, puis passage à l'US et au DE, recompilation, relance sans argument (PC de
      l'utilisateur, 2026-12-06).
- [x] `build_zig.bat` depuis le zip décompressé : 53 s la première fois (cache vide), 191 fichiers identiques.
- [x] Le jeu reste en OpenGL 3.3 (NVIDIA) avec le repli GLES présent (2026-12-06).
- [ ] La fenêtre de choix du dossier de `DoubleTroubleRecomp.bat` (jamais essayée automatiquement).
- [x] Un autre PC Windows : la pré-release `v0.2.0-test.2` y marche (utilisateur, 2026-12-06). Pas précisé si ce PC
      avait des outils de développement ou le runtime Visual C++ (voir la ligne suivante).
- [ ] Un Windows **vraiment vierge**, sans le runtime Visual C++. `bin\dtr-recomp.exe` et le launcher (Rust, cible
      MSVC) importent `VCRUNTIME140.dll`, que Windows n'a pas toujours. Relevé de leurs imports, 2026-12-06 ;
      `tucker.exe` (zig, mingw) et `SDL2.dll` n'en dépendent pas. **Corrigé après `v0.2.0-test.3`** :
      `.cargo/config.toml` (`+crt-static`) dans `launcher/` et `recomp/` ; plus d'import de `VCRUNTIME140.dll` ni
      d'`api-ms-win-crt-*`, contrôle ajouté dans `release.yml`. **Vérifié sur le zip de la CI `4337dbe`**
      (2026-12-06) : le launcher et `dtr-recomp.exe` n'importent plus que des DLL de Windows. Reste à essayer sur
      un Windows vierge.
- [x] Le launcher du zip **sans** Python ni MSVC : voir la section « Launcher » ci-dessous.
- [ ] Version polonaise (PL) de bout en bout sous Windows avec zig.

## Launcher Windows (zip `DoubleTroubleRecomp-<tag>.zip`)

Essais sur un zip fabriqué en local par `tools/paquet_release.sh windows` (commit `b49ad72`), décompressé,
launcher lancé avec un `APPDATA` temporaire.
- [x] **Sans Python ni git dans le `PATH`** (MSVC présent mais inutilisable sans Python) : prérequis verts
      « zig · traducteur · SDL2 », section MSVC facultative avec sa case grisée. FR : « Générer et compiler »
      par zig, message « environ une minute », jeu lancé. US et DE : compilés et reconnus, US lancé ; DE
      « Recompiler seulement » (`nogen de`). PC de l'utilisateur (Windows 11), 2026-12-06.
- [x] Version `VERSION` affichée dans « Mises à jour », lien vers les releases GitHub (2026-12-06).
- [x] Pack HD : « Créer le pack » et « Exporter les images d'origine » grisés sans Python, avec la phrase
      (2026-12-06).
- [x] **Avec Python 3.12.8, capstone 5.0.6 et MSVC** : zig reste la voie par défaut ; case « Compiler avec MSVC »
      cochée → `build.bat`, FR compilé (2026-12-06).
- [x] Non-régression : FR compilé par le launcher, zig puis MSVC : **191 fichiers identiques** à la
      référence MSVC (2026-12-06).
- [x] Launcher du zip **de la CI** (run manuel de `release.yml` sur `portable`, commit `35e29f6`, zip 101 Mo,
      `VERSION` = `v0.2.0-test.2-8-g35e29f6`). Sans Python ni git dans le `PATH` : prérequis verts ; FR (cache
      vide, ~1 min), US et DE compilés par zig et lancés ; FR : 191 fichiers identiques (PC de l'utilisateur,
      2026-12-06).
- [x] Zip **de la CI `4337dbe`** (`VERSION` = `v0.2.0-test.3-18-g4337dbe`), décompressé : `build_zig.bat` FR
      depuis le zip, 53 s cache vide ; **191 fichiers identiques** à la référence MSVC (2026-12-06).
- [ ] Fenêtre de choix du dossier du jeu (WinForms) et image `.iso` depuis le zip.
- [ ] Un autre PC Windows, sans aucun outil de développement (ni MSVC).
- [ ] Version polonaise (PL) et espagnole (ES) par le launcher.

## Langue des messages sans launcher (`DoubleTroubleRecomp.bat`, AppRun)

- [x] Windows : les 5 langues avec `--langue`, langue retenue (`build\langue.txt`) puis `--langue auto`, langue
      inconnue ; sans option, langue de Windows (fr sur le PC de l'utilisateur) ; FR en allemand avec
      `--recompiler`, jeu lancé (2026-12-06).
- [ ] Windows : texte de la fenêtre de choix du dossier dans chaque langue (fenêtre non pilotée).
- [x] Linux (WSL) : `LANG` fr, en, de, es, pl, puis `it_IT` et `C` (anglais) ; `--langue` retenue puis `auto` ;
      aucun octet non ASCII ; mode direct en allemand jusqu'au jeu (2026-12-06).
- [ ] Linux : questions zenity ou kdialog (installation de SDL2, choix du dossier) dans une autre langue.
- [x] Non-régression après ces changements : 191 fichiers identiques (2026-12-06).

## Launcher Linux (AppImage et archive, depuis `8b4064f`)

- [~] Launcher compilé et lancé **dans WSL** (Ubuntu 24.04, WSLg) : depuis un dossier comme l'archive, et par
      l'AppImage (AppDir) qui l'ouvre ; compilation du jeu, lancement, version affichée, sauvegardes dans
      `~/.local/share/DoubleTroubleRecomp` (2026-12-06). Lié par zig : glibc 2.28 au plus.
- [~] Launcher Linux **de la CI `4337dbe`** (x86_64 et aarch64), essayé dans WSL le 2026-12-06 :
      - présent dans l'archive et l'AppImage (même binaire), au plus `GLIBC_2.28`, seulement libc, libm, libdl,
        libpthread ; 21,5 Mo (x86_64) et 20,2 Mo (aarch64) ;
      - l'AppImage ouvre le launcher, qui reste ouvert : x86_64 directement, aarch64 **sous qemu** (bibliothèques
        arm64, OpenGL limité à 3.1) ; fenêtre ni pilotée ni regardée, fermée après 25 s et 90 s.
- [ ] Un vrai bureau : fenêtre du launcher, choix du dossier par zenity (GNOME) ou kdialog (KDE).
- [ ] Image `.iso` montée par le launcher (`udisksctl`).
- [ ] Bouton Installer (SDL2 ou libGL manquants) avec `pkexec`.
- [ ] Corbeille (`gio trash`) pour une partie ou un rapport supprimés.
- [ ] Steam Deck en mode Bureau : le launcher s'ouvre, défauts plein écran et « lissé » affichés.
- [ ] Raspberry Pi / ClockworkPi : launcher aarch64 sur la vraie machine (OpenGL ES pour sa fenêtre).

## Pack HD : morceaux, méthode, taille, barres de progression (commit `9f2405b`)

- [x] Recollage des morceaux avec un **faux Upscayl** (plus proche voisin) : décor RGB 320×200, planche
      1000×700 transparente, planche 320×200, ×2 en morceaux de 256 px : **identique au pixel près** à un
      agrandissement d'un bloc ; progression jusqu'au bout ; dossier de travail supprimé ; arrêt après 3
      images vides (test `agrandit_par_morceaux`, `DTR_FAUX_UPSCAYL`, 2026-12-06).
- [x] Méthode Processeur : `hd_export.py --echelle 2` sur LOC01 et PANEL1 → 640×400, lignes `@progression`.
- [x] Compilation : `@fichiers 50` ; zig `--verbose-cc` annonce 576 fichiers la première fois sous Windows
      (526 de la bibliothèque C mingw), 121 sous Linux (71 de glibc) ; test `compilation_et_morceaux`.
- [x] `cargo test --release` : 25 tests verts ; le launcher compile sans avertissement (Windows).
- [~] **Vrai Upscayl sur la RTX 5070 de l'utilisateur**, version « un lancement par morceau » (2026-12-06) :
      `high-fidelity-4x`, ×4, carte modeste ; décors, cinématiques, barre puis export des sprites sans écran
      noir ; carte calme (50 W, 49 °C), mais **processeur à 136 W** : chaque lancement d'Upscayl ≈ 16 s de temps
      processeur (une dizaine de cœurs pendant 1,5 s), 2 669 lancements prévus pour les sprites. Arrêté à 1/2669.
- [x] **Paquets** : un lancement d'Upscayl par paquet de morceaux (16, ou 8 en carte modeste), petites images
      regroupées ; test avec le faux Upscayl : 3 lancements au lieu de 17, recollage exact, reprise et arrêt.
      Sprites du jeu : 1 740 morceaux en 109 lancements (normal), 2 681 en 336 (carte modeste).
- [~] Vrai Upscayl avec les paquets (2026-12-06, `high-fidelity-4x`, ×4, sans « carte modeste ») : 96 planches
      de sprites en 2 min, puis **écrans noirs, redémarrage forcé** (Reset). Journal Windows, un peu plus tôt :
      `nvlddmkm` 13 « Graphics SM Warp Exception … MMU Fault » et 153. Au moment du blocage, le launcher
      **reprenait seul un morceau raté** (373×131, tuile plus petite) : relancer sur un pilote en défaut a fini
      de le faire tomber. Cause : défaut Upscayl (Vulkan) + pilote RTX 5070, pas la charge (50 W, 49 °C).
- [x] **Arrêt au premier problème** : premier morceau raté, ou erreur `nvlddmkm` / `Display` dans le journal
      Windows depuis le début (wevtutil, après chaque paquet) ; aucune reprise sur la carte. **Reprise** :
      images déjà faites sautées. Tests avec le faux Upscayl : relance sans rien à faire = 0 lancement, image
      supprimée refaite seule, panne = arrêt après 1 lancement ; requête au journal vérifiée sur ce PC (trouve
      l'erreur de 15 h 09, rien après). Réparer (`hd_export.py`) : arrêt à la première image ratée, sans reprise.
- [~] 3e essai réel (arrêt au premier problème, carte modeste, « Compléter les sprites ») : la **reprise marche**
      (96 → 99 planches : A35_01, A35_02), puis **écrans noirs et Reset au même endroit** (après A35_02), sans
      aucune erreur dans le journal de Windows : le pilote tombe d'un coup pendant un paquet. Planches en cause
      (les deux fois) : A35_03, A35_05, A35_06, bandes de 1024 × 131 à 139. Plantage lié à l'image, pas à la charge.
- [x] **Note du paquet en cours** (`hd/.upscayl_en_cours`) : retrouvée au lancement suivant, ses images passent par
      le processeur (Scale2x, Rust) ; test : panne simulée → note gardée → passage suivant : LOC01 au processeur,
      le reste par Upscayl, note effacée. Note créée à la main pour A35_03 à A35_06 dans le pack d'essai.
- [ ] Vrai Upscayl avec la note : « Compléter les sprites » passe A35_03 à A35_06 au processeur et va plus loin.
- [ ] Vrai Upscayl avec l'arrêt au premier problème : la création s'arrête proprement (sans écran noir) si le
      pilote décroche, puis reprend ; ou va jusqu'au bout avec « carte modeste » / un autre modèle.
- [ ] La fenêtre du launcher : choix Méthode / Taille, avertissement, barre qui avance pendant le pack et la
      compilation.
- [ ] Pack ×2 et ×3 dans le jeu (décors, barre, sprites) ; pack Processeur ×2 sur le ClockworkPi.
- [ ] Launcher Linux compilé par la CI avec ces changements (x86_64, aarch64).
- [ ] Un vrai modèle ×2 ajouté à Upscayl (reconnu par son nom, `-z 2`).

## Sprites HD : défauts d'affichage (branche `sprites-hd`)

Pack d'essai : un pack qui a `hd\SHEETS` (Bud, objets, icônes), par exemple `mods\hd_chaiNNer_VolArt-4x\` ;
`mods\hd_upscayl_high-fidelity-4x\` n'a que `hd\SPRITES`. **Personnages et objets HD** coché dans F12.

- [~] Bud tourné vers la gauche (marche, arrêt, quand il parle) : en HD, sans Bud basse résolution ni fantôme HD
      tourné à droite. Simulation (2026-12-06, partie 01, chambre, Bud envoyé à gauche) : les pixels HD retournés
      retrouvent 98 à 100 % de ce que le jeu dessine, contre 8 à 14 % avant. **À voir en jeu** : chambre, cliquer
      sur le plancher à gauche de Bud, puis à droite ; il doit rester net dans les deux sens, et à l'arrêt.
      Vu dans le vrai rendu (capture du pack VolArt, 2026-12-06) : Bud marche à gauche en HD, tourné à gauche.
- [~] `png_alpha=1` (mod.ini) : rien ne change sans la clé ; avec, là où le PNG d'un sprite est transparent on voit
      le décor HD. Vérifié par capture (2026-12-06) : planche `SCROBJ10` de VolArt au fond de la lampe et du
      balancier effacé -> on voit les trous noirs du décor HD, comme prévu. **À faire par l'utilisateur** : un vrai
      pack retouché (fond effacé + trous bouchés dans `LOC01.png`), chambre : plus de rectangle autour de la lampe
      ni sous l'horloge.
- [~] Transparence d'après la forme d'origine (trait en travers de Bud, voile, bords en escalier). Captures avant/après
      (2026-12-06, pack VolArt, chambre) : plus de couture claire et sombre entre la tête et le corps de Bud debout,
      coin noir carré du curseur remplacé par un contour arrondi. **À voir en jeu** : chambre, Bud debout de face
      (pas de trait sur la poitrine), Bud qui marche, le curseur (main jaune) et les objets : contours sans marches
      de 4 pixels ni halo. Comparer avec un mod `png_alpha=1` (ancien comportement de l'alpha).
- [~] Icônes d'inventaire (`PANOBJS1` à `3`) en HD. Elles étaient bien exportées (`SHEETS\PANOBJS1.png`…) mais la
      routine qui les dessine dans la barre n'était pas interceptée. Capture (2026-12-06, pack VolArt, chambre) :
      ordinateur, carte et carnet en HD. **À voir en jeu** : ramasser un objet, faire défiler l'inventaire (flèches),
      ouvrir le menu des options (disquette) puis revenir ; l'icône doit être en HD ou, pendant un changement, celle
      du jeu, jamais une icône HD qui ne correspond pas. Versions EN, DE, ES, PL : adresses trouvées par
      `port_addr.py` (accord complet), pas essayées en jeu.
- [~] Préchargement des planches de Bud : journal détaillé (2026-12-06, chambre) : `BUD_2` à `BUD_6` chargées juste
      après `BUD_1`, avant que Bud bouge. **À voir en jeu** : en entrant dans une pièce, faire marcher Bud tout de
      suite ; ses premiers pas doivent être en HD, sans image pixelisée au démarrage.

## Linux PC x86_64 (AppImage `x86_64`, archive `Linux-x64`)

- [~] AppImage et archive de la CI : traduction, compilation, puis jeu (OpenGL 4.5). Fait **dans WSL**
      (Ubuntu 24.04, sans zenity ni kdialog), 2026-12-06.
- [~] Contrôles d'`AppRun` : système 32 bits, mauvaise architecture, SDL2 ou libGL absents (proposition
      d'installation), erreur OpenGL. **Simulés** dans WSL avec de faux `getconf`, `zenity` et `kdialog`.
- [ ] Un vrai bureau : double-clic sur l'AppImage, fenêtre zenity (GNOME) ou kdialog (KDE) pour le dossier,
      barre de progression. **Prévu par l'utilisateur sur un live USB** (2026-12-06).
- [ ] Installation de SDL2 ou libGL proposée sur une vraie distribution, avec `pkexec` : Debian/Ubuntu (apt),
      Fedora (dnf), Arch (pacman), openSUSE (zypper).
- [ ] Session Wayland native, sans XWayland.
- [ ] Debian 11 ou Ubuntu 20.04 (vieille glibc ; le traducteur statique doit suffire).
- [ ] Les autres versions du jeu (EN, DE, ES, PL) par l'AppImage.

## Steam Deck

- [~] Plein écran 1280×800, filtre « lissé », manette : **manette virtuelle** de SDL et `SteamDeck=1` dans WSL
      (2026-12-06).
- [ ] Sur un **vrai Deck**, en mode Bureau : AppImage, choix du dossier (zenity), compilation, lancement.
- [ ] En mode Jeu, après « Ajouter à Steam » : plein écran, configuration de commandes de Steam, pavé tactile.
- [ ] Manette du Deck : curseur, A/B, roulette des verbes (Y), zones (X), inventaire (L1/R1), menu F12 (Start),
      carte d'aide (Select maintenu).
- [ ] Clavier de Steam (Steam + X) pour nommer une sauvegarde.

## Linux ARM 64 bits (AppImage `aarch64`, archive `Linux-arm64`)

- [x] ClockworkPi, Raspberry Pi **Compute Module 5**, Raspberry Pi OS Bookworm, Wayland. AppImage fabriquée en
      local (commit `f1ba58f`) : compilation en 51 s, OpenGL ES 3.1 (V3D 7.1). Net, Lissé et CRT fluides, xBR un
      peu lent (utilisateur, 2026-12-06).
- [~] AppImage aarch64 **de la CI** (commit `a143039`) : de bout en bout **sous qemu** dans WSL, avec les
      bibliothèques arm64 ; compilation en 74 s, OpenGL ES 3.2 (llvmpipe).
- [x] AppImage aarch64 de la pré-release `v0.2.0-test.2` sur le vrai ClockworkPi : ça marche (utilisateur,
      2026-12-06).
- [ ] Pack HD (949 Mo) sur le CM5 : mémoire, fluidité.
- [ ] Un Raspberry Pi 4 (V3D 4.2) ou un Pi 5.
- [ ] Raspberry Pi OS Bullseye 64 bits (Debian 11).
- [ ] Autres versions du jeu (EN, DE, ES, PL) sur ARM.
- [ ] Message clair sur un vrai système 32 bits (`armv7l`, ou système 32 bits sur noyau 64 bits).

## Release

- [x] Run manuel de `release.yml` sur `portable`, commit `4337dbe` (2026-12-06) : les 3 jobs réussis, launcher Linux
      compilé par zig (glibc 2.28) en x86_64 **et en aarch64**. Le premier essai du job aarch64 échouait :
      `-Wl,--fix-cortex-a53-843419` refusée par zig, retirée dans `tools/zig_linker.sh`. Artefacts pas encore essayés.
- [x] Run manuel de `release.yml` sur `portable` (commit `a143039`). Les 3 jobs ont produit leurs fichiers.
      Traducteurs Linux statiques, fichiers de la bonne architecture, même `VERSION` partout.
- [x] Pré-release `v0.2.0-test.2` (tag sur `f1b454f`), publiée le 2026-12-06. Vérifié par l'API GitHub :
      pré-release, « Latest » reste `v0.1.0`, les 5 fichiers (zip 96,7 Mo ; Linux-x64 53,4 Mo ; x86_64.AppImage
      54,8 Mo ; Linux-arm64 48,8 Mo ; aarch64.AppImage 51,6 Mo), notes de test complètes. Code identique au run
      `a143039` essayé (seuls la doc et les notes ont changé depuis).
- [x] AppImage aarch64 **publiée** sur le ClockworkPi : ça marche (utilisateur, 2026-12-06).
- [x] Zip Windows **publié** sur un autre PC Windows : ça marche (utilisateur, 2026-12-06).
- [x] Pré-release `v0.2.0-test.3` (tag annoté sur `4fcd33a`, accord de l'utilisateur), publiée le 2026-12-06.
      Vérifié par l'API GitHub : pré-release, « Latest » reste `v0.1.0`, les 5 fichiers (zip 101,4 Mo ;
      Linux-x64 55,9 Mo ; x86_64.AppImage 57,4 Mo ; Linux-arm64 51,2 Mo ; aarch64.AppImage 54,1 Mo), notes
      avec le launcher comme voie conseillée sous Windows. Code identique au run `35e29f6` essayé.
- [x] Fusion de `portable` dans `main` (avance rapide, `80e5893` → `ea397f9`) et tag `v0.2.0` : le run du tag
      (4 jobs réussis) publie une release normale, « Latest », avec les 5 fichiers et les notes complètes
      (vérifié par l'API GitHub, 2026-12-06).
