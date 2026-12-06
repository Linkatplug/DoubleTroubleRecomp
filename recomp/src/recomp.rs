//! Traducteur statique x86 (32 bits, Watcom / DOS/4GW) -> C : portage fidèle de tools/recomp.py.
//!
//! Principe (voir recomp.py) : découverte du code par descente récursive à partir du point d'entrée, des cibles
//! d'appel et de toutes les adresses de code relogées ; une fonction C par point d'entrée ; l'état du processeur
//! est celui du runtime (runtime/cpu.h).
//!
//! Le C produit doit rester celui de recomp.py, octet pour octet (aux fins de ligne et à la ligne d'en-tête près) :
//! même désassembleur (capstone 5.0.6), même ordre des effets de bord (tables de saut, boucles d'attente,
//! instructions non traduites). Toute modification se fait dans les deux à la fois.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use capstone::arch::x86::{ArchMode, X86OperandType};
use capstone::arch::{BuildsCapstone, DetailsArchInsn};
use capstone::{Capstone, RegId};

use crate::le::{load_le, LeImage};

const FNS_PER_FILE: usize = 60;

/// Erreur de traduction d'une instruction (NotImplementedError de recomp.py) : l'instruction devient un TRAP
type Tr<T> = Result<T, String>;

#[derive(Clone, Copy)]
enum OpKind {
    Reg(u16),
    Imm(i64),
    Mem { seg: u16, base: u16, index: u16, scale: i32, disp: i64 },
    Invalid,
}

#[derive(Clone, Copy)]
struct Op {
    kind: OpKind,
    size: u8,
}

impl Op {
    fn is_reg(&self) -> bool {
        matches!(self.kind, OpKind::Reg(_))
    }
    fn is_imm(&self) -> bool {
        matches!(self.kind, OpKind::Imm(_))
    }
    fn is_mem(&self) -> bool {
        matches!(self.kind, OpKind::Mem { .. })
    }
    fn reg(&self) -> u16 {
        if let OpKind::Reg(r) = self.kind { r } else { 0 }
    }
    fn imm(&self) -> i64 {
        if let OpKind::Imm(v) = self.kind { v } else { 0 }
    }
    /// (segment, base, index, échelle, déplacement) ; des zéros pour un opérande qui n'est pas en mémoire
    fn mem(&self) -> (u16, u16, u16, i32, i64) {
        if let OpKind::Mem { seg, base, index, scale, disp } = self.kind { (seg, base, index, scale, disp) } else { (0, 0, 0, 0, 0) }
    }
}

struct Ins {
    address: u32,
    size: u32,
    mnemonic: String,
    op_str: String,
    bytes: Vec<u8>,
    ops: Vec<Op>,
}

type InsRef = Option<Rc<Ins>>;

/// `0x…` comme le `:x` de Python (signe moins devant un nombre négatif)
fn pyhex(v: i64) -> String {
    if v < 0 { format!("-0x{:x}", v.unsigned_abs()) } else { format!("0x{v:x}") }
}

fn mask_bits(v: i64, bits: u32) -> u64 {
    if bits >= 64 { v as u64 } else { (v as u64) & ((1u64 << bits) - 1) }
}

const JCC: [(&str, &str); 16] = [
    ("jo", "OF"), ("jno", "!OF"), ("jb", "CF"), ("jae", "!CF"), ("je", "ZF"), ("jne", "!ZF"),
    ("jbe", "(CF||ZF)"), ("ja", "!(CF||ZF)"), ("js", "SF"), ("jns", "!SF"), ("jp", "PF"), ("jnp", "!PF"),
    ("jl", "(SF!=OF)"), ("jge", "(SF==OF)"), ("jle", "(ZF||(SF!=OF))"), ("jg", "(!ZF&&(SF==OF))"),
];

fn jcc(m: &str) -> Option<&'static str> {
    JCC.iter().find(|(k, _)| *k == m).map(|(_, v)| *v)
}
fn is_jcc(m: &str) -> bool {
    jcc(m).is_some()
}
fn is_setcc(m: &str) -> bool {
    m.strip_prefix("set").is_some_and(|cc| is_jcc(&format!("j{cc}")))
}

fn cond_lazy(expr: &str) -> String {
    let mut e = expr.to_string();
    for (k, v) in [("OF", "cOF()"), ("CF", "cCF()"), ("ZF", "cZF()"), ("SF", "cSF()"), ("PF", "cPF()")] {
        e = e.replace(k, v);
    }
    e
}

fn int_types(sz: u32) -> (&'static str, &'static str) {
    match sz {
        8 => ("int8_t", "uint8_t"),
        16 => ("int16_t", "uint16_t"),
        _ => ("int32_t", "uint32_t"),
    }
}

/// condition directe après `cmp a, b` (temporaires a, b)
fn fused_cmp(cc: &str, sz: u32) -> Option<String> {
    let (s, u) = int_types(sz);
    Some(match cc {
        "e" => format!("(({u})a==({u})b)"),
        "ne" => format!("(({u})a!=({u})b)"),
        "b" => format!("(({u})a<({u})b)"),
        "ae" => format!("(({u})a>=({u})b)"),
        "be" => format!("(({u})a<=({u})b)"),
        "a" => format!("(({u})a>({u})b)"),
        "l" => format!("(({s})a<({s})b)"),
        "ge" => format!("(({s})a>=({s})b)"),
        "le" => format!("(({s})a<=({s})b)"),
        "g" => format!("(({s})a>({s})b)"),
        "s" => format!("(({s})(a-b)<0)"),
        "ns" => format!("(({s})(a-b)>=0)"),
        _ => return None,
    })
}

fn fused_test(cc: &str, sz: u32) -> Option<String> {
    let (s, u) = int_types(sz);
    Some(match cc {
        "e" | "be" => format!("(({u})r==0)"),
        "ne" | "a" => format!("(({u})r!=0)"),
        "s" | "l" => format!("(({s})r<0)"),
        "ns" | "ge" => format!("(({s})r>=0)"),
        "le" => format!("(({s})r<=0)"),
        "g" => format!("(({s})r>0)"),
        "b" => "0".into(),
        "ae" => "1".into(),
        _ => return None,
    })
}

