#!/bin/sh
# Compile libSDL2-2.0.so.0 pour Linux avec zig, pour la glibc 2.28 (comme le jeu et le launcher) : elle est livrée
# dans l'AppImage et l'archive Linux (third_party/SDL2-linux/lib), et build_zig.sh s'en sert quand le système n'a
# pas de SDL2. X11, Wayland, PulseAudio, PipeWire, ALSA… sont chargés à l'exécution (dlopen) : la bibliothèque
# ne dépend que de la libc, ce qui la rend utilisable partout.
#
#   sh tools/compiler_sdl2.sh SOURCES.tar.gz ZIG SORTIE
#
#   SOURCES.tar.gz : SDL2-X.Y.Z.tar.gz de https://github.com/libsdl-org/SDL/releases (même version que les en-têtes)
#   ZIG            : dossier de zig (la cible est l'architecture de zig : x86_64 ou aarch64)
#   SORTIE         : dossier où écrire lib/libSDL2-2.0.so.0
# Il faut les en-têtes de développement de X11, Wayland, PulseAudio et ALSA sur la machine qui compile
# (Debian/Ubuntu : libx11-dev libxext-dev libxrandr-dev libxcursor-dev libxi-dev libxss-dev libxfixes-dev
# libxkbcommon-dev libwayland-dev wayland-protocols libdecor-0-dev libpulse-dev libasound2-dev libpipewire-0.3-dev
# libdbus-1-dev libudev-dev libegl-dev libgles-dev) : SDL ne prend un pilote que si son en-tête est là.
set -eu
[ $# -eq 3 ] || { sed -n '7p' "$0" >&2; exit 2; }
src=$(readlink -f "$1") zig=$(readlink -f "$2") out=$3
mkdir -p "$out/lib"
out=$(readlink -f "$out")
case $(od -An -t u2 -j 18 -N 2 "$zig/zig" | tr -d ' ') in
    62) arch=x86_64 ;; 183) arch=aarch64 ;; *) echo "architecture de zig non reconnue" >&2; exit 1 ;;
esac
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar -xzf "$src" -C "$tmp"
cd "$tmp"/SDL2-*
# zig cc avec ses propres en-têtes de la glibc 2.28 ; ceux du système viennent après (X11, Wayland…)
cat > "$tmp/cc" <<EOF
#!/bin/sh
exec "$zig/zig" cc -target $arch-linux-gnu.2.28 "\$@" -idirafter /usr/include -idirafter /usr/include/$arch-linux-gnu -L/usr/lib/$arch-linux-gnu
EOF
chmod +x "$tmp/cc"
export ZIG_GLOBAL_CACHE_DIR="$tmp/zig-cache" ZIG_LOCAL_CACHE_DIR="$tmp/zig-cache"
CC="$tmp/cc" AR="$zig/zig ar" RANLIB="$zig/zig ranlib" CFLAGS="-O2" ./configure --host=$arch-linux-gnu \
    --disable-static --enable-shared --disable-rpath --enable-x11-shared --enable-wayland-shared \
    --enable-pulseaudio-shared --enable-pipewire-shared --enable-alsa-shared --enable-libdecor-shared \
    --disable-oss --disable-esd --disable-arts --disable-nas --disable-sndio --disable-jack --disable-video-vulkan \
    > "$tmp/configure.log" 2>&1 || { tail -n 30 "$tmp/configure.log" >&2; exit 1; }
cp "$tmp/configure.log" config.log "$out/" 2>/dev/null || true
make -j"$(nproc)" > "$tmp/make.log" 2>&1 || { tail -n 30 "$tmp/make.log" >&2; exit 1; }
so=$(readlink -f build/.libs/libSDL2-2.0.so.0)
cp "$so" "$out/lib/libSDL2-2.0.so.0"
"$zig/zig" objcopy --strip-all "$out/lib/libSDL2-2.0.so.0" "$out/lib/libSDL2-2.0.so.0.tmp" 2>/dev/null &&
    mv "$out/lib/libSDL2-2.0.so.0.tmp" "$out/lib/libSDL2-2.0.so.0" || rm -f "$out/lib/libSDL2-2.0.so.0.tmp"
grep -E "^ *(Video drivers|Audio drivers|Input drivers)" "$tmp/configure.log" || true
echo "SDL2 : $out/lib/libSDL2-2.0.so.0 ($arch, glibc 2.28, $(du -k "$out/lib/libSDL2-2.0.so.0" | cut -f1) Ko)"
