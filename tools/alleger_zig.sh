#!/bin/sh
# Allège un zig 0.14.1 décompressé pour la release : ne garde que ce qu'il faut pour compiler le jeu en C
# pour un seul système (Windows x86_64 avec mingw, ou Linux x86_64 / aarch64 avec glibc).
#   sh tools/alleger_zig.sh DOSSIER_ZIG windows|linux|linux-aarch64      (linux = linux-x86_64)
# Travaille SUR PLACE : à lancer sur une copie. Voir docs/PORTABLE.md (release).
set -eu
z=$1 cible=$2
[ -d "$z/lib/libc/include" ] || { echo "pas un dossier zig : $z" >&2; exit 2; }
case $cible in
    windows) garder="any-windows-any" ; libc="mingw" ;;
    linux|linux-x86_64) garder="generic-glibc x86_64-linux-gnu x86-linux-any any-linux-any" ; libc="glibc" ;;
    linux-aarch64)      garder="generic-glibc aarch64-linux-gnu aarch64-linux-any any-linux-any" ; libc="glibc" ;;
    *) echo "cible : windows, linux (x86_64) ou linux-aarch64" >&2; exit 2 ;;
esac
avant=$(du -sk "$z" | cut -f1)
# en-têtes de la bibliothèque C : seulement ceux de la cible
for d in "$z"/lib/libc/include/*/; do
    n=$(basename "$d")
    case " $garder " in *" $n "*) ;; *) rm -rf "$d" ;; esac
done
# sources des bibliothèques C des autres systèmes
for d in "$z"/lib/libc/*/; do
    n=$(basename "$d")
    [ "$n" = include ] || [ "$n" = "$libc" ] || rm -rf "$d"
done
# C++, sanitizers, fuzzer, documentation : le jeu est en C
rm -rf "$z/lib/libcxx" "$z/lib/libcxxabi" "$z/lib/tsan" "$z/lib/fuzzer" "$z/lib/fuzzer.zig" "$z/lib/docs" "$z/doc"
apres=$(du -sk "$z" | cut -f1)
echo "zig allégé pour $cible : $((avant / 1024)) Mo -> $((apres / 1024)) Mo"
