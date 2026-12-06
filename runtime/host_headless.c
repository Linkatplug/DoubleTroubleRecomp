/* Hôte sans fenêtre, pour les essais : temps virtuel déterministe, images écrites en BMP.
 *   --images N   arrêt après N images (70 par seconde de jeu), défaut 700
 *   --tous K     écrit une image sur K, défaut 70
 *   --dossier D  dossier des images, défaut frames
 *   --wav F      enregistre le son mixé dans F (WAV 44,1 kHz stéréo)
 *   --clic I,X,Y clic gauche à l'image I en (X, Y) (coordonnées 320×200), répétable
 *   --memoire F  écrit la mémoire du jeu (16 premiers Mo) dans F à la dernière image (recherche de variables)
 *   --rapport D  écrit un rapport de bug dans le dossier D à la dernière image (essai de report.c)
 *   --auto       active la sauvegarde automatique (SAVEGM.99 à chaque changement de lieu)
 *   --set k=v    réglage de settings.ini pour l'essai (par défaut, l'hôte sans fenêtre a tout à 0)
 *   --suivre A,B,...  affiche les dwords aux adresses A, B… (hexadécimal) à chaque changement, avec l'image
 *   --charger-a I,N  demande à l'image I le chargement de SAVEGM.NN, comme le menu F12 en cours de partie
 *   --menu-bmp P dessine les pages du menu (réglages, « Signaler un bug », rapport écrit) sur la dernière image,
 *                dans P_1.bmp, P_2.bmp, P_3.bmp (960×720), puis les onglets Jeu et Son dans P_4.bmp et P_5.bmp ;
 *                avec --rapport, la page 3 écrit vraiment le rapport ; la page des parties sauvegardées dans P_6.bmp
 *   --parties D  dossier des parties du menu F12 (saves.c), défaut parties_essai : jamais celui du joueur
 *   --sauver I   sauvegarde une nouvelle partie à l'image I, comme « Sauvegarder la partie » (répétable)
 *   --charger-partie I,K  charge à l'image I la K-ième partie de la liste du menu (0 : la première)
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "cpu.h"
#include "rt.h"
#include "menu.h"
#include "report.h"
#include "saves.h"
#include "addr.h"

int host_quit;
static uint64_t vtime;
static unsigned frame, max_frames = 700, every = 70;
static const char *outdir = "frames";
static int mx = 160, my = 100, mb;
static struct { unsigned at; int x, y; } clicks[64];
static struct { unsigned at; unsigned sc; } keys[16];
static int nkeys;
static uint8_t keyq[8];
static int keyq_n;
static int nclicks;
static FILE *wav_out;
static uint32_t wav_bytes;
static const char *mem_out, *report_dir, *menu_prefix;
static unsigned load_at;
static uint32_t watch_addr[8], watch_val[8];
static int nwatch;
static int load_slot_at;
static unsigned save_at[8], load_file_at;
static int nsave, load_file_k;

int host_init(int argc, char **argv) {
    int i;
    for (i = 1; i < argc; i++) if (!strcmp(argv[i], "--auto")) settings.autosave = 1;
    saves_set_root("parties_essai");
    for (i = 1; i + 1 < argc; i++) {
        if (!strcmp(argv[i], "--images")) max_frames = (unsigned)atoi(argv[i + 1]);
        else if (!strcmp(argv[i], "--tous")) every = (unsigned)atoi(argv[i + 1]);
        else if (!strcmp(argv[i], "--dossier")) outdir = argv[i + 1];
        else if (!strcmp(argv[i], "--memoire")) mem_out = argv[i + 1];
        else if (!strcmp(argv[i], "--rapport")) report_dir = argv[i + 1];
        else if (!strcmp(argv[i], "--set")) {
            char k[64];
            const char *eq = strchr(argv[i + 1], '=');
            if (eq && eq - argv[i + 1] < (int)sizeof k) {
                memcpy(k, argv[i + 1], (size_t)(eq - argv[i + 1])); k[eq - argv[i + 1]] = 0;
                if (!settings_override(k, eq + 1)) fprintf(stderr, "--set %s : réglage inconnu\n", argv[i + 1]);
            }
        }
        else if (!strcmp(argv[i], "--menu-bmp")) menu_prefix = argv[i + 1];
        else if (!strcmp(argv[i], "--parties")) saves_set_root(argv[i + 1]);
        else if (!strcmp(argv[i], "--sauver") && nsave < 8) save_at[nsave++] = (unsigned)atoi(argv[i + 1]);
        else if (!strcmp(argv[i], "--charger-partie")) sscanf(argv[i + 1], "%u,%d", &load_file_at, &load_file_k);
        else if (!strcmp(argv[i], "--charger-a")) sscanf(argv[i + 1], "%u,%d", &load_at, &load_slot_at);
        else if (!strcmp(argv[i], "--suivre")) {
            const char *p = argv[i + 1];
            while (*p && nwatch < 8) {
                watch_addr[nwatch] = (uint32_t)strtoul(p, (char **)&p, 16);
                watch_val[nwatch++] = 0xdeadbeefu;
                if (*p == ',') p++; else break;
            }
        }
        else if (!strcmp(argv[i], "--wav")) {
            static const uint8_t hdr[44] = {0};
            wav_out = fopen(argv[i + 1], "wb");
            if (wav_out) fwrite(hdr, 1, 44, wav_out);
        }
        else if (!strcmp(argv[i], "--touche") && nkeys < 16) {   /* --touche IMAGE,CODE (code clavier PC, ex. 0x3c pour F2) */
            sscanf(argv[i + 1], "%u,%i", &keys[nkeys].at, (int *)&keys[nkeys].sc);
            nkeys++;
        }
        else if (!strcmp(argv[i], "--clic") && nclicks < 64) {
            sscanf(argv[i + 1], "%u,%d,%d", &clicks[nclicks].at, &clicks[nclicks].x, &clicks[nclicks].y);
            nclicks++;
        }
    }
    return 1;
}

