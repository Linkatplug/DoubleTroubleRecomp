/* Runtime : ce qui remplace DOS, DOS/4GW, le BIOS et le matériel du PC de 1996. */
#pragma once
#include <stddef.h>
#include <stdint.h>

/* ------------------------------------------------------------------ disposition mémoire */
#define PSP_BASE   0x00008000u     /* PSP DOS (256 octets) */
#define ENV_BASE   0x00008200u     /* environnement + nom du programme */
#define LOWMEM_BASE 0x00009000u    /* tampons « mémoire conventionnelle » (DPMI 0x100) */
#define LOWMEM_END 0x0009f000u
#define VGA_BASE   0x000a0000u
#define HEAP_BASE  0x00100000u     /* tas DPMI / DOS au-delà de 1 Mo */

/* sélecteurs (valeurs arbitraires, comme DOS/4GW en donnerait) */
#define SEL_CODE 0x0170u
#define SEL_DATA 0x0178u
#define SEL_PSP  0x0024u
#define SEL_ENV  0x002cu

void rt_fatal(const char *why);
void rt_exit(int code);
uint32_t sel_base(uint16_t sel);
uint16_t sel_alloc(uint32_t base, uint32_t limit);

/* chemins : données du jeu en lecture seule, sauvegardes à part */
typedef struct {
    const char *cd_dir;     /* contenu du CD : ...\extracted\iso\TUCKER */
    const char *hd_dir;     /* jeu installé : ...\Install\C\TUCKER (peut être NULL) */
    const char *root_dir;   /* racine de C: (G.IN) : ...\Install\C (peut être NULL) */
    const char *save_dir;   /* savegm.NN, nofiles.dta */
    const char *exe_path;   /* TUCKER.EXE */
    int mute;               /* G.IN virtuel sans pilote */
    int verbose;
    int load_slot;          /* --charger N : partie à charger au démarrage (0 = aucune) */
    int in_game;            /* 1 pendant TUCKER.EXE (0 pendant l'intro) : adresses de addr_fr.h valides */
} RtConfig;
extern RtConfig rt_cfg;
/* sauvegarde automatique (overrides.c) */
int game_in_location(void);                /* 1 si une partie est en cours dans un lieu */
void game_request_load(int slot);          /* charge SAVEGM.NN au prochain tour du jeu */
int game_speed_percent(void);              /* vitesse du minuteur du jeu, en % (marche de Bud accélérée) */
int game_mouse_buttons(int b);             /* boutons de la souris vus par le jeu (clic qui passe une réplique) */
void game_frame(void);                     /* à chaque image, après les événements : clic qui passe une réplique */

int load_le_image(const char *path, uint32_t *entry, uint32_t *stack);

/* DOS */
void dos_int21(void);
void dos_init(const char *exe_dos);   /* nom DOS du programme, écrit dans l'environnement */
void dos_reset(void);
void machine_reset(void);
void audio_reset(void);
void fpu_reset(void);

/* DPMI / interruptions */
void dpmi_int31(void);
extern uint32_t pm_vec_off[256];
extern uint16_t pm_vec_sel[256];
void rt_raise_irq(int irq);
void rt_game_timer(uint32_t callback, uint32_t hz);   /* 0 = arrêt */
void rt_callback(uint32_t addr);                      /* appel « en interruption » : état CPU préservé */

/* BIOS */
void bios_int10(void);
void bios_int16(void);
void mouse_int33(void);

/* matériel */
extern uint8_t vga_dac[768];       /* 6 bits par composante */
extern int vga_mode;
extern uint32_t pit_reload;        /* compteur 0 du PIT (0 = 65536) */
uint32_t ports_in(uint32_t port, int size);
void ports_out(uint32_t port, uint32_t v, int size);

/* hôte (fenêtre, entrées, temps) : host_*.c */
uint64_t host_time_us(void);
void host_frame(void);             /* appelé ~70 fois par seconde de temps du jeu */
void host_pump(void);
void host_sleep_us(uint64_t us);     /* dort au moins us microsecondes (attente du prochain évènement) */
void host_audio_lock(void);
void host_audio_unlock(void);

/* mixeur (audio.c) */
#define AUDIO_RATE 44100
enum { AUDIO_FX, AUDIO_MUSIC, AUDIO_SPEECH, AUDIO_GROUPS };
#define AUDIO_FX_CH 32
#define AUDIO_MUS_CH 4
#define AUDIO_VOICES 64
#define AUDIO_AIL_FIRST 40       /* voix 40..63 : canaux AIL émulés */
void audio_v_init(int v, int group);
int audio_v_load_wav(int v, const uint8_t *wav, uint32_t len);
void audio_v_format(int v, int bits16, int stereo, int sign8);
void audio_v_rate(int v, uint32_t rate);
void audio_v_volume(int v, int vol);
void audio_v_loops(int v, int loops);     /* 0 = infini */
void audio_v_group(int v, int group);
void audio_v_start(int v);
void audio_v_pause(int v, int paused);
void audio_v_end(int v);
void audio_v_free(int v);
int audio_v_status(int v);                /* 2 fini, 4 en cours, 8 en pause */
int audio_v_ready(int v);                 /* double tampon : indice à remplir ou -1 */
void audio_v_queue(int v, int slot, const uint8_t *data, uint32_t len);   /* len 0 = fin du flux */
/* émulation de l'API Miles AIL (ail.c) */
void ail_reset(void);
void ail_startup(void);
void ail_shutdown(void);
void ail_set_preference(void);
void ail_install_DIG_INI(void);
void ail_minimum_sample_buffer_size(void);
void ail_allocate_sample_handle(void);
void ail_release_sample_handle(void);
void ail_init_sample(void);
void ail_set_sample_file(void);
void ail_set_sample_type(void);
void ail_set_sample_playback_rate(void);
void ail_set_sample_volume(void);
void ail_set_sample_loop_count(void);
void ail_start_sample(void);
void ail_stop_sample(void);
void ail_resume_sample(void);
void ail_end_sample(void);
void ail_sample_status(void);
void ail_sample_buffer_ready(void);
void ail_load_sample_buffer(void);
extern int (*ail_group_hint)(uint32_t hsample);   /* groupe de volume d'un canal, propre au programme */
extern int audio_volume[AUDIO_GROUPS];   /* % par groupe */
extern int audio_master;                 /* % général */
extern int audio_hold;                   /* 1 = pause (menu) sauf sons en boucle */
void audio_mix(int16_t *out, int frames);            /* stéréo entrelacé, AUDIO_RATE */
void audio_update(void);                             /* fil principal, à chaque image */
void audio_play_mem(int group, int ch, uint32_t addr, int vol, int loop, uint32_t flag);
int audio_play_file(int group, int ch, const char *dos_name, int vol, uint32_t flag);
void audio_stop(int group, int ch);
void audio_set_volume(int group, int ch, int vol);
int audio_playing(int group, int ch);
int dos_map_path(const char *dos, char *out, size_t n, int for_write);              /* le jeu tourne à vide : rendre la main au système (~1 ms) */
int path_nocase(char *path);                 /* fichier existant ? casse des noms corrigée sur place hors de Windows */
int host_key_pop(uint8_t *scancode);
int host_key_peek(uint8_t *scancode);   /* scancodes PC jeu 1, relâchement = | 0x80 */
void host_mouse(int *x, int *y, int *buttons);
void host_toast(const char *msg);           /* bulle discrète en bas à droite, 1,5 s puis fondu (texts.h) */
extern int host_quit;

/* clavier */
extern uint8_t kbd_port60;
