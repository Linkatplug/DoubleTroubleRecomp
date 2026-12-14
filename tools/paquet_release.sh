#!/bin/sh
# Prépare une archive de release : les sources du projet (git archive de HEAD) et de quoi compiler le jeu
# sans rien installer (zig allégé, SDL2, traducteur dtr-recomp). Aucun fichier du jeu : le C est généré chez
# le joueur, à partir de son CD.
#
#   sh tools/paquet_release.sh windows SORTIE NOM ZIG SDL RECOMP [LAUNCHER]
#   sh tools/paquet_release.sh linux   SORTIE NOM ZIG SDL RECOMP [LAUNCHER]
#
#   ZIG      zig 0.14.1 décompressé pour le système visé (copié puis allégé : l'original n'est pas touché) ;
#            sous Linux, l'architecture (x86_64 ou aarch64) est celle de ce zig, et RECOMP doit être la même
#   SDL      windows : le dossier SDL2-2.32.10 (archive SDL2-devel-2.32.10-VC.zip)
#            linux   : un dossier qui contient include/SDL2 (en-têtes de libsdl2-dev avec _real_SDL_config.h)
#   RECOMP   dtr-recomp compilé pour le système visé (cargo build --release dans recomp/)
#   LAUNCHER DoubleTroubleLauncher(.exe) du système visé (facultatif) ; sous Linux, de la même architecture
# Résultat : SORTIE/NOM.zip (windows) ou SORTIE/NOM.tar.xz (linux), avec un dossier racine DoubleTroubleRecomp/.
# Voir docs/PORTABLE.md (Release).
set -eu
[ $# -ge 6 ] || { sed -n '6,7p' "$0" >&2; exit 2; }
os=$1 out=$2 nom=$3 zig=$4 sdl=$5 recomp=$6 launcher=${7:-}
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

case $os in
    windows) [ -f "$zig/zig.exe" ] || err "zig.exe introuvable dans $zig"
             [ -f "$sdl/lib/x64/SDL2.dll" ] || err "SDL2.dll introuvable dans $sdl/lib/x64" ;;
    linux)   [ -f "$zig/zig" ] || err "zig introuvable dans $zig"
             [ -f "$sdl/include/SDL2/_real_SDL_config.h" ] || err "en-têtes SDL2 pour Linux introuvables dans $sdl/include/SDL2"
             arch=$(arch_elf "$zig/zig")
             [ "$arch" != inconnue ] || err "architecture de $zig/zig non reconnue (x86_64 ou aarch64)"
             [ "$(arch_elf "$recomp")" = "$arch" ] || err "$recomp n'est pas un exécutable Linux $arch, comme zig"
             echo "architecture : $arch" ;;
    *) err "système : windows ou linux" ;;
esac
[ -f "$recomp" ] || err "traducteur introuvable : $recomp"

mkdir -p "$out"
out=$(cd "$out" && pwd)
etage=$out/$nom
racine=$etage/DoubleTroubleRecomp
rm -rf "$etage"
mkdir -p "$etage"
git -C "$depot" archive --format=tar --prefix=DoubleTroubleRecomp/ HEAD | tar -x -C "$etage"
# version inscrite dans les rapports de bug du jeu compilé (l'archive n'a pas de .git)
git -C "$depot" describe --tags --always > "$racine/VERSION"
mkdir -p "$racine/third_party" "$racine/bin"

if [ "$os" = windows ]; then
    cp -r "$zig" "$racine/third_party/zig"
    sh "$depot/tools/alleger_zig.sh" "$racine/third_party/zig" windows
    # SDL2 : en-têtes, bibliothèque d'import et DLL (ni .pdb ni bibliothèques de test)
    s=$racine/third_party/SDL2-2.32.10
    mkdir -p "$s/lib/x64"
    cp -r "$sdl/include" "$s/"
    cp "$sdl/lib/x64/SDL2.dll" "$sdl/lib/x64/SDL2.lib" "$s/lib/x64/"
    for f in LICENSE.txt README-SDL.txt; do [ -f "$sdl/$f" ] && cp "$sdl/$f" "$s/"; done
    cp "$recomp" "$racine/bin/dtr-recomp.exe"
    [ -z "$launcher" ] || cp "$launcher" "$racine/"
    rm -f "$out/$nom.zip"
    # tar de Windows (bsdtar) sait écrire un zip ; sinon zip, sinon PowerShell
    if [ -x /c/Windows/System32/tar.exe ]; then
        (cd "$etage" && /c/Windows/System32/tar.exe -a -c -f "../$nom.zip" DoubleTroubleRecomp)
    elif command -v zip >/dev/null 2>&1; then
        (cd "$etage" && zip -qr9 "../$nom.zip" DoubleTroubleRecomp)
    else
        (cd "$etage" && powershell -NoProfile -Command "Compress-Archive -Path DoubleTroubleRecomp -DestinationPath ../$nom.zip")
    fi
    archive=$out/$nom.zip
else
    cp -r "$zig" "$racine/third_party/zig-linux"
    sh "$depot/tools/alleger_zig.sh" "$racine/third_party/zig-linux" "linux-$arch"
    mkdir -p "$racine/third_party/SDL2-linux"
    cp -r "$sdl/include" "$racine/third_party/SDL2-linux/"
    for f in copyright LICENSE.txt; do [ -f "$sdl/$f" ] && cp "$sdl/$f" "$racine/third_party/SDL2-linux/"; done
    # SDL2 compilée pour la glibc 2.28 (tools/compiler_sdl2.sh) : sert quand le système n'en a pas
    if [ -f "$sdl/lib/libSDL2-2.0.so.0" ]; then
        mkdir -p "$racine/third_party/SDL2-linux/lib"
        cp "$sdl/lib/libSDL2-2.0.so.0" "$racine/third_party/SDL2-linux/lib/"
    fi
    # bibliothèques de secours de la fenêtre du launcher (DTR_SECOURS, voir tools/paquet_appimage.sh)
    if [ -n "${DTR_SECOURS:-}" ] && [ -d "$DTR_SECOURS/lib" ]; then
        mkdir -p "$racine/lib-secours"
        cp "$DTR_SECOURS"/lib/*.so.* "$racine/lib-secours/"
        [ ! -d "$DTR_SECOURS/licences" ] || cp -r "$DTR_SECOURS/licences" "$racine/lib-secours/"
    fi
    cp "$recomp" "$racine/bin/dtr-recomp"
    # même lanceur que l'AppImage : ouvre le launcher (ou demande le CD, compile dans
    # ~/.local/share/DoubleTroubleRecomp et lance)
    cp "$depot/tools/appimage/AppRun" "$racine/DoubleTroubleRecomp.sh"
    if [ -n "$launcher" ]; then
        [ "$(arch_elf "$launcher")" = "$arch" ] || err "$launcher n'est pas un exécutable Linux $arch"
        cp "$launcher" "$racine/DoubleTroubleLauncher"
        chmod +x "$racine/DoubleTroubleLauncher"
    fi
    chmod +x "$racine/bin/dtr-recomp" "$racine/third_party/zig-linux/zig" "$racine/build_zig.sh" "$racine/DoubleTroubleRecomp.sh"
    rm -f "$out/$nom.tar.xz"
    (cd "$etage" && tar -c DoubleTroubleRecomp | xz -6 -T0 > "../$nom.tar.xz")
    archive=$out/$nom.tar.xz
fi
rm -rf "$etage"
echo "archive : $archive ($(du -k "$archive" | cut -f1) Ko)"
