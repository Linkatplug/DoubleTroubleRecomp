/* Primitives du processeur émulé : indicateurs, décalages, divisions, chaînes, appels indirects. */
#include <stdio.h>
#include <stdlib.h>
#include "cpu.h"
#include "rt.h"

const FnEntry *cur_fn_table;
unsigned cur_fn_count;

Cpu cpu;
uint8_t *M;

void PUSHAD(void) {
    uint32_t sp = R(4);
    PUSH32(R(0)); PUSH32(R(1)); PUSH32(R(2)); PUSH32(R(3));
    PUSH32(sp); PUSH32(R(5)); PUSH32(R(6)); PUSH32(R(7));
}

void POPAD(void) {
    R(7) = POP32(); R(6) = POP32(); R(5) = POP32(); (void)POP32();
    R(3) = POP32(); R(2) = POP32(); R(1) = POP32(); R(0) = POP32();
}

/* ------------------------------------------------------------------ indicateurs */
uint32_t get_eflags(void) {
    return (uint32_t)cCF() | ((uint32_t)cPF() << 2) | ((uint32_t)cAF() << 4) | ((uint32_t)cZF() << 6)
         | ((uint32_t)cSF() << 7) | (cpu.df << 10) | ((uint32_t)cOF() << 11) | 0x202u;
}

void set_eflags(uint32_t v) {
    cpu.lf_op = LF_FIXED;
    cpu.lf_flags = v;
    cpu.df = (v >> 10) & 1u;
}

void LF_MULFLAGS(int cf_of) {
    uint32_t f = get_eflags() & ~0x801u;
    if (cf_of) f |= 0x801u;
    set_eflags(f);
}

void LF_ZF(int z) {
    uint32_t f = get_eflags() & ~0x40u;
    if (z) f |= 0x40u;
    set_eflags(f);
}

static uint32_t parity(uint32_t r) {
    r &= 0xffu; r ^= r >> 4; r ^= r >> 2; r ^= r >> 1;
    return (~r) & 1u;
}

/* résultat d'un décalage : CF et OF donnés, ZF/SF/PF d'après r */
static void set_shift_flags(uint32_t r, int sz, uint32_t cf, uint32_t of) {
    uint32_t sign = 1u << (sz - 1);
    uint32_t f = (cpu.df << 10) | 0x202u;
    f |= cf & 1u;
    f |= parity(r) << 2;
    if (r == 0) f |= 0x40u;
    if (r & sign) f |= 0x80u;
    if (of) f |= 0x800u;
    cpu.lf_op = LF_FIXED;
    cpu.lf_flags = f;
}

static void set_cf_of(uint32_t cf, uint32_t of) {
    uint32_t f = get_eflags() & ~0x801u;
    f |= cf & 1u;
    if (of) f |= 0x800u;
    set_eflags(f);
}

#define MASK(sz) ((sz) == 32 ? 0xffffffffu : ((1u << (sz)) - 1u))
#define MSB(v, sz) (((v) >> ((sz) - 1)) & 1u)