fn reg_code(n: &str) -> Option<String> {
    const R32: [&str; 8] = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"];
    const R16: [&str; 8] = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"];
    const R8L: [&str; 4] = ["al", "cl", "dl", "bl"];
    const R8H: [&str; 4] = ["ah", "ch", "dh", "bh"];
    let pos = |t: &[&str]| t.iter().position(|x| *x == n);
    if let Some(k) = pos(&R32) {
        return Some(format!("R({k})"));
    }
    if let Some(k) = pos(&R16) {
        return Some(format!("W({k})"));
    }
    if let Some(k) = pos(&R8L) {
        return Some(format!("BL_({k})"));
    }
    if let Some(k) = pos(&R8H) {
        return Some(format!("BH_({k})"));
    }
    seg_id(n).map(|k| format!("SEGR({k})"))
}

fn seg_id(n: &str) -> Option<u32> {
    ["es", "cs", "ss", "ds", "fs", "gs"].iter().position(|x| *x == n).map(|k| k as u32)
}

/// instructions x87 implémentées par le runtime : les `void FPU_XXX(` déclarées dans runtime/cpu.h
fn fpu_known(cpu_h: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut rest = cpu_h;
    while let Some(p) = rest.find("void FPU_") {
        let after = &rest[p + 9..];
        let name: String = after.chars().take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).collect();
        if !name.is_empty() && after[name.len()..].starts_with('(') {
            out.insert(name.clone());
            rest = &after[name.len()..];
        } else {
            rest = after;
        }
    }
    out
}

pub struct Recompiler {
    img: LeImage,
    code_base: u32,
    code_vsize: u32,
    cs: Capstone,
    reg_names: HashMap<u16, String>,
    cache: HashMap<u32, InsRef>,
    /// adresse du jmp indirect -> cibles
    tables: HashMap<u32, Vec<u32>>,
    table_sites: HashSet<u32>,
    entries: HashSet<u32>,
    unresolved: BTreeMap<u32, String>,
    traps: BTreeMap<u32, String>,
    labels: HashSet<u32>,
    cur: u32,
    overrides: HashSet<u32>,
    fused: i64,
    insns: HashMap<u32, InsRef>,
    /// boucles d'attente (WAIT_LOOP)
    wait_loops: BTreeSet<u32>,
    /// listées dans runtime/attentes_<module>.txt
    known_waits: BTreeSet<u32>,
    prefix: String,
    fpu: HashSet<String>,
}

impl Recompiler {
    pub fn new(exe: &Path) -> Result<Self, String> {
        let img = load_le(exe)?;
        let (code_base, code_vsize) = (img.code().base, img.code().vsize);
        let cs = Capstone::new()
            .x86()
            .mode(ArchMode::Mode32)
            .detail(true)
            .build()
            .map_err(|e| format!("capstone : {e}"))?;
        Ok(Self {
            img,
            code_base,
            code_vsize,
            cs,
            reg_names: HashMap::new(),
            cache: HashMap::new(),
            tables: HashMap::new(),
            table_sites: HashSet::new(),
            entries: HashSet::new(),
            unresolved: BTreeMap::new(),
            traps: BTreeMap::new(),
            labels: HashSet::new(),
            cur: 0,
            overrides: HashSet::new(),
            fused: -1,
            insns: HashMap::new(),
            wait_loops: BTreeSet::new(),
            known_waits: BTreeSet::new(),
            prefix: "F".into(),
            fpu: HashSet::new(),
        })
    }

    // ------------------------------------------------------------------ décodage
    fn in_code(&self, a: u32) -> bool {
        self.code_base <= a && (a as u64) < self.code_base as u64 + self.code_vsize as u64
    }

    fn reg_name(&mut self, r: u16) -> String {
        if let Some(n) = self.reg_names.get(&r) {
            return n.clone();
        }
        let n = self.cs.reg_name(RegId(r)).unwrap_or_default();
        self.reg_names.insert(r, n.clone());
        n
    }

    fn decode(&self, a: u32) -> InsRef {
        let bytes = self.img.read(a, 16)?;
        let insns = self.cs.disasm_count(&bytes, a as u64, 1).ok()?;
        let insn = insns.iter().next()?;
        let detail = self.cs.insn_detail(insn).ok()?;
        let arch = detail.arch_detail();
        let x86 = arch.x86()?;
        let ops = x86
            .operands()
            .map(|o| Op {
                size: o.size,
                kind: match o.op_type {
                    X86OperandType::Reg(r) => OpKind::Reg(r.0),
                    X86OperandType::Imm(v) => OpKind::Imm(v),
                    X86OperandType::Mem(m) => OpKind::Mem {
                        seg: m.segment().0,
                        base: m.base().0,
                        index: m.index().0,
                        scale: m.scale(),
                        disp: m.disp(),
                    },
                    X86OperandType::Invalid => OpKind::Invalid,
                },
            })
            .collect();
        Some(Rc::new(Ins {
            address: insn.address() as u32,
            size: insn.len() as u32,
            mnemonic: insn.mnemonic().unwrap_or("").to_string(),
            op_str: insn.op_str().unwrap_or("").to_string(),
            bytes: insn.bytes().to_vec(),
            ops,
        }))
    }

    fn ins(&mut self, a: u32) -> InsRef {
        if let Some(r) = self.cache.get(&a) {
            return r.clone();
        }
        let r = if self.in_code(a) { self.decode(a) } else { None };
        self.cache.insert(a, r.clone());
        r
    }

    /// jmp dword ptr [idx*4 + table] : entrées = relocations consécutives vers le code
    fn jump_table(&mut self, i: &Ins) -> Option<Vec<u32>> {
        let op = i.ops[0];
        if !op.is_mem() {
            return None;
        }
        let (_, base, index, scale, disp) = op.mem();
        let scaled = base == 0 && scale == 4 && index != 0;
        let prescaled = index == 0 && base != 0 && disp > 0;
        if !(scaled || prescaled) {
            return None;
        }
        let mut t = (disp as u64 & 0xFFFF_FFFF) as u32;
        let mut out = Vec::new();
        while let Some(&target) = self.img.fixups.get(&t) {
            if !self.in_code(target) {
                break;
            }
            out.push(target);
            self.table_sites.insert(t);
            t = t.wrapping_add(4);
        }
        if out.is_empty() { None } else { Some(out) }
    }

