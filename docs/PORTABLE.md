# DoubleTroubleRecomp : compilation autonome, Linux et Steam Deck

Journal du chantier « portable » (branche `portable`) : choix faits, commandes, ce qui marche, ce qui reste.
Voir aussi la [feuille de route](ROADMAP.md), sections 7 et 8.

**Buts.**

1. **Compilation autonome** : le joueur n'installe ni Python, ni capstone, ni MSVC, ni SDL2. Le traducteur et un
   compilateur sont livrés avec le projet.
2. **Linux** : construction sans `build.bat`, launcher natif.
3. **Steam Deck** : plein écran 1280×800, manette, clavier virtuel, filtre léger.

**Règle.** Le jeu produit par la nouvelle chaîne doit être *identique* à celui de MSVC : mêmes images et même son,
octet pour octet, sur les scénarios d'essai ci-dessous.

---

## Essai de non-régression : `tools/essai_images.sh`

L'hôte sans affichage (`tucker_headless`) tourne en temps virtuel déterministe : deux compilations correctes du même
C donnent les mêmes images BMP et le même WAV. Le script rejoue six scénarios :

| Scénario | Contenu |
|---|---|
| `intro` | intro complète (4 200 images, une sur 60) et son mixé (`intro.wav`) |
| `jeu` | début du jeu, deux clics (40 images) |
| `p01`, `p03`, `p05`, `p07` | parties `SAVEGM.01/03/05/07` (lieux 1, 6, 15, 32 ; 20 images chacune) |

```sh
sh tools/essai_images.sh build/tucker_headless.exe build/essai_msvc     # Windows (Git Bash)
sh tools/essai_images.sh build/tucker_headless build/essai_linux        # Linux
sh tools/essai_images.sh --comparer build/essai_msvc build/essai_linux  # 191 fichiers (BMP + WAV)
```

Les sauvegardes viennent de `saves/` (jamais dans le dépôt) ; il faut au moins `SAVEGM.01`, `03`, `05` et `07`.
La référence MSVC est reproductible : deux exécutions donnent 0 différence.

---

## Mesures de référence (MSVC, 2026-12-06)

i5-14600KF (20 fils), Windows 11, version française.

| Étape | Temps |
|---|---|
| `build.bat` complet (traduction + compilation, `/MP`) | 6,5 s |
| dont traduction Python (`recomp.py`, TUCKER + INTRO) | 2,0 s |
| C généré | 5,6 Mo (TUCKER) + 2,6 Mo (INTRO) |

---

## Linux : `Makefile`

```sh
make gen CD=/chemin/vers/TUCKER    # traduit (python3 + capstone) puis compile
make -j"$(nproc)"                  # compile sans retraduire (C déjà dans build/gen_*)
make VER=en -j"$(nproc)"           # autre version : build_en/
```

Dépendances : un compilateur C (gcc ou clang), `make`, `pkg-config`, SDL2 (`libsdl2-dev`), OpenGL (Mesa).
Sorties : `build/tucker` et `build/tucker_headless` (objets dans `build/obj-unix/`, à côté de ceux de MSVC).

Options de compilation : `-O2 -fwrapv -fno-strict-aliasing`. Le C traduit suppose l'arithmétique et la mémoire
« à la x86 », comme MSVC qui n'exploite ni le débordement signé ni l'aliasing strict.

### Résultats (WSL2, Ubuntu 24.04, gcc 13.3)

- Compilation (le C généré sous Windows est réutilisé tel quel) : **5,1 s** avec `make -j20`, 4 avertissements
  bénins (`-Wformat-truncation`).
- `tucker_headless` : **191 fichiers identiques** à la référence MSVC (intro, son, jeu, 4 parties).
- `tucker` sous WSLg : fenêtre SDL, OpenGL 4.5 (Mesa llvmpipe), son, chargement d'une partie.
- `settings.ini` est lu dans `$XDG_CONFIG_HOME/DoubleTroubleRecomp/` ou `~/.config/DoubleTroubleRecomp/`.

### Corrections du runtime

- **`dos.c`, `lseek` (int 21h, AH=42h)** : le décalage CX:DX est signé sur 32 bits. Il était converti en `long`,
  qui fait 32 bits avec MSVC mais 64 bits sous Linux. Un recul (`SEEK_CUR` négatif) devenait un saut de 4 Go en
  avant, et l'écran du jeu restait noir. Il passe maintenant par `int32_t`.
- **`main.c`, pile de 64 Mo** : le C traduit empile un appel C par appel x86. Sous Windows, `/STACK:67108864`
  réserve la pile. Ailleurs, le fil principal n'a que `ulimit -s` (8 Mo), alors le jeu tourne dans un fil
  `pthread` doté d'une pile de 64 Mo. Essai : identique même avec `ulimit -s 1024`.

---

## Choix

| Sujet | Choix | Raison |
|---|---|---|
| Traducteur | Portage en Rust dans le launcher, avec la crate `capstone` (même désassembleur que Python) | Un seul exécutable, Windows et Linux, sans Python ; le C produit dépend du texte de capstone, donc on garde capstone pour qu'il soit identique |
| Compilateur livré | `zig cc` (MIT) | Compile pour Windows *et* Linux (glibc ancienne ciblable pour le Steam Deck, qui n'a aucun compilateur) ; compile aussi les `.rc` |
| Construction Linux | `Makefile` (GNU make) | `make` est partout ; CMake n'apporterait rien ici |
| SDL2 | Livrée dans la release (pas dans git) | Licence zlib |

---

## Reste à faire

- [ ] Traducteur en Rust (`capstone`), C produit identique à `recomp.py` sur les 5 versions
- [ ] `zig cc` sous Windows : comparaison des images, temps de compilation
- [ ] SDL2 livrée avec la release
- [ ] Casse des noms de fichiers sous Linux : `dos.c` cherche les noms en MAJUSCULES. Ça marche sur `/mnt/…` (WSL)
      et avec des fichiers en majuscules, mais une ISO montée par `udisksctl` montre souvent des noms en
      minuscules : il faut une recherche insensible à la casse.
- [ ] `crash.c` sous Linux : rapport de plantage sur signal (`SIGSEGV`…), aujourd'hui seulement `rt_fatal`
- [ ] Launcher sous Linux (dialogues, `udisksctl`, `xdg-open`, `~/.config`)
- [ ] Steam Deck : 1280×800, manette, clavier virtuel, filtre léger
- [ ] Paquets AppImage ou Flatpak
