#!/bin/sh
# Fabrique l'AppImage Linux x86_64 ou aarch64 (celle de ZIG) : AppRun (tools/appimage), runtime/ et build_zig.sh, zig allégé, en-têtes SDL2
# et dtr-recomp. Aucun fichier du jeu : l'AppImage compile le jeu chez le joueur, à partir de son CD.
#
#   sh tools/paquet_appimage.sh SORTIE NOM ZIG SDL RECOMP APPIMAGETOOL [RUNTIME] [LAUNCHER]
#
#   ZIG, SDL, RECOMP : comme pour tools/paquet_release.sh linux
#   APPIMAGETOOL     : appimagetool de la machine qui fabrique (lancé avec APPIMAGE_EXTRACT_AND_RUN=1 : pas
#                      besoin de FUSE) ou « aucun » pour seulement préparer SORTIE/NOM.AppDir (essai de AppRun)
#   RUNTIME          : runtime-x86_64 ou runtime-aarch64 de AppImage/type2-runtime, de l'architecture visée ;
#                      sans lui, appimagetool le télécharge ; « "" » pour le laisser vide et donner LAUNCHER
#   LAUNCHER         : DoubleTroubleLauncher de la même architecture (facultatif) ; AppRun l'ouvre s'il y a un
#                      écran
#   DTR_SECOURS      : (variable d'environnement, facultative) dossier lib/ et licences/ des bibliothèques de
#                      secours du launcher, copiées dans lib-secours/
# L'architecture visée est celle de ZIG ; RECOMP doit être la même.
# Résultat : SORTIE/NOM.AppImage. Voir docs/PORTABLE.md (AppImage).
set -eu
[ $# -ge 6 ] || { sed -n '5p' "$0" >&2; exit 2; }
out=$1 nom=$2 zig=$3 sdl=$4 recomp=$5 outil=$6 runtime=${7:-} launcher=${8:-}
ici=$(pwd)
cd "$(dirname "$0")/.."
depot=$(pwd)
cd "$ici"
err() { echo "$*" >&2; exit 1; }
# architecture d'un exécutable Linux (champ e_machine de l'en-tête ELF) : x86_64 ou aarch64
arch_elf() {
    case $(od -An -t u2 -j 18 -N 2 "$1" | tr -d ' ') in
        62) echo x86_64 ;;
        183) echo aarch64 ;;
        *) echo inconnue ;;
    esac
}
[ -f "$zig/zig" ] || err "zig introuvable dans $zig"
[ -f "$sdl/include/SDL2/_real_SDL_config.h" ] || err "en-têtes SDL2 pour Linux introuvables dans $sdl/include/SDL2"
[ -f "$recomp" ] || err "traducteur introuvable : $recomp"
[ "$outil" = aucun ] || [ -f "$outil" ] || err "appimagetool introuvable : $outil"
[ -z "$runtime" ] || [ -f "$runtime" ] || err "runtime AppImage introuvable : $runtime"
arch=$(arch_elf "$zig/zig")
[ "$arch" != inconnue ] || err "architecture de $zig/zig non reconnue (x86_64 ou aarch64)"
[ "$(arch_elf "$recomp")" = "$arch" ] || err "$recomp n'est pas un exécutable Linux $arch, comme zig"
[ -z "$runtime" ] || [ "$(arch_elf "$runtime")" = "$arch" ] || err "$runtime n'est pas un runtime AppImage $arch"
[ -z "$launcher" ] || [ "$(arch_elf "$launcher")" = "$arch" ] || err "$launcher n'est pas un exécutable Linux $arch"
echo "architecture : $arch"

mkdir -p "$out"
out=$(cd "$out" && pwd)
d=$out/$nom.AppDir
rm -rf "$d"
mkdir -p "$d/bin" "$d/third_party/SDL2-linux"
# seulement ce qu'il faut pour compiler : runtime/ et build_zig.sh, et tools/hd_export.py pour le pack HD du
# launcher (le reste du dépôt est dans l'archive .tar.xz) ; recomplauncher.json à la racine, où RecompLauncher
# le lit dans l'AppImage sans la lancer (docs/RECOMPLAUNCHER.md)
git -C "$depot" archive --format=tar HEAD runtime build_zig.sh tools/hd_export.py LICENSE recomplauncher.json | tar -x -C "$d"
git -C "$depot" describe --tags --always > "$d/VERSION"
cp "$depot/tools/appimage/AppRun" "$d/AppRun"
cp "$depot/tools/appimage/doubletroublerecomp.desktop" "$d/"
cp "$depot/assets/icon/dtr-256.png" "$d/doubletroublerecomp.png"
ln -s doubletroublerecomp.png "$d/.DirIcon"
cp -r "$zig" "$d/third_party/zig-linux"
sh "$depot/tools/alleger_zig.sh" "$d/third_party/zig-linux" "linux-$arch"
cp -r "$sdl/include" "$d/third_party/SDL2-linux/"
for f in copyright LICENSE.txt; do [ -f "$sdl/$f" ] && cp "$sdl/$f" "$d/third_party/SDL2-linux/"; done
# SDL2 compilée pour la glibc 2.28 (tools/compiler_sdl2.sh) : sert quand le système n'en a pas
if [ -f "$sdl/lib/libSDL2-2.0.so.0" ]; then
    [ "$(arch_elf "$sdl/lib/libSDL2-2.0.so.0")" = "$arch" ] || err "$sdl/lib/libSDL2-2.0.so.0 n'est pas une bibliothèque $arch"
    mkdir -p "$d/third_party/SDL2-linux/lib"
    cp "$sdl/lib/libSDL2-2.0.so.0" "$d/third_party/SDL2-linux/lib/"
fi
cp "$recomp" "$d/bin/dtr-recomp"
[ -z "$launcher" ] || { cp "$launcher" "$d/DoubleTroubleLauncher"; chmod +x "$d/DoubleTroubleLauncher"; }
# bibliothèques de secours de la fenêtre du launcher (DTR_SECOURS/lib : libxkbcommon-x11, libxkbcommon et
# libxcb-xkb de Debian 10) : AppRun ne s'en sert que si le système ne les a pas
if [ -n "${DTR_SECOURS:-}" ] && [ -d "$DTR_SECOURS/lib" ]; then
    mkdir -p "$d/lib-secours"
    for l in "$DTR_SECOURS"/lib/*.so.*; do
        [ "$(arch_elf "$l")" = "$arch" ] || err "$l n'est pas une bibliothèque $arch"
        cp "$l" "$d/lib-secours/"
    done
    [ ! -d "$DTR_SECOURS/licences" ] || cp -r "$DTR_SECOURS/licences" "$d/lib-secours/"
fi
chmod +x "$d/AppRun" "$d/bin/dtr-recomp" "$d/third_party/zig-linux/zig" "$d/build_zig.sh"

if [ "$outil" = aucun ]; then
    echo "AppDir : $d"
    exit 0
fi
rm -f "$out/$nom.AppImage"
set -- --no-appstream
[ -z "$runtime" ] || set -- "$@" --runtime-file "$runtime"
APPIMAGE_EXTRACT_AND_RUN=1 ARCH=$arch "$outil" "$@" "$d" "$out/$nom.AppImage"
rm -rf "$d"
echo "AppImage : $out/$nom.AppImage ($(du -k "$out/$nom.AppImage" | cut -f1) Ko)"