    /// (sauts dans la fonction, appels, l'instruction continue-t-elle à la suivante ?)
    fn successors(&mut self, i: &Ins) -> (Vec<u32>, Vec<u32>, bool) {
        let m = i.mnemonic.as_str();
        let nxt = i.address.wrapping_add(i.size);
        let op0 = i.ops.first().copied();
        let imm0 = || (op0.map_or(0, |o| o.imm()) as u64 & 0xFFFF_FFFF) as u32;
        if m == "jmp" {
            if op0.is_some_and(|o| o.is_imm()) {
                return (vec![imm0()], vec![], false);
            }
            if let Some(tab) = self.jump_table(i) {
                self.tables.insert(i.address, tab.clone());
                return (tab, vec![], false);
            }
            self.unresolved.insert(i.address, format!("{m} {}", i.op_str));
            return (vec![], vec![], false);
        }
        if is_jcc(m) || matches!(m, "loop" | "loope" | "loopne" | "jecxz" | "jcxz") {
            return (vec![imm0(), nxt], vec![], false);
        }
        if m == "call" {
            if op0.is_some_and(|o| o.is_imm()) {
                return (vec![], vec![imm0()], true);
            }
            return (vec![], vec![], true);
        }
        if matches!(m, "ret" | "retf" | "iretd" | "iret" | "hlt") {
            return (vec![], vec![], false);
        }
        (vec![], vec![], true)
    }

    // ------------------------------------------------------------------ découverte
    fn closure(&mut self, entry: u32, stop_at_entries: bool) -> (HashMap<u32, InsRef>, HashSet<u32>, HashSet<u32>) {
        let mut insns: HashMap<u32, InsRef> = HashMap::new();
        let mut labels: HashSet<u32> = HashSet::from([entry]);
        let mut calls: HashSet<u32> = HashSet::new();
        let mut work = vec![entry];
        while let Some(mut a) = work.pop() {
            while !insns.contains_key(&a) {
                let Some(i) = self.ins(a) else {
                    self.traps.insert(a, "instruction illisible".into());
                    insns.insert(a, None);
                    break;
                };
                insns.insert(a, Some(i.clone()));
                let (jumps, cs, falls) = self.successors(&i);
                calls.extend(cs);
                for t in jumps {
                    if stop_at_entries && self.entries.contains(&t) && t != entry {
                        continue;
                    }
                    labels.insert(t);
                    work.push(t);
                }
                if !falls {
                    break;
                }
                a = i.address.wrapping_add(i.size);
            }
        }
        (insns, labels, calls)
    }

    fn code_ptrs(&self) -> HashSet<u32> {
        self.img
            .fixups
            .iter()
            .filter(|(s, t)| self.in_code(**t) && !self.table_sites.contains(s))
            .map(|(_, t)| *t)
            .collect()
    }

    fn discover(&mut self, extra: &[u32]) {
        let mut seeds: HashSet<u32> = extra.iter().copied().collect();
        seeds.insert(self.img.entry);
        loop {
            let code_ptrs = self.code_ptrs();
            let mut entries: HashSet<u32> = seeds.union(&code_ptrs).copied().collect();
            let mut done: HashSet<u32> = HashSet::new();
            let mut work: Vec<u32> = entries.iter().copied().collect();
            while let Some(e) = work.pop() {
                if !done.insert(e) {
                    continue;
                }
                let (_, _, calls) = self.closure(e, false);
                for c in calls {
                    if !entries.contains(&c) && self.in_code(c) {
                        entries.insert(c);
                        work.push(c);
                    }
                }
            }
            if self.code_ptrs() == code_ptrs {
                self.entries = entries.into_iter().filter(|e| self.in_code(*e)).collect();
                break;
            }
        }
    }

    // ------------------------------------------------------------------ opérandes
    fn reg(&mut self, r: u16) -> Tr<String> {
        let n = self.reg_name(r);
        reg_code(&n).ok_or_else(|| format!("registre {n}"))
    }

    fn ea_parts(&mut self, op: &Op) -> Tr<Vec<String>> {
        let (_, base, index, scale, disp) = op.mem();
        let mut parts = Vec::new();
        if base != 0 {
            parts.push(self.reg(base)?);
        }
        if index != 0 {
            let idx = self.reg(index)?;
            parts.push(if scale == 1 { idx } else { format!("{idx}*{scale}u") });
        }
        if disp != 0 || parts.is_empty() {
            parts.push(format!("0x{:x}u", disp as u64 & 0xFFFF_FFFF));
        }
        Ok(parts)
    }

    fn ea(&mut self, op: &Op) -> Tr<String> {
        let parts = self.ea_parts(op)?;
        let (segment, base, ..) = op.mem();
        let seg_name = if segment != 0 { self.reg_name(segment) } else { String::new() };
        let base_name = if base != 0 { self.reg_name(base) } else { String::new() };
        let seg = if let Some(s) = seg_id(&seg_name) {
            s
        } else if base_name == "esp" || base_name == "ebp" {
            2
        } else {
            3
        };
        Ok(format!("(uint32_t)({})", std::iter::once(format!("SB({seg})")).chain(parts).collect::<Vec<_>>().join("+")))
    }

    /// lea : l'adresse effective seule, sans base de segment
    fn ea_noseg(&mut self, op: &Op) -> Tr<String> {
        Ok(format!("(uint32_t)({})", self.ea_parts(op)?.join("+")))
    }

    fn rd(&mut self, op: &Op, sz: Option<u32>) -> Tr<String> {
        let sz = sz.unwrap_or(op.size as u32 * 8);
        match op.kind {
            OpKind::Reg(r) => self.reg(r),
            OpKind::Imm(v) => Ok(format!("0x{:x}u", mask_bits(v, sz))),
            _ => Ok(format!("RD{sz}({})", self.ea(op)?)),
        }
    }

    fn wr(&mut self, op: &Op, val: &str) -> Tr<String> {
        let sz = op.size as u32 * 8;
        if let OpKind::Reg(r) = op.kind {
            let r = self.reg(r)?;
            if let Some(s) = r.strip_prefix("SEGR(") {
                return Ok(format!("set_seg({}, (uint16_t)({val}));", &s[..s.len() - 1]));
            }
            let ty = match sz {
                8 => "uint8_t",
                16 => "uint16_t",
                32 => "uint32_t",
                _ => return Err(format!("taille {sz}")),
            };
            return Ok(format!("{r} = ({ty})({val});"));
        }
        Ok(format!("WR{sz}({}, {val});", self.ea(op)?))
    }

    fn is_segr(&mut self, op: &Op) -> Tr<bool> {
        Ok(op.is_reg() && self.reg(op.reg())?.starts_with("SEGR("))
    }

