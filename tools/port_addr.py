"""Retrouve dans une autre version de TUCKER.EXE / INTRO.EXE les adresses de la version française.

    python -I tools/port_addr.py FR.EXE AUTRE.EXE runtime/addr_fr.h [--intro] [--liste FICHIER...]

Pour chaque adresse de addr_fr.h (préfixe FN_/ADR_ pour TUCKER.EXE, INTRO_ pour INTRO.EXE avec --intro) :
- fonction ou point du code : on cherche les octets qui suivent l'adresse dans l'autre exécutable, en masquant
  ce qui change d'une version à l'autre (adresses relogées, déplacements des call/jmp) ; la signature
  s'allonge jusqu'à n'avoir qu'une seule place. À défaut, on passe par les appels vers cette fonction.
- variable : on prend les instructions du code français qui la citent (relocations), on les retrouve dans
  l'autre version, et on lit l'adresse qu'elles y citent. Vote entre tous les sites.
Une variable jamais citée directement est placée par rapport à la plus proche variable citée.
Affiche une ligne par nom : nouvelle adresse, méthode, et accord des votes. Ne modifie rien.
Avec --liste, traduit aussi les adresses en tête de ligne d'un fichier (overrides_*.txt, attentes_*.txt).
"""
from __future__ import annotations

import re
import sys
from collections import Counter

sys.path.insert(0, __import__("os").path.dirname(__file__))
from le import load_le  # noqa: E402


class Img:
    def __init__(self, path: str):
        self.le = load_le(path)
        c = self.le.code
        self.cbase, self.code = c.base, bytes(c.data[:c.vsize])
        self.fix = self.le.fixups
        self.mask = bytearray(len(self.code))          # 1 = octet qui peut changer d'une version à l'autre
        for s in self.fix:
            for k in range(4):
                i = s - self.cbase + k
                if 0 <= i < len(self.mask):
                    self.mask[i] = 1
        cd = self.code
        for i in range(len(cd) - 5):                   # déplacements relatifs probables (call/jmp rel32, jcc rel32)
            if cd[i] in (0xE8, 0xE9) or (cd[i] == 0x0F and 0x80 <= cd[i + 1] <= 0x8F):
                k = i + (2 if cd[i] == 0x0F else 1)
                for j in range(k, min(k + 4, len(cd))):
                    self.mask[j] = 1
        self.by_target: dict[int, list[int]] = {}
        for s, t in self.fix.items():
            self.by_target.setdefault(t, []).append(s)

    def in_code(self, a: int) -> bool:
        return self.cbase <= a < self.cbase + len(self.code)

    def pattern(self, a: int, n: int) -> bytes | None:
        i = a - self.cbase
        if i < 0 or i + n > len(self.code):
            return None
        out = bytearray()
        for k in range(n):
            out += b"." if self.mask[i + k] else re.escape(bytes([self.code[i + k]]))
        return bytes(out)


def find_unique(src: Img, dst: Img, a: int, lens=(16, 24, 32, 48, 64, 96, 128, 192, 256)) -> int | None:
    """position de a (adresse de code de src) dans dst, par signature masquée unique"""
    for n in lens:
        p = src.pattern(a, n)
        if p is None or p.count(b".") > n * 0.6:
            continue
        ms = [m.start() for m in re.finditer(p, dst.code, re.DOTALL)]
        if len(ms) == 1:
            return ms[0] + dst.cbase
        if not ms:
            return None
    return None


def find_around(src: Img, dst: Img, a: int, before=24, after=16) -> int | None:
    """position de a dans dst par une fenêtre qui l'entoure (instruction au milieu d'une fonction)"""
    for b, f in ((before, after), (40, 24), (64, 32), (96, 48), (16, 12)):
        p = src.pattern(a - b, b + f)
        if p is None:
            continue
        ms = [m.start() for m in re.finditer(p, dst.code, re.DOTALL)]
        if len(ms) == 1:
            return ms[0] + dst.cbase + b
    return None


def map_code(src: Img, dst: Img, a: int) -> tuple[int | None, str]:
    r = find_unique(src, dst, a)
    if r is not None:
        return r, "signature"
    for d in (8, 16, 24, 32, 48, 64):                 # début modifié : signature un peu plus loin…
        r = find_unique(src, dst, a + d)
        if r is not None:
            # …puis on recule jusqu'aux premiers octets de la fonction (le code entre deux peut avoir changé
            # de longueur) : occurrence la plus proche de r - d, au plus d + 32 octets avant r
            for n in (12, 8, 6):
                p = src.pattern(a, n)
                lo = max(0, r - d - 32 - dst.cbase)
                hits = [m.start() + lo + dst.cbase for m in re.finditer(p, dst.code[lo:r - dst.cbase], re.DOTALL)]
                if hits:
                    best = min(hits, key=lambda h: abs(h - (r - d)))
                    return best, f"signature +{d}, début {n} octets (À VÉRIFIER)"
            return r - d, f"signature +{d} (À VÉRIFIER)"
    votes = Counter()                                  # par les appels « call a »
    cd = src.code
    for i in range(len(cd) - 5):
        if cd[i] == 0xE8 and (src.cbase + i + 5 + int.from_bytes(cd[i + 1:i + 5], "little", signed=True)) == a:
            j = find_around(src, dst, src.cbase + i)
            if j is not None:
                k = j - dst.cbase
                if dst.code[k] == 0xE8:
                    votes[dst.cbase + k + 5 + int.from_bytes(dst.code[k + 1:k + 5], "little", signed=True)] += 1
    if votes:
        (v, n), = votes.most_common(1)
        return v, f"appels {n}/{sum(votes.values())}"
    p = src.pattern(a, 12)                             # dernier recours : même code à la même adresse
    if p and dst.in_code(a) and re.match(p, dst.code[a - dst.cbase:a - dst.cbase + 12], re.DOTALL):
        return a, "même adresse, 12 octets (À VÉRIFIER)"
    return None, "introuvable"


