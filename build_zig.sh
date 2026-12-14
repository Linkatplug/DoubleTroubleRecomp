#!/bin/sh
# Compile tucker-recomp sous Linux (Steam Deck compris) sans make, Python ni paquets de développement :
# traducteur Rust (dtr-recomp) et zig, comme build_zig.bat sous Windows ; mêmes arguments :
#   sh build_zig.sh               -> traduit TUCKER.EXE et INTRO.EXE puis compile build/tucker et build/tucker_headless
#   sh build_zig.sh DOSSIER       -> idem, avec les exécutables du jeu pris dans DOSSIER (CD, ISO montée…)
#   sh build_zig.sh nogen [VER]   -> compile sans retraduire (C déjà généré pour la version VER, fr par défaut)
# Outils (premier trouvé) :
#   zig        : $DTR_ZIG, third_party/zig-linux/zig, ou zig dans le PATH (zig 0.14.1)
#   traducteur : $DTR_RECOMP, bin/dtr-recomp (release), recomp/target/release/dtr-recomp (cargo build --release)
#   SDL2       : en-têtes third_party/SDL2-linux/include/SDL2 (release), sinon pkg-config sdl2 ;
#                bibliothèques du système libSDL2-2.0.so.0 et libGL.so.1 (SteamOS et distributions de bureau)
# Le binaire vise glibc 2.28 : il tourne sur le Steam Deck et toute distribution récente. Voir docs/PORTABLE.md.
# Architecture : celle de la machine (uname -m), x86_64 ou aarch64 (ClockworkPi, Raspberry Pi 64 bits).
set -eu
cd "$(dirname "$0")"

err() { echo "$*" >&2; exit 1; }

case $(uname -m) in
    x86_64|amd64) ARCH=x86_64 ;;
    aarch64|arm64) ARCH=aarch64 ;;
    *) err "unsupported architecture: $(uname -m) (x86_64 or aarch64; a 32-bit ARM system will not do)" ;;
esac
# système 32 bits sur noyau 64 bits (Raspberry Pi OS 32 bits) : uname -m dit aarch64, les bibliothèques sont 32 bits
[ "$(getconf LONG_BIT 2>/dev/null || echo 64)" = 64 ] || err "32-bit system on a $ARCH kernel: install the 64-bit version of the system"

ZIG=${DTR_ZIG:-}
if [ -z "$ZIG" ]; then
    if [ -x third_party/zig-linux/zig ]; then ZIG=third_party/zig-linux/zig
    elif command -v zig >/dev/null 2>&1; then ZIG=zig
    else err "zig not found (third_party/zig-linux/zig, or DTR_ZIG)"; fi
fi
RECOMP=${DTR_RECOMP:-}
if [ -z "$RECOMP" ]; then
    if [ -x bin/dtr-recomp ]; then RECOMP=bin/dtr-recomp; else RECOMP=recomp/target/release/dtr-recomp; fi
fi

ARG1=${1:-}
VER=fr
ISO=${TUCKER_CD:-../extracted/iso/TUCKER}
if [ "$ARG1" = nogen ]; then
    VER=${2:-fr}
else
    [ -n "$ARG1" ] && ISO=$ARG1
    [ -x "$RECOMP" ] || err "translator not found: $RECOMP (cargo build --release in recomp/)"
    VER=$("$RECOMP" --version-jeu "$ISO") || err "game version not recognized in \"$ISO\""
fi
# jeu d'adresses : la version polonaise a le code de l'espagnole
case $VER in
    fr) ADDR=fr DEF="" ;;
    en) ADDR=en DEF="-DDTR_ADDR_EN" ;;
    es) ADDR=es DEF="-DDTR_ADDR_ES" ;;
    pl) ADDR=es DEF="-DDTR_ADDR_ES -DDTR_VER_PL" ;;
    de) ADDR=de DEF="-DDTR_ADDR_DE" ;;
    *) err "unknown version: $VER" ;;
esac
B=build; [ "$VER" = fr ] || B=build_$VER
echo "Version du jeu : $VER (adresses $ADDR), sortie dans $B/"