static void put32(uint8_t *p, uint32_t v) { p[0] = (uint8_t)v; p[1] = (uint8_t)(v >> 8); p[2] = (uint8_t)(v >> 16); p[3] = (uint8_t)(v >> 24); }

void host_shutdown(void) {
    uint8_t h[44];
    if (!wav_out) return;
    memcpy(h, "RIFF", 4); put32(h + 4, 36 + wav_bytes); memcpy(h + 8, "WAVEfmt ", 8);
    put32(h + 16, 16); h[20] = 1; h[21] = 0; h[22] = 2; h[23] = 0;
    put32(h + 24, AUDIO_RATE); put32(h + 28, AUDIO_RATE * 4); h[32] = 4; h[33] = 0; h[34] = 16; h[35] = 0;
    memcpy(h + 36, "data", 4); put32(h + 40, wav_bytes);
    fseek(wav_out, 0, SEEK_SET); fwrite(h, 1, 44, wav_out); fclose(wav_out);
}

uint64_t host_time_us(void) {
    vtime += 20;                       /* chaque appel avance le temps virtuel */
    return vtime;
}

static void write_bmp(const char *path) {
    FILE *f = fopen(path, "wb");
    uint8_t hdr[54 + 1024];
    int y, i;
    if (!f) return;
    memset(hdr, 0, sizeof hdr);
    hdr[0] = 'B'; hdr[1] = 'M';
    *(uint32_t *)(hdr + 2) = 54 + 1024 + 64000;
    *(uint32_t *)(hdr + 10) = 54 + 1024;
    *(uint32_t *)(hdr + 14) = 40;
    *(int32_t *)(hdr + 18) = 320; *(int32_t *)(hdr + 22) = 200;
    *(uint16_t *)(hdr + 26) = 1; *(uint16_t *)(hdr + 28) = 8;
    *(uint32_t *)(hdr + 34) = 64000; *(uint32_t *)(hdr + 46) = 256;
    for (i = 0; i < 256; i++) {
        hdr[54 + i * 4 + 0] = (uint8_t)(vga_dac[i * 3 + 2] * 255 / 63);
        hdr[54 + i * 4 + 1] = (uint8_t)(vga_dac[i * 3 + 1] * 255 / 63);
        hdr[54 + i * 4 + 2] = (uint8_t)(vga_dac[i * 3 + 0] * 255 / 63);
    }
    fwrite(hdr, 1, sizeof hdr, f);
    for (y = 199; y >= 0; y--) fwrite(M + VGA_BASE + (uint32_t)y * 320, 1, 320, f);
    fclose(f);
}

