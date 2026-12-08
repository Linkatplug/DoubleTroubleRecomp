/* Hôte SDL2 + OpenGL 3.3 : fenêtre, temps réel, souris, clavier, son, menu de réglages.
 * F12 : menu de réglages (le jeu est en pause) ; F11 ou Alt+Entrée : plein écran ; fermer la fenêtre : quitter.
 * Manette (SDL GameController) : curseur au stick, A / B clics gauche / droit, Y roulette des verbes, Start menu F12,
 * X ou gâchette gauche (LT, L2, ZL) comme Espace (zones cliquables, réplique passée), croix : haut plein écran (F11), bas sous-titres (F2), droite pack HD (F10).
 * Réglages lus et écrits dans settings.ini (%APPDATA%\DoubleTroubleRecomp\ par défaut, $RECOMPLAUNCHER_DATA sous
 * RecompLauncher, ou --config FICHIER),
 * partagé avec le launcher. Options d'affichage en ligne de commande (valables pour la session, voir docs/SETTINGS.md) :
 *   --resolution LxH   --echelle N   --plein   --fenetre   --filtre nearest|smooth|xbr|crt   --format43 0|1   --vsync 0|1
 *   --set cle=valeur   --config FICHIER
 * Mods (voir docs/MODS.md) : --mods DOSSIER   --sans-mods   --sans-hd */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <sys/stat.h>
#define SDL_MAIN_HANDLED
#include <SDL.h>
#include "cpu.h"
#include "rt.h"
#include "menu.h"
#include "zones.h"
#include "report.h"
#include "gfx.h"
#include "hd.h"
#include "hd_sprites.h"
#include "mods.h"
#include "png.h"
#include "texts.h"

#ifndef DTR_COMMIT
#define DTR_COMMIT "inconnu"                /* version du projet, donnée par build*.bat, build_zig.sh, Makefile */
#endif

int host_quit;
static SDL_Window *win;
static SDL_GLContext glctx;
static uint32_t *ovl_px;                    /* surimpression : menu ou bulle d'aide */
static SDL_AudioDeviceID adev;
static uint64_t t0, freq, toast_t0;
static int mx = 160, my = 100, mb;
static int game_h = 240;                    /* format affiché : 240 (4:3) ou 200 (pixels carrés) */
static int swallow_esc_up;                  /* Échap a fermé le menu : son relâchement ne va pas au jeu */
static char cfg_path[600];
static uint64_t press_until[3];             /* un appui reste visible au moins 80 ms : le jeu lit l'état des boutons à chaque image */
#define FULL_SMOOTH 45                      /* images régulières (< 100 ms d'écart) avant le plein écran du démarrage */
static int full_wait;                       /* plein écran demandé, en attente de ces images (voir host_init) */
#define FADE_S 0.4                          /* durée du fondu de F10 (secondes) */
static int zones_held, zones_n = -1;        /* Espace maintenu : zones cliquables montrées ; dernières zones dessinées */
static Zone zones_last[ZONES_MAX];
static uint64_t fade_t0;                    /* début du fondu de F10, 0 : pas de fondu */
static int redraw = 1;                      /* l'image doit être redessinée même si le jeu n'a rien changé */

/* ------------------------------------------------------------------ clavier : SDL → scancodes PC (jeu 1) */
static uint8_t keyq[64];
static int kq_head, kq_tail;

static void key_push(uint8_t sc) {
    int n = (kq_tail + 1) & 63;
    if (n != kq_head) { keyq[kq_tail] = sc; kq_tail = n; }
}
int host_key_peek(uint8_t *sc) { if (kq_head == kq_tail) return 0; *sc = keyq[kq_head]; return 1; }
int host_key_pop(uint8_t *sc) { if (!host_key_peek(sc)) return 0; kq_head = (kq_head + 1) & 63; return 1; }

static uint8_t pc_scancode(SDL_Scancode s) {
    static const struct { SDL_Scancode s; uint8_t pc; } map[] = {
        {SDL_SCANCODE_ESCAPE, 0x01}, {SDL_SCANCODE_1, 0x02}, {SDL_SCANCODE_2, 0x03}, {SDL_SCANCODE_3, 0x04},
        {SDL_SCANCODE_4, 0x05}, {SDL_SCANCODE_5, 0x06}, {SDL_SCANCODE_6, 0x07}, {SDL_SCANCODE_7, 0x08},
        {SDL_SCANCODE_8, 0x09}, {SDL_SCANCODE_9, 0x0a}, {SDL_SCANCODE_0, 0x0b}, {SDL_SCANCODE_MINUS, 0x0c},
        {SDL_SCANCODE_EQUALS, 0x0d}, {SDL_SCANCODE_BACKSPACE, 0x0e}, {SDL_SCANCODE_TAB, 0x0f},
        {SDL_SCANCODE_Q, 0x10}, {SDL_SCANCODE_W, 0x11}, {SDL_SCANCODE_E, 0x12}, {SDL_SCANCODE_R, 0x13},
        {SDL_SCANCODE_T, 0x14}, {SDL_SCANCODE_Y, 0x15}, {SDL_SCANCODE_U, 0x16}, {SDL_SCANCODE_I, 0x17},
        {SDL_SCANCODE_O, 0x18}, {SDL_SCANCODE_P, 0x19}, {SDL_SCANCODE_LEFTBRACKET, 0x1a},
        {SDL_SCANCODE_RIGHTBRACKET, 0x1b}, {SDL_SCANCODE_RETURN, 0x1c}, {SDL_SCANCODE_KP_ENTER, 0x1c},
        {SDL_SCANCODE_LCTRL, 0x1d}, {SDL_SCANCODE_RCTRL, 0x1d},
        {SDL_SCANCODE_A, 0x1e}, {SDL_SCANCODE_S, 0x1f}, {SDL_SCANCODE_D, 0x20}, {SDL_SCANCODE_F, 0x21},
        {SDL_SCANCODE_G, 0x22}, {SDL_SCANCODE_H, 0x23}, {SDL_SCANCODE_J, 0x24}, {SDL_SCANCODE_K, 0x25},
        {SDL_SCANCODE_L, 0x26}, {SDL_SCANCODE_SEMICOLON, 0x27}, {SDL_SCANCODE_APOSTROPHE, 0x28},
        {SDL_SCANCODE_GRAVE, 0x29}, {SDL_SCANCODE_LSHIFT, 0x2a}, {SDL_SCANCODE_BACKSLASH, 0x2b},
        {SDL_SCANCODE_Z, 0x2c}, {SDL_SCANCODE_X, 0x2d}, {SDL_SCANCODE_C, 0x2e}, {SDL_SCANCODE_V, 0x2f},
        {SDL_SCANCODE_B, 0x30}, {SDL_SCANCODE_N, 0x31}, {SDL_SCANCODE_M, 0x32}, {SDL_SCANCODE_COMMA, 0x33},
        {SDL_SCANCODE_PERIOD, 0x34}, {SDL_SCANCODE_SLASH, 0x35}, {SDL_SCANCODE_RSHIFT, 0x36},
        {SDL_SCANCODE_KP_MULTIPLY, 0x37}, {SDL_SCANCODE_LALT, 0x38}, {SDL_SCANCODE_SPACE, 0x39},
        {SDL_SCANCODE_CAPSLOCK, 0x3a}, {SDL_SCANCODE_F1, 0x3b}, {SDL_SCANCODE_F2, 0x3c}, {SDL_SCANCODE_F3, 0x3d},
        {SDL_SCANCODE_F4, 0x3e}, {SDL_SCANCODE_F5, 0x3f}, {SDL_SCANCODE_F6, 0x40}, {SDL_SCANCODE_F7, 0x41},
        {SDL_SCANCODE_F8, 0x42}, {SDL_SCANCODE_F9, 0x43}, {SDL_SCANCODE_F10, 0x44},
        {SDL_SCANCODE_HOME, 0x47}, {SDL_SCANCODE_UP, 0x48}, {SDL_SCANCODE_PAGEUP, 0x49},
        {SDL_SCANCODE_KP_MINUS, 0x4a}, {SDL_SCANCODE_LEFT, 0x4b}, {SDL_SCANCODE_RIGHT, 0x4d},
        {SDL_SCANCODE_KP_PLUS, 0x4e}, {SDL_SCANCODE_END, 0x4f}, {SDL_SCANCODE_DOWN, 0x50},
        {SDL_SCANCODE_PAGEDOWN, 0x51}, {SDL_SCANCODE_INSERT, 0x52}, {SDL_SCANCODE_DELETE, 0x53},
        {SDL_SCANCODE_KP_7, 0x47}, {SDL_SCANCODE_KP_8, 0x48}, {SDL_SCANCODE_KP_9, 0x49},
        {SDL_SCANCODE_KP_4, 0x4b}, {SDL_SCANCODE_KP_5, 0x4c}, {SDL_SCANCODE_KP_6, 0x4d},
        {SDL_SCANCODE_KP_1, 0x4f}, {SDL_SCANCODE_KP_2, 0x50}, {SDL_SCANCODE_KP_3, 0x51},
        {SDL_SCANCODE_KP_0, 0x52}, {SDL_SCANCODE_KP_PERIOD, 0x53},
    };
    size_t i;
    for (i = 0; i < sizeof map / sizeof map[0]; i++) if (map[i].s == s) return map[i].pc;
    return 0;
}

