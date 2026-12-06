/* Fonctions de TUCKER.EXE réécrites à la main (liste : overrides.txt).
 * C'est aussi le point d'accroche des mods : une fonction du jeu remplacée ici peut appeler
 * l'originale (ORIG(FN_xxx)) avant ou après son propre travail.
 * Adresses du jeu : uniquement par leurs noms (addr.h). */
#include "cpu.h"
#include "rt.h"
#include "addr.h"
#include "recomp_tucker.h"
#include "recomp_intro.h"
#include "sprites.h"
#include "menu.h"
#include "texts.h"
#include "report.h"
#include "saves.h"

/* int386x(eax = n° d'interruption, edx = REGS entrée, ebx = REGS sortie, ecx = SREGS) -> eax = sortie.eax
 * REGS : eax ebx ecx edx esi edi cflag (dwords) ; SREGS : es cs ss ds fs gs (mots).
 * L'original saute dans une table de stubs « int N ; ret » par push/ret (ADR_INT_STUBS). */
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

void FN_INT386X(void) { int386x_impl(); }        /* TUCKER.EXE */
void INTRO_FN_INT386X(void) { int386x_impl(); }  /* INTRO.EXE : même bibliothèque Watcom */

/* ------------------------------------------------------------------ son et minuteur
 * Le jeu passe par Miles AIL, qui charge un pilote .DIG 16 bits (SB16.DIG) : impossible à
 * recompiler. On remplace toutes les fonctions du module son du jeu qui appellent AIL ; elles jouent
 * par notre mixeur (audio.c). Les chargements de WAV en mémoire (FN_CHARGE_BRUITAGES, FN_CHARGE_MUSIQUES)
 * restent ceux du jeu : ils ne travaillent que si ADR_SOUND_ON = 1. */

#include <stdio.h>

void FN_SON_INIT(void) {               /* int son_init(void) -> 0 = succès */
    WR32(ADR_SOUND_ON, 1);             /* les fonctions de chargement des WAV ne travaillent que si le son est actif */
    WR32(ADR_SON_PILOTE, 1);           /* « pilote » AIL : seulement testé à zéro */
    WR32(ADR_SON_ZONE_COPIE, RD32(ADR_SON_ZONE)); /* comme l'original */
    R(0) = 0;
    R(4) += 4;
}

void FN_SON_FIN(void) {
    int i;
    for (i = 0; i < AUDIO_FX_CH; i++) audio_stop(AUDIO_FX, i);
    for (i = 0; i < AUDIO_MUS_CH; i++) audio_stop(AUDIO_MUSIC, i);
    audio_stop(AUDIO_SPEECH, 0);
    R(4) += 4;
}

static int fx_ch(uint32_t n) { return (int)(n % AUDIO_FX_CH); }
static int mus_ch(uint32_t n) { return (int)(n % AUDIO_MUS_CH); }

/* bruitage_joue(eax = décalage du WAV dans la zone, edx = canal, ebx = volume 0..127) */
void FN_BRUITAGE_JOUE(void) {
    uint32_t off = R(0), n = R(2);
    int vol = (int)R(3), type = (int)RD32(ADR_FX_BOUCLE + 4 * n);
    audio_play_mem(AUDIO_FX, fx_ch(n), RD32(ADR_SON_ZONE) + off, vol, type == 2 || type == 5 || type == 7,
                   n < 7 ? ADR_FX_EN_COURS + 4 * n : 0);
    R(4) += 4;
}

void FN_BRUITAGE_ARRETE(void) {        /* (eax = canal) */
    uint32_t n = R(0);
    audio_stop(AUDIO_FX, fx_ch(n));
    if (n < 6) WR32(ADR_FX_EN_COURS + 4 * n, 0);
    R(4) += 4;
}

void FN_BRUITAGE_VOLUME(void) {        /* (eax = canal, edx = volume) */
    int v = (int)R(2);
    audio_set_volume(AUDIO_FX, fx_ch(R(0)), v < 0 ? 0 : v);
    R(4) += 4;
}

