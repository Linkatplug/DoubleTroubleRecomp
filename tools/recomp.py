"""Traducteur statique x86 (32 bits, Watcom / DOS/4GW) -> C.

Usage : python -I tools/recomp.py CHEMIN\\TUCKER.EXE build/gen

Principe :
- découverte du code par descente récursive, à partir du point d'entrée, des cibles d'appel et
  de toutes les adresses de code relogées (dans un LE, toute adresse absolue de code est une
  relocation : la couverture des pointeurs de fonction est donc complète) ;
- une fonction C par point d'entrée ; ses blocs sont ceux qu'on atteint par sauts depuis
  l'entrée (un bloc partagé est simplement recopié) ; un saut vers l'entrée d'une autre fonction
  devient un appel terminal ;
- l'état du processeur (registres, pile dans la mémoire émulée, indicateurs paresseux) est celui
  du runtime (runtime/cpu.h). `call` empile vraiment l'adresse de retour, `ret` la dépile.

Le C produit dérive du TUCKER.EXE de l'utilisateur : il reste dans build/ et n'est pas distribué.
"""
from __future__ import annotations

import os
import sys
from collections import defaultdict

import capstone
from capstone import x86 as X

sys.path.insert(0, os.path.dirname(__file__))
from le import load_le  # noqa: E402

FNS_PER_FILE = 60

_FPU_KNOWN: set[str] | None = None


def fpu_known() -> set[str]:
    """Instructions x87 implémentées par le runtime : les FPU_* déclarées dans runtime/cpu.h."""
    global _FPU_KNOWN
    if _FPU_KNOWN is None:
        import re
        h = open(os.path.join(os.path.dirname(__file__), "..", "runtime", "cpu.h"), encoding="utf-8").read()
        _FPU_KNOWN = set(re.findall(r"void FPU_([A-Z0-9]+)\(", h))
    return _FPU_KNOWN

REG32 = {"eax": 0, "ecx": 1, "edx": 2, "ebx": 3, "esp": 4, "ebp": 5, "esi": 6, "edi": 7}
REG16 = {"ax": 0, "cx": 1, "dx": 2, "bx": 3, "sp": 4, "bp": 5, "si": 6, "di": 7}
REG8L = {"al": 0, "cl": 1, "dl": 2, "bl": 3}
REG8H = {"ah": 0, "ch": 1, "dh": 2, "bh": 3}
SEGS = {"es": 0, "cs": 1, "ss": 2, "ds": 3, "fs": 4, "gs": 5}
SEG_IDS = {X.X86_REG_ES: 0, X.X86_REG_CS: 1, X.X86_REG_SS: 2, X.X86_REG_DS: 3, X.X86_REG_FS: 4, X.X86_REG_GS: 5}

JCC = {
    "jo": "OF", "jno": "!OF", "jb": "CF", "jae": "!CF", "je": "ZF", "jne": "!ZF",
    "jbe": "(CF||ZF)", "ja": "!(CF||ZF)", "js": "SF", "jns": "!SF", "jp": "PF", "jnp": "!PF",
    "jl": "(SF!=OF)", "jge": "(SF==OF)", "jle": "(ZF||(SF!=OF))", "jg": "(!ZF&&(SF==OF))",
}
SETCC = {"set" + k[1:]: v for k, v in JCC.items()}
COND_FN = {"OF": "cOF()", "CF": "cCF()", "ZF": "cZF()", "SF": "cSF()", "PF": "cPF()"}


def cond_lazy(expr: str) -> str:
    for k, v in COND_FN.items():
        expr = expr.replace(k, v)
    return expr


def fused_cmp(cc: str, sz: int) -> str:
    """Condition directe après `cmp a, b` (temporaires a, b)."""
    s = {8: "int8_t", 16: "int16_t", 32: "int32_t"}[sz]
    u = {8: "uint8_t", 16: "uint16_t", 32: "uint32_t"}[sz]
    return {
        "e": f"(({u})a==({u})b)", "ne": f"(({u})a!=({u})b)",
        "b": f"(({u})a<({u})b)", "ae": f"(({u})a>=({u})b)",
        "be": f"(({u})a<=({u})b)", "a": f"(({u})a>({u})b)",
        "l": f"(({s})a<({s})b)", "ge": f"(({s})a>=({s})b)",
        "le": f"(({s})a<=({s})b)", "g": f"(({s})a>({s})b)",
        "s": f"(({s})(a-b)<0)", "ns": f"(({s})(a-b)>=0)",
    }.get(cc)


def fused_test(cc: str, sz: int) -> str:
    s = {8: "int8_t", 16: "int16_t", 32: "int32_t"}[sz]
    u = {8: "uint8_t", 16: "uint16_t", 32: "uint32_t"}[sz]
    return {
        "e": f"(({u})r==0)", "ne": f"(({u})r!=0)", "s": f"(({s})r<0)", "ns": f"(({s})r>=0)",
        "l": f"(({s})r<0)", "ge": f"(({s})r>=0)", "le": f"(({s})r<=0)", "g": f"(({s})r>0)",
        "be": f"(({u})r==0)", "a": f"(({u})r!=0)", "b": "0", "ae": "1",
    }.get(cc)