#define SHIFTS(sz)                                                                  \
uint32_t SHL##sz(uint32_t a, uint32_t n) {                                          \
    uint32_t r, cf;                                                                 \
    if (!n) return a;                                                               \
    r = n >= 32 ? 0 : (a << n) & MASK(sz);                                          \
    cf = n <= sz ? (uint32_t)(((uint64_t)a >> (sz - n)) & 1u) : 0;                  \
    set_shift_flags(r, sz, cf, MSB(r, sz) ^ cf);                                    \
    return r;                                                                       \
}                                                                                   \
uint32_t SHR##sz(uint32_t a, uint32_t n) {                                          \
    uint32_t r, cf;                                                                 \
    if (!n) return a;                                                               \
    r = n >= 32 ? 0 : (a >> n);                                                     \
    cf = n <= 32 ? (uint32_t)(((uint64_t)a >> (n - 1)) & 1u) : 0;                   \
    set_shift_flags(r, sz, cf, n == 1 ? MSB(a, sz) : 0);                            \
    return r;                                                                       \
}                                                                                   \
uint32_t SAR##sz(uint32_t a, uint32_t n) {                                          \
    int64_t s;                                                                      \
    uint32_t r, cf;                                                                 \
    if (!n) return a;                                                               \
    s = (int64_t)(a & MASK(sz));                                                    \
    if (MSB(a, sz)) s -= ((int64_t)1 << sz);                                        \
    r = (uint32_t)((s >> (n > sz ? sz : n)) & MASK(sz));                            \
    cf = (uint32_t)((s >> (n - 1 > sz ? sz : n - 1)) & 1);                          \
    set_shift_flags(r, sz, cf, 0);                                                  \
    return r;                                                                       \
}                                                                                   \
uint32_t ROL##sz(uint32_t a, uint32_t n) {                                          \
    uint32_t k = n % sz, r;                                                         \
    if (!n) return a;                                                               \
    r = k ? ((a << k) | (a >> (sz - k))) & MASK(sz) : a;                            \
    set_cf_of(r & 1u, MSB(r, sz) ^ (r & 1u));                                       \
    return r;                                                                       \
}                                                                                   \
uint32_t ROR##sz(uint32_t a, uint32_t n) {                                          \
    uint32_t k = n % sz, r;                                                         \
    if (!n) return a;                                                               \
    r = k ? ((a >> k) | (a << (sz - k))) & MASK(sz) : a;                            \
    set_cf_of(MSB(r, sz), MSB(r, sz) ^ MSB(r << 1, sz));                            \
    return r;                                                                       \
}                                                                                   \
uint32_t RCL##sz(uint32_t a, uint32_t n) {                                          \
    uint32_t k = n % (sz + 1), cf = (uint32_t)cCF(), i;                             \
    if (!k) return a;                                                               \
    for (i = 0; i < k; i++) {                                                       \
        uint32_t out = MSB(a, sz);                                                  \
        a = ((a << 1) | cf) & MASK(sz);                                             \
        cf = out;                                                                   \
    }                                                                               \
    set_cf_of(cf, MSB(a, sz) ^ cf);                                                 \
    return a;                                                                       \
}                                                                                   \
uint32_t RCR##sz(uint32_t a, uint32_t n) {                                          \
    uint32_t k = n % (sz + 1), cf = (uint32_t)cCF(), i, of;                         \
    if (!k) return a;                                                               \
    of = MSB(a, sz) ^ cf;                                                           \
    for (i = 0; i < k; i++) {                                                       \
        uint32_t out = a & 1u;                                                      \
        a = (a >> 1) | (cf << (sz - 1));                                            \
        cf = out;                                                                   \
    }                                                                               \
    set_cf_of(cf, of);                                                              \
    return a;                                                                       \
}

SHIFTS(8)
SHIFTS(16)
SHIFTS(32)

/* ------------------------------------------------------------------ divisions */
static void div_error(uint32_t at) {
    fprintf(stderr, "division par zéro (ou dépassement) à 0x%x\n", at);
    rt_fatal("division");
}

void DIV8(uint32_t v, uint32_t at) {
    uint32_t n = W(0);
    if (!(v & 0xffu) || n / (v & 0xffu) > 0xffu) div_error(at);
    BL_(0) = (uint8_t)(n / (v & 0xffu)); BH_(0) = (uint8_t)(n % (v & 0xffu));
}
void DIV16(uint32_t v, uint32_t at) {
    uint32_t n = ((uint32_t)W(2) << 16) | W(0), d = v & 0xffffu;
    if (!d || n / d > 0xffffu) div_error(at);
    W(0) = (uint16_t)(n / d); W(2) = (uint16_t)(n % d);
}
void DIV32(uint32_t v, uint32_t at) {
    uint64_t n = ((uint64_t)R(2) << 32) | R(0);
    if (!v || n / v > 0xffffffffu) div_error(at);
    R(0) = (uint32_t)(n / v); R(2) = (uint32_t)(n % v);
}
void IDIV8(uint32_t v, uint32_t at) {
    int32_t n = (int16_t)W(0), d = (int8_t)v, q;
    if (!d) div_error(at);
    q = n / d;
    if (q > 127 || q < -128) div_error(at);
    BL_(0) = (uint8_t)q; BH_(0) = (uint8_t)(n % d);
}
void IDIV16(uint32_t v, uint32_t at) {
    int32_t n = (int32_t)(((uint32_t)W(2) << 16) | W(0)), d = (int16_t)v, q;
    if (!d) div_error(at);
    q = n / d;
    if (q > 32767 || q < -32768) div_error(at);
    W(0) = (uint16_t)q; W(2) = (uint16_t)(n % d);
}
void IDIV32(uint32_t v, uint32_t at) {
    int64_t n = (int64_t)(((uint64_t)R(2) << 32) | R(0)), d = (int32_t)v, q;
    if (!d) div_error(at);
    q = n / d;
    if (q > 2147483647LL || q < -2147483648LL) div_error(at);
    R(0) = (uint32_t)q; R(2) = (uint32_t)(n % d);
}

