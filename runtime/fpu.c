/* Coprocesseur x87 : le sous-ensemble utilisé par TUCKER.EXE (bibliothèque C Watcom). */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "cpu.h"
#include "rt.h"

static double st[8];
static int top;
static uint16_t fsw, fcw = 0x037f;

#define ST(i) st[(top + (i)) & 7]
static void push(double v) { top = (top - 1) & 7; st[top] = v; }
static double pop(void) { double v = st[top]; top = (top + 1) & 7; return v; }

static double rd_float(FpuOp o) {
    if (o.k >= 100 && o.k < 108) return ST(o.k - 100);
    if (o.k == 32) { uint32_t v = RD32(o.a); float f; memcpy(&f, &v, 4); return f; }
    if (o.k == 64) { uint64_t v = (uint64_t)RD32(o.a) | (uint64_t)RD32(o.a + 4) << 32; double d; memcpy(&d, &v, 8); return d; }
    if (o.k == 80) {
        uint64_t mant = (uint64_t)RD32(o.a) | (uint64_t)RD32(o.a + 4) << 32;
        uint16_t se = RD16(o.a + 8);
        int e = (se & 0x7fff) - 16383 - 63;
        double d = ldexp((double)mant, e);
        return (se & 0x8000) ? -d : d;
    }
    rt_fatal("FPU : opérande flottant inconnu");
    return 0;
}

static double rd_int(FpuOp o) {
    if (o.k == 16) return (double)(int16_t)RD16(o.a);
    if (o.k == 32) return (double)(int32_t)RD32(o.a);
    if (o.k == 64) return (double)(int64_t)((uint64_t)RD32(o.a) | (uint64_t)RD32(o.a + 4) << 32);
    rt_fatal("FPU : opérande entier inconnu");
    return 0;
}

static void wr_float(FpuOp o, double v) {
    if (o.k >= 100 && o.k < 108) { ST(o.k - 100) = v; return; }
    if (o.k == 32) { float f = (float)v; uint32_t u; memcpy(&u, &f, 4); WR32(o.a, u); return; }
    if (o.k == 64) { uint64_t u; memcpy(&u, &v, 8); WR32(o.a, (uint32_t)u); WR32(o.a + 4, (uint32_t)(u >> 32)); return; }
    rt_fatal("FPU : écriture flottante inconnue");
}

static double round_mode(double v) {
    switch ((fcw >> 10) & 3) {
    case 0: return nearbyint(v);
    case 1: return floor(v);
    case 2: return ceil(v);
    default: return trunc(v);
    }
}

static void wr_int(FpuOp o, double v) {
    v = round_mode(v);
    if (o.k == 16) { WR16(o.a, (uint16_t)(int16_t)v); return; }
    if (o.k == 32) { WR32(o.a, (uint32_t)(int32_t)v); return; }
    if (o.k == 64) { int64_t i = (int64_t)v; WR32(o.a, (uint32_t)i); WR32(o.a + 4, (uint32_t)((uint64_t)i >> 32)); return; }
    rt_fatal("FPU : écriture entière inconnue");
}

static void compare(double a, double b) {
    fsw &= ~0x4500u;
    if (isnan(a) || isnan(b)) fsw |= 0x4500u;
    else if (a < b) fsw |= 0x0100u;
    else if (a == b) fsw |= 0x4000u;
}

