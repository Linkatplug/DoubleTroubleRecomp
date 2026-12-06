#!/bin/sh
# Fabrique l'AppImage Linux x86_64 : AppRun (tools/appimage), runtime/ et build_zig.sh, zig allégé, en-têtes SDL2
# et dtr-recomp. Aucun fichier du jeu : l'AppImage compile le jeu chez le joueur, à partir de son CD.
#
#   sh tools/paquet_appimage.sh SORTIE NOM ZIG SDL RECOMP APPIMAGETOOL [RUNTIME]
#
#   ZIG, SDL, RECOMP : comme pour tools/paquet_release.sh linux
#   APPIMAGETOOL     : appimagetool x86_64 (lancé avec APPIMAGE_EXTRACT_AND_RUN=1 : pas besoin de FUSE)
#                      ou « aucun » pour seulement préparer SORTIE/NOM.AppDir (essai de AppRun sans paquet)
#   RUNTIME          : runtime-x86_64 de AppImage/type2-runtime ; sans lui, appimagetool le télécharge
# Résultat : SORTIE/NOM.AppImage. Voir docs/PORTABLE.md (AppImage).
set -eu
[ $# -ge 6 ] || { sed -n '5p' "$0" >&2; exit 2; }
out=$1 nom=$2 zig=$3 sdl=$4 recomp=$5 outil=$6 runtime=${7:-}
ici=$(pwd)
cd "$(dirname "$0")/.."
depot=$(pwd)
cd "$ici"
err() { echo "$*" >&2; exit 1; }
[ -f "$zig/zig" ] || err "zig introuvable dans $zig"
[ -f "$sdl/include/SDL2/_real_SDL_config.h" ] || err "en-têtes SDL2 pour Linux introuvables dans $sdl/include/SDL2"
[ -f "$recomp" ] || err "traducteur introuvable : $recomp"
[ "$outil" = aucun ] || [ -f "$outil" ] || err "appimagetool introuvable : $outil"
[ -z "$runtime" ] || [ -f "$runtime" ] || err "runtime AppImage introuvable : $runtime"

mkdir -p "$out"
out=$(cd "$out" && pwd)
d=$out/$nom.AppDir
rm -rf "$d"
mkdir -p "$d/bin" "$d/third_party/SDL2-linux"
# seulement ce qu'il faut pour compiler : runtime/ et build_zig.sh (le reste du dépôt est dans l'archive .tar.xz)
git -C "$depot" archive --format=tar HEAD runtime build_zig.sh LICENSE | tar -x -C "$d"
git -C "$depot" describe --tags --always > "$d/VERSION"
cp "$depot/tools/appimage/AppRun" "$d/AppRun"
cp "$depot/tools/appimage/doubletroublerecomp.desktop" "$d/"
cp "$depot/assets/icon/dtr-256.png" "$d/doubletroublerecomp.png"
ln -s doubletroublerecomp.png "$d/.DirIcon"
cp -r "$zig" "$d/third_party/zig-linux"
sh "$depot/tools/alleger_zig.sh" "$d/third_party/zig-linux" linux
cp -r "$sdl/include" "$d/third_party/SDL2-linux/"
for f in copyright LICENSE.txt; do [ -f "$sdl/$f" ] && cp "$sdl/$f" "$d/third_party/SDL2-linux/"; done
cp "$recomp" "$d/bin/dtr-recomp"
chmod +x "$d/AppRun" "$d/bin/dtr-recomp" "$d/third_party/zig-linux/zig" "$d/build_zig.sh"

if [ "$outil" = aucun ]; then
    echo "AppDir : $d"
    exit 0
fi
rm -f "$out/$nom.AppImage"
set -- --no-appstream
[ -z "$runtime" ] || set -- "$@" --runtime-file "$runtime"
APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64 "$outil" "$@" "$d" "$out/$nom.AppImage"
rm -rf "$d"
echo "AppImage : $out/$nom.AppImage ($(du -k "$out/$nom.AppImage" | cut -f1) Ko)"