/* page du menu par-dessus l'image du jeu (étirée en 4:3, voile comme dans le jeu), en BMP 24 bits */
static void write_menu_bmp(const char *prefix, int n) {
    static uint32_t px[MENU_W * MENU_H];
    static uint8_t row[MENU_W * 3];
    uint8_t hdr[54];
    char path[512];
    int x, y, c;
    FILE *f;
    menu_draw(px);
    snprintf(path, sizeof path, "%s_%d.bmp", prefix, n);
    f = fopen(path, "wb");
    if (!f) return;
    memset(hdr, 0, sizeof hdr);
    hdr[0] = 'B'; hdr[1] = 'M';
    put32(hdr + 2, 54 + MENU_W * MENU_H * 3); put32(hdr + 10, 54); put32(hdr + 14, 40);
    put32(hdr + 18, MENU_W); put32(hdr + 22, MENU_H); hdr[26] = 1; hdr[28] = 24;
    put32(hdr + 34, MENU_W * MENU_H * 3);
    fwrite(hdr, 1, sizeof hdr, f);
    for (y = MENU_H - 1; y >= 0; y--) {
        for (x = 0; x < MENU_W; x++) {
            uint8_t g = M[VGA_BASE + (uint32_t)(y * 200 / MENU_H) * 320 + (uint32_t)(x * 320 / MENU_W)];
            uint32_t m = px[y * MENU_W + x], a = m >> 24;
            for (c = 0; c < 3; c++) {                          /* c : 0 bleu, 1 vert, 2 rouge */
                uint32_t game = (uint32_t)(vga_dac[g * 3 + 2 - c] & 63) * 255 / 63 * 45 / 100;   /* voile 0,55 */
                uint32_t menu = m >> (8 * c) & 255;
                row[x * 3 + c] = (uint8_t)((menu * a + game * (255 - a)) / 255);
            }
        }
        fwrite(row, 1, sizeof row, f);
    }
    fclose(f);
}

/* --menu-bmp : parcours des pages au clavier, comme un joueur */
static void menu_pages(void) {
    int r;
    menu_open(1920, 1080, 1920, 1040);
    write_menu_bmp(menu_prefix, 1);                      /* onglet Affichage */
    menu_key(MK_NEXT_TAB); write_menu_bmp(menu_prefix, 4);  /* Jeu */
    menu_key(MK_NEXT_TAB); write_menu_bmp(menu_prefix, 5);  /* Son */
    menu_key(MK_NEXT_TAB);                                 /* retour à Affichage, sur son premier élément */
    menu_key(MK_UP); menu_key(MK_UP); menu_key(MK_RIGHT);  /* onglets, boutons, « Signaler un bug » */
    menu_key(MK_OK);
    menu_key(MK_DOWN); menu_key(MK_OK);                    /* type « Graphismes HD », puis le commentaire */
    menu_text("Le singe disparait par moments");
    write_menu_bmp(menu_prefix, 2);
    menu_key(MK_DOWN); menu_key(MK_DOWN);                  /* rangée des boutons, « Écrire le rapport » */
    r = menu_key(MK_OK);
    if (r & MENU_REPORT)
        menu_report_done(report_dir ? report_write(menu_report_type(), menu_report_comment(), NULL, 0, 0, NULL) : NULL);
    write_menu_bmp(menu_prefix, 3);
    menu_key(MK_BACK); menu_key(MK_BACK);                 /* retour aux réglages */
    menu_key(MK_NEXT_TAB);                                 /* onglet Jeu, sur la rangée des boutons */
    menu_key(MK_UP); menu_key(MK_OK);                      /* « Parties sauvegardées » : Ouvrir */
    menu_key(MK_RIGHT);
    write_menu_bmp(menu_prefix, 6);
}