class Recompiler:
    def __init__(self, exe: str):
        self.img = load_le(exe)
        self.code = self.img.code
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md.detail = True
        self._cache: dict[int, object] = {}
        self.tables: dict[int, list[int]] = {}       # adresse du jmp indirect -> cibles
        self.table_sites: set[int] = set()
        self.entries: set[int] = set()
        self.unresolved: dict[int, str] = {}
        self.traps: dict[int, str] = {}
        self._labels: set[int] = set()
        self._cur = 0
        self.overrides: set[int] = set()
        self._fused = -1
        self._insns: dict = {}
        self.wait_loops: set[int] = set()          # boucles d'attente (WAIT_LOOP)
        self.known_waits: set[int] = set()         # listées dans runtime/attentes_<module>.txt

    # ------------------------------------------------------------------ décodage
    def in_code(self, a: int) -> bool:
        return self.code.base <= a < self.code.base + self.code.vsize

    def ins(self, a: int):
        if a in self._cache:
            return self._cache[a]
        r = None
        if self.in_code(a):
            for i in self.md.disasm(self.img.read(a, 16), a, count=1):
                r = i
        self._cache[a] = r
        return r

    def jump_table(self, i) -> list[int] | None:
        """jmp dword ptr [idx*4 + table] : entrées = relocations consécutives vers le code."""
        op = i.operands[0]
        if op.type != X.X86_OP_MEM:
            return None
        scaled = op.mem.base == 0 and op.mem.scale == 4 and op.mem.index != 0
        prescaled = op.mem.index == 0 and op.mem.base != 0 and op.mem.disp > 0
        if not (scaled or prescaled):
            return None
        t = op.mem.disp & 0xFFFFFFFF
        out = []
        while t in self.img.fixups and self.in_code(self.img.fixups[t]):
            out.append(self.img.fixups[t])
            self.table_sites.add(t)
            t += 4
        return out or None

    def successors(self, i) -> tuple[list[int], list[int], bool]:
        """(sauts dans la fonction, appels, l'instruction continue-t-elle à la suivante ?)"""
        m, nxt = i.mnemonic, i.address + i.size
        op0 = i.operands[0] if i.operands else None
        if m == "jmp":
            if op0.type == X.X86_OP_IMM:
                return [op0.imm & 0xFFFFFFFF], [], False
            tab = self.jump_table(i)
            if tab:
                self.tables[i.address] = tab
                return tab, [], False
            self.unresolved[i.address] = f"{m} {i.op_str}"
            return [], [], False
        if m in JCC or m in ("loop", "loope", "loopne", "jecxz", "jcxz"):
            return [op0.imm & 0xFFFFFFFF, nxt], [], False
        if m == "call":
            if op0.type == X.X86_OP_IMM:
                return [], [op0.imm & 0xFFFFFFFF], True
            return [], [], True
        if m in ("ret", "retf", "iretd", "iret", "hlt"):
            return [], [], False
        return [], [], True

    # ------------------------------------------------------------------ découverte
    def closure(self, entry: int, stop_at_entries: bool) -> tuple[dict[int, object], set[int], set[int]]:
        insns: dict[int, object] = {}
        labels: set[int] = {entry}
        calls: set[int] = set()
        work = [entry]
        while work:
            a = work.pop()
            while a not in insns:
                i = self.ins(a)
                if i is None:
                    self.traps[a] = "instruction illisible"
                    insns[a] = None
                    break
                insns[a] = i
                jumps, cs, falls = self.successors(i)
                calls.update(cs)
                for t in jumps:
                    if stop_at_entries and t in self.entries and t != entry:
                        continue
                    labels.add(t)
                    work.append(t)
                if not falls:
                    break
                a = i.address + i.size
        return insns, labels, calls

    def discover(self, extra: list[int]):
        seeds = {self.img.entry, *extra}
        while True:
            code_ptrs = {t for s, t in self.img.fixups.items()
                         if self.in_code(t) and s not in self.table_sites}
            entries = seeds | code_ptrs
            done: set[int] = set()
            work = list(entries)
            while work:
                e = work.pop()
                if e in done:
                    continue
                done.add(e)
                _, _, calls = self.closure(e, stop_at_entries=False)
                for c in calls:
                    if c not in entries and self.in_code(c):
                        entries.add(c)
                        work.append(c)
            code_ptrs2 = {t for s, t in self.img.fixups.items()
                          if self.in_code(t) and s not in self.table_sites}
            if code_ptrs2 == code_ptrs:
                self.entries = {e for e in entries if self.in_code(e)}
                break

    # ------------------------------------------------------------------ opérandes
    def reg(self, i, r: int) -> str:
        n = i.reg_name(r)
        if n in REG32:
            return f"R({REG32[n]})"
        if n in REG16:
            return f"W({REG16[n]})"
        if n in REG8L:
            return f"BL_({REG8L[n]})"
        if n in REG8H:
            return f"BH_({REG8H[n]})"
        if n in SEGS:
            return f"SEGR({SEGS[n]})"
        raise NotImplementedError(f"registre {n}")

    def ea(self, i, op) -> str:
        m = op.mem
        parts = []
        if m.base:
            parts.append(self.reg(i, m.base))
        if m.index:
            idx = self.reg(i, m.index)
            parts.append(idx if m.scale == 1 else f"{idx}*{m.scale}u")
        if m.disp or not parts:
            parts.append(f"0x{m.disp & 0xFFFFFFFF:x}u")
        if m.segment in SEG_IDS:
            seg = SEG_IDS[m.segment]
        elif m.base in (X.X86_REG_ESP, X.X86_REG_EBP):
            seg = 2
        else:
            seg = 3
        return "(uint32_t)(" + "+".join([f"SB({seg})"] + parts) + ")"

    def ea_noseg(self, i, op) -> str:
        """lea : l'adresse effective seule, sans base de segment."""
        m = op.mem
        parts = []
        if m.base:
            parts.append(self.reg(i, m.base))
        if m.index:
            idx = self.reg(i, m.index)
            parts.append(idx if m.scale == 1 else f"{idx}*{m.scale}u")
        if m.disp or not parts:
            parts.append(f"0x{m.disp & 0xFFFFFFFF:x}u")
        return "(uint32_t)(" + "+".join(parts) + ")"

    def rd(self, i, op, sz: int | None = None) -> str:
        sz = sz or op.size * 8
        if op.type == X.X86_OP_REG:
            return self.reg(i, op.reg)
        if op.type == X.X86_OP_IMM:
            return f"0x{op.imm & ((1 << sz) - 1):x}u"
        return f"RD{sz}({self.ea(i, op)})"

    def wr(self, i, op, val: str) -> str:
        sz = op.size * 8
        if op.type == X.X86_OP_REG:
            r = self.reg(i, op.reg)
            if r.startswith("SEGR("):
                return f"set_seg({r[5:-1]}, (uint16_t)({val}));"
            return f"{r} = ({ {8: 'uint8_t', 16: 'uint16_t', 32: 'uint32_t'}[sz]})({val});"
        return f"WR{sz}({self.ea(i, op)}, {val});"

    # ------------------------------------------------------------------ traduction
    def emit_fn(self, entry: int) -> list[str]:
        insns, labels, _ = self.closure(entry, stop_at_entries=True)
        self._insns = insns
        order = sorted(insns)
        self._fused = -1
        name = f"{self.prefix}_{entry:08x}" + ("_orig" if entry in self.overrides else "")
        out = [f"void {name}(void) {{", "    int fz = 0; (void)fz;", "    POLL();", f"    goto L_{entry:08x};"]
        # étiquettes : cibles de saut + suites de blocs non contigus
        fall_targets = set()
        for k, a in enumerate(order):
            i = insns[a]
            if i is None:
                continue
            nxt = a + i.size
            _, _, falls = self.successors(i)
            if (falls or i.mnemonic in JCC or i.mnemonic.startswith("loop") or i.mnemonic == "jecxz") \
                    and (k + 1 >= len(order) or order[k + 1] != nxt):
                fall_targets.add(nxt)
        labels |= fall_targets
        for k, a in enumerate(order):
            i = insns[a]
            if a in labels:
                out.append(f"L_{a:08x}:")
            if i is None:
                out.append(f"    TRAP(0x{a:x}u); return;")
                continue
            prev = insns.get(order[k - 1]) if k else None
            if prev is not None and prev.address + prev.size != a:
                prev = None
            try:
                self._labels = labels
                self._cur = a
                body = self.translate(i, entry, prev)
            except NotImplementedError as e:
                self.traps[a] = f"{i.mnemonic} {i.op_str} ({e})"
                body = [f"TRAP(0x{a:x}u); return; /* {i.mnemonic} {i.op_str} */"]
            out.append(f"    /* {a:08x}  {i.mnemonic} {i.op_str} */")
            out.extend("    " + b for b in body)
            nxt = a + i.size
            if nxt in fall_targets and (k + 1 >= len(order) or order[k + 1] != nxt):
                _, _, falls = self.successors(i)
                if falls or i.mnemonic in JCC or i.mnemonic.startswith("loop") or i.mnemonic == "jecxz":
                    out.append(f"    {self.goto(nxt, entry)}")
        out.append("}")
        return out

    def goto(self, t: int, entry: int) -> str:
        if t in self.entries and t != entry:
            return f"{{ {self.prefix}_{t:08x}(); return; }}"
        if t <= self._cur:
            if t in self.known_waits or self.is_wait_loop(t, self._cur):
                self.wait_loops.add(t)
                return f"{{ WAIT_LOOP(); goto L_{t:08x}; }}"
            return f"{{ POLL(); goto L_{t:08x}; }}"
        return f"goto L_{t:08x};"

    def is_wait_loop(self, t: int, end: int) -> bool:
        """Boucle d'attente pure : de t au saut arrière en end, au plus 8 instructions qui ne font que lire
        la mémoire (mov/movzx/movsx vers un registre, cmp, test) et sauter ; aucune écriture, aucun appel,
        aucun calcul, et aucun registre d'adresse modifié dans la boucle (un parcours de liste chaînée avance
        tout seul : ce n'est pas une attente). Seul un évènement extérieur (interruption, son) peut la faire
        sortir : le runtime dort jusqu'à la prochaine échéance au lieu de tourner (même comportement, sans
        brûler un cœur)."""
        def fam(r: int) -> str:                       # eax, ax, al, ah -> ax ; esi, si -> si
            n = self.md.reg_name(r).lower()
            if len(n) == 3 and n[0] == "e":
                n = n[1:]
            return n[0] + "x" if len(n) == 2 and n[0] in "abcd" and n[1] in "lhx" else n
        a, n, reads, written, addr_regs = t, 0, False, set(), set()
        while a <= end:
            i = self._insns.get(a)
            if i is None or n >= 8:
                return False
            m, ops = i.mnemonic, i.operands
            if m in ("mov", "movzx", "movsx"):
                if len(ops) != 2 or ops[0].type != X.X86_OP_REG or ops[0].reg == X.X86_REG_ESP:
                    return False
                written.add(fam(ops[0].reg))
            elif m in ("cmp", "test"):
                pass
            elif m in JCC or (m == "jmp" and a == end):
                if a != end and not (ops and ops[0].type == X.X86_OP_IMM):
                    return False
            else:
                return False
            for o in ops:
                if o.type == X.X86_OP_MEM:
                    reads = True
                    addr_regs |= {fam(r) for r in (o.mem.base, o.mem.index) if r}
            a += i.size
            n += 1
        return reads and a > end and not (written & addr_regs)

    def translate(self, i, entry: int, prev) -> list[str]:
        m = i.mnemonic
        ops = i.operands
        nxt = i.address + i.size
        sz = ops[0].size * 8 if ops else 32
        mask = {8: "0xffu", 16: "0xffffu", 32: "0xffffffffu"}.get(sz, "0xffffffffu")

        # préfixes rep : capstone écrit « rep movsd », « repne scasb »…
        if m.startswith("rep ") or m.startswith("repne ") or m.startswith("repe "):
            pre, base = m.split(" ", 1)
            return self.string_op(i, base, pre)
        if m in ("movsb", "movsw", "movsd", "stosb", "stosw", "stosd", "lodsb", "lodsw", "lodsd",
                 "cmpsb", "cmpsw", "cmpsd", "scasb", "scasw", "scasd") and not (m == "movsd" and len(ops) == 2 and ops[0].type == X.X86_OP_REG):
            # capstone ne montre pas F2 devant movs/stos/lods (Watcom écrit « repne movsd ») :
            # on lit les préfixes dans les octets ; F2/F3 y valent tous deux « rep »
            pre = ""
            for byte in i.bytes:
                if byte in (0xF2, 0xF3):
                    pre = "repne" if byte == 0xF2 else "repe"
                elif byte not in (0x66, 0x67, 0x26, 0x2E, 0x36, 0x3E, 0x64, 0x65, 0xF0):
                    break
            if pre and m[:4] in ("movs", "stos", "lods"):
                pre = "rep"
            return self.string_op(i, m, pre)

        if m == "nop" or m == "wait" or m in ("cli", "sti", "fwait"):
            return [";"]
        if m == "mov":
            if ops[0].type == X.X86_OP_REG and self.reg(i, ops[0].reg).startswith("SEGR("):
                return [self.wr(i, ops[0], self.rd(i, ops[1]))]
            src = self.rd(i, ops[1], sz)
            if ops[1].type == X.X86_OP_REG and self.reg(i, ops[1].reg).startswith("SEGR("):
                src = self.reg(i, ops[1].reg)
            return [self.wr(i, ops[0], src)]
        if m in ("movsx", "movzx"):
            ssz = ops[1].size * 8
            st = {8: "int8_t", 16: "int16_t"}[ssz] if m == "movsx" else {8: "uint8_t", 16: "uint16_t"}[ssz]
            dst = {16: "int16_t", 32: "int32_t"}[sz] if m == "movsx" else "uint32_t"
            return [self.wr(i, ops[0], f"({dst})({st})({self.rd(i, ops[1])})")]
        if m == "lea":
            return [self.wr(i, ops[0], self.ea_noseg(i, ops[1]))]
        if m == "xchg":
            if ops[0].type == X.X86_OP_REG and ops[1].type == X.X86_OP_REG and ops[0].reg == ops[1].reg:
                return [";"]
            return ["{", f"  uint32_t t = {self.rd(i, ops[0])};",
                    "  " + self.wr(i, ops[0], self.rd(i, ops[1])),
                    "  " + self.wr(i, ops[1], "t"), "}"]
        if m == "push":
            if ops[0].type == X.X86_OP_IMM:
                return [f"PUSH32(0x{ops[0].imm & 0xFFFFFFFF:x}u);"]
            if ops[0].type == X.X86_OP_REG and self.reg(i, ops[0].reg).startswith("SEGR("):
                return [f"PUSH32({self.reg(i, ops[0].reg)});"]
            if ops[0].size == 2:
                return [f"PUSH16({self.rd(i, ops[0])});"]
            return [f"PUSH32({self.rd(i, ops[0])});"]
        if m == "pop":
            if ops[0].type == X.X86_OP_REG and self.reg(i, ops[0].reg).startswith("SEGR("):
                return ["{ uint32_t t = POP32(); " + self.wr(i, ops[0], "t") + " }"]
            if ops[0].size == 2:
                return ["{ uint16_t t = POP16(); " + self.wr(i, ops[0], "t") + " }"]
            if ops[0].type == X.X86_OP_MEM:
                return ["{ uint32_t t = POP32(); " + self.wr(i, ops[0], "t") + " }"]
            return [self.wr(i, ops[0], "POP32()")]
        if m == "pushal":
            return ["PUSHAD();"]
        if m == "popal":
            return ["POPAD();"]
        if m in ("pushfd", "pushf"):
            return ["PUSH32(get_eflags());"]
        if m in ("popfd", "popf"):
            return ["set_eflags(POP32());"]
        if m == "lahf":
            return ["BH_(0) = (uint8_t)get_eflags();"]
        if m == "sahf":
            return ["set_eflags((get_eflags() & ~0xffu) | BH_(0));"]
        if m == "cld":
            return ["cpu.df = 0;"]
        if m == "std":
            return ["cpu.df = 1;"]
        if m == "clc":
            return ["set_eflags(get_eflags() & ~1u);"]
        if m == "stc":
            return ["set_eflags(get_eflags() | 1u);"]
        if m == "cmc":
            return ["set_eflags(get_eflags() ^ 1u);"]
        if m == "cwde":
            return ["R(0) = (uint32_t)(int32_t)(int16_t)W(0);"]
        if m == "cbw":
            return ["W(0) = (uint16_t)(int16_t)(int8_t)BL_(0);"]
        if m == "cwd":
            return ["W(2) = ((int16_t)W(0) < 0) ? 0xffffu : 0;"]
        if m == "cdq":
            return ["R(2) = ((int32_t)R(0) < 0) ? 0xffffffffu : 0;"]
        if m == "leave":
            return ["R(4) = R(5); R(5) = POP32();"]
        if m in ("les", "lds", "lfs", "lgs", "lss"):
            seg = {"les": 0, "lds": 3, "lfs": 4, "lgs": 5, "lss": 2}[m]
            a = self.ea(i, ops[1])
            return ["{", f"  uint32_t ea = {a};", "  " + self.wr(i, ops[0], "RD32(ea)"),
                    f"  set_seg({seg}, RD16(ea + 4));", "}"]
        if m == "lsl":
            return [self.wr(i, ops[0], "0xffffffffu") + " LF_ZF(1);"]
        if m == "lar":
            return [self.wr(i, ops[0], "0x00cff300u") + " LF_ZF(1);"]
        if m == "verr" or m == "verw":
            return ["LF_ZF(1);"]
        if m == "enter":
            if ops[1].imm != 0:
                raise NotImplementedError("enter imbriqué")
            return [f"PUSH32(R(5)); R(5) = R(4); R(4) -= 0x{ops[0].imm:x}u;"]

        # ---------------------------------------------------------- arithmétique
        if m in ("add", "sub", "and", "or", "xor", "cmp", "test", "adc", "sbb"):
            a = self.rd(i, ops[0], sz)
            b = self.rd(i, ops[1], sz)
            if ops[1].type == X.X86_OP_IMM:
                b = f"0x{ops[1].imm & ((1 << sz) - 1):x}u"
            lines = ["{", f"  uint32_t a = {a}, b = {b};"]
            if m in ("add", "adc"):
                cin = " + c" if m == "adc" else ""
                if m == "adc":
                    lines.append("  uint32_t c = cCF();")
                lines.append(f"  uint32_t r = (a + b{cin}) & {mask};")
                lines.append(f"  LF({'LF_ADC' if m == 'adc' else 'LF_ADD'}, {sz}, a, b, r{', c' if m == 'adc' else ', 0'});")
            elif m in ("sub", "cmp", "sbb"):
                cin = " - c" if m == "sbb" else ""
                if m == "sbb":
                    lines.append("  uint32_t c = cCF();")
                lines.append(f"  uint32_t r = (a - b{cin}) & {mask};")
                lines.append(f"  LF({'LF_SBB' if m == 'sbb' else 'LF_SUB'}, {sz}, a, b, r{', c' if m == 'sbb' else ', 0'});")
            else:
                op = {"and": "&", "test": "&", "or": "|", "xor": "^"}[m]
                if m == "xor" and ops[0].type == X.X86_OP_REG and ops[1].type == X.X86_OP_REG and ops[0].reg == ops[1].reg:
                    lines = ["{", "  uint32_t r = 0;"]
                else:
                    lines.append(f"  uint32_t r = (a {op} b) & {mask};")
                lines.append(f"  LF(LF_LOGIC, {sz}, 0, 0, r, 0);")
            if m not in ("cmp", "test"):
                lines.append("  " + self.wr(i, ops[0], "r"))
            nx = self.ins(nxt)
            # fusion cmp/test + jcc/setcc
            if m in ("cmp", "test") and nx is not None and (nx.mnemonic in JCC or nx.mnemonic in SETCC)                     and nxt not in self._labels:
                cc = nx.mnemonic[1:] if nx.mnemonic in JCC else nx.mnemonic[3:]
                cexpr = fused_cmp(cc, sz) if m == "cmp" else fused_test(cc, sz)
                if cexpr:
                    lines.append(f"  fz = {cexpr};")
                    self._fused = nxt
            lines.append("}")
            return lines
        if m in ("inc", "dec", "neg", "not"):
            a = self.rd(i, ops[0])
            if m == "not":
                return [self.wr(i, ops[0], f"~{a}")]
            expr = {"inc": f"(a + 1) & {mask}", "dec": f"(a - 1) & {mask}", "neg": f"(0u - a) & {mask}"}[m]
            lf = {"inc": "LF_INC", "dec": "LF_DEC", "neg": "LF_NEG"}[m]
            cf = "cCF()" if m != "neg" else "0"
            return ["{", f"  uint32_t a = {a}; uint32_t c = {cf};", f"  uint32_t r = {expr};",
                    f"  LF({lf}, {sz}, a, 0, r, c);", "  " + self.wr(i, ops[0], "r"), "}"]
        if m in ("shl", "sal", "shr", "sar", "rol", "ror", "rcl", "rcr"):
            a = self.rd(i, ops[0])
            cnt = "1u" if len(ops) == 1 else self.rd(i, ops[1], 8)
            fn = {"shl": "SHL", "sal": "SHL", "shr": "SHR", "sar": "SAR", "rol": "ROL", "ror": "ROR",
                  "rcl": "RCL", "rcr": "RCR"}[m]
            return ["{", f"  uint32_t n = ({cnt}) & 31u;", f"  uint32_t r = {fn}{sz}({a}, n);",
                    "  " + self.wr(i, ops[0], "r"), "}"]
        if m in ("shld", "shrd"):
            raise NotImplementedError("shld/shrd")
        if m == "imul":
            if len(ops) == 1:
                if sz == 32:
                    return ["{ int64_t p = (int64_t)(int32_t)R(0) * (int32_t)" + self.rd(i, ops[0]) + ";",
                            "  R(0) = (uint32_t)p; R(2) = (uint32_t)(p >> 32); LF_MULFLAGS(p != (int64_t)(int32_t)p); }"]
                if sz == 16:
                    return ["{ int32_t p = (int32_t)(int16_t)W(0) * (int16_t)" + self.rd(i, ops[0]) + ";",
                            "  W(0) = (uint16_t)p; W(2) = (uint16_t)(p >> 16); LF_MULFLAGS(p != (int32_t)(int16_t)p); }"]
                return ["{ int16_t p = (int16_t)(int8_t)BL_(0) * (int8_t)" + self.rd(i, ops[0]) + ";",
                        "  W(0) = (uint16_t)p; LF_MULFLAGS(p != (int16_t)(int8_t)p); }"]
            src1 = self.rd(i, ops[1]) if len(ops) == 3 else self.rd(i, ops[0])
            src2 = (f"0x{ops[2].imm & 0xFFFFFFFF:x}u" if len(ops) == 3 else self.rd(i, ops[1]))
            st = {16: "int16_t", 32: "int32_t"}[sz]
            wide = {16: "int32_t", 32: "int64_t"}[sz]
            return ["{", f"  {wide} p = ({wide})({st})({src1}) * ({wide})({st})({src2});",
                    "  " + self.wr(i, ops[0], "p"), f"  LF_MULFLAGS(p != ({wide})({st})p);", "}"]
        if m == "mul":
            if sz == 32:
                return ["{ uint64_t p = (uint64_t)R(0) * " + self.rd(i, ops[0]) + ";",
                        "  R(0) = (uint32_t)p; R(2) = (uint32_t)(p >> 32); LF_MULFLAGS(R(2) != 0); }"]
            if sz == 16:
                return ["{ uint32_t p = (uint32_t)W(0) * " + self.rd(i, ops[0]) + ";",
                        "  W(0) = (uint16_t)p; W(2) = (uint16_t)(p >> 16); LF_MULFLAGS(W(2) != 0); }"]
            return ["{ uint16_t p = (uint16_t)BL_(0) * " + self.rd(i, ops[0]) + ";",
                    "  W(0) = p; LF_MULFLAGS(BH_(0) != 0); }"]
        if m in ("div", "idiv"):
            return [f"{m.upper()}{sz}({self.rd(i, ops[0])}, 0x{i.address:x}u);"]
        if m in SETCC:
            return [self.wr(i, ops[0], self.cond(m[3:], i.address))]

        # ---------------------------------------------------------- flot
        if m == "jmp":
            if ops[0].type == X.X86_OP_IMM:
                return [self.goto(ops[0].imm & 0xFFFFFFFF, entry)]
            if i.address in self.tables:
                op = ops[0]
                idx = self.reg(i, op.mem.index) if op.mem.index else f"({self.reg(i, op.mem.base)} >> 2)"
                tab = self.tables[i.address]
                lines = [f"switch ({idx}) {{"]
                for k, t in enumerate(tab):
                    lines.append(f"  case {k}: {self.goto(t, entry)}")
                lines.append(f"  default: JUMP_INDIRECT(RD32({self.ea(i, op)})); return;")
                lines.append("}")
                return lines
            if ops[0].type == X.X86_OP_MEM and ops[0].size == 6:     # jmp far [m16:32]
                return [f"JUMP_FAR({self.ea(i, ops[0])}); return;"]
            return [f"JUMP_INDIRECT({self.rd(i, ops[0])}); return;"]
        if m in JCC:
            return [f"if ({self.cond(m[1:], i.address)}) {self.goto(ops[0].imm & 0xFFFFFFFF, entry)}"]
        if m == "jecxz":
            return [f"if (R(1) == 0) {self.goto(ops[0].imm & 0xFFFFFFFF, entry)}"]
        if m == "loop":
            return [f"if (--R(1) != 0) {self.goto(ops[0].imm & 0xFFFFFFFF, entry)}"]
        if m in ("loope", "loopne"):
            c = "cZF()" if m == "loope" else "!cZF()"
            return [f"if (--R(1) != 0 && {c}) {self.goto(ops[0].imm & 0xFFFFFFFF, entry)}"]
        if m == "call":
            if ops[0].type == X.X86_OP_IMM:
                t = ops[0].imm & 0xFFFFFFFF
                if t == nxt:                               # call $+5 : lit eip
                    return [f"PUSH32(0x{nxt:x}u);"]
                if t not in self.entries:                  # données décodées comme du code
                    return [f"TRAP(0x{i.address:x}u); return;"]
                return [f"PUSH32(0x{nxt:x}u); {self.prefix}_{t:08x}();"]
            if ops[0].type == X.X86_OP_MEM and ops[0].size == 6:     # call far [m16:32]
                return [f"CALL_FAR({self.ea(i, ops[0])}, 0x{nxt:x}u);"]
            return ["{", f"  uint32_t t = {self.rd(i, ops[0])};", f"  PUSH32(0x{nxt:x}u); CALL_INDIRECT(t);", "}"]
        if m == "ret":
            n = ops[0].imm if ops else 0
            return [f"R(4) += {4 + n}u; return;"]
        if m == "iretd":
            return ["R(4) += 12u; return;"]
        if m == "int":
            return [f"rt_int(0x{ops[0].imm & 0xff:x}u);"]
        if m == "int3":
            return ["rt_int(3u);"]
        if m == "in":
            p = self.rd(i, ops[1], 16) if ops[1].type == X.X86_OP_REG else f"0x{ops[1].imm & 0xffff:x}u"
            return [self.wr(i, ops[0], f"rt_in({p}, {sz})")]
        if m == "out":
            p = self.rd(i, ops[0], 16) if ops[0].type == X.X86_OP_REG else f"0x{ops[0].imm & 0xffff:x}u"
            return [f"rt_out({p}, {self.rd(i, ops[1])}, {ops[1].size * 8});"]
        if m == "hlt":
            return [f"TRAP(0x{i.address:x}u); return;"]
        if m.startswith("f"):
            return self.fpu(i)
        raise NotImplementedError("instruction non gérée")

    def cond(self, cc: str, addr: int) -> str:
        """Condition : valeur calculée par le cmp/test juste avant (fz), sinon indicateurs paresseux."""
        if self._fused == addr:
            return "fz"
        return cond_lazy(JCC["j" + cc])

    def string_op(self, i, base: str, pre: str) -> list[str]:
        k = base[:4]
        sz = {"b": 8, "w": 16, "d": 32}[base[-1]]
        fn = {"movs": "MOVS", "stos": "STOS", "lods": "LODS", "cmps": "CMPS", "scas": "SCAS"}[k]
        if pre and k in ("cmps", "scas"):
            return [f"REP{'NE' if pre == 'repne' else 'E'}_{fn}{sz}();"]
        if pre:
            return [f"REP_{fn}{sz}();"]
        return [f"{fn}{sz}();"]

    def fpu(self, i) -> list[str]:
        m = i.mnemonic
        ops = i.operands
        args = []
        for op in ops:
            if op.type == X.X86_OP_REG:
                n = i.reg_name(op.reg)
                if n.startswith("st"):
                    args.append(f"ST_REG({n[3:-1] if '(' in n else '0'})")
                else:
                    args.append(f"REG_{n}")
            elif op.type == X.X86_OP_MEM:
                args.append(f"MEM{op.size * 8}({self.ea(i, op)})")
            else:
                args.append(f"0x{op.imm:x}u")
        name = m.upper()
        if len(args) == 2 and m in ("fadd", "fsub", "fsubr", "fmul", "fdiv", "fdivr"):
            if args[0] == "ST_REG(0)":
                args = args[1:]                     # st(0) op= src : forme à un opérande
            else:
                name += "2"                         # st(i) op= st(0)
        elif len(args) == 2 and m in ("faddp", "fsubp", "fsubrp", "fmulp", "fdivp", "fdivrp"):
            args = args[:1]                         # st(i) = st(i) op st(0) ; pop
        if name not in fpu_known():                 # non implémentée (souvent des données lues comme du code)
            self.traps[i.address] = f"{m} {i.op_str}"
            return [f"TRAP(0x{i.address:x}u); return;"]
        return [f"FPU_{name}({', '.join(args)});"]

    # ------------------------------------------------------------------ sortie
    def run(self, outdir: str, mod: str = "tucker", prefix: str = "F", version: str = "fr"):
        self.prefix = prefix
        rt = os.path.join(os.path.dirname(__file__), "..", "runtime")

        def liste(nom: str) -> str:
            """runtime/NOM_VERSION.txt s'il existe (adresses de cette version), sinon runtime/NOM.txt"""
            v = os.path.join(rt, f"{nom}_{version}.txt")
            return v if version != "fr" and os.path.exists(v) else os.path.join(rt, f"{nom}.txt")
        ov = liste(f"overrides_{mod}")
        if os.path.exists(ov):
            for line in open(ov, encoding="utf-8"):
                line = line.split("#")[0].strip()
                if line:
                    self.overrides.add(int(line, 16))
        # boucles d'attente que la détection automatique ne voit pas (elles appellent une fonction à chaque tour)
        wl = liste(f"attentes_{mod}")
        if os.path.exists(wl):
            for line in open(wl, encoding="utf-8"):
                line = line.split("#")[0].strip()
                if line:
                    self.known_waits.add(int(line, 16))
        self.discover([])
        os.makedirs(outdir, exist_ok=True)
        fns = sorted(self.entries)
        bodies = {e: self.emit_fn(e) for e in fns}
        hdr = f"recomp_{mod}.h"
        with open(os.path.join(outdir, hdr), "w", encoding="utf-8") as f:
            f.write("/* Généré par tools/recomp.py : ne pas modifier, ne pas distribuer. */\n#pragma once\n")
            for e in fns:
                f.write(f"void {prefix}_{e:08x}(void);\n")
            f.write(f"#define {mod.upper()}_ENTRY {prefix}_{self.img.entry:08x}\n")
            f.write(f"#define {mod.upper()}_STACK 0x{self.img.stack:x}u\n")
            f.write(f"extern const FnEntry {mod}_fn_table[];\nextern const unsigned {mod}_fn_count;\n")
        for n in range(0, len(fns), FNS_PER_FILE):
            with open(os.path.join(outdir, f"{mod}_{n // FNS_PER_FILE:03d}.c"), "w", encoding="utf-8") as f:
                f.write(f'#include "cpu.h"\n#include "{hdr}"\n\n')
                for e in fns[n:n + FNS_PER_FILE]:
                    f.write("\n".join(bodies[e]) + "\n\n")
        with open(os.path.join(outdir, f"{mod}_fntable.c"), "w", encoding="utf-8") as f:
            f.write(f'#include "cpu.h"\n#include "{hdr}"\n\nconst FnEntry {mod}_fn_table[] = {{\n')
            for e in fns:
                f.write(f"    {{0x{e:x}u, {prefix}_{e:08x}}},\n")
            f.write(f"}};\nconst unsigned {mod}_fn_count = {len(fns)};\n")
        report = [f"fonctions : {len(fns)}", f"tables de saut : {len(self.tables)}",
                  f"sauts indirects non résolus : {len(self.unresolved)}",
                  f"boucles d'attente (WAIT_LOOP) : {len(self.wait_loops)}"]
        report += [f"  {a:#x} {s}" for a, s in sorted(self.unresolved.items())]
        report += [f"  {a:#x} boucle d'attente" + (" (listée)" if a in self.known_waits else "")
                   for a in sorted(self.wait_loops)]
        missing = sorted(self.known_waits - self.wait_loops)
        if missing:
            report.append("boucles d'attente listées mais introuvables : " + ", ".join(f"{a:#x}" for a in missing))
            print(report[-1])
        report.append(f"instructions non traduites : {len(self.traps)}")
        report += [f"  {a:#x} {s}" for a, s in sorted(self.traps.items())]
        with open(os.path.join(outdir, "rapport.txt"), "w", encoding="utf-8") as f:
            f.write("\n".join(report) + "\n")
        print("\n".join(report[:3]), f"\nboucles d'attente : {len(self.wait_loops)}",
              f"\ninstructions non traduites : {len(self.traps)}")


if __name__ == "__main__":
    # recomp.py EXE DOSSIER [module] [préfixe] [version]   ex. : recomp.py INTRO.EXE build/gen_intro intro I de
    # version (fr, en, es, de ; voir tools/version.py) : choisit les listes runtime/overrides_<module>_<version>.txt
    Recompiler(sys.argv[1]).run(sys.argv[2], *(sys.argv[3:6]))
