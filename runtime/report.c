/* Rapports de bug : voir report.h. Lecture seule de la mémoire du jeu ; rien n'est envoyé sur le réseau. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "cpu.h"
#include "rt.h"
#include "addr.h"
#include "menu.h"
#include "mods.h"
#include "zones.h"
#include "report.h"
#include "texts.h"
#ifdef _WIN32
#include <direct.h>
#define MKDIR(d) _mkdir(d)
#define SEP "\\"
#else
#include <sys/stat.h>
#define MKDIR(d) mkdir(d, 0755)
#define SEP "/"
#endif
#ifndef DTR_COMMIT
#define DTR_COMMIT "inconnu"
#endif

const char *const bug_types[BUG_COUNT] = {
    TR("Graphismes (image d'origine)", "Graphics (original image)", "Gráficos (imagen original)",
       "Grafik (Originalbild)", "Grafika (oryginalny obraz)"),
    TR("Graphismes HD (décors, sprites, barre)", "HD graphics (backgrounds, sprites, bar)",
       "Gráficos HD (fondos, sprites, barra)", "HD-Grafik (Hintergründe, Sprites, Leiste)",
       "Grafika HD (tła, sprite'y, pasek)"),
    TR("Son ou musique", "Sound or music", "Sonido o música", "Ton oder Musik", "Dźwięk lub muzyka"),
    TR("Texte ou traduction", "Text or translation", "Texto o traducción", "Text oder Übersetzung", "Tekst lub tłumaczenie"),
    TR("Zone ou clic", "Area or click", "Zona o clic", "Zone oder Klick", "Strefa lub kliknięcie"),
    TR("Blocage (impossible d'avancer)", "Stuck (can't progress)", "Bloqueo (no se puede avanzar)",
       "Feststecken (kein Weiterkommen)", "Blokada (nie da się iść dalej)"),
    TR("Plantage ou gel", "Crash or freeze", "Cierre o cuelgue", "Absturz oder Einfrieren", "Awaria lub zawieszenie"),
    TR("Autre", "Other", "Otro", "Sonstiges", "Inne"),
};

static char root[600];

void report_set_root(const char *dir) { snprintf(root, sizeof root, "%s", dir ? dir : ""); }

const char *report_root(void) {
    if (!root[0]) {
        const char *cfg = settings_default_path();
        const char *slash = strrchr(cfg, '\\'), *s2 = strrchr(cfg, '/');
        if (s2 > slash) slash = s2;
        if (slash) snprintf(root, sizeof root, "%.*s" SEP "rapports", (int)(slash - cfg), cfg);
        else snprintf(root, sizeof root, "rapports");
    }
    return root;
}

/* crée chaque dossier du chemin (les dossiers existants sont ignorés) */
static void make_dirs(const char *path) {
    char tmp[700];
    size_t i;
    snprintf(tmp, sizeof tmp, "%s", path);
    for (i = 1; tmp[i]; i++)
        if ((tmp[i] == '\\' || tmp[i] == '/') && tmp[i - 1] != ':') { char c = tmp[i]; tmp[i] = 0; MKDIR(tmp); tmp[i] = c; }
    MKDIR(tmp);
}

static FILE *open_in(const char *dir, const char *name, const char *mode) {
    char p[800];
    snprintf(p, sizeof p, "%s" SEP "%s", dir, name);
    return fopen(p, mode);
}

static void put16(FILE *f, unsigned v) { fputc(v & 255, f); fputc(v >> 8 & 255, f); }
static void put32(FILE *f, uint32_t v) { put16(f, v & 0xffff); put16(f, v >> 16); }

static void bmp_header(FILE *f, int w, int h, int bpp, int colors, uint32_t data_size) {
    uint32_t off = 14 + 40 + 4u * colors;
    fputc('B', f); fputc('M', f); put32(f, off + data_size); put32(f, 0); put32(f, off);
    put32(f, 40); put32(f, (uint32_t)w); put32(f, (uint32_t)h); put16(f, 1); put16(f, (unsigned)bpp);
    put32(f, 0); put32(f, data_size); put32(f, 2835); put32(f, 2835); put32(f, (uint32_t)colors); put32(f, 0);
}