# exécutable du jeu à la casse près (ISO montée sous Linux : noms souvent en minuscules)
exe_du_jeu() {
    for f in "$ISO"/*; do
        [ "$(basename "$f" | tr '[:lower:]' '[:upper:]')" = "$1" ] && { echo "$f"; return 0; }
    done
    echo "$ISO/$1"
}
if [ "$ARG1" != nogen ]; then
    "$RECOMP" "$(exe_du_jeu TUCKER.EXE)" "$B/gen_tucker" tucker F "$ADDR"
    "$RECOMP" "$(exe_du_jeu INTRO.EXE)" "$B/gen_intro" intro I "$ADDR"
fi
[ -d "$B/gen_tucker" ] || err "generated C missing: $B/gen_tucker (run without nogen)"

# en-têtes SDL2 : ceux livrés avec le projet, sinon ceux du système
if [ -f third_party/SDL2-linux/include/SDL2/SDL.h ]; then
    SDL_INC="-Ithird_party/SDL2-linux/include/SDL2 -Ithird_party/SDL2-linux/include"
elif SDL_INC=$(pkg-config --cflags sdl2 2>/dev/null); then
    SDL_INC="$SDL_INC -idirafter /usr/include/$ARCH-linux-gnu"
else
    err "SDL2 headers not found (third_party/SDL2-linux, or the SDL2 development package)"
fi

# bibliothèques du système, liées par leur nom versionné (pas besoin des paquets -dev)
find_lib() {
    for d in /usr/lib/$ARCH-linux-gnu /lib/$ARCH-linux-gnu /usr/lib64 /lib64 /usr/lib /lib; do
        [ -e "$d/$1" ] && { echo "$d/$1"; return 0; }
    done
    command -v ldconfig >/dev/null 2>&1 && ldconfig -p 2>/dev/null | awk -v n="$1" '$1 == n { print $NF; exit }' | grep . && return 0
    [ -x /sbin/ldconfig ] && /sbin/ldconfig -p 2>/dev/null | awk -v n="$1" '$1 == n { print $NF; exit }' | grep . && return 0
    return 1
}
LIBDIR=$B/lib-systeme
mkdir -p "$LIBDIR"
# SDL2 : celle du système si elle existe (comme avant) ; sinon celle livrée avec l'AppImage ou l'archive Linux
# (third_party/SDL2-linux/lib, compilée pour la glibc 2.28 par tools/compiler_sdl2.sh), trouvée au lancement
# grâce au chemin relatif $ORIGIN/../third_party/SDL2-linux/lib (build/tucker -> third_party). DTR_SDL_LIVREE=1
# force celle livrée (essais).
SDL_LIVREE=third_party/SDL2-linux/lib/libSDL2-2.0.so.0
RPATH=""
if [ "${DTR_SDL_LIVREE:-0}" != 1 ] && SDL_SO=$(find_lib libSDL2-2.0.so.0); then
    :
elif [ -f "$SDL_LIVREE" ]; then
    SDL_SO=$PWD/$SDL_LIVREE
    RPATH='$ORIGIN/../third_party/SDL2-linux/lib'
    echo "SDL2 : celle livrée avec le projet ($SDL_LIVREE)"
else
    err "libSDL2-2.0.so.0 not found: install SDL2 (package sdl2 or libsdl2-2.0-0)"
fi
GL_SO=$(find_lib libGL.so.1) || err "libGL.so.1 not found: install the OpenGL drivers (Mesa)"
ln -sf "$SDL_SO" "$LIBDIR/libSDL2.so"
ln -sf "$GL_SO" "$LIBDIR/libGL.so"

mkdir -p build/zig-cache-linux
export ZIG_GLOBAL_CACHE_DIR="$PWD/build/zig-cache-linux" ZIG_LOCAL_CACHE_DIR="$PWD/build/zig-cache-linux"

# version inscrite dans les rapports de bug (commit, suivi de + si runtime/ a des modifications non commitées)
COMMIT=$(git rev-parse --short HEAD 2>/dev/null || echo inconnu)
git diff --quiet HEAD -- runtime 2>/dev/null || COMMIT="$COMMIT+"
# archive de release ou AppImage (pas de .git) : version écrite par tools/paquet_release.sh
[ -f VERSION ] && COMMIT=$(head -n 1 VERSION)

JEU=""
for f in cpu fpu loader dos machine audio ail menu zones report saves crash mods hd png sprites overrides main; do
    JEU="$JEU runtime/$f.c"
done
JEU="$JEU $(ls "$B"/gen_tucker/*.c "$B"/gen_intro/*.c | tr '\n' ' ')"

# -fwrapv -fno-strict-aliasing : le C traduit suppose l'arithmétique et la mémoire « à la x86 », comme MSVC ;
# -Wno-date-time : zig refuse __DATE__/__TIME__ par défaut (date de compilation des rapports de bug) ;
# -fsigned-char : char est signé sur x86 mais pas sur ARM (le runtime le suppose signé, comme MSVC)
ZFLAGS="-target $ARCH-linux-gnu.2.28 -O ReleaseFast -fstrip -lc -lm -lpthread"
CFLAGS="-std=gnu11 -fwrapv -fno-strict-aliasing -fsigned-char -Wno-date-time -Wno-comment -w"
INC="-Iruntime -I$B/gen_tucker -I$B/gen_intro $DEF -DDTR_COMMIT=\"$COMMIT\""

# shellcheck disable=SC2086
"$ZIG" build-exe $ZFLAGS --name tucker_headless -femit-bin="$B/tucker_headless" -cflags $CFLAGS -- runtime/host_headless.c $JEU $INC
set --
[ -z "$RPATH" ] || set -- -rpath "$RPATH"
# shellcheck disable=SC2086
"$ZIG" build-exe $ZFLAGS "$@" --name tucker -femit-bin="$B/tucker" -cflags $CFLAGS -- \
    runtime/host_sdl.c runtime/gfx_gl.c runtime/hd_sprites.c runtime/dxt.c $JEU $INC $SDL_INC -L"$LIBDIR" -lSDL2 -lGL
echo "OK : $B/tucker et $B/tucker_headless (version $VER, zig, $ARCH, glibc 2.28)"