/* musique_joue(eax = décalage du WAV, edx = canal, ebx = volume) */
void FN_MUSIQUE_JOUE(void) {
    uint32_t off = R(0), n = R(2);
    audio_play_mem(AUDIO_MUSIC, mus_ch(n), RD32(ADR_SON_ZONE) + off, (int)R(3), RD32(ADR_MUS_BOUCLE + 4 * n) == 2,
                   n < 2 ? ADR_MUS_EN_COURS + 4 * n : 0);
    R(4) += 4;
}

void FN_MUSIQUE_ARRETE(void) {         /* (eax = canal) */
    audio_stop(AUDIO_MUSIC, mus_ch(R(0)));
    R(4) += 4;
}

void FN_MUSIQUE_VOLUME(void) {         /* (eax = canal, edx = volume) */
    int v = (int)R(2);
    audio_set_volume(AUDIO_MUSIC, mus_ch(R(0)), v < 0 ? 0 : v);
    R(4) += 4;
}

/* voix_joue(eax = numéro, edx = volume) : X:\tucker\speech\samNNNN.wav, X = lettre du lecteur ADR_LECTEUR_CD */
void FN_VOIX_JOUE(void) {
    char name[64];
    uint32_t n = R(0) % 10000;
    snprintf(name, sizeof name, "%c:\\tucker\\speech\\sam%04u.wav", (char)(RD8(ADR_LECTEUR_CD) + 0x40), n);
    if (!audio_play_file(AUDIO_SPEECH, 0, name, (int)R(2), ADR_VOIX_EN_COURS)) WR32(ADR_VOIX_EN_COURS, 0);
    R(4) += 4;
}

void FN_VOIX_SUITE(void) {             /* l'original remplit le tampon de lecture en flux */
    audio_update();
    R(4) += 4;
}

void FN_VOIX_ARRETE(void) {
    audio_stop(AUDIO_SPEECH, 0);
    WR32(ADR_VOIX_EN_COURS, 0);
    R(4) += 4;
}

void FN_MINUTEUR_DEBUT(void) {         /* int minuteur_debut(void) -> poignée */
    rt_game_timer(ADR_MINUTEUR_RAPPEL, TUCKER_MINUTEUR_HZ);
    R(0) = 0;
    R(4) += 4;
}

void FN_MINUTEUR_FIN(void) {           /* minuteur_fin(poignée) */
    rt_game_timer(0, 0);
    R(4) += 4;
}

/* ------------------------------------------------------------------ INTRO.EXE : API AIL émulée (ail.c)
 * Canaux de l'intro : INTRO_ADR_CANAL_MUSIQUE, INTRO_ADR_CANAL_NARRATION, sinon bruitages. */
static int intro_group(uint32_t h) {
    if (h == RD32(INTRO_ADR_CANAL_MUSIQUE)) return AUDIO_MUSIC;
    if (h == RD32(INTRO_ADR_CANAL_NARRATION)) return AUDIO_SPEECH;
    return AUDIO_FX;
}

void INTRO_FN_AIL_STARTUP(void) { ail_group_hint = intro_group; ail_startup(); }
void INTRO_FN_AIL_SHUTDOWN(void) { ail_shutdown(); }
void INTRO_FN_AIL_SET_PREFERENCE(void) { ail_set_preference(); }
void INTRO_FN_AIL_INSTALL_DIG_INI(void) { ail_install_DIG_INI(); }
void INTRO_FN_AIL_ALLOCATE_SAMPLE_HANDLE(void) { ail_allocate_sample_handle(); }
void INTRO_FN_AIL_RELEASE_SAMPLE_HANDLE(void) { ail_release_sample_handle(); }
void INTRO_FN_AIL_INIT_SAMPLE(void) { ail_init_sample(); }
void INTRO_FN_AIL_SET_SAMPLE_FILE(void) { ail_set_sample_file(); }
void INTRO_FN_AIL_SET_SAMPLE_TYPE(void) { ail_set_sample_type(); }
void INTRO_FN_AIL_START_SAMPLE(void) { ail_start_sample(); }
void INTRO_FN_AIL_STOP_SAMPLE(void) { ail_stop_sample(); }
void INTRO_FN_AIL_SET_SAMPLE_PLAYBACK_RATE(void) { ail_set_sample_playback_rate(); }
void INTRO_FN_AIL_SET_SAMPLE_VOLUME(void) { ail_set_sample_volume(); }
void INTRO_FN_AIL_SET_SAMPLE_LOOP_COUNT(void) { ail_set_sample_loop_count(); }
void INTRO_FN_AIL_SAMPLE_STATUS(void) { ail_sample_status(); }
void INTRO_FN_AIL_MINIMUM_SAMPLE_BUFFER_SIZE(void) { ail_minimum_sample_buffer_size(); }
void INTRO_FN_AIL_SAMPLE_BUFFER_READY(void) { ail_sample_buffer_ready(); }
void INTRO_FN_AIL_LOAD_SAMPLE_BUFFER(void) { ail_load_sample_buffer(); }