/* ------------------------------------------------------------------ manette (SDL GameController) */
/* En jeu : stick gauche : curseur, d'autant plus vite qu'il est incliné ; croix et stick droit : curseur lent,
 * pour viser ; A : clic gauche ; B : clic droit (verbe suivant, comme la souris) ; X maintenu : zones
 * cliquables (comme Espace) ; Y maintenu : roulette des verbes ; LB / RB : curseur sur les cases de
 * l'inventaire et ses flèches ; Start : menu F12 ; Back : Échap. Dans le menu F12 : croix ou stick gauche pour
 * choisir et régler, A valide, B revient, LB / RB changent d'onglet, Start ferme.
 * Sur Steam Deck, Steam présente les commandes comme une manette ; son pavé tactile droit reste une souris. */
static SDL_GameController *pad;
static int pad_mb;                          /* boutons de souris tenus par la manette (A, B) */
static float pad_x, pad_y;                  /* curseur au sous-pixel près, pendant un déplacement à la manette */
static uint64_t pad_t;                      /* temps du dernier déplacement calculé */
#define PAD_DEAD 0.18f                      /* zone morte des sticks */
#define PAD_FAST 240.f                      /* pixels du jeu par seconde, stick gauche au bout */
#define PAD_SLOW 50.f                       /* pixels du jeu par seconde, stick droit au bout */

static float pad_axis(SDL_GameControllerAxis a) {
    float v = SDL_GameControllerGetAxis(pad, a) / 32767.f;
    if (v > -PAD_DEAD && v < PAD_DEAD) return 0;
    v = v > 0 ? (v - PAD_DEAD) / (1 - PAD_DEAD) : (v + PAD_DEAD) / (1 - PAD_DEAD);
    return v > 1 ? 1 : v < -1 ? -1 : v;
}

static int pad_held(SDL_GameControllerButton b) { return pad && SDL_GameControllerGetButton(pad, b); }

static int pad_fam = PAD_XBOX;              /* famille de la manette ouverte, pour le nom des boutons */
static int help_pending, help_seen;         /* carte d'aide des boutons à montrer (première manette de la session) */
static int help_held, help_auto;            /* carte d'aide affichée : Select maintenu / 5 s à la détection */

static int pad_family(SDL_GameController *c) {
    switch (SDL_GameControllerGetType(c)) {
    case SDL_CONTROLLER_TYPE_PS3: case SDL_CONTROLLER_TYPE_PS4: case SDL_CONTROLLER_TYPE_PS5: return PAD_PLAYSTATION;
    case SDL_CONTROLLER_TYPE_NINTENDO_SWITCH_PRO: return PAD_NINTENDO;
#if SDL_VERSION_ATLEAST(2, 24, 0)
    case SDL_CONTROLLER_TYPE_NINTENDO_SWITCH_JOYCON_LEFT: case SDL_CONTROLLER_TYPE_NINTENDO_SWITCH_JOYCON_RIGHT:
    case SDL_CONTROLLER_TYPE_NINTENDO_SWITCH_JOYCON_PAIR: return PAD_NINTENDO;
#endif
    default: return PAD_XBOX;                /* Xbox, Steam Deck (manette de Steam), inconnues */
    }
}

/* dernière entrée du joueur : manette (1) ou clavier et souris (0) ; les aides du menu F12 suivent */
static void input_from(int from_pad) { menu_pad_family = from_pad && pad ? pad_fam : -1; }

static void pad_open(int index) {
    if (pad || !SDL_IsGameController(index)) return;
    pad = SDL_GameControllerOpen(index);
    if (!pad) return;
    pad_fam = pad_family(pad);
    input_from(1);
    if (!help_seen) help_seen = help_pending = 1;
    if (rt_cfg.verbose) fprintf(stderr, "[manette] %s\n", SDL_GameControllerName(pad));
}

static void pad_close(SDL_JoystickID id) {
    int i;
    if (!pad || SDL_JoystickInstanceID(SDL_GameControllerGetJoystick(pad)) != id) return;
    SDL_GameControllerClose(pad);
    pad = NULL; pad_mb = 0;
    input_from(0);
    for (i = 0; i < SDL_NumJoysticks(); i++) pad_open(i);   /* une autre manette branchée prend le relais */
}

/* menu F12 : direction tenue (croix ou stick gauche), répétée comme une touche du clavier */
static int pad_menu_dir(int *dirty) {
    static int last = -1;
    static Uint32 next;
    Uint32 now = SDL_GetTicks();
    int d = -1;
    if (pad) {
        float x = SDL_GameControllerGetAxis(pad, SDL_CONTROLLER_AXIS_LEFTX) / 32767.f;
        float y = SDL_GameControllerGetAxis(pad, SDL_CONTROLLER_AXIS_LEFTY) / 32767.f;
        if (pad_held(SDL_CONTROLLER_BUTTON_DPAD_UP) || y < -0.6f) d = MK_UP;
        else if (pad_held(SDL_CONTROLLER_BUTTON_DPAD_DOWN) || y > 0.6f) d = MK_DOWN;
        else if (pad_held(SDL_CONTROLLER_BUTTON_DPAD_LEFT) || x < -0.6f) d = MK_LEFT;
        else if (pad_held(SDL_CONTROLLER_BUTTON_DPAD_RIGHT) || x > 0.6f) d = MK_RIGHT;
    }
    if (d < 0) { last = -1; return 0; }
    if (d == last && (Sint32)(now - next) < 0) return 0;
    next = now + (d == last ? 90 : 400);
    last = d;
    *dirty = 1;
    input_from(1);
    return menu_key((MenuKey)d);
}

/* ------------------------------------------------------------------ son */
static void SDLCALL audio_cb(void *user, Uint8 *stream, int len) {
    (void)user;
    audio_mix((int16_t *)stream, len / 4);
}
void host_audio_lock(void) { if (adev) SDL_LockAudioDevice(adev); }
void host_audio_unlock(void) { if (adev) SDL_UnlockAudioDevice(adev); }

/* ------------------------------------------------------------------ affichage */
/* écran de la fenêtre : taille totale et place utilisable (barre des tâches et barre de titre déduites),
 * en unités de fenêtre */
static void screen_size(int *sw, int *sh, int *uw, int *uh) {
    SDL_Rect r, u;
    int d = win ? SDL_GetWindowDisplayIndex(win) : 0;
    if (d < 0 || SDL_GetDisplayBounds(d, &r) != 0) { r.w = 1280; r.h = 1024; }
    if (d < 0 || SDL_GetDisplayUsableBounds(d, &u) != 0) u = r;
    *sw = r.w; *sh = r.h; *uw = u.w; *uh = u.h - 40;
}

/* pixels de dessin par unité de fenêtre (1, sauf écran haute densité sans prise en charge du DPI) */
static float px_ratio(void) {
    int dw, dh, ww, wh;
    if (!win) return 1.f;
    SDL_GL_GetDrawableSize(win, &dw, &dh);
    SDL_GetWindowSize(win, &ww, &wh);
    return ww > 0 && dw > 0 ? (float)dw / (float)ww : 1.f;
}

/* plus grande échelle de fenêtre qui tient dans l'espace utilisable de l'écran */
static int max_scale(void) {
    int sw, sh, uw, uh, m;
    screen_size(&sw, &sh, &uw, &uh);
    m = uw / 320;
    if (uh / 240 < m) m = uh / 240;
    return m < 1 ? 1 : m;
}

/* taille de la fenêtre en unités de fenêtre : window_width × window_height pixels, réduite (format gardé)
 * si elle ne tient pas à l'écran ; sinon 320 × window_scale */