/* image du jeu telle qu'en mémoire vidéo : 320×200, 256 couleurs */
static int write_game_bmp(const char *dir) {
    FILE *f = open_in(dir, "jeu.bmp", "wb");
    int i, y;
    if (!f) return 0;
    bmp_header(f, 320, 200, 8, 256, 320 * 200);
    for (i = 0; i < 256; i++) {
        int r = vga_dac[i * 3] & 63, g = vga_dac[i * 3 + 1] & 63, b = vga_dac[i * 3 + 2] & 63;
        fputc(b << 2 | b >> 4, f); fputc(g << 2 | g >> 4, f); fputc(r << 2 | r >> 4, f); fputc(0, f);
    }
    for (y = 199; y >= 0; y--) fwrite(M + VGA_BASE + (uint32_t)y * 320, 1, 320, f);
    return fclose(f) == 0;
}

/* capture de la fenêtre (RVB de bas en haut) ; réduite de moitié au-delà de 2560 pixels de large */
static int write_screen_bmp(const char *dir, const uint8_t *rgb, int w, int h) {
    int k = w > 2560 ? 2 : 1, ow = w / k, oh = h / k, pad = (4 - ow * 3 % 4) % 4, x, y;
    FILE *f = open_in(dir, "ecran.bmp", "wb");
    uint8_t *row = (uint8_t *)malloc((size_t)ow * 3 + 4);
    if (!f || !row) { if (f) fclose(f); free(row); return 0; }
    bmp_header(f, ow, oh, 24, 0, (uint32_t)(ow * 3 + pad) * (uint32_t)oh);
    memset(row, 0, (size_t)ow * 3 + 4);
    for (y = 0; y < oh; y++) {
        for (x = 0; x < ow; x++) {
            int c;
            for (c = 0; c < 3; c++) {
                int s = 0, dy, dx;
                for (dy = 0; dy < k; dy++)
                    for (dx = 0; dx < k; dx++) s += rgb[((size_t)(y * k + dy) * w + (size_t)(x * k + dx)) * 3 + c];
                row[x * 3 + 2 - c] = (uint8_t)(s / (k * k));   /* BMP : BVR */
            }
        }
        fwrite(row, 1, (size_t)ow * 3 + pad, f);
    }
    free(row);
    return fclose(f) == 0;
}

/* mêmes octets que la sauvegarde du jeu (routine 0x25424) */
void game_state_snapshot(uint8_t *buf) {
    uint32_t i, v;
    memset(buf, 0, TUCKER_PARTIE_TAILLE);
    for (i = 0; i < 460; i++) {
        uint32_t base = i < 300 ? ADR_DRAPEAUX : i < 340 ? ADR_PARTIE_VARS2 : ADR_PARTIE_VARS3;
        v = RD32(base + 4 * i);
        memcpy(buf + 4 * i, &v, 4);
    }
    v = RD32(ADR_LIEU); memcpy(buf + 0x730, &v, 4);
    v = RD32(ADR_BUD_X); memcpy(buf + 0x734, &v, 4);
    v = RD32(ADR_BUD_Y); memcpy(buf + 0x738, &v, 4);
    v = RD32(ADR_PARTIE_73C); memcpy(buf + 0x73c, &v, 4);
    v = (uint32_t)(int32_t)(int16_t)RD16(ADR_PARTIE_740); memcpy(buf + 0x740, &v, 4);
}

/* SAVEGM.98 : la partie à l'instant du rapport */
static int write_save(const char *dir) {
    uint8_t buf[TUCKER_PARTIE_TAILLE];
    char name[16];
    FILE *f;
    game_state_snapshot(buf);
    snprintf(name, sizeof name, "SAVEGM.%02d", TUCKER_PARTIE_RAPPORT);
    f = open_in(dir, name, "wb");
    if (!f) return 0;
    fwrite(buf, 1, sizeof buf, f);
    return fclose(f) == 0;
}

/* variables du jeu (tables des lieux, des zones, des personnages…) pour l'analyse */
static void write_memory(const char *dir) {
    FILE *f = open_in(dir, "memoire.bin", "wb");
    if (!f) return;
    fwrite(M + 0x40000u, 1, 0x20000u, f);
    fclose(f);
}

