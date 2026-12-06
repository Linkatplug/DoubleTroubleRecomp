/* Parties sauvegardées du menu F12 : voir saves.h. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "cpu.h"
#include "rt.h"
#include "addr.h"
#include "menu.h"
#include "report.h"
#include "saves.h"
#include "texts.h"
#ifdef _WIN32
#include <direct.h>
#include <io.h>
#define MKDIR(d) _mkdir(d)
#define SEP "\\"
#else
#include <dirent.h>
#include <sys/stat.h>
#define MKDIR(d) mkdir(d, 0755)
#define SEP "/"
#endif

/* en-tête (petit-boutiste) */
#define MAGIC "DTRSAVE1"
#define HDR_SIZE 64
#define OFS_STATE HDR_SIZE
#define OFS_PAL (OFS_STATE + TUCKER_PARTIE_TAILLE)
#define OFS_PIX (OFS_PAL + 768)
#define FILE_SIZE (OFS_PIX + SAVE_THUMB_W * SAVE_THUMB_H)
#define AUTO_FILE "auto.sav"

static char root[600];

void saves_set_root(const char *dir) { snprintf(root, sizeof root, "%s", dir ? dir : ""); }

/* une version du jeu par dossier : parties\ pour la française (comme avant), parties\xx\ pour les autres.
 * Une partie ne se charge que dans sa version (octets 36 à 39 de l'en-tête ; vides : française). */
#define SUBDIR (strcmp(DTR_VERSION, "fr") ? SEP DTR_VERSION : "")

static int same_version(const uint8_t *v) {
    char s[5];
    memcpy(s, v, 4);
    s[4] = 0;
    return !strcmp(s[0] ? s : "fr", DTR_VERSION);
}

const char *saves_root(void) {
    if (!root[0]) {
        const char *cfg = settings_default_path();
        const char *slash = strrchr(cfg, '\\'), *s2 = strrchr(cfg, '/');
        if (s2 > slash) slash = s2;
        if (slash) snprintf(root, sizeof root, "%.*s" SEP "parties%s", (int)(slash - cfg), cfg, SUBDIR);
        else snprintf(root, sizeof root, "parties%s", SUBDIR);
    }
    return root;
}

static void make_dirs(const char *path) {
    char tmp[700];
    size_t i;
    snprintf(tmp, sizeof tmp, "%s", path);
    for (i = 1; tmp[i]; i++)
        if ((tmp[i] == '\\' || tmp[i] == '/') && tmp[i - 1] != ':') { char c = tmp[i]; tmp[i] = 0; MKDIR(tmp); tmp[i] = c; }
    MKDIR(tmp);
}

static void full_path(const char *file, char *out, size_t n) { snprintf(out, n, "%s" SEP "%s", saves_root(), file); }

static void put32(uint8_t *p, uint32_t v) { p[0] = (uint8_t)v; p[1] = (uint8_t)(v >> 8); p[2] = (uint8_t)(v >> 16); p[3] = (uint8_t)(v >> 24); }
static uint32_t get32(const uint8_t *p) { return p[0] | p[1] << 8 | p[2] << 16 | (uint32_t)p[3] << 24; }

static int lieu_ok(int lieu) { return lieu >= 1 && lieu <= 98; }

/* ------------------------------------------------------------------ dernière image bien visible */
static uint8_t view_pal[768], view_pix[SAVE_THUMB_W * SAVE_THUMB_H];
static int view_ok;

static int palette_visible(void) {
    int i, top = 0;
    for (i = 0; i < 768; i++) if ((vga_dac[i] & 63) > top) top = vga_dac[i] & 63;
    return top >= 40;                                      /* fondu au noir : toutes les couleurs baissent */
}

static void grab_view(void) {
    int i;
    for (i = 0; i < 768; i++) { int v = vga_dac[i] & 63; view_pal[i] = (uint8_t)(v << 2 | v >> 4); }
    memcpy(view_pix, M + VGA_BASE, sizeof view_pix);
    view_ok = 1;
}

void saves_frame(void) {
    static unsigned n;
    if (!M || !rt_cfg.in_game || ++n % 8) return;          /* une image sur 8 suffit */
    if (palette_visible()) grab_view();
}