static void window_size(int *w, int *h) {
    int sw, sh, uw, uh;
    screen_size(&sw, &sh, &uw, &uh);
    if (settings.window_width > 0 && settings.window_height > 0) {
        float k = px_ratio(), fw = settings.window_width / k, fh = settings.window_height / k, s = 1.f;
        if (fw > uw) s = uw / fw;
        if (fh * s > uh) s = uh / fh;
        *w = (int)(fw * s); *h = (int)(fh * s);
    } else {
        int sc = settings.window_scale < max_scale() ? settings.window_scale : max_scale();
        *w = 320 * sc; *h = game_h * sc;
    }
}

/* applique settings à la fenêtre ; ne redimensionne que si la taille ou le format ont changé.
 * L'image est mise à l'échelle dans la fenêtre comme en plein écran (format gardé, bandes noires sinon). */
static void apply_display(void) {
    static int done_scale = -1, done_w = -1, done_h = -1, done_fmt = -1, done_full = -1, done_vsync = -1;
    int full = (SDL_GetWindowFlags(win) & SDL_WINDOW_FULLSCREEN_DESKTOP) != 0;
    game_h = settings.aspect_43 ? 240 : 200;
    if (full != settings.fullscreen) SDL_SetWindowFullscreen(win, settings.fullscreen ? SDL_WINDOW_FULLSCREEN_DESKTOP : 0);
    if (!settings.fullscreen && (settings.window_scale != done_scale || settings.window_width != done_w ||
                                 settings.window_height != done_h || settings.aspect_43 != done_fmt || done_full == 1)) {
        int w, h;
        window_size(&w, &h);
        SDL_SetWindowSize(win, w, h);
        SDL_SetWindowPosition(win, SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED);
    }
    if (settings.vsync != done_vsync) SDL_GL_SetSwapInterval(settings.vsync ? 1 : 0);
    hd_set_enabled(settings.hd_pack && settings.hd_decors);
    gfx_set_backdrop(settings.wide_fill);
    hd_set_panel_enabled(settings.hd_pack && settings.hd_panel);
    redraw = 1;
    done_scale = settings.window_scale; done_w = settings.window_width; done_h = settings.window_height;
    done_fmt = settings.aspect_43; done_full = settings.fullscreen;
    done_vsync = settings.vsync;
}

/* taille de la zone de dessin, et rapport pixels de dessin / coordonnées de la souris */
static void out_size(int *w, int *h, float *k) {
    int ww, wh;
    SDL_GL_GetDrawableSize(win, w, h);
    SDL_GetWindowSize(win, &ww, &wh);
    *k = ww > 0 ? (float)*w / (float)ww : 1.f;
}

/* position de la souris (coordonnées fenêtre) → repère d'un rectangle de taille logique lw × lh */
static void to_rect(int ex, int ey, GfxRect r, int lw, int lh, int *x, int *y) {
    int w, h;
    float k;
    out_size(&w, &h, &k);
    *x = r.w > 0 ? (int)((ex * k - r.x) * lw / r.w) : 0;
    *y = r.h > 0 ? (int)((ey * k - r.y) * lh / r.h) : 0;
}

static void game_mouse(int ex, int ey) {
    int w, h;
    float k;
    out_size(&w, &h, &k);
    to_rect(ex, ey, gfx_fit(w, h, 320, game_h), 320, 200, &mx, &my);
}

static void menu_mouse_pos(int ex, int ey, int *x, int *y) {
    int w, h;
    float k;
    out_size(&w, &h, &k);
    to_rect(ex, ey, gfx_fit(w, h, 4, 3), MENU_W, MENU_H, x, y);
}

static void present(float veil, float overlay_alpha) {
    int w, h;
    float k;
    out_size(&w, &h, &k);
    gfx_draw(w, h, settings.filter, game_h, veil, overlay_alpha);
    SDL_GL_SwapWindow(win);
}

/* ------------------------------------------------------------------ ligne de commande */
static void usage_option(const char *opt, const char *val) {
    fprintf(stderr, "option ignorée : %s %s (voir docs/SETTINGS.md)\n", opt, val ? val : "");
}

static void parse_options(int argc, char **argv) {
    int i;
    for (i = 1; i < argc; i++) {
        const char *a = argv[i], *v = i + 1 < argc ? argv[i + 1] : NULL;
        if (!strcmp(a, "--plein")) settings_override("fullscreen", "1");
        else if (!strcmp(a, "--fenetre")) settings_override("fullscreen", "0");
        else if (!strcmp(a, "--echelle") && v) {
            if (!settings_override("window_scale", v)) usage_option(a, v);
            else { settings_override("window_width", "0"); settings_override("window_height", "0"); }
            i++;
        }
        else if (!strcmp(a, "--resolution") && v) {          /* --resolution 1280x960 : taille de la fenêtre */
            char w[16], h[16];
            int lw = 0, lh = 0;
            if (sscanf(v, "%d%*[xX×]%d", &lw, &lh) == 2 && lw > 0 && lh > 0) {
                snprintf(w, sizeof w, "%d", lw); snprintf(h, sizeof h, "%d", lh);
                if (!settings_override("window_width", w) || !settings_override("window_height", h)) usage_option(a, v);
            } else usage_option(a, v);
            i++;
        }
        else if (!strcmp(a, "--filtre") && v) { if (!settings_override("filter", v)) usage_option(a, v); i++; }
        else if (!strcmp(a, "--format43") && v) { if (!settings_override("aspect_43", v)) usage_option(a, v); i++; }
        else if (!strcmp(a, "--vsync") && v) { if (!settings_override("vsync", v)) usage_option(a, v); i++; }
        else if (!strcmp(a, "--mods") && v) { settings_override("mods.dir", v); i++; }
        else if (!strcmp(a, "--sans-mods")) settings_override("mods.enabled", "0");
        else if (!strcmp(a, "--sans-hd")) settings_override("hd_pack", "0");
        else if (!strcmp(a, "--set") && v) {                 /* --set cle=valeur, pour n'importe quelle clé */
            char kv[128], *eq;
            snprintf(kv, sizeof kv, "%s", v);
            eq = strchr(kv, '=');
            if (eq) *eq = 0;
            if (!eq || !settings_override(kv, eq + 1)) usage_option(a, v);
            i++;
        }
    }
}

/* ------------------------------------------------------------------ mods */
static int is_dir(const char *p) {
    struct stat st;
    return stat(p, &st) == 0 && (st.st_mode & S_IFDIR);
}

/* icône de la fenêtre (barre de titre, Alt+Tab, Linux) : dtr-256.png à côté de l'exécutable, ou assets/icon/ du
 * dépôt depuis build\. Sous Windows, sans ce fichier, la fenêtre garde l'icône compilée dans tucker.exe. */
static void set_window_icon(void) {
    char *base = SDL_GetBasePath();
    char path[700];
    int i, w, h;
    uint32_t *img = NULL;
    if (!base) return;
    for (i = 0; i < 3 && !img; i++) {
        char sep = base[strlen(base) - 1];
        if (i == 0) snprintf(path, sizeof path, "%sdtr-256.png", base);
        else if (i == 1) snprintf(path, sizeof path, "%sassets%cicon%cdtr-256.png", base, sep, sep);
        else snprintf(path, sizeof path, "%s..%cassets%cicon%cdtr-256.png", base, sep, sep, sep);
        img = png_load(path, &w, &h, NULL);
    }
    SDL_free(base);
    if (img) {
        SDL_Surface *s = SDL_CreateRGBSurfaceWithFormatFrom(img, w, h, 32, w * 4, SDL_PIXELFORMAT_ARGB8888);
        if (s) { SDL_SetWindowIcon(win, s); SDL_FreeSurface(s); }
        free(img);
    }
}

/* dossier des mods : réglage mods.dir, sinon « mods » à côté de l'exécutable (ou du dossier build\), sinon ./mods */
static void init_mods(void) {
    char dir[600];
    if (!settings.mods_enabled) { fprintf(stderr, "[mods] désactivés\n"); return; }
    if (settings.mods_dir[0]) snprintf(dir, sizeof dir, "%s", settings.mods_dir);
    else {
        char *base = SDL_GetBasePath();
        snprintf(dir, sizeof dir, "mods");
        if (base) {
            char a[600], b[600];
            snprintf(a, sizeof a, "%smods", base);
            snprintf(b, sizeof b, "%s..%cmods", base, base[strlen(base) - 1]);
            if (is_dir(a)) snprintf(dir, sizeof dir, "%s", a);
            else if (is_dir(b)) snprintf(dir, sizeof dir, "%s", b);
            SDL_free(base);
        }
    }
    if (rt_cfg.verbose) fprintf(stderr, "[mods] dossier %s\n", dir);
    mods_init(dir, settings.mods_disabled);
    menu_hd_available = mods_hd_count();
}

