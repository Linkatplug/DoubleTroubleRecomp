/* Point d'entrée : prépare la mémoire, puis enchaîne les programmes recompilés comme BUD.BAT :
 * INTRO.EXE (logo, cinématiques), puis TUCKER.EXE (le jeu).
 *   --sans-intro   lance directement le jeu
 *   --intro        ne joue que l'intro
 *   --charger N    démarre directement sur la partie sauvegardée SAVEGM.NN (implique --sans-intro)
 *   --cd D --hd D --root D --saves D   dossiers des fichiers du jeu
 *   -v             journal détaillé */
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "cpu.h"
#include "rt.h"
#include "report.h"
#include "recomp_tucker.h"
#include "recomp_intro.h"

typedef struct {
    const char *name;
    const char *host_path;      /* exécutable lu (en lecture seule) */
    const char *dos_name;       /* nom vu par le programme dans son environnement */
    const FnEntry *table;
    unsigned count;
    void (*entry)(void);
} Program;

static jmp_buf exit_jmp;
static int exit_code;
static int fatal_hit;                       /* arrêt sur erreur (rt_fatal) : code de sortie 99 */

void rt_fatal(const char *why) {
    fprintf(stderr, "arrêt : %s (esp=%08x ebp=%08x eax=%08x)\n", why, R(4), R(5), R(0));
    crash_fatal(why);                                      /* rapport de bug, si l'hôte l'a activé */
    exit_code = 99;
    fatal_hit = 1;
    longjmp(exit_jmp, 1);
}

void rt_exit(int code) {
    exit_code = code;
    longjmp(exit_jmp, 1);
}

int host_init(int argc, char **argv);
void host_shutdown(void);

static const char *arg(int argc, char **argv, const char *name, const char *def) {
    int i;
    for (i = 1; i + 1 < argc; i++) if (!strcmp(argv[i], name)) return argv[i + 1];
    return def;
}

static int flag(int argc, char **argv, const char *name) {
    int i;
    for (i = 1; i < argc; i++) if (!strcmp(argv[i], name)) return 1;
    return 0;
}

/* charge et exécute un programme jusqu'à sa sortie ; renvoie son code de sortie */
static int run_program(const Program *p) {
    uint32_t entry, stack;
    memset(M, 0, MEM_SIZE + 16);
    dos_reset();
    machine_reset();
    audio_reset();
    ail_reset();
    fpu_reset();
    if (!load_le_image(p->host_path, &entry, &stack)) {
        fprintf(stderr, "impossible de lire %s\n", p->host_path);
        return -1;
    }
    dos_init(p->dos_name);
    cur_fn_table = p->table;
    cur_fn_count = p->count;
    memset(&cpu, 0, sizeof cpu);
    set_seg(S_CS, SEL_CODE); set_seg(S_DS, SEL_DATA); set_seg(S_SS, SEL_DATA);
    set_seg(S_ES, SEL_PSP); set_seg(S_FS, 0); set_seg(S_GS, 0);
    R(4) = stack;
    set_eflags(0x202);
    PUSH32(0);
    exit_code = 0;
    if (rt_cfg.verbose) fprintf(stderr, "[main] lance %s\n", p->name);
    if (!setjmp(exit_jmp)) {
        p->entry();
        fprintf(stderr, "%s est revenu de son point d'entrée\n", p->name);
    }
    if (rt_cfg.verbose) fprintf(stderr, "[main] %s terminé (code %d)\n", p->name, exit_code);
    return exit_code;
}

static int game_main(int argc, char **argv) {
    static char intro_path[600];
    Program progs[2];
    int i, first, last, code = 0;
    rt_cfg.cd_dir = arg(argc, argv, "--cd", "../extracted/iso/TUCKER");
    rt_cfg.hd_dir = arg(argc, argv, "--hd", "../Install/C/TUCKER");
    rt_cfg.root_dir = arg(argc, argv, "--root", "../Install/C");
    rt_cfg.save_dir = arg(argc, argv, "--saves", "saves");
    rt_cfg.exe_path = arg(argc, argv, "--exe", "../extracted/iso/TUCKER/TUCKER.EXE");
    snprintf(intro_path, sizeof intro_path, "%s/INTRO.EXE", rt_cfg.cd_dir);
    rt_cfg.mute = !flag(argc, argv, "--son");
    rt_cfg.verbose = flag(argc, argv, "-v");
    {
        const char *charger = arg(argc, argv, "--charger", NULL);
        if (charger) {
            char *end;
            long n = strtol(charger, &end, 10);
            if (*end || n < 1 || n > 99) fprintf(stderr, "--charger %s : numéro de partie invalide (1 à 99)\n", charger);
            else rt_cfg.load_slot = (int)n;
        }
    }

    progs[0].name = "intro"; progs[0].host_path = intro_path; progs[0].dos_name = "E:\\TUCKER\\INTRO.EXE";
    progs[0].table = intro_fn_table; progs[0].count = intro_fn_count; progs[0].entry = INTRO_ENTRY;
    progs[1].name = "jeu"; progs[1].host_path = rt_cfg.exe_path; progs[1].dos_name = "C:\\TUCKER\\TUCKER.EXE";
    progs[1].table = tucker_fn_table; progs[1].count = tucker_fn_count; progs[1].entry = TUCKER_ENTRY;
    first = flag(argc, argv, "--sans-intro") || rt_cfg.load_slot ? 1 : 0;
    last = flag(argc, argv, "--intro") ? 0 : 1;

    M = (uint8_t *)calloc(MEM_SIZE + 16, 1);
    if (!M) { fprintf(stderr, "mémoire insuffisante\n"); return 1; }
    if (!host_init(argc, argv)) return 1;
    for (i = first; i <= last && !host_quit; i++) {
        rt_cfg.in_game = i == 1;
        code = run_program(&progs[i]);
        rt_cfg.in_game = 0;
        if (code < 0) break;
    }
    host_shutdown();
    fprintf(stderr, "fin (code %d)\n", code);
    /* le code DOS de fin (int 21h, 4Ch) est celui que le jeu laisse dans AL, sans signification (souvent 40) :
     * une fin normale rend 0, pour que le launcher et RecompLauncher n'y voient pas un plantage */
    return code < 0 ? 1 : fatal_hit ? 99 : 0;
}

/* Le C traduit empile un appel C par appel x86 : il lui faut une grande pile. Sous Windows, l'éditeur de liens
 * la réserve (/STACK:67108864 dans build.bat) ; ailleurs, le fil principal n'a que ulimit -s (8 Mo en général),
 * alors le jeu tourne dans un fil doté d'une pile de 64 Mo. */
#define GAME_STACK (64u << 20)
#ifdef _WIN32
int main(int argc, char **argv) { return game_main(argc, argv); }
#else
#include <pthread.h>
static int g_argc, g_code;
static char **g_argv;
static void *game_thread(void *unused) { (void)unused; g_code = game_main(g_argc, g_argv); return NULL; }
int main(int argc, char **argv) {
    pthread_attr_t at;
    pthread_t th;
    g_argc = argc; g_argv = argv;
    if (pthread_attr_init(&at) || pthread_attr_setstacksize(&at, GAME_STACK) || pthread_create(&th, &at, game_thread, NULL)) {
        fprintf(stderr, "pile de 64 Mo indisponible : le jeu tourne sur le fil principal\n");
        return game_main(argc, argv);
    }
    pthread_join(th, NULL);
    return g_code;
}
#endif