    // ------------------------------------------------------------------ traduction
    fn emit_fn(&mut self, entry: u32) -> Vec<String> {
        let (insns, mut labels, _) = self.closure(entry, true);
        self.insns = insns.clone();
        let mut order: Vec<u32> = insns.keys().copied().collect();
        order.sort_unstable();
        self.fused = -1;
        let name = format!("{}_{entry:08x}{}", self.prefix, if self.overrides.contains(&entry) { "_orig" } else { "" });
        let mut out = vec![
            format!("void {name}(void) {{"),
            "    int fz = 0; (void)fz;".into(),
            "    POLL();".into(),
            format!("    goto L_{entry:08x};"),
        ];
        let continues = |m: &str, falls: bool| falls || is_jcc(m) || m.starts_with("loop") || m == "jecxz";
        // étiquettes : cibles de saut + suites de blocs non contigus
        let mut fall_targets = HashSet::new();
        for (k, &a) in order.iter().enumerate() {
            let Some(i) = insns[&a].clone() else { continue };
            let nxt = a.wrapping_add(i.size);
            let (_, _, falls) = self.successors(&i);
            if continues(&i.mnemonic, falls) && (k + 1 >= order.len() || order[k + 1] != nxt) {
                fall_targets.insert(nxt);
            }
        }
        labels.extend(fall_targets.iter().copied());
        self.labels = labels.clone();
        for (k, &a) in order.iter().enumerate() {
            let i = insns[&a].clone();
            if labels.contains(&a) {
                out.push(format!("L_{a:08x}:"));
            }
            let Some(i) = i else {
                out.push(format!("    TRAP(0x{a:x}u); return;"));
                continue;
            };
            self.cur = a;
            let body = match self.translate(&i, entry) {
                Ok(b) => b,
                Err(e) => {
                    self.traps.insert(a, format!("{} {} ({e})", i.mnemonic, i.op_str));
                    vec![format!("TRAP(0x{a:x}u); return; /* {} {} */", i.mnemonic, i.op_str)]
                }
            };
            out.push(format!("    /* {a:08x}  {} {} */", i.mnemonic, i.op_str));
            out.extend(body.into_iter().map(|b| format!("    {b}")));
            let nxt = a.wrapping_add(i.size);
            if fall_targets.contains(&nxt) && (k + 1 >= order.len() || order[k + 1] != nxt) {
                let (_, _, falls) = self.successors(&i);
                if continues(&i.mnemonic, falls) {
                    let g = self.goto(nxt, entry);
                    out.push(format!("    {g}"));
                }
            }
        }
        out.push("}".into());
        out
    }

    fn goto(&mut self, t: u32, entry: u32) -> String {
        if self.entries.contains(&t) && t != entry {
            return format!("{{ {}_{t:08x}(); return; }}", self.prefix);
        }
        if t <= self.cur {
            if self.known_waits.contains(&t) || self.is_wait_loop(t, self.cur) {
                self.wait_loops.insert(t);
                return format!("{{ WAIT_LOOP(); goto L_{t:08x}; }}");
            }
            return format!("{{ POLL(); goto L_{t:08x}; }}");
        }
        format!("goto L_{t:08x};")
    }

    /// famille d'un registre : eax, ax, al, ah -> ax ; esi, si -> si
    fn fam(&mut self, r: u16) -> String {
        let mut n = self.reg_name(r).to_lowercase();
        if n.len() == 3 && n.starts_with('e') {
            n = n[1..].to_string();
        }
        let b = n.as_bytes();
        if b.len() == 2 && b"abcd".contains(&b[0]) && b"lhx".contains(&b[1]) {
            return format!("{}x", b[0] as char);
        }
        n
    }

    /// Boucle d'attente pure (voir recomp.py) : de t au saut arrière en end, au plus 8 instructions qui ne font
    /// que lire la mémoire et sauter, sans écriture ni appel ni registre d'adresse modifié.
    fn is_wait_loop(&mut self, t: u32, end: u32) -> bool {
        let (mut a, mut n, mut reads) = (t, 0, false);
        let mut written: HashSet<String> = HashSet::new();
        let mut addr_regs: HashSet<String> = HashSet::new();
        while a <= end {
            let Some(i) = self.insns.get(&a).cloned().flatten() else { return false };
            if n >= 8 {
                return false;
            }
            let m = i.mnemonic.as_str();
            let ops = &i.ops;
            if matches!(m, "mov" | "movzx" | "movsx") {
                if ops.len() != 2 || !ops[0].is_reg() || self.reg_name(ops[0].reg()) == "esp" {
                    return false;
                }
                let f = self.fam(ops[0].reg());
                written.insert(f);
            } else if m == "cmp" || m == "test" {
            } else if is_jcc(m) || (m == "jmp" && a == end) {
                if a != end && !(!ops.is_empty() && ops[0].is_imm()) {
                    return false;
                }
            } else {
                return false;
            }
            for o in ops {
                if o.is_mem() {
                    reads = true;
                    let (_, base, index, ..) = o.mem();
                    for r in [base, index] {
                        if r != 0 {
                            let f = self.fam(r);
                            addr_regs.insert(f);
                        }
                    }
                }
            }
            a = a.wrapping_add(i.size);
            n += 1;
        }
        reads && a > end && written.is_disjoint(&addr_regs)
    }