/* textures du décor HD courant ; rechargées quand hd.c change de jeu d'images */
static int hd_loaded_id = -1, hd_loaded_ok;

static int load_hd_set(const HdFrame *f) {
    int i;
    for (i = 0; i < f->parts; i++) {
        int w, h;
        const char *err = NULL;
        uint64_t t = SDL_GetPerformanceCounter();
        uint32_t *img = png_load(f->png[i], &w, &h, &err);
        if (!img) { fprintf(stderr, "[hd] %s : %s\n", f->png[i], err ? err : "illisible"); return 0; }
        if (!gfx_hd_load(i, img, w, h)) { free(img); return 0; }
        free(img);
        if (rt_cfg.verbose)
            fprintf(stderr, "[hd] %s : %dx%d (%.0f ms)\n", f->png[i], w, h,
                    (double)(SDL_GetPerformanceCounter() - t) * 1000.0 / (double)SDL_GetPerformanceFrequency());
    }
    return 1;
}

/* planches HD de la barre d'actions ; rechargées quand hd.c en charge une nouvelle */
static int panel_loaded_id = -1;

static void load_panels(const HdFrame *f) {
    int i;
    for (i = 0; i < HD_PANELS; i++) {
        int w = 0, h = 0;
        const char *err = NULL;
        uint32_t *img = f->panel_png[i] ? png_load(f->panel_png[i], &w, &h, &err) : NULL;
        if (f->panel_png[i] && !img) fprintf(stderr, "[hd] %s : %s\n", f->panel_png[i], err ? err : "illisible");
        gfx_panel_load(i, img, w, h);
        free(img);
    }
}

/* ------------------------------------------------------------------ cycle de vie */
/* Steam Deck : Steam y définit SteamDeck=1 pour les jeux qu'il lance ; à défaut, la carte mère de Valve */
static int on_steam_deck(void) {
    const char *e = getenv("SteamDeck");
    if (e && *e) return *e == '1';
#ifdef __linux__
    {
        char s[32] = "";
        FILE *f = fopen("/sys/devices/virtual/dmi/id/board_vendor", "r");
        if (f) { if (!fgets(s, sizeof s, f)) s[0] = 0; fclose(f); }
        if (!strncmp(s, "Valve", 5)) return 1;
    }
#endif
    return 0;
}

/* fenêtre et contexte OpenGL 3.3 core (es = 0) ou OpenGL ES 3.0 (es = 1) ; en cas d'échec, rien ne reste ouvert */
static int create_gl_window(int es) {
    int w, h;
    SDL_GL_ResetAttributes();
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_MAJOR_VERSION, 3);
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_MINOR_VERSION, es ? 0 : 3);
    SDL_GL_SetAttribute(SDL_GL_CONTEXT_PROFILE_MASK, es ? SDL_GL_CONTEXT_PROFILE_ES : SDL_GL_CONTEXT_PROFILE_CORE);
    SDL_GL_SetAttribute(SDL_GL_DOUBLEBUFFER, 1);
    window_size(&w, &h);                                 /* corrigée par apply_display si l'écran est haute densité */
    /* version dans le titre : celle des rapports de bug (v0.2.0 dans une release, sinon le commit) */
    win = SDL_CreateWindow("Bud Tucker in Double Trouble (recomp " DTR_COMMIT ")  —  F12 : réglages", SDL_WINDOWPOS_CENTERED,
                           SDL_WINDOWPOS_CENTERED, w, h, SDL_WINDOW_OPENGL | SDL_WINDOW_RESIZABLE | SDL_WINDOW_ALLOW_HIGHDPI);
    if (!win) return 0;
    glctx = SDL_GL_CreateContext(win);
    if (!glctx) { SDL_DestroyWindow(win); win = NULL; return 0; }
    set_window_icon();
    return 1;
}

int host_init(int argc, char **argv) {
    int i, deck = on_steam_deck();
    const char *cfg = NULL;
    for (i = 1; i + 1 < argc; i++) if (!strcmp(argv[i], "--config")) cfg = argv[i + 1];
    snprintf(cfg_path, sizeof cfg_path, "%s", cfg ? cfg : settings_default_path());
    settings_defaults();
    /* Steam Deck (écran 1280×800) : plein écran, et filtre « lissé » (un seul passage, pixels réguliers à
     * l'échelle 3,33) ; settings.ini et la ligne de commande passent devant */
    if (deck) { settings.fullscreen = 1; settings.filter = FILTER_SMOOTH; }
    settings_load(cfg_path);
    /* RecompLauncher en mode Big Picture (télé, manette) : plein écran pour cette session, sans toucher au fichier */
    { const char *m = getenv("RECOMPLAUNCHER_MODE"); if (m && !strcmp(m, "bigpicture")) settings_override("fullscreen", "1"); }
    parse_options(argc, argv);
    settings_apply_audio();
    if (rt_cfg.verbose) fprintf(stderr, "[réglages] %s%s\n", cfg_path, deck ? " (Steam Deck)" : "");

    SDL_SetMainReady();
    if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_TIMER | SDL_INIT_AUDIO) != 0) {
        fprintf(stderr, "SDL : %s\n", SDL_GetError());
        return 0;
    }
    if (SDL_InitSubSystem(SDL_INIT_GAMECONTROLLER) != 0)  /* manettes : facultatives (SDL_CONTROLLERDEVICEADDED) */
        fprintf(stderr, "SDL : pas de manette (%s)\n", SDL_GetError());
    if (settings.window_scale > max_scale()) settings.window_scale = max_scale();
    game_h = settings.aspect_43 ? 240 : 200;
    /* OpenGL 3.3 core, sinon OpenGL ES 3.0 (GPU ARM : Raspberry Pi V3D, Mali Panfrost n'offrent qu'OpenGL 3.1
     * ou GLES 3). DTR_GLES=1 force GLES (essais). La fenêtre est recréée pour GLES : sous X11, SDL choisit
     * EGL ou GLX au moment de créer la fenêtre. */
    {
        const char *e = getenv("DTR_GLES");
        if (!(e && e[0] == '1') && !create_gl_window(0)) {
            fprintf(stderr, "OpenGL 3.3 indisponible (%s) : essai d'OpenGL ES 3.0\n", SDL_GetError());
        }
        if (!glctx && !create_gl_window(1)) {
            fprintf(stderr, "OpenGL 3.3 et OpenGL ES 3.0 indisponibles : %s\n", SDL_GetError());
            if (SDL_ShowSimpleMessageBox(SDL_MESSAGEBOX_ERROR, "Bud Tucker in Double Trouble (recomp)", TXT[TXT_NO_GL], NULL))
                fprintf(stderr, "%s\n(fenêtre d'erreur impossible : %s)\n", TXT[TXT_NO_GL], SDL_GetError());
            return 0;
        }
    }
    if (!gfx_init()) { fprintf(stderr, "initialisation du rendu OpenGL impossible\n"); return 0; }
    ovl_px = (uint32_t *)malloc((size_t)MENU_W * MENU_H * 4);
    if (!ovl_px) return 0;
    /* Plein écran : la fenêtre s'ouvre d'abord en fenêtre, et passe en plein écran une fois que le jeu tourne
     * sans à-coup (host_frame). Un plein écran pris dès la création pouvait rester figé sur sa première image
     * si le jeu se bloquait juste après (chargement d'une partie avec --charger) : écran noir jusqu'à F11. */
    if (settings.fullscreen) { settings.fullscreen = 0; apply_display(); settings.fullscreen = 1; full_wait = 1; }
    else apply_display();
    init_mods();
    hds_init();
    crash_install();                                      /* rapport si le jeu plante (debug.crash_report) */
    menu_draw_toast(ovl_px, TXT[TXT_F12]);
    gfx_set_overlay(ovl_px, MENU_W, MENU_H);
    SDL_ShowCursor(SDL_DISABLE);                         /* le jeu dessine son propre curseur */
    {
        SDL_AudioSpec want, got;
        SDL_zero(want);
        want.freq = AUDIO_RATE; want.format = AUDIO_S16SYS; want.channels = 2; want.samples = 1024;
        want.callback = audio_cb;
        adev = SDL_OpenAudioDevice(NULL, 0, &want, &got, 0);
        if (adev) SDL_PauseAudioDevice(adev, 0);
        else fprintf(stderr, "SDL : pas de sortie audio (%s)\n", SDL_GetError());
    }
    freq = SDL_GetPerformanceFrequency();
    t0 = toast_t0 = SDL_GetPerformanceCounter();
    return 1;
}

