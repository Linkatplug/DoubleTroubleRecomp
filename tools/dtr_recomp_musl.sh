#!/bin/sh
# Compile dtr-recomp en musl statique, comme release.yml, sur un PC Linux x86_64 (ou WSL) :
#   sh tools/dtr_recomp_musl.sh x86_64     # musl-gcc (paquet musl-tools), comme la CI
#   sh tools/dtr_recomp_musl.sh aarch64    # croisé : zig sert de compilateur C et d'éditeur de liens
# Prérequis : rustup avec la cible <arch>-unknown-linux-musl ; pour aarch64, zig (DTR_ZIG, third_party/zig-linux/zig
# ou le PATH). Sortie : recomp/target/<arch>-unknown-linux-musl/release/dtr-recomp. Voir docs/PORTABLE.md.
# La CI compile aarch64 sur une machine ARM avec musl-gcc ; ce chemin croisé sert aux essais locaux (sous qemu).
set -eu
cd "$(dirname "$0")/.."
arch=${1:-x86_64}
cible=$arch-unknown-linux-musl
err() { echo "$*" >&2; exit 1; }
command -v cargo >/dev/null 2>&1 || err "cargo introuvable (rustup)"
case $arch in
    x86_64)
        command -v musl-gcc >/dev/null 2>&1 || err "musl-gcc introuvable (paquet musl-tools)"
        export CC_x86_64_unknown_linux_musl=musl-gcc ;;
    aarch64)
        zig=${DTR_ZIG:-}
        if [ -z "$zig" ]; then
            if [ -x third_party/zig-linux/zig ]; then zig=$PWD/third_party/zig-linux/zig
            else zig=$(command -v zig) || err "zig introuvable (DTR_ZIG ou third_party/zig-linux/zig)"; fi
        fi
        # enveloppe : cc-rs ajoute --target=<triplet Rust> et rustc -Wl,--fix-cortex-a53-843419, inconnus de zig
        w=$PWD/recomp/target/zig-cc-$arch
        mkdir -p recomp/target
        cat > "$w" <<FIN
#!/bin/sh
n=\$#
while [ "\$n" -gt 0 ]; do
    a=\$1; shift; n=\$((n - 1))
    case \$a in --target=*|-Wl,--fix-cortex-a53-843419) ;; *) set -- "\$@" "\$a" ;; esac
done
exec "$zig" cc -target aarch64-linux-musl "\$@"
FIN
        printf '#!/bin/sh\nexec "%s" ar "$@"\n' "$zig" > "$w-ar"
        chmod +x "$w" "$w-ar"
        export CC_aarch64_unknown_linux_musl="$w" AR_aarch64_unknown_linux_musl="$w-ar" \
               CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="$w" \
               CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C link-self-contained=no"   # crt et libc de zig
        ;;
    *) err "architecture : x86_64 ou aarch64" ;;
esac
cd recomp
cargo build --release --locked --target "$cible"
r=$PWD/target/$cible/release/dtr-recomp
file "$r" 2>/dev/null || true
echo "OK : $r"
