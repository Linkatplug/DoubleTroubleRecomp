/* Fonctions de TUCKER.EXE réécrites à la main (liste : overrides.txt).
 * C'est aussi le point d'accroche des mods : une fonction du jeu remplacée ici peut appeler
 * l'originale (F_xxxxxxxx_orig) avant ou après son propre travail. */
#include "cpu.h"
#include "rt.h"
#include "recomp_tucker.h"
#include "recomp_intro.h"
#include "sprites.h"

/* int386x(eax = n° d'interruption, edx = REGS entrée, ebx = REGS sortie, ecx = SREGS) -> eax = sortie.eax
 * REGS : eax ebx ecx edx esi edi cflag (dwords) ; SREGS : es cs ss ds fs gs (mots).
 * L'original saute dans une table de stubs « int N ; ret » par push/ret (0x377CC). */
static void int386x_impl(void) {
    uint32_t n = R(0), in = R(2), out = R(3), sregs = R(1);
    uint32_t keep_ebx = R(3), keep_ecx = R(1), keep_edx = R(2), keep_esi = R(6), keep_edi = R(7), keep_ebp = R(5);
    uint16_t keep_es = SEGR(S_ES), keep_ds = SEGR(S_DS);
    R(0) = RD32(in); R(3) = RD32(in + 4); R(1) = RD32(in + 8); R(2) = RD32(in + 12);
    R(6) = RD32(in + 16); R(7) = RD32(in + 20);
    if (sregs) { set_seg(S_ES, RD16(sregs)); set_seg(S_DS, RD16(sregs + 6)); }
    set_eflags(get_eflags() & ~1u);
    rt_int(n & 0xff);
    WR32(out, R(0)); WR32(out + 4, R(3)); WR32(out + 8, R(1)); WR32(out + 12, R(2));
    WR32(out + 16, R(6)); WR32(out + 20, R(7)); WR32(out + 24, get_eflags() & 1u);
    if (sregs) { WR16(sregs, SEGR(S_ES)); WR16(sregs + 6, SEGR(S_DS)); }
    set_seg(S_ES, keep_es); set_seg(S_DS, keep_ds);
    R(0) = RD32(out);
    R(3) = keep_ebx; R(1) = keep_ecx; R(2) = keep_edx; R(6) = keep_esi; R(7) = keep_edi; R(5) = keep_ebp;
    R(4) += 4;                                   /* ret */
}

void F_0002eea5(void) { int386x_impl(); }      /* TUCKER.EXE */
void I_000222a4(void) { int386x_impl(); }      /* INTRO.EXE : même bibliothèque Watcom */

/* ------------------------------------------------------------------ son et minuteur
 * Le jeu passe par Miles AIL, qui charge un pilote .DIG 16 bits (SB16.DIG) : impossible à
 * recompiler. On remplace toutes les fonctions du module son du jeu (0x114d4-0x122f9) qui
 * appellent AIL ; elles jouent par notre mixeur (audio.c). Les chargements de WAV en mémoire
 * (0x11784 fx, 0x11ae8 musiques) restent ceux du jeu : ils ne travaillent que si [0x41f90] = 1. */
#define SOUND_ON 0x41f90u
#define SND_BASE 0x4661cu          /* début de la zone où le jeu charge ses WAV (fx, musiques) */
#define FX_LOOPS 0x46dd4u          /* type de son par canal : 2, 5, 7 = en boucle */
#define MUS_LOOPS 0x472a8u         /* 2 = musique en boucle */
#define FX_FLAGS 0x46644u          /* « en cours » des canaux de bruitage 0..6 */
#define MUS_FLAGS 0x4663cu         /* « en cours » des musiques 0..1 */
#define SPEECH_FLAG 0x46638u

#include <stdio.h>

void F_000114d4(void) {            /* int son_init(void) -> 0 = succès */
    WR32(SOUND_ON, 1);             /* les fonctions de chargement des WAV ne travaillent que si le son est actif */
    WR32(0x46674, 1);              /* « pilote » AIL : seulement testé à zéro */
    WR32(0x46618, RD32(SND_BASE)); /* comme l'original */
    R(0) = 0;
    R(4) += 4;
}

void F_00011598(void) {            /* son_fin */
    int i;
    for (i = 0; i < AUDIO_FX_CH; i++) audio_stop(AUDIO_FX, i);
    for (i = 0; i < AUDIO_MUS_CH; i++) audio_stop(AUDIO_MUSIC, i);
    audio_stop(AUDIO_SPEECH, 0);
    R(4) += 4;
}

static int fx_ch(uint32_t n) { return (int)(n % AUDIO_FX_CH); }
static int mus_ch(uint32_t n) { return (int)(n % AUDIO_MUS_CH); }

/* bruitage_joue(eax = décalage du WAV dans la zone, edx = canal, ebx = volume 0..127) */
void F_000118b0(void) {
    uint32_t off = R(0), n = R(2);
    int vol = (int)R(3), type = (int)RD32(FX_LOOPS + 4 * n);
    audio_play_mem(AUDIO_FX, fx_ch(n), RD32(SND_BASE) + off, vol, type == 2 || type == 5 || type == 7,
                   n < 7 ? FX_FLAGS + 4 * n : 0);
    R(4) += 4;
}

void F_00011614(void) {            /* bruitage_arrete(eax = canal) */
    uint32_t n = R(0);
    audio_stop(AUDIO_FX, fx_ch(n));
    if (n < 6) WR32(FX_FLAGS + 4 * n, 0);
    R(4) += 4;
}