void host_shutdown(void) {
    if (adev) SDL_CloseAudioDevice(adev);
    hds_shutdown();
    gfx_shutdown();
    hd_reset();
    mods_shutdown();
    free(ovl_px);
    if (glctx) SDL_GL_DeleteContext(glctx);
    if (win) SDL_DestroyWindow(win);
    SDL_Quit();
}

uint64_t host_time_us(void) {
    return (SDL_GetPerformanceCounter() - t0) * 1000000u / freq;
}

/* ------------------------------------------------------------------ image */
/* Rien n'est dessiné ni présenté quand la fenêtre est réduite ou cachée, ni quand l'écran du jeu (pixels et
 * palette) n'a pas changé depuis la dernière image présentée : un écran fixe ne coûte presque rien. */
void host_frame(void) {
    static uint32_t px[320 * 200];
    static uint8_t mask[320 * 200];
    static uint8_t last_fb[320 * 200], last_dac[768];
    uint32_t pal[256];
    const uint8_t *src = M + VGA_BASE;
    float toast = 0;
    int i, hd_on = 0, panel_on = 0, nspr;
    HdFrame hf = {0};
    if (full_wait) {                                      /* plein écran du démarrage : voir host_init */
        static uint64_t last, smooth;
        uint64_t now = SDL_GetPerformanceCounter();
        smooth = last && now - last < freq / 10 ? smooth + 1 : 0;
        last = now;
        if (smooth >= FULL_SMOOTH) { full_wait = 0; apply_display(); }
    }
    if (hds_poll()) redraw = 1;                           /* une image de sprites HD vient d'être chargée */
    if (SDL_GetWindowFlags(win) & (SDL_WINDOW_MINIMIZED | SDL_WINDOW_HIDDEN)) { redraw = 1; return; }
    if (zones_held) {                                     /* cadres redessinés seulement si les zones ou la fenêtre changent */
        Zone z[ZONES_MAX];
        int n;
        n = zones_read(z, ZONES_MAX);
        if (redraw || n != zones_n || memcmp(z, zones_last, (size_t)n * sizeof *z)) {
            int w, h;
            float k, kx, ky;
            GfxRect g, o;
            out_size(&w, &h, &k);
            g = gfx_fit(w, h, 320, game_h); o = gfx_fit(w, h, 4, 3);
            kx = (float)MENU_W / (float)o.w; ky = (float)MENU_H / (float)o.h;
            menu_draw_zones(ovl_px, z, n, (g.x - o.x) * kx, (g.y - o.y) * ky, g.w * kx / 320.f, g.h * ky / 200.f);
            gfx_set_overlay(ovl_px, MENU_W, MENU_H);
            memcpy(zones_last, z, (size_t)n * sizeof *z); zones_n = n;
            toast_t0 = 0;
            redraw = 1;
        }
    }
    if (!redraw && !toast_t0 && !fade_t0 && !memcmp(last_fb, src, sizeof last_fb) && !memcmp(last_dac, vga_dac, sizeof last_dac))
        return;
    redraw = 0;
    memcpy(last_fb, src, sizeof last_fb);
    memcpy(last_dac, vga_dac, sizeof last_dac);
    for (i = 0; i < 256; i++) {
        uint32_t r = vga_dac[i * 3] & 63, g = vga_dac[i * 3 + 1] & 63, b = vga_dac[i * 3 + 2] & 63;
        pal[i] = 0xff000000u | (r << 2 | r >> 4) << 16 | (g << 2 | g >> 4) << 8 | (b << 2 | b >> 4);
    }
    if (settings.filter != FILTER_CRT && hd_compose(src, vga_dac, mask, &hf)) {
        if (hf.active && hf.set_id != hd_loaded_id) { hd_loaded_id = hf.set_id; hd_loaded_ok = load_hd_set(&hf); }
        hd_on = hf.active && hd_loaded_ok;
        if (hf.nruns && hf.panel_id != panel_loaded_id) { panel_loaded_id = hf.panel_id; load_panels(&hf); }
        panel_on = hf.nruns > 0;
        if (!hd_on && panel_on)                           /* décor non affiché en HD : seulement la barre */
            for (i = 0; i < HD_PANEL_Y0 * 320; i++) mask[i] = 255;
    }
    if (!hd_on && !panel_on) memset(mask, 255, sizeof mask);
    nspr = hds_compose(src, vga_dac, mask, hd_on ? hf.bg : NULL, hf.bg_stride,
                       settings.filter != FILTER_CRT && settings.hd_pack && settings.hd_sprites);
    if (hd_on || panel_on || nspr) for (i = 0; i < 320 * 200; i++) px[i] = (pal[src[i]] & 0xffffffu) | (uint32_t)mask[i] << 24;
    else for (i = 0; i < 320 * 200; i++) px[i] = pal[src[i]];
    gfx_set_game(px, 320, 200);
    gfx_hd_frame(hd_on, hd_on ? hf.parts : 0, hd_on ? hf.offset : 0, hd_on ? hf.tint : NULL);
    {
        GfxRun runs[GFX_PANEL_RUNS];
        int n = panel_on ? hf.nruns : 0;
        for (i = 0; i < n && i < GFX_PANEL_RUNS; i++) {
            runs[i].y0 = hf.runs[i].y0; runs[i].y1 = hf.runs[i].y1;
            runs[i].sheet = hf.runs[i].sheet; runs[i].src_y = hf.runs[i].src_y;
        }
        gfx_panel_frame(n, runs, n ? hf.panel_tint : NULL);
    }
    if (toast_t0) {                                       /* bulle « F12 : réglages » : 4 s, puis fondu d'1 s */
        double t = (double)(SDL_GetPerformanceCounter() - toast_t0) / (double)freq;
        if (t >= 5.0) toast_t0 = 0;
        else toast = t < 4.0 ? 1.f : (float)(5.0 - t);
    }
    if (fade_t0) {                                        /* F10 : fondu de l'image d'avant vers la nouvelle */
        double t = (double)(SDL_GetPerformanceCounter() - fade_t0) / (double)freq;
        if (t >= FADE_S) fade_t0 = 0;
        gfx_snapshot_alpha(fade_t0 ? (float)(1.0 - t / FADE_S) : 0.f);
    }
    present(0, zones_held || help_held ? 1.f : toast);
}

void host_toast(const char *msg) {
    if (!ovl_px) return;
    menu_draw_toast(ovl_px, msg);
    gfx_set_overlay(ovl_px, MENU_W, MENU_H);
    toast_t0 = SDL_GetPerformanceCounter() - freq * 5 / 2;   /* bulle : 1,5 s, puis fondu d'1 s */
    redraw = 1;
}

/* carte d'aide des boutons de la manette : 5 s à la première manette de la session (un appui la ferme),
 * ou tant que Select est maintenu ; le jeu continue dessous */
static Uint32 back_down;                    /* Select enfoncé depuis (SDL_GetTicks), 0 : relâché */

static void pad_help(int held) {
    if (!ovl_px) return;
    menu_draw_pad_help(ovl_px);
    gfx_set_overlay(ovl_px, MENU_W, MENU_H);
    zones_held = 0;
    help_held = held; help_auto = !held;
    toast_t0 = held ? 0 : SDL_GetPerformanceCounter();    /* 4 s, puis fondu d'1 s, comme la bulle F12 */
    redraw = 1;
}

static void pad_help_hide(void) {
    if (help_held || (help_auto && toast_t0)) { toast_t0 = 0; redraw = 1; }
    help_held = help_auto = 0;
}

/* F10 : pack HD activé / désactivé en jeu (même réglage que « Pack HD (mods) » dans F12), avec un fondu */
static void toggle_hd(void) {
    int w, h;
    float k;
    if (!menu_hd_available) { host_toast(TXT[TXT_NO_HD]); return; }
    out_size(&w, &h, &k);
    if (settings.filter != FILTER_CRT && gfx_snapshot(w, h, settings.filter, game_h)) fade_t0 = SDL_GetPerformanceCounter();
    settings.hd_pack ^= 1;
    hd_set_enabled(settings.hd_pack && settings.hd_decors);
    hd_set_panel_enabled(settings.hd_pack && settings.hd_panel);
    settings_save(cfg_path);
    host_toast(TXT[settings.hd_pack ? TXT_HD_ON : TXT_HD_OFF]);
}

/* F11, Alt+Entrée ou croix haut de la manette : plein écran ↔ fenêtre, retenu dans settings.ini */
static void toggle_fullscreen(void) {
    settings.fullscreen = !(SDL_GetWindowFlags(win) & SDL_WINDOW_FULLSCREEN_DESKTOP);
    full_wait = 0;
    apply_display();
    settings_save(cfg_path);
}

