/* Hôte SDL2 : fenêtre, temps réel, souris, clavier.
 *   --echelle N    taille de la fenêtre (défaut 3 → 960×720)
 *   --plein        démarre en plein écran
 * F11 ou Alt+Entrée : plein écran ; fermer la fenêtre : quitter.
 * L'image 320×200 est affichée au format 4:3 (pixels plus hauts que larges, comme sur un écran VGA). */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define SDL_MAIN_HANDLED
#include <SDL.h>
#include "cpu.h"
#include "rt.h"

int host_quit;
static SDL_Window *win;
static SDL_Renderer *ren;
static SDL_Texture *tex;
static SDL_AudioDeviceID adev;
static uint64_t t0, freq;
static int mx = 160, my = 100, mb;
static uint64_t press_until[3];             /* un appui reste visible au moins 80 ms : le jeu lit l'état des boutons à chaque image */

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

/* ------------------------------------------------------------------ son */
static void SDLCALL audio_cb(void *user, Uint8 *stream, int len) {
    (void)user;
    audio_mix((int16_t *)stream, len / 4);
}
void host_audio_lock(void) { if (adev) SDL_LockAudioDevice(adev); }
void host_audio_unlock(void) { if (adev) SDL_UnlockAudioDevice(adev); }

/* ------------------------------------------------------------------ cycle de vie */
int host_init(int argc, char **argv) {
    int i, scale = 3, full = 0;
    for (i = 1; i < argc; i++) {
        if (!strcmp(argv[i], "--echelle") && i + 1 < argc) scale = atoi(argv[i + 1]);
        else if (!strcmp(argv[i], "--plein")) full = 1;
    }
    if (scale < 1) scale = 1;
    SDL_SetMainReady();
    if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_TIMER | SDL_INIT_AUDIO) != 0) {
        fprintf(stderr, "SDL : %s\n", SDL_GetError());
        return 0;
    }
    SDL_SetHint(SDL_HINT_RENDER_SCALE_QUALITY, "0");
    win = SDL_CreateWindow("Bud Tucker in Double Trouble (recomp)", SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED,
                           320 * scale, 240 * scale, SDL_WINDOW_RESIZABLE | (full ? SDL_WINDOW_FULLSCREEN_DESKTOP : 0));
    ren = win ? SDL_CreateRenderer(win, -1, SDL_RENDERER_ACCELERATED) : NULL;
    if (!ren) { fprintf(stderr, "SDL : %s\n", SDL_GetError()); return 0; }
    SDL_RenderSetLogicalSize(ren, 320, 240);            /* 4:3 ; souris convertie par SDL */
    tex = SDL_CreateTexture(ren, SDL_PIXELFORMAT_ARGB8888, SDL_TEXTUREACCESS_STREAMING, 320, 200);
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
    t0 = SDL_GetPerformanceCounter();
    return 1;
}

void host_shutdown(void) {
    if (adev) SDL_CloseAudioDevice(adev);
    if (tex) SDL_DestroyTexture(tex);
    if (ren) SDL_DestroyRenderer(ren);
    if (win) SDL_DestroyWindow(win);
    SDL_Quit();
}

uint64_t host_time_us(void) {
    return (SDL_GetPerformanceCounter() - t0) * 1000000u / freq;
}

/* ------------------------------------------------------------------ image */
void host_frame(void) {
    uint32_t pal[256];
    void *pixels;
    int pitch, x, y, i;
    for (i = 0; i < 256; i++) {
        uint32_t r = vga_dac[i * 3] & 63, g = vga_dac[i * 3 + 1] & 63, b = vga_dac[i * 3 + 2] & 63;
        pal[i] = 0xff000000u | (r << 2 | r >> 4) << 16 | (g << 2 | g >> 4) << 8 | (b << 2 | b >> 4);
    }
    if (SDL_LockTexture(tex, NULL, &pixels, &pitch) == 0) {
        const uint8_t *src = M + VGA_BASE;
        for (y = 0; y < 200; y++) {
            uint32_t *dst = (uint32_t *)((uint8_t *)pixels + y * pitch);
            for (x = 0; x < 320; x++) dst[x] = pal[src[y * 320 + x]];
        }
        SDL_UnlockTexture(tex);
    }
    SDL_SetRenderDrawColor(ren, 0, 0, 0, 255);
    SDL_RenderClear(ren);
    SDL_RenderCopy(ren, tex, NULL, NULL);
    SDL_RenderPresent(ren);
}

/* ------------------------------------------------------------------ événements */
void host_pump(void) {
    SDL_Event e;
    while (SDL_PollEvent(&e)) {
        switch (e.type) {
        case SDL_QUIT: host_quit = 1; break;
        case SDL_MOUSEMOTION:
            mx = e.motion.x; my = e.motion.y * 200 / 240;
            break;
        case SDL_MOUSEBUTTONDOWN: case SDL_MOUSEBUTTONUP: {
            int bit = e.button.button == SDL_BUTTON_LEFT ? 1 : e.button.button == SDL_BUTTON_RIGHT ? 2 : 4;
            mx = e.button.x; my = e.button.y * 200 / 240;
            if (e.type == SDL_MOUSEBUTTONDOWN) { mb |= bit; press_until[bit >> 1] = host_time_us() + 80000; }
            else mb &= ~bit;
            break;
        }
        case SDL_KEYDOWN: case SDL_KEYUP: {
            uint8_t sc;
            if (e.type == SDL_KEYDOWN && (e.key.keysym.scancode == SDL_SCANCODE_F11 ||
                (e.key.keysym.scancode == SDL_SCANCODE_RETURN && (e.key.keysym.mod & KMOD_ALT)))) {
                uint32_t fl = SDL_GetWindowFlags(win);
                SDL_SetWindowFullscreen(win, (fl & SDL_WINDOW_FULLSCREEN_DESKTOP) ? 0 : SDL_WINDOW_FULLSCREEN_DESKTOP);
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
    if (mx < 0) mx = 0; if (mx > 319) mx = 319;
    if (my < 0) my = 0; if (my > 199) my = 199;
}

void host_idle(void) { SDL_Delay(1); }

void host_mouse(int *x, int *y, int *b) {
    uint64_t now = host_time_us();
    int i, held = mb;
    for (i = 0; i < 3; i++) if (now < press_until[i]) held |= 1 << i;
    *x = mx; *y = my; *b = held;
}