    fn translate(&mut self, i: &Ins, entry: u32) -> Tr<Vec<String>> {
        let m = i.mnemonic.as_str();
        let ops = &i.ops;
        let nxt = i.address.wrapping_add(i.size);
        let sz: u32 = if ops.is_empty() { 32 } else { ops[0].size as u32 * 8 };
        let mask = match sz {
            8 => "0xffu",
            16 => "0xffffu",
            _ => "0xffffffffu",
        };
        let v = |s: String| Ok(vec![s]);
        let imm32 = |o: &Op| format!("0x{:x}u", o.imm() as u64 & 0xFFFF_FFFF);
        let tgt = |o: &Op| (o.imm() as u64 & 0xFFFF_FFFF) as u32;

        // préfixes rep : capstone écrit « rep movsd », « repne scasb »…
        if m.starts_with("rep ") || m.starts_with("repne ") || m.starts_with("repe ") {
            let (pre, base) = m.split_once(' ').unwrap();
            return self.string_op(base, pre);
        }
        const STR_OPS: [&str; 15] = [
            "movsb", "movsw", "movsd", "stosb", "stosw", "stosd", "lodsb", "lodsw", "lodsd", "cmpsb", "cmpsw",
            "cmpsd", "scasb", "scasw", "scasd",
        ];
        if STR_OPS.contains(&m) && !(m == "movsd" && ops.len() == 2 && ops[0].is_reg()) {
            // capstone ne montre pas F2 devant movs/stos/lods (Watcom écrit « repne movsd ») :
            // on lit les préfixes dans les octets ; F2/F3 y valent tous deux « rep »
            let mut pre = "";
            for &byte in &i.bytes {
                if byte == 0xF2 || byte == 0xF3 {
                    pre = if byte == 0xF2 { "repne" } else { "repe" };
                } else if ![0x66, 0x67, 0x26, 0x2E, 0x36, 0x3E, 0x64, 0x65, 0xF0].contains(&byte) {
                    break;
                }
            }
            if !pre.is_empty() && ["movs", "stos", "lods"].contains(&&m[..4]) {
                pre = "rep";
            }
            return self.string_op(m, pre);
        }

        if matches!(m, "nop" | "wait" | "cli" | "sti" | "fwait") {
            return v(";".into());
        }
        if m == "mov" {
            if self.is_segr(&ops[0])? {
                let src = self.rd(&ops[1], None)?;
                return v(self.wr(&ops[0], &src)?);
            }
            let mut src = self.rd(&ops[1], Some(sz))?;
            if self.is_segr(&ops[1])? {
                src = self.reg(ops[1].reg())?;
            }
            return v(self.wr(&ops[0], &src)?);
        }
        if m == "movsx" || m == "movzx" {
            let ssz = ops[1].size as u32 * 8;
            let st = match (m, ssz) {
                ("movsx", 8) => "int8_t",
                ("movsx", 16) => "int16_t",
                (_, 8) => "uint8_t",
                (_, 16) => "uint16_t",
                _ => return Err(format!("{m} {ssz}")),
            };
            let dst = if m == "movsx" {
                match sz {
                    16 => "int16_t",
                    32 => "int32_t",
                    _ => return Err(format!("{m} {sz}")),
                }
            } else {
                "uint32_t"
            };
            let src = self.rd(&ops[1], None)?;
            return v(self.wr(&ops[0], &format!("({dst})({st})({src})"))?);
        }
        if m == "lea" {
            let a = self.ea_noseg(&ops[1])?;
            return v(self.wr(&ops[0], &a)?);
        }
        if m == "xchg" {
            if ops[0].is_reg() && ops[1].is_reg() && ops[0].reg() == ops[1].reg() {
                return v(";".into());
            }
            let a = self.rd(&ops[0], None)?;
            let b = self.rd(&ops[1], None)?;
            let w0 = self.wr(&ops[0], &b)?;
            let w1 = self.wr(&ops[1], "t")?;
            return Ok(vec!["{".into(), format!("  uint32_t t = {a};"), format!("  {w0}"), format!("  {w1}"), "}".into()]);
        }
        if m == "push" {
            if ops[0].is_imm() {
                return v(format!("PUSH32({});", imm32(&ops[0])));
            }
            if self.is_segr(&ops[0])? {
                return v(format!("PUSH32({});", self.reg(ops[0].reg())?));
            }
            if ops[0].size == 2 {
                return v(format!("PUSH16({});", self.rd(&ops[0], None)?));
            }
            return v(format!("PUSH32({});", self.rd(&ops[0], None)?));
        }
        if m == "pop" {
            if self.is_segr(&ops[0])? {
                return v(format!("{{ uint32_t t = POP32(); {} }}", self.wr(&ops[0], "t")?));
            }
            if ops[0].size == 2 {
                return v(format!("{{ uint16_t t = POP16(); {} }}", self.wr(&ops[0], "t")?));
            }
            if ops[0].is_mem() {
                return v(format!("{{ uint32_t t = POP32(); {} }}", self.wr(&ops[0], "t")?));
            }
            return v(self.wr(&ops[0], "POP32()")?);
        }
        let simple = match m {
            "pushal" => Some("PUSHAD();"),
            "popal" => Some("POPAD();"),
            "pushfd" | "pushf" => Some("PUSH32(get_eflags());"),
            "popfd" | "popf" => Some("set_eflags(POP32());"),
            "lahf" => Some("BH_(0) = (uint8_t)get_eflags();"),
            "sahf" => Some("set_eflags((get_eflags() & ~0xffu) | BH_(0));"),
            "cld" => Some("cpu.df = 0;"),
            "std" => Some("cpu.df = 1;"),
            "clc" => Some("set_eflags(get_eflags() & ~1u);"),
            "stc" => Some("set_eflags(get_eflags() | 1u);"),
            "cmc" => Some("set_eflags(get_eflags() ^ 1u);"),
            "cwde" => Some("R(0) = (uint32_t)(int32_t)(int16_t)W(0);"),
            "cbw" => Some("W(0) = (uint16_t)(int16_t)(int8_t)BL_(0);"),
            "cwd" => Some("W(2) = ((int16_t)W(0) < 0) ? 0xffffu : 0;"),
            "cdq" => Some("R(2) = ((int32_t)R(0) < 0) ? 0xffffffffu : 0;"),
            "leave" => Some("R(4) = R(5); R(5) = POP32();"),
            _ => None,
        };
        if let Some(s) = simple {
            return v(s.into());
        }
        if matches!(m, "les" | "lds" | "lfs" | "lgs" | "lss") {
            let seg = match m {
                "les" => 0,
                "lds" => 3,
                "lfs" => 4,
                "lgs" => 5,
                _ => 2,
            };
            let a = self.ea(&ops[1])?;
            let w = self.wr(&ops[0], "RD32(ea)")?;
            return Ok(vec!["{".into(), format!("  uint32_t ea = {a};"), format!("  {w}"), format!("  set_seg({seg}, RD16(ea + 4));"), "}".into()]);
        }
        if m == "lsl" {
            return v(self.wr(&ops[0], "0xffffffffu")? + " LF_ZF(1);");
        }
        if m == "lar" {
            return v(self.wr(&ops[0], "0x00cff300u")? + " LF_ZF(1);");
        }
        if m == "verr" || m == "verw" {
            return v("LF_ZF(1);".into());
        }
        if m == "enter" {
            if ops[1].imm() != 0 {
                return Err("enter imbriqué".into());
            }
            return v(format!("PUSH32(R(5)); R(5) = R(4); R(4) -= {}u;", pyhex(ops[0].imm())));
        }

        // ---------------------------------------------------------- arithmétique
        if matches!(m, "add" | "sub" | "and" | "or" | "xor" | "cmp" | "test" | "adc" | "sbb") {
            let a = self.rd(&ops[0], Some(sz))?;
            let mut b = self.rd(&ops[1], Some(sz))?;
            if ops[1].is_imm() {
                b = format!("0x{:x}u", mask_bits(ops[1].imm(), sz));
            }
            let mut lines: Vec<String> = vec!["{".into(), format!("  uint32_t a = {a}, b = {b};")];
            if m == "add" || m == "adc" {
                let adc = m == "adc";
                if adc {
                    lines.push("  uint32_t c = cCF();".into());
                }
                lines.push(format!("  uint32_t r = (a + b{}) & {mask};", if adc { " + c" } else { "" }));
                lines.push(format!("  LF({}, {sz}, a, b, r{});", if adc { "LF_ADC" } else { "LF_ADD" }, if adc { ", c" } else { ", 0" }));
            } else if matches!(m, "sub" | "cmp" | "sbb") {
                let sbb = m == "sbb";
                if sbb {
                    lines.push("  uint32_t c = cCF();".into());
                }
                lines.push(format!("  uint32_t r = (a - b{}) & {mask};", if sbb { " - c" } else { "" }));
                lines.push(format!("  LF({}, {sz}, a, b, r{});", if sbb { "LF_SBB" } else { "LF_SUB" }, if sbb { ", c" } else { ", 0" }));
            } else {
                let op = match m {
                    "and" | "test" => "&",
                    "or" => "|",
                    _ => "^",
                };
                if m == "xor" && ops[0].is_reg() && ops[1].is_reg() && ops[0].reg() == ops[1].reg() {
                    lines = vec!["{".into(), "  uint32_t r = 0;".into()];
                } else {
                    lines.push(format!("  uint32_t r = (a {op} b) & {mask};"));
                }
                lines.push(format!("  LF(LF_LOGIC, {sz}, 0, 0, r, 0);"));
            }
            if m != "cmp" && m != "test" {
                lines.push(format!("  {}", self.wr(&ops[0], "r")?));
            }
            let nx = self.ins(nxt);
            // fusion cmp/test + jcc/setcc
            if let Some(nx) = nx {
                if (m == "cmp" || m == "test") && (is_jcc(&nx.mnemonic) || is_setcc(&nx.mnemonic)) && !self.labels.contains(&nxt) {
                    let cc = if is_jcc(&nx.mnemonic) { &nx.mnemonic[1..] } else { &nx.mnemonic[3..] };
                    let cexpr = if m == "cmp" { fused_cmp(cc, sz) } else { fused_test(cc, sz) };
                    if let Some(c) = cexpr {
                        lines.push(format!("  fz = {c};"));
                        self.fused = nxt as i64;
                    }
                }
            }
            lines.push("}".into());
            return Ok(lines);
        }
        if matches!(m, "inc" | "dec" | "neg" | "not") {
            let a = self.rd(&ops[0], None)?;
            if m == "not" {
                return v(self.wr(&ops[0], &format!("~{a}"))?);
            }
            let (expr, lf, cf) = match m {
                "inc" => (format!("(a + 1) & {mask}"), "LF_INC", "cCF()"),
                "dec" => (format!("(a - 1) & {mask}"), "LF_DEC", "cCF()"),
                _ => (format!("(0u - a) & {mask}"), "LF_NEG", "0"),
            };
            let w = self.wr(&ops[0], "r")?;
            return Ok(vec![
                "{".into(),
                format!("  uint32_t a = {a}; uint32_t c = {cf};"),
                format!("  uint32_t r = {expr};"),
                format!("  LF({lf}, {sz}, a, 0, r, c);"),
                format!("  {w}"),
                "}".into(),
            ]);
        }
        if matches!(m, "shl" | "sal" | "shr" | "sar" | "rol" | "ror" | "rcl" | "rcr") {
            let a = self.rd(&ops[0], None)?;
            let cnt = if ops.len() == 1 { "1u".to_string() } else { self.rd(&ops[1], Some(8))? };
            let f = match m {
                "shl" | "sal" => "SHL",
                "shr" => "SHR",
                "sar" => "SAR",
                "rol" => "ROL",
                "ror" => "ROR",
                "rcl" => "RCL",
                _ => "RCR",
            };
            let w = self.wr(&ops[0], "r")?;
            return Ok(vec!["{".into(), format!("  uint32_t n = ({cnt}) & 31u;"), format!("  uint32_t r = {f}{sz}({a}, n);"), format!("  {w}"), "}".into()]);
        }
        if m == "shld" || m == "shrd" {
            return Err("shld/shrd".into());
        }
        if m == "imul" {
            if ops.len() == 1 {
                let s = self.rd(&ops[0], None)?;
                return Ok(match sz {
                    32 => vec![
                        format!("{{ int64_t p = (int64_t)(int32_t)R(0) * (int32_t){s};"),
                        "  R(0) = (uint32_t)p; R(2) = (uint32_t)(p >> 32); LF_MULFLAGS(p != (int64_t)(int32_t)p); }".into(),
                    ],
                    16 => vec![
                        format!("{{ int32_t p = (int32_t)(int16_t)W(0) * (int16_t){s};"),
                        "  W(0) = (uint16_t)p; W(2) = (uint16_t)(p >> 16); LF_MULFLAGS(p != (int32_t)(int16_t)p); }".into(),
                    ],
                    _ => vec![
                        format!("{{ int16_t p = (int16_t)(int8_t)BL_(0) * (int8_t){s};"),
                        "  W(0) = (uint16_t)p; LF_MULFLAGS(p != (int16_t)(int8_t)p); }".into(),
                    ],
                });
            }
            let src1 = if ops.len() == 3 { self.rd(&ops[1], None)? } else { self.rd(&ops[0], None)? };
            let src2 = if ops.len() == 3 { imm32(&ops[2]) } else { self.rd(&ops[1], None)? };
            let (st, wide) = match sz {
                16 => ("int16_t", "int32_t"),
                32 => ("int32_t", "int64_t"),
                _ => return Err(format!("imul {sz}")),
            };
            let w = self.wr(&ops[0], "p")?;
            return Ok(vec![
                "{".into(),
                format!("  {wide} p = ({wide})({st})({src1}) * ({wide})({st})({src2});"),
                format!("  {w}"),
                format!("  LF_MULFLAGS(p != ({wide})({st})p);"),
                "}".into(),
            ]);
        }
        if m == "mul" {
            let s = self.rd(&ops[0], None)?;
            return Ok(match sz {
                32 => vec![
                    format!("{{ uint64_t p = (uint64_t)R(0) * {s};"),
                    "  R(0) = (uint32_t)p; R(2) = (uint32_t)(p >> 32); LF_MULFLAGS(R(2) != 0); }".into(),
                ],
                16 => vec![
                    format!("{{ uint32_t p = (uint32_t)W(0) * {s};"),
                    "  W(0) = (uint16_t)p; W(2) = (uint16_t)(p >> 16); LF_MULFLAGS(W(2) != 0); }".into(),
                ],
                _ => vec![format!("{{ uint16_t p = (uint16_t)BL_(0) * {s};"), "  W(0) = p; LF_MULFLAGS(BH_(0) != 0); }".into()],
            });
        }
        if m == "div" || m == "idiv" {
            return v(format!("{}{sz}({}, 0x{:x}u);", m.to_uppercase(), self.rd(&ops[0], None)?, i.address));
        }
        if is_setcc(m) {
            let c = self.cond(&m[3..], i.address);
            return v(self.wr(&ops[0], &c)?);
        }

        // ---------------------------------------------------------- flot
        if m == "jmp" {
            if ops[0].is_imm() {
                return v(self.goto(tgt(&ops[0]), entry));
            }
            if let Some(tab) = self.tables.get(&i.address).cloned() {
                let op = ops[0];
                let (_, base, index, ..) = op.mem();
                let idx = if index != 0 { self.reg(index)? } else { format!("({} >> 2)", self.reg(base)?) };
                let mut lines = vec![format!("switch ({idx}) {{")];
                for (k, t) in tab.into_iter().enumerate() {
                    let g = self.goto(t, entry);
                    lines.push(format!("  case {k}: {g}"));
                }
                lines.push(format!("  default: JUMP_INDIRECT(RD32({})); return;", self.ea(&op)?));
                lines.push("}".into());
                return Ok(lines);
            }
            if ops[0].is_mem() && ops[0].size == 6 {
                // jmp far [m16:32]
                return v(format!("JUMP_FAR({}); return;", self.ea(&ops[0])?));
            }
            return v(format!("JUMP_INDIRECT({}); return;", self.rd(&ops[0], None)?));
        }
        if is_jcc(m) {
            let c = self.cond(&m[1..], i.address);
            let g = self.goto(tgt(&ops[0]), entry);
            return v(format!("if ({c}) {g}"));
        }
        if m == "jecxz" {
            return v(format!("if (R(1) == 0) {}", self.goto(tgt(&ops[0]), entry)));
        }
        if m == "loop" {
            return v(format!("if (--R(1) != 0) {}", self.goto(tgt(&ops[0]), entry)));
        }
        if m == "loope" || m == "loopne" {
            let c = if m == "loope" { "cZF()" } else { "!cZF()" };
            return v(format!("if (--R(1) != 0 && {c}) {}", self.goto(tgt(&ops[0]), entry)));
        }
        if m == "call" {
            if ops[0].is_imm() {
                let t = tgt(&ops[0]);
                if t == nxt {
                    // call $+5 : lit eip
                    return v(format!("PUSH32(0x{nxt:x}u);"));
                }
                if !self.entries.contains(&t) {
                    // données décodées comme du code
                    return v(format!("TRAP(0x{:x}u); return;", i.address));
                }
                return v(format!("PUSH32(0x{nxt:x}u); {}_{t:08x}();", self.prefix));
            }
            if ops[0].is_mem() && ops[0].size == 6 {
                // call far [m16:32]
                return v(format!("CALL_FAR({}, 0x{nxt:x}u);", self.ea(&ops[0])?));
            }
            let s = self.rd(&ops[0], None)?;
            return Ok(vec!["{".into(), format!("  uint32_t t = {s};"), format!("  PUSH32(0x{nxt:x}u); CALL_INDIRECT(t);"), "}".into()]);
        }
        if m == "ret" {
            let n = ops.first().map_or(0, |o| o.imm());
            return v(format!("R(4) += {}u; return;", 4 + n));
        }
        if m == "iretd" {
            return v("R(4) += 12u; return;".into());
        }
        if m == "int" {
            return v(format!("rt_int(0x{:x}u);", ops[0].imm() as u64 & 0xff));
        }
        if m == "int3" {
            return v("rt_int(3u);".into());
        }
        if m == "in" {
            let p = if ops[1].is_reg() { self.rd(&ops[1], Some(16))? } else { format!("0x{:x}u", ops[1].imm() as u64 & 0xffff) };
            return v(self.wr(&ops[0], &format!("rt_in({p}, {sz})"))?);
        }
        if m == "out" {
            let p = if ops[0].is_reg() { self.rd(&ops[0], Some(16))? } else { format!("0x{:x}u", ops[0].imm() as u64 & 0xffff) };
            return v(format!("rt_out({p}, {}, {});", self.rd(&ops[1], None)?, ops[1].size as u32 * 8));
        }
        if m == "hlt" {
            return v(format!("TRAP(0x{:x}u); return;", i.address));
        }
        if m.starts_with('f') {
            return self.fpu_op(i);
        }
        Err("instruction non gérée".into())
    }