/* ------------------------------------------------------------------ menu de réglages (modal : le jeu est en pause) */
static int is_fullscreen_key(const SDL_KeyboardEvent *k) {
    return k->keysym.scancode == SDL_SCANCODE_F11 ||
           ((k->keysym.scancode == SDL_SCANCODE_RETURN || k->keysym.scancode == SDL_SCANCODE_KP_ENTER) && (k->keysym.mod & KMOD_ALT));
}

static void menu_render(void) {
    menu_draw(ovl_px);
    gfx_set_overlay(ovl_px, MENU_W, MENU_H);
    present(0.55f, 1.f);                                  /* dernière image du jeu, figée, sous un voile */
}

/* « Signaler un bug » validé : capture de l'image telle qu'avant le menu, puis dossier du rapport */
static void write_report(void) {
    int w, h, ok = 0;
    float k;
    uint8_t *rgb;
    const char *dir;
    out_size(&w, &h, &k);
    rgb = w > 0 && h > 0 ? (uint8_t *)malloc((size_t)w * h * 3) : NULL;
    if (rgb) ok = gfx_capture(w, h, settings.filter, game_h, rgb);
    dir = report_write(menu_report_type(), menu_report_comment(), ok ? rgb : NULL, w, h, NULL);
    free(rgb);
    menu_report_done(dir);
}

static void open_folder(const char *dir) {
    char url[800];
    size_t i, n;
    if (!dir || !*dir) return;
    n = (size_t)snprintf(url, sizeof url, "file:///%s", dir);
    for (i = 0; i < n && i < sizeof url; i++) if (url[i] == '\\') url[i] = '/';
    SDL_OpenURL(url);
}

static void menu_modal(void) {
    uint64_t start = SDL_GetPerformanceCounter();
    int open = 1, dirty = 1, pmx = -1, pmy = -1;
    SDL_Event e;
    {
        int sw, sh, uw, uh;
        float k = px_ratio();
        screen_size(&sw, &sh, &uw, &uh);
        menu_open((int)(sw * k), (int)(sh * k), (int)(uw * k), (int)(uh * k));
    }
    toast_t0 = 0;
    zones_held = 0;
    help_held = help_auto = 0; back_down = 0;     /* carte d'aide de la manette fermée */
    host_audio_lock(); audio_hold = 1; host_audio_unlock();
    SDL_ShowCursor(SDL_ENABLE);
    SDL_StartTextInput();                                 /* commentaire du rapport de bug */
    while (open && !host_quit) {
        int r = 0;
        while (SDL_PollEvent(&e)) {
            switch (e.type) {
            case SDL_QUIT: host_quit = 1; break;
            case SDL_KEYDOWN: {
                SDL_Scancode s = e.key.keysym.scancode;
                dirty = 1;
                input_from(0);
                if (is_fullscreen_key(&e.key)) { settings.fullscreen ^= 1; r |= MENU_DISPLAY; break; }
                if (menu_text_wanted() && (s == SDL_SCANCODE_SPACE || s == SDL_SCANCODE_KP_2 || s == SDL_SCANCODE_KP_4 ||
                                           s == SDL_SCANCODE_KP_6 || s == SDL_SCANCODE_KP_8))
                    break;                                 /* saisie : le caractère arrive par SDL_TEXTINPUT */
                switch (s) {
                case SDL_SCANCODE_F12: if (!e.key.repeat) r |= MENU_CLOSE; break;
                case SDL_SCANCODE_ESCAPE:                      /* page du rapport : retour ; sinon fermeture */
                    if (!e.key.repeat) { int k = menu_key(MK_BACK); r |= k; if (k & MENU_CLOSE) swallow_esc_up = 1; }
                    break;
                case SDL_SCANCODE_BACKSPACE: r |= menu_key(MK_ERASE); break;
                case SDL_SCANCODE_UP: case SDL_SCANCODE_KP_8: r |= menu_key(MK_UP); break;
                case SDL_SCANCODE_DOWN: case SDL_SCANCODE_KP_2: r |= menu_key(MK_DOWN); break;
                case SDL_SCANCODE_TAB: r |= menu_key(e.key.keysym.mod & KMOD_SHIFT ? MK_PREV_TAB : MK_NEXT_TAB); break;
                case SDL_SCANCODE_PAGEUP: r |= menu_key(MK_PREV_TAB); break;
                case SDL_SCANCODE_PAGEDOWN: r |= menu_key(MK_NEXT_TAB); break;
                case SDL_SCANCODE_LEFT: case SDL_SCANCODE_KP_4: r |= menu_key(MK_LEFT); break;
                case SDL_SCANCODE_RIGHT: case SDL_SCANCODE_KP_6: r |= menu_key(MK_RIGHT); break;
                case SDL_SCANCODE_HOME: r |= menu_key(MK_HOME); break;
                case SDL_SCANCODE_END: r |= menu_key(MK_END); break;
                case SDL_SCANCODE_RETURN: case SDL_SCANCODE_KP_ENTER: case SDL_SCANCODE_SPACE:
                    if (!e.key.repeat) r |= menu_key(MK_OK);
                    break;
                default: break;
                }
                break;
            }
            case SDL_MOUSEMOTION:
                menu_mouse_pos(e.motion.x, e.motion.y, &pmx, &pmy);
                r |= menu_mouse(pmx, pmy, 0, 0, 0); dirty = 1;
                break;
            case SDL_MOUSEBUTTONDOWN: case SDL_MOUSEBUTTONUP:
                input_from(0);
                menu_mouse_pos(e.button.x, e.button.y, &pmx, &pmy);
                if (e.button.button == SDL_BUTTON_LEFT)
                    r |= menu_mouse(pmx, pmy, e.type == SDL_MOUSEBUTTONDOWN, e.type == SDL_MOUSEBUTTONUP, 0);
                else if (e.button.button == SDL_BUTTON_RIGHT && e.type == SDL_MOUSEBUTTONDOWN) r |= menu_key(MK_BACK);
                dirty = 1;
                break;
            case SDL_MOUSEWHEEL:                               /* agit sur la rangée survolée */
                if (e.wheel.y) r |= menu_mouse(pmx, pmy, 0, 0, e.wheel.y > 0 ? 1 : -1);
                dirty = 1;
                break;
            case SDL_WINDOWEVENT: dirty = 1; break;
            case SDL_TEXTINPUT: menu_text(e.text.text); dirty = 1; break;
            case SDL_CONTROLLERDEVICEADDED: pad_open(e.cdevice.which); break;
            case SDL_CONTROLLERDEVICEREMOVED: pad_close(e.cdevice.which); break;
            case SDL_CONTROLLERBUTTONDOWN:
                input_from(1);
                switch (e.cbutton.button) {
                case SDL_CONTROLLER_BUTTON_A: r |= menu_key(MK_OK); break;
                case SDL_CONTROLLER_BUTTON_X: r |= menu_key(MK_ERASE); break;   /* comme Retour arrière */
                case SDL_CONTROLLER_BUTTON_B: r |= menu_key(MK_BACK); break;
                case SDL_CONTROLLER_BUTTON_LEFTSHOULDER: r |= menu_key(MK_PREV_TAB); break;
                case SDL_CONTROLLER_BUTTON_RIGHTSHOULDER: r |= menu_key(MK_NEXT_TAB); break;
                case SDL_CONTROLLER_BUTTON_START: r |= MENU_CLOSE; break;
                default: break;
                }
                dirty = 1;
                break;
            default: break;
            }
        }
        r |= pad_menu_dir(&dirty);
        if (r & MENU_REPORT) { write_report(); dirty = 1; }
        if (r & MENU_OPEN_DIR) open_folder(menu_report_dir());
        if (r & MENU_DISPLAY) apply_display();
        if (r & MENU_QUIT) host_quit = 1;
        if (r & MENU_CLOSE) open = 0;
        if (dirty && open) { menu_render(); dirty = 0; }
        SDL_Delay(8);
    }
    SDL_StopTextInput();
    settings_save(cfg_path);
    SDL_ShowCursor(SDL_DISABLE);
    host_audio_lock(); audio_hold = 0; host_audio_unlock();
    mb = 0; memset(press_until, 0, sizeof press_until);
    redraw = 1;
    t0 += SDL_GetPerformanceCounter() - start;            /* le temps du jeu ne s'est pas écoulé pendant le menu */
}