/* ------------------------------------------------------------------ sprites HD (sprites.c) */
void ORIG(FN_SPR_DESSINE)(void);
void ORIG(FN_SPR_DESSINE_DERRIERE)(void);
void ORIG(FN_SPR_DESSINE_PROFONDEUR)(void);
void ORIG(FN_COPIE_ECRAN)(void);
void ORIG(FN_PLANCHE_DECOUPE)(void);
void ORIG(FN_BARRE_ICONE)(void);
/* les trois routines de dessin des .SPR : on note le sprite, puis l'original dessine */
void FN_SPR_DESSINE(void) { spr_blit(R(0), R(2), (int)R(3), (int)R(1), 0); ORIG(FN_SPR_DESSINE)(); }
void FN_SPR_DESSINE_DERRIERE(void) { spr_blit(R(0), R(2), (int)R(3), (int)R(1), 0); ORIG(FN_SPR_DESSINE_DERRIERE)(); }
/* celle-ci sait dessiner en miroir (Bud et les objets tournés vers la gauche) : drapeau global ADR_MIROIR */
void FN_SPR_DESSINE_PROFONDEUR(void) {
    spr_blit(R(0), R(2), (int)R(3), (int)R(1), RD32(SB(S_DS) + ADR_MIROIR) != 0);
    ORIG(FN_SPR_DESSINE_PROFONDEUR)();
}
/* découpe d'un rectangle de planche PCX (eax = source dans ADR_TAMPON_PLANCHE, edx = destination,
 * ebx = largeur, ecx = hauteur) en RLE ; renvoie la longueur : on note d'où vient ce sprite */
void FN_PLANCHE_DECOUPE(void) {
    uint32_t src = R(0), dest = R(2);
    int w = (int)R(3), h = (int)R(1);
    ORIG(FN_PLANCHE_DECOUPE)();
    spr_encode(src, dest, w, h, R(0));
}
/* icône d'inventaire dans le tampon de la barre (mêmes registres) : notée pour les sprites HD */
void FN_BARRE_ICONE(void) { spr_blit_bar(R(0), R(2), (int)R(3), (int)R(1)); ORIG(FN_BARRE_ICONE)(); }
/* copie vers l'écran : l'image est complète */
void FN_COPIE_ECRAN(void) { spr_present(R(0)); ORIG(FN_COPIE_ECRAN)(); }

/* ------------------------------------------------------------------ --charger N
 * Le jeu initialisé demande le lieu 1 ; juste avant d'y entrer, on charge la partie comme le panneau
 * Charger du jeu (FN_PARTIE_CHARGE), qui remplace le lieu demandé par celui de la partie. On évite ainsi
 * de passer par la chambre. NOFILES.DTA est mis à jour comme quand le jeu sauvegarde : dernière partie
 * utilisée (choisie par défaut dans le panneau) et nombre de parties. */
static int save_path(const char *name, char *path, size_t n) {
    return dos_map_path(name, path, n, 1);
}

static int save_valid(int slot, int *lieu) {
    char name[16], path[600];
    uint8_t buf[TUCKER_PARTIE_TAILLE + 1];
    size_t got;
    FILE *f;
    snprintf(name, sizeof name, "SAVEGM.%02d", slot);
    if (!save_path(name, path, sizeof path) || !(f = fopen(path, "rb"))) {
        fprintf(stderr, "--charger %d : %s introuvable, démarrage normal\n", slot, name);
        return 0;
    }
    got = fread(buf, 1, sizeof buf, f);
    fclose(f);
    *lieu = got == TUCKER_PARTIE_TAILLE ? (int)(buf[TUCKER_PARTIE_OFS_LIEU] | buf[TUCKER_PARTIE_OFS_LIEU + 1] << 8 |
                                               buf[TUCKER_PARTIE_OFS_LIEU + 2] << 16 | (uint32_t)buf[TUCKER_PARTIE_OFS_LIEU + 3] << 24) : 0;
    if (got != TUCKER_PARTIE_TAILLE || *lieu < 1 || *lieu > 98) {
        fprintf(stderr, "--charger %d : %s invalide, démarrage normal\n", slot, name);
        return 0;
    }
    return 1;
}