/* ------------------------------------------------------------------ chaînes */
#define STEP(sz) (cpu.df ? (uint32_t)-(int32_t)((sz) / 8) : (uint32_t)((sz) / 8))
#define SRC (SB(S_DS) + R(6))
#define DST (SB(S_ES) + R(7))

#define STRINGS(sz)                                                                  \
void MOVS##sz(void) { WR##sz(DST, RD##sz(SRC)); R(6) += STEP(sz); R(7) += STEP(sz); } \
void REP_MOVS##sz(void) { while (R(1)) { MOVS##sz(); R(1)--; } }                    \
void STOS##sz(void) { WR##sz(DST, R(0)); R(7) += STEP(sz); }                        \
void REP_STOS##sz(void) { while (R(1)) { STOS##sz(); R(1)--; } }                    \
void LODS##sz(void) { uint32_t v = RD##sz(SRC); R(6) += STEP(sz);                   \
    if (sz == 8) BL_(0) = (uint8_t)v; else if (sz == 16) W(0) = (uint16_t)v; else R(0) = v; } \
void REP_LODS##sz(void) { while (R(1)) { LODS##sz(); R(1)--; } }                    \
void CMPS##sz(void) { uint32_t a = RD##sz(SRC), b = RD##sz(DST);                    \
    LF(LF_SUB, sz, a, b, (a - b) & MASK(sz), 0); R(6) += STEP(sz); R(7) += STEP(sz); } \
void SCAS##sz(void) { uint32_t a = R(0) & MASK(sz), b = RD##sz(DST);                \
    LF(LF_SUB, sz, a, b, (a - b) & MASK(sz), 0); R(7) += STEP(sz); }                \
void REPE_CMPS##sz(void) { while (R(1)) { CMPS##sz(); R(1)--; if (!cZF()) break; } } \
void REPNE_CMPS##sz(void) { while (R(1)) { CMPS##sz(); R(1)--; if (cZF()) break; } } \
void REPE_SCAS##sz(void) { while (R(1)) { SCAS##sz(); R(1)--; if (!cZF()) break; } } \
void REPNE_SCAS##sz(void) { while (R(1)) { SCAS##sz(); R(1)--; if (cZF()) break; } }

STRINGS(8)
STRINGS(16)
STRINGS(32)

/* ------------------------------------------------------------------ appels indirects */
static RecompFn find_fn(uint32_t addr) {
    unsigned lo = 0, hi = cur_fn_count;
    while (lo < hi) {
        unsigned mid = (lo + hi) / 2;
        if (cur_fn_table[mid].addr == addr) return cur_fn_table[mid].fn;
        if (cur_fn_table[mid].addr < addr) lo = mid + 1; else hi = mid;
    }
    return 0;
}

void rt_call(uint32_t addr) {
    RecompFn f = find_fn(addr);
    if (!f) {
        fprintf(stderr, "appel indirect vers 0x%x : pas de fonction connue\n", addr);
        rt_fatal("appel indirect");
    }
    f();
}

void TRAP(uint32_t addr) {
    fprintf(stderr, "instruction non traduite exécutée à 0x%x\n", addr);
    rt_fatal("instruction non traduite");
}

/* jmp far [m16:32] : en pratique un gestionnaire d'interruption qui chaîne vers l'ancien vecteur
 * (sauvé par int 21h/35h). Sans ancien gestionnaire (vecteur 0, celui du BIOS), on fait son travail :
 * rien, puis iretd. */
void JUMP_FAR(uint32_t ea) {
    uint32_t off = RD32(ea);
    void (*fn)(void) = off ? find_fn(off) : NULL;
    if (fn) { fn(); return; }
    R(4) += 12;                                  /* iretd : eip, cs, eflags */
}

void CALL_FAR(uint32_t ea, uint32_t ret) {
    uint32_t off = RD32(ea);
    void (*fn)(void) = off ? find_fn(off) : NULL;
    if (!fn) { TRAP(off); return; }
    PUSH32(SEL_CODE);
    PUSH32(ret);
    fn();
}