/* ------------------------------------------------------------------ roulette des verbes (manette : Y maintenu) */
/* Le jeu est en pause pendant la roulette. Le verbe choisi est donné au jeu par son propre chemin : verbe
 * précédent écrit dans ADR_VERBE, puis un clic droit simulé, que le jeu traite comme celui de la souris
 * (verbe suivant, figé, phrase en cours abandonnée). S'il refuse le clic (réplique en cours…), l'ancien verbe
 * est remis. Noms des verbes : lignes 2 à 10 de INFOBAR.TXT (INFOBRGR.TXT en allemand), celui du jeu ou d'un mod. */
#define VERBS 9
static char verb_name[VERBS][48];
static int verbs_read = -1;                 /* -1 : INFOBAR.TXT pas encore lu ; 0 : illisible */
static struct { uint32_t prev, old; uint64_t check; } verb_wait;   /* clic simulé en attente de vérification */

/* lettres accentuées des fichiers texte du jeu : page de code 850 (852 pour la version polonaise) */
static uint32_t dos_char(uint8_t c) {
#ifdef DTR_VER_PL
    static const uint8_t from[] = {0xa5, 0xa4, 0x86, 0x8f, 0xa9, 0xa8, 0x88, 0x9d, 0xe4, 0xe3, 0xa2, 0xe0, 0x98, 0x97, 0xab, 0x8d, 0xbe, 0xbd};
    static const uint16_t to[] = {0x105, 0x104, 0x107, 0x106, 0x119, 0x118, 0x142, 0x141, 0x144, 0x143, 0xf3, 0xd3, 0x15b, 0x15a, 0x17a, 0x179, 0x17c, 0x17b};
#else
    static const uint8_t from[] = {0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8e, 0x90, 0x93, 0x94, 0x96, 0x97, 0x99, 0x9a, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xe1};
    static const uint16_t to[] = {0xc7, 0xfc, 0xe9, 0xe2, 0xe4, 0xe0, 0xe7, 0xea, 0xeb, 0xe8, 0xef, 0xee, 0xc4, 0xc9, 0xf4, 0xf6, 0xfb, 0xf9, 0xd6, 0xdc, 0xe1, 0xed, 0xf3, 0xfa, 0xf1, 0xd1, 0xdf};
#endif
    size_t i;
    if (c < 0x80) return c;
    for (i = 0; i < sizeof from; i++) if (from[i] == c) return to[i];
    return '?';
}

static int verbs_load(void) {
    char path[600], line[128];
    FILE *f;
    int n = -1;                                           /* la première ligne du fichier est vide */
    /* INFOBRGR.TXT : nom du fichier sur le CD allemand (mêmes lignes) */
    if ((!dos_map_path("INFOBAR.TXT", path, sizeof path, 0) && !dos_map_path("INFOBRGR.TXT", path, sizeof path, 0)) ||
        !(f = fopen(path, "rb"))) {
        fprintf(stderr, "[manette] INFOBAR.TXT introuvable : pas de roulette des verbes\n");
        return 0;
    }
    while (n < VERBS && fgets(line, sizeof line, f)) {
        if (n >= 0) {
            char *o = verb_name[n], *end = o + sizeof verb_name[n] - 3;
            const char *s;
            size_t k = strcspn(line, "\r\n");
            line[k] = 0;
            while (k > 0 && (line[k - 1] == ' ' || line[k - 1] == '-')) line[--k] = 0;   /* « Idź do - » (PL) */
            for (s = line; *s && o < end; s++) {
                uint32_t u = dos_char((uint8_t)*s);
                if (u < 0x80) *o++ = (char)u;
                else { *o++ = (char)(0xc0 | u >> 6); *o++ = (char)(0x80 | (u & 63)); }
            }
            *o = 0;
        }
        n++;
    }
    fclose(f);
    if (n < VERBS) fprintf(stderr, "[manette] %s : verbes illisibles\n", path);
    return n == VERBS;
}

static void wheel_modal(void) {
    uint64_t start = SDL_GetPerformanceCounter();
    const char *names[VERBS];
    int i, sel = -1, shown = -2, cur, open = 1, ok = 0;
    SDL_Event e;
    if (verbs_read < 0) verbs_read = verbs_load();
    if (!verbs_read) return;
    for (i = 0; i < VERBS; i++) names[i] = verb_name[i];
    cur = (int)RD32(ADR_VERBE);
    if (cur < 0 || cur >= VERBS) cur = -1;
    toast_t0 = 0;
    zones_held = 0;
    help_held = help_auto = 0; back_down = 0;     /* carte d'aide de la manette fermée */
    host_audio_lock(); audio_hold = 1; host_audio_unlock();
    while (open && !host_quit) {
        while (SDL_PollEvent(&e)) {
            switch (e.type) {
            case SDL_QUIT: host_quit = 1; break;
            case SDL_WINDOWEVENT: shown = -2; break;
            case SDL_CONTROLLERDEVICEREMOVED: pad_close(e.cdevice.which); if (!pad) open = 0; break;
            case SDL_CONTROLLERBUTTONUP: if (e.cbutton.button == SDL_CONTROLLER_BUTTON_Y) { open = 0; ok = 1; } break;
            case SDL_CONTROLLERBUTTONDOWN:                 /* croix : verbe précédent / suivant sur le cercle */
                switch (e.cbutton.button) {
                case SDL_CONTROLLER_BUTTON_B: open = 0; break;
                case SDL_CONTROLLER_BUTTON_DPAD_LEFT: case SDL_CONTROLLER_BUTTON_DPAD_UP:
                    sel = sel < 0 ? (cur < 0 ? 0 : cur) : (sel + VERBS - 1) % VERBS; break;
                case SDL_CONTROLLER_BUTTON_DPAD_RIGHT: case SDL_CONTROLLER_BUTTON_DPAD_DOWN:
                    sel = sel < 0 ? (cur < 0 ? 0 : cur) : (sel + 1) % VERBS; break;
                default: break;
                }
                break;
            default: break;
            }
        }
        if (pad) {                                        /* stick gauche : le verbe dans sa direction */
            float x = SDL_GameControllerGetAxis(pad, SDL_CONTROLLER_AXIS_LEFTX) / 32767.f;
            float y = SDL_GameControllerGetAxis(pad, SDL_CONTROLLER_AXIS_LEFTY) / 32767.f;
            if (x * x + y * y > 0.25f) {
                double deg = atan2(y, x) * 180.0 / 3.14159265358979 + 90.0;   /* 0 en haut, sens horaire */
                sel = (int)floor(deg / (360.0 / VERBS) + 0.5 + VERBS) % VERBS;
            }
        }
        if (sel != shown && open) {
            menu_draw_wheel(ovl_px, names, VERBS, sel, cur);
            gfx_set_overlay(ovl_px, MENU_W, MENU_H);
            present(0.35f, 1.f);
            shown = sel;
        }
        SDL_Delay(8);
    }
    host_audio_lock(); audio_hold = 0; host_audio_unlock();
    redraw = 1;
    t0 += SDL_GetPerformanceCounter() - start;            /* le temps du jeu ne s'est pas écoulé */
    if (ok && sel >= 0) {
        verb_wait.old = RD32(ADR_VERBE);
        verb_wait.prev = (uint32_t)(sel + VERBS - 1) % VERBS;
        WR32(ADR_VERBE, verb_wait.prev);
        press_until[1] = host_time_us() + 80000;          /* clic droit */
        verb_wait.check = host_time_us() + 250000;
    }
}

/* le jeu a-t-il pris le clic droit simulé ? Sinon, son verbe d'avant */
static void verb_check(void) {
    if (!verb_wait.check || host_time_us() < verb_wait.check) return;
    if (RD32(ADR_VERBE) == verb_wait.prev) WR32(ADR_VERBE, verb_wait.old);
    verb_wait.check = 0;
}

/* LB / RB : curseur posé sur l'inventaire de la barre d'actions (flèches et 2 × 3 cases, mêmes places dans
 * toutes les versions) ; le clic reste à faire avec A */
static void pad_inventory(int dir) {
    static const int px[8] = {205, 228, 262, 296, 228, 262, 296, 205}, py[8] = {160, 162, 162, 162, 188, 188, 188, 190};
    int i, k = -1;
    for (i = 0; i < 8; i++) if (mx == px[i] && my == py[i]) k = i;
    k = k < 0 ? (dir > 0 ? 1 : 6) : (k + 8 + dir) % 8;
    mx = px[k]; my = py[k];
}

/* ------------------------------------------------------------------ manette en jeu (voir plus haut) */
/* X et la gâchette gauche font comme Espace : zones cliquables tant qu'ils sont tenus, et la touche Espace pour le
 * jeu, qui s'en sert pour passer la réplique en cours (d'une scène à l'autre) */