/* ------------------------------------------------------------------ écriture */
static int write_file(const char *file, const uint8_t *state, int lieu, int64_t t) {
    char path[700], tmp[720];
    uint8_t *buf = (uint8_t *)calloc(1, FILE_SIZE);
    FILE *f;
    int ok;
    if (!buf) return 0;
    if (!view_ok && M) grab_view();
    memcpy(buf, MAGIC, 8);
    put32(buf + 8, HDR_SIZE);
    put32(buf + 12, (uint32_t)lieu);
    put32(buf + 16, (uint32_t)(uint64_t)t); put32(buf + 20, (uint32_t)((uint64_t)t >> 32));
    put32(buf + 24, TUCKER_PARTIE_TAILLE);
    put32(buf + 28, SAVE_THUMB_W); put32(buf + 32, SAVE_THUMB_H);
    memcpy(buf + 36, DTR_VERSION, 2);                     /* version du jeu ("fr", "en"…), complétée par des zéros */
    memcpy(buf + OFS_STATE, state, TUCKER_PARTIE_TAILLE);
    memcpy(buf + OFS_PAL, view_pal, 768);
    memcpy(buf + OFS_PIX, view_pix, sizeof view_pix);
    make_dirs(saves_root());
    full_path(file, path, sizeof path);
    snprintf(tmp, sizeof tmp, "%s.tmp", path);            /* fichier complet ou rien, même si le jeu s'arrête */
    ok = (f = fopen(tmp, "wb")) != NULL;
    if (ok) { ok = fwrite(buf, 1, FILE_SIZE, f) == FILE_SIZE; ok = fclose(f) == 0 && ok; }
    free(buf);
    if (!ok) { remove(tmp); return 0; }
    remove(path);                                          /* rename ne remplace pas un fichier sous Windows */
    if (rename(tmp, path) != 0) { remove(tmp); return 0; }
    return 1;
}

int saves_can_save(char *why, size_t n) {
    if (!game_in_location()) { snprintf(why, n, TR("pas de partie en cours", "no game in progress", "ninguna partida en curso", "kein laufendes Spiel", "brak trwającej gry")); return 0; }
    if (RD32(ADR_BUD_SCRIPT) || (int32_t)RD32(ADR_PAROLE_DUREE) > 0) { snprintf(why, n, TR("pas pendant une scène", "not during a scene", "no durante una escena", "nicht während einer Szene", "nie podczas sceny")); return 0; }
    return 1;
}

int saves_write(SaveInfo *info) {
    char why[64], file[64];
    uint8_t state[TUCKER_PARTIE_TAILLE];
    time_t now = time(NULL);
    struct tm tm;
    int i;
    if (!saves_can_save(why, sizeof why)) return 0;
#ifdef _WIN32
    localtime_s(&tm, &now);
#else
    localtime_r(&now, &tm);
#endif
    for (i = 1; i < 100; i++) {                            /* deux sauvegardes dans la même seconde : -2, -3… */
        char path[700];
        FILE *f;
        int len = snprintf(file, sizeof file, "partie-%04d%02d%02d-%02d%02d%02d", tm.tm_year + 1900, tm.tm_mon + 1,
                           tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec);
        if (i > 1) len += snprintf(file + len, sizeof file - (size_t)len, "-%d", i);
        snprintf(file + len, sizeof file - (size_t)len, ".sav");
        full_path(file, path, sizeof path);
        if (!(f = fopen(path, "rb"))) break;
        fclose(f);
    }
    game_state_snapshot(state);
    if (!write_file(file, state, (int)RD32(ADR_LIEU), (int64_t)now)) return 0;
    if (info) {
        snprintf(info->file, sizeof info->file, "%s", file);
        info->time = (int64_t)now; info->lieu = (int)RD32(ADR_LIEU); info->is_auto = 0;
    }
    if (rt_cfg.verbose) fprintf(stderr, "[parties] %s (lieu %d)\n", file, (int)RD32(ADR_LIEU));
    return 1;
}

void saves_write_auto(void) {
    uint8_t state[TUCKER_PARTIE_TAILLE];
    game_state_snapshot(state);
    write_file(AUTO_FILE, state, (int)RD32(ADR_LIEU), (int64_t)time(NULL));
}