void FPU_FLD(FpuOp o) { push(rd_float(o)); }
void FPU_FILD(FpuOp o) { push(rd_int(o)); }
void FPU_FST(FpuOp o) { wr_float(o, ST(0)); }
void FPU_FSTP(FpuOp o) { wr_float(o, ST(0)); pop(); }
void FPU_FIST(FpuOp o) { wr_int(o, ST(0)); }
void FPU_FISTP(FpuOp o) { wr_int(o, ST(0)); pop(); }
void FPU_FLDZ(void) { push(0.0); }
void FPU_FLD1(void) { push(1.0); }
void FPU_FLDLG2(void) { push(0.30102999566398119521); }
void FPU_FADD(FpuOp o) { ST(0) += rd_float(o); }
void FPU_FSUB(FpuOp o) { ST(0) -= rd_float(o); }
void FPU_FSUBR(FpuOp o) { ST(0) = rd_float(o) - ST(0); }
void FPU_FMUL(FpuOp o) { ST(0) *= rd_float(o); }
void FPU_FDIV(FpuOp o) { ST(0) /= rd_float(o); }
void FPU_FDIVR(FpuOp o) { ST(0) = rd_float(o) / ST(0); }
void FPU_FIADD(FpuOp o) { ST(0) += rd_int(o); }
void FPU_FISUB(FpuOp o) { ST(0) -= rd_int(o); }
void FPU_FIMUL(FpuOp o) { ST(0) *= rd_int(o); }
void FPU_FIDIV(FpuOp o) { ST(0) /= rd_int(o); }
void FPU_FDIVP(FpuOp o) { int i = o.k - 100; ST(i) = ST(i) / ST(0); pop(); }
void FPU_FMULP(FpuOp o) { int i = o.k - 100; ST(i) = ST(i) * ST(0); pop(); }
void FPU_FADDP(FpuOp o) { int i = o.k - 100; ST(i) = ST(i) + ST(0); pop(); }
void FPU_FSUBP(FpuOp o) { int i = o.k - 100; ST(i) = ST(i) - ST(0); pop(); }
void FPU_FADD2(FpuOp a, FpuOp b) { ST(a.k - 100) = ST(a.k - 100) + ST(b.k - 100); }
void FPU_FSUB2(FpuOp a, FpuOp b) { ST(a.k - 100) = ST(a.k - 100) - ST(b.k - 100); }
void FPU_FSUBR2(FpuOp a, FpuOp b) { ST(a.k - 100) = ST(b.k - 100) - ST(a.k - 100); }
void FPU_FMUL2(FpuOp a, FpuOp b) { ST(a.k - 100) = ST(a.k - 100) * ST(b.k - 100); }
void FPU_FDIV2(FpuOp a, FpuOp b) { ST(a.k - 100) = ST(a.k - 100) / ST(b.k - 100); }
void FPU_FDIVR2(FpuOp a, FpuOp b) { ST(a.k - 100) = ST(b.k - 100) / ST(a.k - 100); }
void FPU_FSUBRP(FpuOp o) { int i = o.k - 100; ST(i) = ST(0) - ST(i); pop(); }
void FPU_FDIVRP(FpuOp o) { int i = o.k - 100; ST(i) = ST(0) / ST(i); pop(); }
void FPU_FCOM(FpuOp o) { compare(ST(0), rd_float(o)); }
void FPU_FCOMP(FpuOp o) { compare(ST(0), rd_float(o)); pop(); }
void FPU_FCOMPP(void) { compare(ST(0), ST(1)); pop(); pop(); }
void FPU_FCHS(void) { ST(0) = -ST(0); }
void FPU_FABS(void) { ST(0) = fabs(ST(0)); }
void FPU_FRNDINT(void) { ST(0) = round_mode(ST(0)); }
void FPU_FYL2X(void) { double x = pop(); ST(0) = ST(0) * log2(x); }
void FPU_FXCH(FpuOp a, FpuOp b) { double t = ST(a.k - 100); ST(a.k - 100) = ST(b.k - 100); ST(b.k - 100) = t; }
void FPU_FNSTSW(FpuOp o) {
    uint16_t v = (uint16_t)((fsw & ~0x3800u) | ((top & 7) << 11));
    if (o.k == 200) W(0) = v; else WR16(o.a, v);
}
void FPU_FNSTCW(FpuOp o) { WR16(o.a, fcw); }
void FPU_FLDCW(FpuOp o) { fcw = RD16(o.a); }
void FPU_FNINIT(void) { top = 0; fsw = 0; fcw = 0x037f; }
void fpu_reset(void) { FPU_FNINIT(); }
void FPU_FNSAVE(FpuOp o) { WR16(o.a, fcw); WR16(o.a + 4, fsw); FPU_FNINIT(); }
void FPU_FRSTOR(FpuOp o) { fcw = RD16(o.a); fsw = RD16(o.a + 4); }