def map_data(src: Img, dst: Img, a: int) -> tuple[int | None, str]:
    def votes_for(t: int) -> Counter:
        v = Counter()
        for s in src.by_target.get(t, []):
            if not src.in_code(s):
                continue
            j = find_around(src, dst, s)
            if j is not None and j in dst.fix:
                v[dst.fix[j]] += 1
        return v
    v = votes_for(a)
    if v:
        (r, n), = v.most_common(1)
        return r, f"cité {n}/{sum(v.values())}"
    # variable jamais citée telle quelle : voisine citée la plus proche (dessous puis dessus)
    cites = sorted(t for t in src.by_target if not src.in_code(t))
    below = [t for t in cites if a - 256 <= t < a][::-1]
    above = [t for t in cites if a < t <= a + 256]
    res = []
    for t in below[:3] + above[:3]:
        vt = votes_for(t)
        if vt:
            (r, n), = vt.most_common(1)
            res.append((r + (a - t), t))
    if res:
        c = Counter(r for r, _ in res)
        (r, n), = c.most_common(1)
        return r, f"voisine {n}/{len(res)} (ex. {res[0][1]:#x})"
    return None, "introuvable"


def parse_addr_h(path: str, intro: bool):
    out = []
    for line in open(path, encoding="utf-8"):
        m = re.match(r"#define\s+(\w+)\s+(F_|I_)?([0-9a-fA-Fx]+)u?\b", line)
        if not m:
            continue
        name, pre, val = m.groups()
        if name.startswith("TUCKER_") or not (name.startswith(("FN_", "ADR_", "INTRO_"))):
            continue
        if name.startswith("INTRO_") != intro:
            continue
        out.append((name, pre or "", int(val, 16)))
    return out


def write_header(fr_h: str, out_h: str, lang: str, mapping: dict, intro: bool, exe: str):
    """addr_xx.h : copie de addr_fr.h (ou de out_h existant pour --intro) avec les adresses traduites"""
    import os
    base = out_h if intro and os.path.exists(out_h) else fr_h
    lines = open(base, encoding="utf-8").read().split("\n")
    out = []
    for line in lines:
        m = re.match(r"(#define\s+(\w+)\s+)(F_|I_)?([0-9a-fA-Fx]+)(u?)(\b.*)", line)
        if m and m.group(2).startswith(("FN_", "ADR_", "INTRO_")) and not m.group(2).startswith("TUCKER_") \
                and m.group(2).startswith("INTRO_") == intro:
            a = int(m.group(4), 16)
            r = mapping[a]
            val = f"{m.group(3)}{r:08x}" if m.group(3) else f"{r:#07x}"
            line = m.group(1) + val + m.group(5) + m.group(6)
        out.append(line)
    if not intro:                                      # en-tête : d'où vient ce fichier
        out[0] = (f"/* Adresses de la version « {lang} » du jeu, écrites par tools/port_addr.py depuis addr_fr.h "
                  f"({os.path.basename(exe)}).\n * Mêmes noms que addr_fr.h ; les commentaires restent ceux de la "
                  f"version française.\n *")
    open(out_h, "w", encoding="utf-8", newline="\n").write("\n".join(out))


def main():
    args = sys.argv[1:]
    intro = "--intro" in args
    lang = None
    if "--ecrire" in args:
        k = args.index("--ecrire")
        lang = args[k + 1]
        del args[k:k + 2]
    lists = []
    if "--liste" in args:
        k = args.index("--liste")
        lists = args[k + 1:]
        args = args[:k]
    args = [a for a in args if a != "--intro"]
    src, dst = Img(args[0]), Img(args[1])
    mapping, missing = {}, 0
    for name, pre, a in parse_addr_h(args[2], intro):
        if src.in_code(a):
            r, how = map_code(src, dst, a)
        else:
            r, how = map_data(src, dst, a)
        mapping[a] = r
        missing += r is None
        shown = f"{r:#07x}" if r is not None else "   ?   "
        print(f"{name:40} {a:#07x} -> {shown}  {r - a if r is not None else 0:+6d}  {how}")
    list_out = {}
    for path in lists:
        print(f"--- {path}")
        res = []
        for line in open(path, encoding="utf-8"):
            m = re.match(r"([0-9a-fA-F]{4,8})\b(.*)", line)
            if not m:
                res.append(line)
                continue
            a = int(m.group(1), 16)
            r = mapping.get(a)
            how = "addr.h"
            if r is None:
                r, how = map_code(src, dst, a) if src.in_code(a) else map_data(src, dst, a)
            missing += r is None
            print(f"{a:x} -> {r:x}  {how}" if r is not None else f"{a:x} -> ?  {how}")
            res.append(f"{r:x}{m.group(2)}\n" if r is not None else line)
        list_out[path] = res
    if lang:
        import os
        if missing:
            sys.exit(f"{missing} adresse(s) introuvable(s) : rien n'est écrit")
        h = os.path.join(os.path.dirname(args[2]), f"addr_{lang}.h")
        write_header(args[2], h, lang, mapping, intro, args[1])
        print(f"écrit : {h}")
        for path, res in list_out.items():
            root, ext = os.path.splitext(path)
            out = f"{root}_{lang}{ext}"
            if res and res[0].startswith("#"):
                res = [f"# Version « {lang} » : adresses traduites par tools/port_addr.py depuis {os.path.basename(path)}.\n"] + res
            open(out, "w", encoding="utf-8", newline="\n").writelines(res)
            print(f"écrit : {out}")


if __name__ == "__main__":
    main()