void host_frame(void) {
    int i;
    static int16_t snd[2 * (AUDIO_RATE / 70 + 1)];
    frame++;
    audio_mix(snd, AUDIO_RATE / 70);   /* fait avancer les sons au rythme du jeu */
    if (wav_out) { fwrite(snd, 4, AUDIO_RATE / 70, wav_out); wav_bytes += 4 * (AUDIO_RATE / 70); }
    mb = 0;
    for (i = 0; i < nkeys; i++)
        if ((frame == keys[i].at || frame == keys[i].at + 5) && keyq_n < (int)sizeof keyq)   /* appui, relâchement 5 images plus tard */
            keyq[keyq_n++] = (uint8_t)(frame == keys[i].at ? keys[i].sc : keys[i].sc | 0x80);
    for (i = 0; i < nclicks; i++) {
        if (frame >= clicks[i].at && frame <= clicks[i].at + 8) { mx = clicks[i].x; my = clicks[i].y; }
        if (frame > clicks[i].at && frame <= clicks[i].at + 8) mb = 1;   /* bouton tenu 8 images */
    }
    if (every && frame % every == 0) {
        char p[512];
        snprintf(p, sizeof p, "%s/img_%05u.bmp", outdir, frame);
        write_bmp(p);
    }
    for (i = 0; i < nwatch; i++) {
        uint32_t v = RD32(watch_addr[i]);
        if (v != watch_val[i]) {
            fprintf(stderr, "[suivre] image %5u  %05x = %d\n", frame, watch_addr[i], (int)v);
            watch_val[i] = v;
        }
    }
    if (load_at && frame == load_at) {
        fprintf(stderr, "[essai] image %u, lieu %d : chargement de la partie %d demandé\n", frame, (int)RD32(ADR_LIEU), load_slot_at);
        game_request_load(load_slot_at);
    }
    for (i = 0; i < nsave; i++)
        if (frame == save_at[i]) {
            SaveInfo si;
            char why[64];
            if (saves_write(&si)) fprintf(stderr, "[essai] image %u : %s écrite (lieu %d)\n", frame, si.file, si.lieu);
            else { saves_can_save(why, sizeof why); fprintf(stderr, "[essai] image %u : sauvegarde refusée (%s)\n", frame, why); }
        }
    if (load_file_at && frame == load_file_at) {
        int n;
        SaveInfo *l = saves_list(&n);
        if (load_file_k >= 0 && load_file_k < n)
            fprintf(stderr, "[essai] image %u, lieu %d : chargement de %s (lieu %d) : %s\n", frame, (int)RD32(ADR_LIEU),
                    l[load_file_k].file, l[load_file_k].lieu, saves_load(l[load_file_k].file) ? "demandé" : "refusé");
        else fprintf(stderr, "[essai] --charger-partie : %d parties seulement\n", n);
        free(l);
    }
    if (frame >= max_frames) {
        fprintf(stderr, "[essai] fin, image %u, lieu %d\n", frame, (int)RD32(ADR_LIEU));
        if (mem_out) {
            FILE *f = fopen(mem_out, "wb");
            if (f) { fwrite(M, 1, 16u << 20, f); fclose(f); }
        }
        if (report_dir) report_set_root(report_dir);
        if (menu_prefix) menu_pages();
        else if (report_dir) {
            const char *d = report_write(BUG_AUTRE, "essai sans fenêtre", NULL, 0, 0, NULL);
            fprintf(stderr, "rapport : %s\n", d ? d : "échec");
        }
        host_quit = 1;
    }
}

void host_pump(void) {}
void host_sleep_us(uint64_t us) { vtime += us; }   /* temps virtuel : l'attente est instantanée */
void host_audio_lock(void) {}
void host_audio_unlock(void) {}
int host_key_pop(uint8_t *sc) {
    if (!keyq_n) return 0;
    *sc = keyq[0];
    memmove(keyq, keyq + 1, (size_t)--keyq_n);
    return 1;
}
void host_toast(const char *msg) { fprintf(stderr, "[bulle] %s\n", msg); }
int host_key_peek(uint8_t *sc) { if (!keyq_n) return 0; *sc = keyq[0]; return 1; }
void host_mouse(int *x, int *y, int *b) { *x = mx; *y = my; *b = mb; }