static void nofiles_update(int slot) {
    char path[600];
    uint8_t buf[TUCKER_NOFILES_TAILLE] = {0};
    FILE *f;
    if (!save_path("NOFILES.DTA", path, sizeof path)) return;
    if ((f = fopen(path, "rb")) != NULL) { if (fread(buf, 1, sizeof buf, f)) {} fclose(f); }
    if (buf[0] < slot) buf[0] = (uint8_t)slot;
    buf[4] = (uint8_t)slot;
    WR8(ADR_NB_PARTIES, buf[0]);
    WR8(ADR_DERNIERE_PARTIE, buf[4]);
    if ((f = fopen(path, "wb")) != NULL) { fwrite(buf, 1, sizeof buf, f); fclose(f); }
    else fprintf(stderr, "--charger : impossible d'écrire %s\n", path);
}

/* ------------------------------------------------------------------ sauvegarde automatique
 * À chaque changement de lieu, juste avant de quitter la pièce, la partie est écrite dans SAVEGM.99 (même format
 * que les sauvegardes du jeu, en passant par un fichier temporaire). Cet emplacement n'est pas compté dans
 * NOFILES.DTA : le panneau du jeu ne le montre pas, on le recharge par le menu F12 ou --charger 99. */
static int lieu_valide(uint32_t lieu) { return lieu >= 1 && lieu <= 98; }

static void autosave_write(void) {
    char name[16], path[600], tmp[620];
    uint8_t buf[TUCKER_PARTIE_TAILLE];
    FILE *f;
    snprintf(name, sizeof name, "SAVEGM.%02d", TUCKER_PARTIE_AUTO);
    if (!save_path(name, path, sizeof path)) return;
    snprintf(tmp, sizeof tmp, "%s.tmp", path);
    game_state_snapshot(buf);
    if (!(f = fopen(tmp, "wb"))) return;
    if (fwrite(buf, 1, sizeof buf, f) != sizeof buf) { fclose(f); remove(tmp); return; }
    if (fclose(f) != 0) { remove(tmp); return; }
    remove(path);                                          /* rename ne remplace pas un fichier sous Windows */
    if (rename(tmp, path) != 0) remove(tmp);
    saves_write_auto();                                    /* même partie, avec miniature, pour le menu F12 */
    if (rt_cfg.verbose) fprintf(stderr, "[auto] lieu %d sauvegardé\n", (int)RD32(ADR_LIEU));
}

int game_in_location(void) { return M && rt_cfg.in_game && lieu_valide(RD32(ADR_LIEU)); }

/* chargement en cours de partie : le jeu quitte le lieu courant comme par une sortie, et la partie est
 * chargée au passage (FN_CHANGE_LIEU) */
void game_request_load(int slot) {
    if (!game_in_location()) return;
    rt_cfg.load_slot = slot;
    WR32(ADR_LIEU_DEMANDE, RD32(ADR_LIEU));
}

/* ------------------------------------------------------------------ confort de jeu
 * Marche accélérée (game.walk_speed) : tant que Bud marche à la demande du joueur (pas pendant une scène),
 * le minuteur du jeu bat plus vite. Toute la logique avance donc au même rythme relatif ; la musique et les
 * voix, mixées en temps réel, ne changent pas. */
int game_speed_percent(void) {
    static const int pct[3] = {100, 150, 200};
    uint32_t etat;
    if (!rt_cfg.in_game || settings.walk_speed <= 0) return 100;
    etat = RD32(ADR_BUD_ETAT);
    if (etat < 1 || etat > 4 || RD32(ADR_BUD_SCRIPT)) return 100;
    return pct[settings.walk_speed > 2 ? 2 : settings.walk_speed];
}