static void write_text(const char *dir, int type, const char *comment, const char *detail, const struct tm *t,
                       int shot, int save) {
    static const char *const kinds[4] = {"décor     ", "sortie    ", "objet     ", "personnage"};   /* même largeur à l'écran */
    FILE *f = open_in(dir, "rapport.txt", "w");
    Zone z[ZONES_MAX];
    int i, n;
    if (!f) return;
    fprintf(f, "Rapport de bug - DoubleTroubleRecomp\n\n");
    fprintf(f, "Date        : %04d-%02d-%02d %02d:%02d:%02d\n", t->tm_year + 1900, t->tm_mon + 1, t->tm_mday,
            t->tm_hour, t->tm_min, t->tm_sec);
    fprintf(f, "Version     : commit %s, compilé le %s %s\n", DTR_COMMIT, __DATE__, __TIME__);
    fprintf(f, "Type        : %s\n", type >= 0 && type < BUG_COUNT ? bug_types[type] : "?");
    fprintf(f, "Commentaire : %s\n", comment && *comment ? comment : "(aucun)");
    if (detail && *detail) fprintf(f, "Détail      : %s\n", detail);
    fprintf(f, "\nOù\n");
    fprintf(f, "Lieu        : %d\n", (int)(int32_t)RD32(ADR_LIEU));
    fprintf(f, "Défilement  : %d\n", (int)(int32_t)RD32(ADR_DEFILEMENT));
    fprintf(f, "Bud         : x %d, y %d (pixels de la pièce)\n", (int)(int32_t)RD32(ADR_BUD_X), (int)(int32_t)RD32(ADR_BUD_Y));
    fprintf(f, "Souris      : x %d, y %d (pixels du jeu, 320 x 200)\n", (int)(int16_t)RD16(ADR_SOURIS_X), (int)(int16_t)RD16(ADR_SOURIS_Y));
    n = zones_read(z, ZONES_MAX);
    fprintf(f, "Zones       : %d\n", n);
    for (i = 0; i < n; i++)
        fprintf(f, "  %s x %3d  y %3d  l %3d  h %3d\n", kinds[z[i].kind & 3], z[i].x, z[i].y, z[i].w, z[i].h);
    fprintf(f, "\nRéglages\n");
    fprintf(f, "Filtre %s, 4:3 %d, plein écran %d, bords flous %d, pack HD %d (décors %d, sprites %d, barre %d), "
               "mods %d, zones Espace %d\n",
            filter_names[settings.filter], settings.aspect_43, settings.fullscreen, settings.wide_fill, settings.hd_pack,
            settings.hd_decors, settings.hd_sprites, settings.hd_panel, settings.mods_enabled, settings.hotspots);
    n = mods_count();
    fprintf(f, "Mods actifs : %d\n", n);
    for (i = 0; i < n; i++) fprintf(f, "  %s\n", mods_name(i));
    fprintf(f, "\nFichiers\n");
    fprintf(f, "  jeu.bmp      image du jeu (320 x 200)\n");
    if (shot) fprintf(f, "  ecran.bmp    capture de la fenêtre (décors et sprites HD compris)\n");
    if (save) fprintf(f, "  SAVEGM.%02d    la partie à cet instant : la copier dans le dossier des sauvegardes,\n"
                         "               puis lancer le jeu avec --charger %d\n", TUCKER_PARTIE_RAPPORT, TUCKER_PARTIE_RAPPORT);
    fprintf(f, "  settings.ini réglages au moment du rapport\n");
    fprintf(f, "  memoire.bin  variables du jeu (pour l'analyse)\n");
    fclose(f);
}

const char *report_write(int type, const char *comment, const uint8_t *screen, int sw, int sh, const char *detail) {
    static char dir[700];
    char p[800];
    time_t now = time(NULL);
    struct tm t = *localtime(&now);
    int i, shot = 0, save;
    FILE *probe;
    if (!M) return NULL;
    make_dirs(report_root());
    for (i = 1; i < 100; i++) {                            /* un dossier par rapport, jamais réutilisé */
        snprintf(dir, sizeof dir, "%s" SEP "%04d-%02d-%02d_%02d%02d%02d", report_root(), t.tm_year + 1900, t.tm_mon + 1,
                 t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec);
        if (i > 1) { size_t l = strlen(dir); snprintf(dir + l, sizeof dir - l, "_%d", i); }
        snprintf(p, sizeof p, "%s" SEP "rapport.txt", dir);
        probe = fopen(p, "r");
        if (!probe) break;
        fclose(probe);
    }
    make_dirs(dir);
    if (!write_game_bmp(dir)) return NULL;                 /* dossier impossible à écrire */
    if (screen && sw > 0 && sh > 0) shot = write_screen_bmp(dir, screen, sw, sh);
    save = write_save(dir);
    snprintf(p, sizeof p, "%s" SEP "settings.ini", dir);
    settings_save(p);
    write_memory(dir);
    write_text(dir, type, comment, detail, &t, shot, save);
    return dir;
}
