#!/bin/sh
# Éditeur de liens pour cargo sous Linux : zig cc, avec une glibc ancienne (2.28) pour que le launcher tourne
# aussi sur Debian 10+, Raspberry Pi OS et SteamOS, quelle que soit la machine qui compile (même cible que
# build_zig.sh pour le jeu). Architecture : celle de la machine (x86_64 ou aarch64).
#   CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=tools/zig_linker.sh   (ou AARCH64)
#   DTR_ZIG : zig à utiliser (défaut : third_party/zig-linux/zig, sinon zig du PATH)
ici=$(cd "$(dirname "$0")/.." && pwd)
zig=${DTR_ZIG:-$ici/third_party/zig-linux/zig}
[ -x "$zig" ] || zig=zig
case $(uname -m) in
    aarch64|arm64) cible=aarch64-linux-gnu.2.28 ;;
    *) cible=x86_64-linux-gnu.2.28 ;;
esac
# options que zig cc ne connaît pas (ajoutées par rustc pour gcc) : on les retire.
# -Wl,--fix-cortex-a53-843419 : ajoutée par rustc sur aarch64 seulement (défaut des anciens Cortex-A53) ; lld de
# zig la refuse (« unsupported linker arg »). Même piège que pour dtr-recomp (tools/dtr_recomp_musl.sh).
args=""
for a in "$@"; do
    case $a in
        -Wl,--no-undefined-version|-Wl,-znostart-stop-gc|-Wl,-z,nostart-stop-gc|-Wl,-O1|-Wl,--fix-cortex-a53-843419) ;;
        *) args="$args $(printf "'%s'" "$(printf '%s' "$a" | sed "s/'/'\\\\''/g")")" ;;
    esac
done
eval "exec \"\$zig\" cc -target $cible $args"