/* ------------------------------------------------------------------ lecture */
static int read_header(const char *file, SaveInfo *si) {
    char path[700];
    uint8_t h[HDR_SIZE];
    FILE *f;
    size_t got;
    long size;
    full_path(file, path, sizeof path);
    if (!(f = fopen(path, "rb"))) return 0;
    got = fread(h, 1, sizeof h, f);
    fseek(f, 0, SEEK_END);
    size = ftell(f);
    fclose(f);
    if (got != sizeof h || memcmp(h, MAGIC, 8) || get32(h + 8) != HDR_SIZE || get32(h + 24) != TUCKER_PARTIE_TAILLE ||
        get32(h + 28) != SAVE_THUMB_W || get32(h + 32) != SAVE_THUMB_H || size != FILE_SIZE || !same_version(h + 36))
        return 0;
    snprintf(si->file, sizeof si->file, "%s", file);
    si->lieu = (int)get32(h + 12);
    si->time = (int64_t)((uint64_t)get32(h + 16) | (uint64_t)get32(h + 20) << 32);
    si->is_auto = !strcmp(file, AUTO_FILE);
    return lieu_ok(si->lieu);
}

static int cmp_saves(const void *a, const void *b) {
    const SaveInfo *x = (const SaveInfo *)a, *y = (const SaveInfo *)b;
    if (x->is_auto != y->is_auto) return y->is_auto - x->is_auto;
    if (x->time != y->time) return x->time < y->time ? 1 : -1;
    return strcmp(y->file, x->file);
}

static int is_save_name(const char *name) {
    size_t n = strlen(name);
    if (!strcmp(name, AUTO_FILE)) return 1;
    return n > 11 && n < 60 && !strncmp(name, "partie-", 7) && !strcmp(name + n - 4, ".sav");
}

SaveInfo *saves_list(int *n) {
    SaveInfo *list = NULL, si;
    int cap = 0;
    *n = 0;
#ifdef _WIN32
    {
        char pat[700];
        struct _finddata_t fd;
        intptr_t h;
        full_path("*.sav", pat, sizeof pat);
        if ((h = _findfirst(pat, &fd)) == -1) return NULL;
        do {
            if ((fd.attrib & _A_SUBDIR) || !is_save_name(fd.name) || !read_header(fd.name, &si)) continue;
#else
    {
        DIR *d = opendir(saves_root());
        struct dirent *e;
        if (!d) return NULL;
        while ((e = readdir(d)) != NULL) {
            if (!is_save_name(e->d_name) || !read_header(e->d_name, &si)) continue;
#endif
            if (*n == cap) {
                SaveInfo *nl = (SaveInfo *)realloc(list, sizeof *list * (size_t)(cap = cap ? cap * 2 : 32));
                if (!nl) break;
                list = nl;
            }
            list[(*n)++] = si;
#ifdef _WIN32
        } while (_findnext(h, &fd) == 0);
        _findclose(h);
    }
#else
        }
        closedir(d);
    }
#endif
    if (*n > 1) qsort(list, (size_t)*n, sizeof *list, cmp_saves);
    return list;
}

static int read_block(const char *file, long ofs, void *out, size_t n) {
    char path[700];
    FILE *f;
    int ok;
    SaveInfo si;
    if (!read_header(file, &si)) return 0;
    full_path(file, path, sizeof path);
    if (!(f = fopen(path, "rb"))) return 0;
    ok = fseek(f, ofs, SEEK_SET) == 0 && fread(out, 1, n, f) == n;
    fclose(f);
    return ok;
}

int saves_thumb(const char *file, uint8_t *pal, uint8_t *pixels) {
    return read_block(file, OFS_PAL, pal, 768) && read_block(file, OFS_PIX, pixels, SAVE_THUMB_W * SAVE_THUMB_H);
}

int saves_load(const char *file) {
    uint8_t state[TUCKER_PARTIE_TAILLE];
    char name[16], path[600];
    FILE *f;
    int ok;
    if (!game_in_location() || !read_block(file, OFS_STATE, state, sizeof state)) return 0;
    if (!lieu_ok((int)get32(state + TUCKER_PARTIE_OFS_LIEU))) return 0;
    snprintf(name, sizeof name, "SAVEGM.%02d", TUCKER_PARTIE_MENU);
    if (!dos_map_path(name, path, sizeof path, 1) || !(f = fopen(path, "wb"))) return 0;
    ok = fwrite(state, 1, sizeof state, f) == sizeof state;
    ok = fclose(f) == 0 && ok;
    if (!ok) return 0;
    if (rt_cfg.verbose) fprintf(stderr, "[parties] chargement de %s\n", file);
    game_request_load(TUCKER_PARTIE_MENU);
    return 1;
}

int saves_delete(const char *file) {
    char path[700];
    if (!is_save_name(file)) return 0;
    full_path(file, path, sizeof path);
    return remove(path) == 0;
}
