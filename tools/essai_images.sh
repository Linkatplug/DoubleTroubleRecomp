#!/bin/sh
# Essai de non-régression : rejoue des scénarios fixes avec l'hôte sans affichage (temps virtuel
# déterministe) et écrit les images BMP et le son, pour comparer deux compilations octet par octet.
#
#   tools/essai_images.sh HEADLESS DOSSIER            produit les images dans DOSSIER
#   tools/essai_images.sh --comparer DOSSIER1 DOSSIER2  compare deux séries d'images
#
# À lancer depuis la racine du dépôt (chemins du jeu par défaut : ../extracted/iso/TUCKER,
# ../Install/C ; sauvegardes SAVEGM.01, 03, 05, 07 dans saves/). Rien n'est écrit hors de DOSSIER.
# Git Bash sous Windows, ou n'importe quel shell POSIX sous Linux.
set -e

if [ "$1" = "--comparer" ]; then
    a=$2 b=$3 diff=0 n=0
    for f in $(cd "$a" && find . -type f \( -name '*.bmp' -o -name '*.wav' \) | sort); do   # pas les journaux (fins de ligne)
        n=$((n + 1))
        if ! cmp -s "$a/$f" "$b/$f"; then echo "différent : $f"; diff=$((diff + 1)); fi
    done
    echo "$n fichiers comparés, $diff différents"
    [ "$diff" -eq 0 ]
    exit
fi

exe=$1 out=$2
[ -x "$exe" ] || { echo "usage : $0 HEADLESS DOSSIER | --comparer D1 D2"; exit 2; }
mkdir -p "$out"

scenario() {   # nom, options
    nom=$1; shift
    mkdir -p "$out/$nom"
    "$exe" "$@" --dossier "$out/$nom" > "$out/$nom.log" 2>&1
    echo "$nom : $(ls "$out/$nom" | wc -l) images"
}

scenario intro --intro --images 4200 --tous 60 --wav "$out/intro.wav"
scenario jeu --sans-intro --images 2800 --tous 70 --clic 300,160,120 --clic 900,250,150
for n in 01 03 05 07; do
    scenario "p$n" --charger "$n" --images 1400 --tous 70
done