static void pad_space(int down) {
    if (help_held) return;
    if (settings.hotspots && down != zones_held) { zones_held = down; zones_n = -1; redraw = 1; }
    key_push(down ? 0x39 : 0xB9);
}

static void pad_button(const SDL_ControllerButtonEvent *b) {
    int down = b->state == SDL_PRESSED, bit;
    if (down) input_from(1);
    if (down && help_auto && b->button != SDL_CONTROLLER_BUTTON_BACK) pad_help_hide();   /* un appui ferme l'aide */
    switch (b->button) {
    case SDL_CONTROLLER_BUTTON_A: bit = 1; break;
    case SDL_CONTROLLER_BUTTON_B: bit = 2; break;
    case SDL_CONTROLLER_BUTTON_X: pad_space(down); return;
    case SDL_CONTROLLER_BUTTON_Y: if (down) wheel_modal(); return;
    case SDL_CONTROLLER_BUTTON_LEFTSHOULDER: if (down) pad_inventory(-1); return;
    case SDL_CONTROLLER_BUTTON_RIGHTSHOULDER: if (down) pad_inventory(1); return;
    case SDL_CONTROLLER_BUTTON_START: if (down) menu_modal(); return;
    /* croix : les touches de fonction du jeu, pour jouer sans clavier ; gauche reste libre */
    case SDL_CONTROLLER_BUTTON_DPAD_UP: if (down) toggle_fullscreen(); return;            /* F11 */
    case SDL_CONTROLLER_BUTTON_DPAD_DOWN:                                                 /* F2 : sous-titres, géré par le jeu */
        if (down) { uint8_t sc = pc_scancode(SDL_SCANCODE_F2); key_push(sc); key_push((uint8_t)(sc | 0x80)); }
        return;
    case SDL_CONTROLLER_BUTTON_DPAD_RIGHT: if (down) toggle_hd(); return;                 /* F10 */
    case SDL_CONTROLLER_BUTTON_BACK:                    /* appui court : Échap ; maintenu : carte d'aide */
        if (down) { back_down = SDL_GetTicks() | 1; return; }
        if (help_held) pad_help_hide();
        else if (back_down) { key_push(0x01); key_push(0x81); }
        back_down = 0;
        return;
    default: return;
    }
    if (down) { pad_mb |= bit; press_until[bit >> 1] = host_time_us() + 80000; }
    else pad_mb &= ~bit;
}

/* gâchette gauche (LT, L2, ZL), comme X ou Espace (pad_space). C'est un axe : seuils différents à l'appui et au
 * relâchement, pour ne pas clignoter à mi-course */
static int lt_down;
static void pad_trigger(const SDL_ControllerAxisEvent *a) {
    int down;
    if (a->axis != SDL_CONTROLLER_AXIS_TRIGGERLEFT) return;
    down = a->value > 16000 ? 1 : a->value < 8000 ? 0 : lt_down;
    if (down == lt_down) return;
    lt_down = down;
    if (down) { input_from(1); if (help_auto) pad_help_hide(); }
    pad_space(down);
}

/* curseur : vitesse des sticks × temps écoulé depuis le dernier appel (la croix sert aux touches de fonction) */
static void pad_move(void) {
    uint64_t now = host_time_us();
    float dt = pad_t && now > pad_t ? (float)(now - pad_t) / 1e6f : 0, lx, ly, n, vx, vy;
    pad_t = now;
    if (!pad || dt <= 0) return;
    if (dt > 0.05f) dt = 0.05f;
    lx = pad_axis(SDL_CONTROLLER_AXIS_LEFTX); ly = pad_axis(SDL_CONTROLLER_AXIS_LEFTY);
    n = sqrtf(lx * lx + ly * ly);                         /* vitesse en n² : précis près du centre */
    vx = lx * n * PAD_FAST + pad_axis(SDL_CONTROLLER_AXIS_RIGHTX) * PAD_SLOW;
    vy = ly * n * PAD_FAST + pad_axis(SDL_CONTROLLER_AXIS_RIGHTY) * PAD_SLOW;
    if (vx == 0 && vy == 0) return;
    if ((int)pad_x != mx || (int)pad_y != my) { pad_x = mx + 0.5f; pad_y = my + 0.5f; }   /* la souris a bougé */
    pad_x += vx * dt; pad_y += vy * dt;
    if (pad_x < 0) pad_x = 0; if (pad_x > 319.99f) pad_x = 319.99f;
    if (pad_y < 0) pad_y = 0; if (pad_y > 199.99f) pad_y = 199.99f;
    mx = (int)pad_x; my = (int)pad_y;
}

/* ------------------------------------------------------------------ événements */
void host_pump(void) {
    SDL_Event e;
    while (SDL_PollEvent(&e)) {
        switch (e.type) {
        case SDL_QUIT: host_quit = 1; break;
        case SDL_CONTROLLERDEVICEADDED: pad_open(e.cdevice.which); break;
        case SDL_CONTROLLERDEVICEREMOVED: pad_close(e.cdevice.which); break;
        case SDL_CONTROLLERBUTTONDOWN: case SDL_CONTROLLERBUTTONUP: pad_button(&e.cbutton); break;
        case SDL_CONTROLLERAXISMOTION: pad_trigger(&e.caxis); break;
        case SDL_WINDOWEVENT:                             /* exposée, redimensionnée, restaurée… */
            if (e.window.event == SDL_WINDOWEVENT_FOCUS_LOST) zones_held = 0;   /* Espace relâché hors de la fenêtre */
            redraw = 1;
            break;
        case SDL_MOUSEMOTION: game_mouse(e.motion.x, e.motion.y); break;
        case SDL_MOUSEBUTTONDOWN: case SDL_MOUSEBUTTONUP: {
            int bit = e.button.button == SDL_BUTTON_LEFT ? 1 : e.button.button == SDL_BUTTON_RIGHT ? 2 : 4;
            game_mouse(e.button.x, e.button.y);
            if (e.type == SDL_MOUSEBUTTONDOWN) input_from(0);
            if (e.type == SDL_MOUSEBUTTONDOWN) { mb |= bit; press_until[bit >> 1] = host_time_us() + 80000; }
            else mb &= ~bit;
            break;
        }
        case SDL_KEYDOWN: case SDL_KEYUP: {
            uint8_t sc;
            if (e.type == SDL_KEYDOWN) input_from(0);
            if (e.type == SDL_KEYDOWN && is_fullscreen_key(&e.key)) {
                toggle_fullscreen();
                break;
            }
            if (e.key.keysym.scancode == SDL_SCANCODE_F10) {   /* le jeu ne s'en sert qu'en mode débogage */
                if (e.type == SDL_KEYDOWN && !e.key.repeat) toggle_hd();
                break;
            }
            if (e.key.keysym.scancode == SDL_SCANCODE_F12) {
                if (e.type == SDL_KEYDOWN && !e.key.repeat) menu_modal();
                break;
            }
            /* Espace : zones cliquables tant qu'elle est tenue ; elle va aussi au jeu, qui s'en sert pour passer la
             * réplique en cours (d'une scène à l'autre) */
            if (e.key.keysym.scancode == SDL_SCANCODE_SPACE && settings.hotspots &&
                (e.type == SDL_KEYDOWN) != zones_held) { zones_held = e.type == SDL_KEYDOWN; zones_n = -1; redraw = 1; }
            if (e.type == SDL_KEYUP && e.key.keysym.scancode == SDL_SCANCODE_ESCAPE && swallow_esc_up) {
                swallow_esc_up = 0;
                break;
            }
            sc = pc_scancode(e.key.keysym.scancode);
            if (sc)
                key_push(e.type == SDL_KEYDOWN ? sc : (uint8_t)(sc | 0x80));
            break;
        }
        default: break;
        }
    }
    pad_move();
    if (back_down && !help_held && SDL_GetTicks() - back_down >= 350) pad_help(1);
    if (help_pending) { help_pending = 0; pad_help(0); }
    verb_check();
    if (mx < 0) mx = 0; if (mx > 319) mx = 319;
    if (my < 0) my = 0; if (my > 199) my = 199;
}

void host_sleep_us(uint64_t us) { SDL_Delay((Uint32)((us + 999) / 1000)); }   /* un peu en retard plutôt qu'en avance */

void host_mouse(int *x, int *y, int *b) {
    uint64_t now = host_time_us();
    int i, held = mb | pad_mb;
    for (i = 0; i < 3; i++) if (now < press_until[i]) held |= 1 << i;
    *x = mx; *y = my; *b = held;
}
