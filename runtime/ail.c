/* Émulation de l'API Miles AIL 3 (« Audio Interface Library ») au niveau de ses fonctions publiques.
 * Le vrai AIL charge un pilote .DIG 16 bits impossible à recompiler ; ici chaque canal (HSAMPLE)
 * devient une voix du mixeur (audio.c). Convention : cdecl, arguments sur la pile, résultat dans eax,
 * l'appelant dépile. Les fonctions ail_* lisent les arguments, rendent eax et font le « ret ».
 *
 * Programme qui l'utilise : INTRO.EXE (liste des adresses dans overrides_intro.txt). */
#include <stdio.h>
#include <string.h>
#include "cpu.h"
#include "rt.h"

#define ARG(n) RD32(R(4) + 4 + 4 * (n))
#define RET(v) do { R(0) = (uint32_t)(v); R(4) += 4; } while (0)

#define AIL_DRV 0x03ff0000u                  /* poignée du pilote numérique (jamais déréférencée) */
#define AIL_HBASE 0x03ff1000u                /* poignées de canaux : AIL_HBASE + 0x40 * i */
#define AIL_NCH (AUDIO_VOICES - AUDIO_AIL_FIRST)

static int used[AIL_NCH];
static int32_t prefs[64];
int (*ail_group_hint)(uint32_t hsample);

void ail_reset(void) {
    int i;
    for (i = 0; i < AIL_NCH; i++) if (used[i]) audio_v_free(AUDIO_AIL_FIRST + i);
    memset(used, 0, sizeof used);
    memset(prefs, 0, sizeof prefs);
    ail_group_hint = NULL;
}

/* poignée -> voix du mixeur, ou -1 */
static int voice_of(uint32_t h) {
    uint32_t i = (h - AIL_HBASE) / 0x40;
    if (h < AIL_HBASE || (h - AIL_HBASE) % 0x40 || i >= AIL_NCH || !used[i]) return -1;
    return AUDIO_AIL_FIRST + (int)i;
}

static int group_of(uint32_t h, int def) {
    int g = ail_group_hint ? ail_group_hint(h) : -1;
    return g >= 0 ? g : def;
}

static void trace(const char *what, uint32_t h, uint32_t a, uint32_t b) {
    if (rt_cfg.verbose) fprintf(stderr, "[ail] %s(%08x, %u, %u)\n", what, h, a, b);
}

/* ------------------------------------------------------------------ système */
void ail_startup(void) { RET(0); }
void ail_shutdown(void) { ail_reset(); RET(0); }

void ail_set_preference(void) {               /* S32 AIL_set_preference(U32 n, S32 valeur) -> ancienne */
    uint32_t n = ARG(0) & 63;
    int32_t old = prefs[n];
    prefs[n] = (int32_t)ARG(1);
    RET(old);
}

void ail_install_DIG_INI(void) { RET(AIL_DRV); }   /* HDIGDRIVER AIL_install_DIG_INI(void) */

void ail_minimum_sample_buffer_size(void) {   /* S32 (HDIGDRIVER, S32 débit, S32 format) */
    RET(0x2000);
}

/* ------------------------------------------------------------------ canaux */
void ail_allocate_sample_handle(void) {       /* HSAMPLE AIL_allocate_sample_handle(HDIGDRIVER) */
    int i;
    for (i = 0; i < AIL_NCH; i++)
        if (!used[i]) {
            used[i] = 1;
            audio_v_init(AUDIO_AIL_FIRST + i, AUDIO_FX);
            RET(AIL_HBASE + 0x40u * (uint32_t)i);
            return;
        }
    RET(0);
}

void ail_release_sample_handle(void) {
    uint32_t h = ARG(0);
    int v = voice_of(h);
    if (v >= 0) { audio_v_free(v); used[v - AUDIO_AIL_FIRST] = 0; }
    RET(0);
}

void ail_init_sample(void) {
    int v = voice_of(ARG(0));
    if (v >= 0) audio_v_init(v, AUDIO_FX);
    RET(0);
}