    /// condition : valeur calculée par le cmp/test juste avant (fz), sinon indicateurs paresseux
    fn cond(&self, cc: &str, addr: u32) -> String {
        if self.fused == addr as i64 {
            return "fz".into();
        }
        cond_lazy(jcc(&format!("j{cc}")).unwrap_or(""))
    }

    fn string_op(&mut self, base: &str, pre: &str) -> Tr<Vec<String>> {
        let k = base.get(..4).unwrap_or(base);
        let sz = match base.chars().last() {
            Some('b') => 8,
            Some('w') => 16,
            Some('d') => 32,
            _ => return Err(format!("chaîne {base}")),
        };
        let f = match k {
            "movs" => "MOVS",
            "stos" => "STOS",
            "lods" => "LODS",
            "cmps" => "CMPS",
            "scas" => "SCAS",
            _ => return Err(format!("chaîne {base}")),
        };
        if !pre.is_empty() && (k == "cmps" || k == "scas") {
            return Ok(vec![format!("REP{}_{f}{sz}();", if pre == "repne" { "NE" } else { "E" })]);
        }
        if !pre.is_empty() {
            return Ok(vec![format!("REP_{f}{sz}();")]);
        }
        Ok(vec![format!("{f}{sz}();")])
    }

    fn fpu_op(&mut self, i: &Ins) -> Tr<Vec<String>> {
        let m = i.mnemonic.as_str();
        let mut args: Vec<String> = Vec::new();
        for op in &i.ops {
            match op.kind {
                OpKind::Reg(r) => {
                    let n = self.reg_name(r);
                    if n.starts_with("st") {
                        let k = if n.contains('(') { n[3..n.len() - 1].to_string() } else { "0".into() };
                        args.push(format!("ST_REG({k})"));
                    } else {
                        args.push(format!("REG_{n}"));
                    }
                }
                OpKind::Mem { .. } => {
                    let e = self.ea(op)?;
                    args.push(format!("MEM{}({e})", op.size as u32 * 8));
                }
                _ => args.push(format!("{}u", pyhex(op.imm()))),
            }
        }
        let mut name = m.to_uppercase();
        if args.len() == 2 && matches!(m, "fadd" | "fsub" | "fsubr" | "fmul" | "fdiv" | "fdivr") {
            if args[0] == "ST_REG(0)" {
                args.remove(0); // st(0) op= src : forme à un opérande
            } else {
                name.push('2'); // st(i) op= st(0)
            }
        } else if args.len() == 2 && matches!(m, "faddp" | "fsubp" | "fsubrp" | "fmulp" | "fdivp" | "fdivrp") {
            args.truncate(1); // st(i) = st(i) op st(0) ; pop
        }
        if !self.fpu.contains(&name) {
            // non implémentée (souvent des données lues comme du code)
            self.traps.insert(i.address, format!("{m} {}", i.op_str));
            return Ok(vec![format!("TRAP(0x{:x}u); return;", i.address)]);
        }
        Ok(vec![format!("FPU_{name}({});", args.join(", "))])
    }