/* Passer les dialogues (game.skip_speech) : dans le jeu d'origine, un clic pendant une réplique ne fait rien
 * (le jeu ne lit même pas la souris). Ici, à chaque image, un nouveau clic gauche pendant une réplique coupe
 * la voix, et la bulle disparaît au tick suivant. Le bouton reste caché au jeu jusqu'à ce qu'il soit relâché,
 * pour que ce clic ne lance pas d'action une fois la réplique finie. */
static int click_masked;

/* Sous-titres (game.subtitles) : les versions EN, ES, PL et DE démarrent texte caché, et F2 l'affiche. Sans
 * voix (version espagnole), aucune réplique n'est donc lisible avant F2. Le réglage choisit l'état de départ
 * (Auto : affiché si le jeu n'a pas de voix ou si le volume des voix est nul) et l'applique quand il change ;
 * F2 reste libre entre deux changements : une bulle annonce alors le nouvel état, dans la langue du jeu. */
#ifdef ADR_SOUSTITRES
static void subtitles_frame(void) {
    static int voices = -1, applied = -1, seen = -1;
    int want, now;
    char path[600];
    if (!rt_cfg.in_game) { applied = seen = -1; return; }
    if (voices < 0)
        voices = dos_map_path("TUCKER\\SPEECH\\SAM0000.WAV", path, sizeof path, 0) ||
                 dos_map_path("TUCKER\\SPEECH\\SAM0001.WAV", path, sizeof path, 0);
    want = settings.subtitles == 1 ? 1 : settings.subtitles == 2 ? 0
         : (!voices || settings.vol[VOL_VOIX] == 0 || settings.vol[VOL_GENERAL] == 0);
    if (want != applied) {
        applied = seen = want;
        WR32(ADR_SOUSTITRES, (uint32_t)want);
        WR32(ADR_TEXTE_DUREE, want ? TUCKER_TEXTE_DUREE : 1);
        if (rt_cfg.verbose) fprintf(stderr, "[sous-titres] %s (voix %s)\n", want ? "affichés" : "cachés", voices ? "présentes" : "absentes");
        return;
    }
    now = RD32(ADR_SOUSTITRES) != 0;                       /* F2 : le jeu a basculé de lui-même */
    if (now != seen) { seen = now; host_toast(TXT[now ? TXT_SUBS_ON : TXT_SUBS_OFF]); }
}
#endif

void game_frame(void) {
    static int prev;
    int x, y, b, pressed;
    host_mouse(&x, &y, &b);
    pressed = (b & 1) && !(prev & 1);
    prev = b;
    saves_frame();                                         /* image pour la miniature des parties (saves.c) */
#ifdef ADR_SOUSTITRES
    subtitles_frame();
#endif
    if (click_masked && !(b & 3)) click_masked = 0;
    if (!rt_cfg.in_game || !pressed || !settings.skip_speech || (int32_t)RD32(ADR_PAROLE_DUREE) <= 0) return;
    audio_stop(AUDIO_SPEECH, 0);
    WR32(ADR_VOIX_EN_COURS, 0);
    if ((int32_t)RD32(ADR_PAROLE_DUREE) > 1) WR32(ADR_PAROLE_DUREE, 1);
    click_masked = 1;
}

int game_mouse_buttons(int b) { return click_masked ? 0 : b; }

void ORIG(FN_CHANGE_LIEU)(void);
void FN_CHANGE_LIEU(void) {
    int slot = rt_cfg.load_slot, lieu;
    rt_cfg.load_slot = 0;
    if (!slot && settings.autosave && lieu_valide(RD32(ADR_LIEU))) autosave_write();
    if (slot && save_valid(slot, &lieu)) {
        uint32_t keep = R(0);
        if (rt_cfg.verbose) fprintf(stderr, "[charger] partie %d, lieu %d\n", slot, lieu);
        R(0) = (uint32_t)slot;
        PUSH32(0); FN_PARTIE_CHARGE();
        R(0) = keep;
        if (slot != TUCKER_PARTIE_AUTO && slot != TUCKER_PARTIE_RAPPORT && slot != TUCKER_PARTIE_MENU) nofiles_update(slot);
    }
    ORIG(FN_CHANGE_LIEU)();
}