void F_00011d78(void) {            /* bruitage_volume(eax = canal, edx = volume) */
    int v = (int)R(2);
    audio_set_volume(AUDIO_FX, fx_ch(R(0)), v < 0 ? 0 : v);
    R(4) += 4;
}

/* musique_joue(eax = décalage du WAV, edx = canal, ebx = volume) */
void F_00011c14(void) {
    uint32_t off = R(0), n = R(2);
    audio_play_mem(AUDIO_MUSIC, mus_ch(n), RD32(SND_BASE) + off, (int)R(3), RD32(MUS_LOOPS + 4 * n) == 2,
                   n < 2 ? MUS_FLAGS + 4 * n : 0);
    R(4) += 4;
}

void F_000115dc(void) {            /* musique_arrete(eax = canal) */
    audio_stop(AUDIO_MUSIC, mus_ch(R(0)));
    R(4) += 4;
}

void F_00011d2c(void) {            /* musique_volume(eax = canal, edx = volume) */
    int v = (int)R(2);
    audio_set_volume(AUDIO_MUSIC, mus_ch(R(0)), v < 0 ? 0 : v);
    R(4) += 4;
}

/* voix_joue(eax = numéro, edx = volume) : X:\tucker\speech\samNNNN.wav, X = [0x4671c] + 0x40 (lecteur CD) */
void F_00011f64(void) {
    char name[64];
    uint32_t n = R(0) % 10000;
    snprintf(name, sizeof name, "%c:\\tucker\\speech\\sam%04u.wav", (char)(RD8(0x4671c) + 0x40), n);
    if (!audio_play_file(AUDIO_SPEECH, 0, name, (int)R(2), SPEECH_FLAG)) WR32(SPEECH_FLAG, 0);
    R(4) += 4;
}

void F_00011eb4(void) {            /* voix_suite : l'original remplit le tampon de lecture en flux */
    audio_update();
    R(4) += 4;
}

void F_00011f24(void) {            /* voix_arrete */
    audio_stop(AUDIO_SPEECH, 0);
    WR32(SPEECH_FLAG, 0);
    R(4) += 4;
}

void F_00012274(void) {                        /* int minuteur_debut(void) -> poignée */
    rt_game_timer(0x12250, 46);
    R(0) = 0;
    R(4) += 4;
}

void F_000122c8(void) {                        /* minuteur_fin(poignée) */
    rt_game_timer(0, 0);
    R(4) += 4;
}

/* ------------------------------------------------------------------ INTRO.EXE : API AIL émulée (ail.c)
 * Canaux de l'intro : [0x35f80] musique, [0x35f70] flux audio\*.raw (narration), [0x35e14 + 4n] bruitages. */
static int intro_group(uint32_t h) {
    if (h == RD32(0x35f80)) return AUDIO_MUSIC;
    if (h == RD32(0x35f70)) return AUDIO_SPEECH;
    return AUDIO_FX;
}

void I_00014cf9(void) { ail_group_hint = intro_group; ail_startup(); }
void I_00014e75(void) { ail_shutdown(); }
void I_00014f08(void) { ail_set_preference(); }
void I_00016032(void) { ail_install_DIG_INI(); }
void I_0001626a(void) { ail_allocate_sample_handle(); }
void I_00016448(void) { ail_release_sample_handle(); }
void I_000164b5(void) { ail_init_sample(); }
void I_00016522(void) { ail_set_sample_file(); }
void I_000166aa(void) { ail_set_sample_type(); }
void I_0001672c(void) { ail_start_sample(); }
void I_00016799(void) { ail_stop_sample(); }
void I_000168e0(void) { ail_set_sample_playback_rate(); }
void I_00016956(void) { ail_set_sample_volume(); }
void I_00016a42(void) { ail_set_sample_loop_count(); }
void I_00016ab8(void) { ail_sample_status(); }
void I_00017036(void) { ail_minimum_sample_buffer_size(); }
void I_0001712f(void) { ail_sample_buffer_ready(); }
void I_00017214(void) { ail_load_sample_buffer(); }

/* ------------------------------------------------------------------ sprites HD (sprites.c) */
void F_00010f18_orig(void);
void F_00011038_orig(void);
void F_00011168_orig(void);
void F_00010d88_orig(void);
void F_00010df0_orig(void);
/* les trois routines de dessin des .SPR : on note le sprite, puis l'original dessine */
void F_00010f18(void) { spr_blit(R(0), R(2), (int)R(3), (int)R(1)); F_00010f18_orig(); }
void F_00011038(void) { spr_blit(R(0), R(2), (int)R(3), (int)R(1)); F_00011038_orig(); }
void F_00011168(void) { spr_blit(R(0), R(2), (int)R(3), (int)R(1)); F_00011168_orig(); }
/* découpe d'un rectangle de planche PCX (eax = source dans [0x46858], edx = destination, ebx = largeur,
 * ecx = hauteur) en RLE ; renvoie la longueur : on note d'où vient ce sprite */
void F_00010df0(void) {
    uint32_t src = R(0), dest = R(2);
    int w = (int)R(3), h = (int)R(1);
    F_00010df0_orig();
    spr_encode(src, dest, w, h, R(0));
}
/* copie vers l'écran : l'image est complète */
void F_00010d88(void) { spr_present(R(0)); F_00010d88_orig(); }