    // ------------------------------------------------------------------ sortie
    /// Traduit et écrit `outdir` : recomp_<mod>.h, <mod>_NNN.c, <mod>_fntable.c, rapport.txt.
    /// `runtime` : dossier runtime/ du dépôt (listes de remplacements et d'attentes, cpu.h).
    /// Renvoie le résumé affiché par recomp.py.
    pub fn run(&mut self, runtime: &Path, outdir: &Path, module: &str, prefix: &str, version: &str) -> Result<String, String> {
        self.prefix = prefix.to_string();
        let cpu_h = runtime.join("cpu.h");
        self.fpu = fpu_known(&std::fs::read_to_string(&cpu_h).map_err(|e| format!("{} : {e}", cpu_h.display()))?);
        // runtime/NOM_VERSION.txt s'il existe (adresses de cette version), sinon runtime/NOM.txt
        let liste = |nom: &str| -> PathBuf {
            let v = runtime.join(format!("{nom}_{version}.txt"));
            if version != "fr" && v.exists() { v } else { runtime.join(format!("{nom}.txt")) }
        };
        let lire = |p: PathBuf| -> Result<Vec<u32>, String> {
            if !p.exists() {
                return Ok(vec![]);
            }
            let txt = std::fs::read_to_string(&p).map_err(|e| format!("{} : {e}", p.display()))?;
            let mut out = vec![];
            for line in txt.lines() {
                let line = line.split('#').next().unwrap_or("").trim();
                if line.is_empty() {
                    continue;
                }
                let h = line.strip_prefix("0x").or_else(|| line.strip_prefix("0X")).unwrap_or(line);
                out.push(u32::from_str_radix(h, 16).map_err(|_| format!("{} : adresse invalide « {line} »", p.display()))?);
            }
            Ok(out)
        };
        self.overrides.extend(lire(liste(&format!("overrides_{module}")))?);
        // boucles d'attente que la détection automatique ne voit pas (elles appellent une fonction à chaque tour)
        self.known_waits.extend(lire(liste(&format!("attentes_{module}")))?);
        self.discover(&[]);
        std::fs::create_dir_all(outdir).map_err(|e| format!("{} : {e}", outdir.display()))?;
        let mut fns: Vec<u32> = self.entries.iter().copied().collect();
        fns.sort_unstable();
        let bodies: HashMap<u32, Vec<String>> = fns.iter().map(|&e| (e, self.emit_fn(e))).collect();
        let write = |name: &str, s: &str| -> Result<(), String> {
            let p = outdir.join(name);
            std::fs::write(&p, s).map_err(|e| format!("{} : {e}", p.display()))
        };
        let hdr = format!("recomp_{module}.h");
        let mut h = String::from("/* Généré par le traducteur (tools/recomp.py ou recomp/) : ne pas modifier, ne pas distribuer. */\n#pragma once\n");
        for e in &fns {
            let _ = writeln!(h, "void {prefix}_{e:08x}(void);");
        }
        let up = module.to_uppercase();
        let _ = writeln!(h, "#define {up}_ENTRY {prefix}_{:08x}", self.img.entry);
        let _ = writeln!(h, "#define {up}_STACK 0x{:x}u", self.img.stack);
        let _ = writeln!(h, "extern const FnEntry {module}_fn_table[];\nextern const unsigned {module}_fn_count;");
        write(&hdr, &h)?;
        for (n, chunk) in fns.chunks(FNS_PER_FILE).enumerate() {
            let mut c = format!("#include \"cpu.h\"\n#include \"{hdr}\"\n\n");
            for e in chunk {
                c.push_str(&bodies[e].join("\n"));
                c.push_str("\n\n");
            }
            write(&format!("{module}_{n:03}.c"), &c)?;
        }
        let mut t = format!("#include \"cpu.h\"\n#include \"{hdr}\"\n\nconst FnEntry {module}_fn_table[] = {{\n");
        for e in &fns {
            let _ = writeln!(t, "    {{0x{e:x}u, {prefix}_{e:08x}}},");
        }
        let _ = writeln!(t, "}};\nconst unsigned {module}_fn_count = {};", fns.len());
        write(&format!("{module}_fntable.c"), &t)?;

        let mut report = vec![
            format!("fonctions : {}", fns.len()),
            format!("tables de saut : {}", self.tables.len()),
            format!("sauts indirects non résolus : {}", self.unresolved.len()),
            format!("boucles d'attente (WAIT_LOOP) : {}", self.wait_loops.len()),
        ];
        report.extend(self.unresolved.iter().map(|(a, s)| format!("  {a:#x} {s}")));
        report.extend(self.wait_loops.iter().map(|a| {
            format!("  {a:#x} boucle d'attente{}", if self.known_waits.contains(a) { " (listée)" } else { "" })
        }));
        let mut summary = String::new();
        let missing: Vec<String> = self.known_waits.difference(&self.wait_loops).map(|a| format!("{a:#x}")).collect();
        if !missing.is_empty() {
            report.push(format!("boucles d'attente listées mais introuvables : {}", missing.join(", ")));
            summary.push_str(report.last().unwrap());
            summary.push('\n');
        }
        report.push(format!("instructions non traduites : {}", self.traps.len()));
        report.extend(self.traps.iter().map(|(a, s)| format!("  {a:#x} {s}")));
        write("rapport.txt", &(report.join("\n") + "\n"))?;
        let _ = write!(
            summary,
            "{}\nboucles d'attente : {}\ninstructions non traduites : {}",
            report[..3].join("\n"),
            self.wait_loops.len(),
            self.traps.len()
        );
        Ok(summary)
    }
}