void ail_set_sample_file(void) {              /* S32 (HSAMPLE, void *image, S32 bloc) -> 1 si reconnu */
    uint32_t h = ARG(0), img = ARG(1), len;
    int v = voice_of(h), ok = 0;
    if (v >= 0 && RD32(img) == 0x46464952u) {                 /* "RIFF" */
        len = RD32(img + 4) + 8;
        if (len < (64u << 20)) ok = audio_v_load_wav(v, M + (img & MEM_MASK), len);
    }
    trace("set_sample_file", h, img, ok);
    RET(ok);
}

void ail_set_sample_type(void) {              /* (HSAMPLE, S32 format, U32 options) */
    int v = voice_of(ARG(0));
    uint32_t fmt = ARG(1), flags = ARG(2);
    if (v >= 0) audio_v_format(v, fmt & 1, (fmt & 2) != 0, flags & 1);
    trace("set_sample_type", ARG(0), fmt, flags);
    RET(0);
}

void ail_set_sample_playback_rate(void) {
    int v = voice_of(ARG(0));
    if (v >= 0 && ARG(1)) audio_v_rate(v, ARG(1));
    RET(0);
}

void ail_set_sample_volume(void) {
    int v = voice_of(ARG(0));
    if (v >= 0) audio_v_volume(v, (int)ARG(1));
    RET(0);
}

void ail_set_sample_loop_count(void) {
    int v = voice_of(ARG(0));
    if (v >= 0) audio_v_loops(v, (int)ARG(1));
    RET(0);
}

void ail_start_sample(void) {
    uint32_t h = ARG(0);
    int v = voice_of(h);
    if (v >= 0) { audio_v_group(v, group_of(h, AUDIO_FX)); audio_v_start(v); }
    trace("start_sample", h, 0, 0);
    RET(0);
}

void ail_stop_sample(void) {                  /* pause : l'état devient SMP_STOPPED */
    int v = voice_of(ARG(0));
    if (v >= 0) audio_v_pause(v, 1);
    RET(0);
}

void ail_resume_sample(void) {
    int v = voice_of(ARG(0));
    if (v >= 0) audio_v_pause(v, 0);
    RET(0);
}

void ail_end_sample(void) {
    int v = voice_of(ARG(0));
    if (v >= 0) audio_v_end(v);
    RET(0);
}

void ail_sample_status(void) {                /* SMP_FREE 1, SMP_DONE 2, SMP_PLAYING 4, SMP_STOPPED 8 */
    int v = voice_of(ARG(0));
    RET(v < 0 ? 1 : audio_v_status(v));
}

/* ------------------------------------------------------------------ double tampon (lecture en flux) */
void ail_sample_buffer_ready(void) {          /* S32 (HSAMPLE) -> 0 ou 1 = tampon à remplir, -1 sinon */
    int v = voice_of(ARG(0));
    RET(v < 0 ? -1 : audio_v_ready(v));
}

void ail_load_sample_buffer(void) {           /* (HSAMPLE, U32 n°, void *données, U32 taille) ; démarre la lecture */
    uint32_t h = ARG(0), n = ARG(1), p = ARG(2), len = ARG(3);
    int v = voice_of(h);
    if (v >= 0) {
        audio_v_group(v, group_of(h, AUDIO_SPEECH));
        audio_v_queue(v, (int)n, M + (p & MEM_MASK), len > (16u << 20) ? 0 : len);
    }
    if (rt_cfg.verbose) {
        static int shown;
        if (shown++ < 6) fprintf(stderr, "[ail] load_sample_buffer(%08x, %u, %08x, %u) %02x %02x %02x %02x %02x %02x %02x %02x\n",
                                 h, n, p, len, RD8(p), RD8(p + 1), RD8(p + 2), RD8(p + 3), RD8(p + 4), RD8(p + 5), RD8(p + 6), RD8(p + 7));
    }
    RET(0);
}
