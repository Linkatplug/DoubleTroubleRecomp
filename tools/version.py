"""Reconnaît la version du jeu par l'empreinte MD5 de TUCKER.EXE (et de INTRO.EXE).

    python -I tools/version.py DOSSIER_DU_JEU        -> affiche « fr », « en », « es », « pl » ou « de »
    python -I tools/version.py DOSSIER_DU_JEU addr   -> jeu d'adresses à utiliser (pl -> es)

Code de sortie 1 et message si la version n'est pas reconnue : ses adresses ne sont pas connues, le
runtime ne peut pas la faire tourner telle quelle (voir tools/port_addr.py pour en ajouter une).

Le launcher a sa copie de ces tables (launcher/src/version.rs) : une version ajoutée ici doit l'être là aussi.
"""
import hashlib
import os
import sys

# TUCKER.EXE -> version
TUCKER = {
    "27e2fc60dc9ee161ebeb65ac14b7f145": "fr",   # CD français (26/11/1996)
    "4fd8130f0416b06eba817cc20f5bc1d2": "en",   # version anglaise (07/06/1996)
    "986be438689b790880be5e0c7012a658": "es",   # version espagnole (28/01/1997)
    "1a7682b53f4541ac478a96948537be49": "pl",   # réédition polonaise : TUCKER.EXE espagnol, deux tailles de texte changées
    "5942bae6977bebfd74ee284f3d54bec3": "de",   # version allemande (12/01/1997)
}
# INTRO.EXE attendu pour chaque version
INTRO = {
    "fr": "056db10c9e41b1eb2ee6e1f7efe96fce", "en": "056db10c9e41b1eb2ee6e1f7efe96fce",
    "es": "056db10c9e41b1eb2ee6e1f7efe96fce", "pl": "056db10c9e41b1eb2ee6e1f7efe96fce",
    "de": "a5fc4e800af8a29242ad55b01aa54242",
}
# jeu d'adresses (runtime/addr_<x>.h, listes runtime/*_<x>.txt) de chaque version
ADDR = {"fr": "fr", "en": "en", "es": "es", "pl": "es", "de": "de"}


def md5(path: str) -> str:
    with open(path, "rb") as f:
        return hashlib.md5(f.read()).hexdigest()


def detect(folder: str) -> str:
    t = os.path.join(folder, "TUCKER.EXE")
    if not os.path.exists(t):
        sys.exit(f"TUCKER.EXE introuvable dans {folder}")
    v = TUCKER.get(md5(t))
    if v is None:
        sys.exit(f"version de TUCKER.EXE non reconnue ({md5(t)}) : ses adresses ne sont pas connues")
    i = os.path.join(folder, "INTRO.EXE")
    if os.path.exists(i) and md5(i) != INTRO[v]:
        sys.exit(f"INTRO.EXE inattendu pour la version {v} ({md5(i)})")
    return v


if __name__ == "__main__":
    v = detect(sys.argv[1])
    print(ADDR[v] if len(sys.argv) > 2 and sys.argv[2] == "addr" else v)
