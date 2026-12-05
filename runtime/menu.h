/* Menu de réglages en surimpression (volumes, affichage) et fichier de réglages.
 * Indépendant de SDL : l'hôte fournit les touches et la souris, le menu dessine dans un tampon ARGB
 * de MENU_W × MENU_H pixels (4:3), que l'hôte affiche par-dessus l'image du jeu. */
#pragma once
#include <stdint.h>

#define MENU_W 960
#define MENU_H 720

enum { VOL_GENERAL, VOL_MUSIQUE, VOL_VOIX, VOL_BRUITAGES, VOL_COUNT };

typedef struct {
    int vol[VOL_COUNT];     /* 0..100 % (courbe perceptive appliquée au mixeur) */
    int plein_ecran;        /* 0/1 */
    int echelle;            /* taille de la fenêtre : 320 × echelle */
    int lissage;            /* 0 = pixels nets, 1 = filtrage bilinéaire */
    int format_43;          /* 1 = 320×200 étiré en 4:3 comme sur un écran VGA, 0 = pixels carrés */
} Settings;

extern Settings settings;

void settings_defaults(void);
int settings_load(const char *path);          /* 1 si lu */
int settings_save(const char *path);
void settings_apply_audio(void);              /* settings.vol → audio_volume / audio_master */

typedef enum { MK_UP, MK_DOWN, MK_LEFT, MK_RIGHT, MK_OK, MK_BACK, MK_HOME, MK_END } MenuKey;

/* ce que l'hôte doit faire après un événement */
enum { MENU_STAY = 0, MENU_CLOSE = 1, MENU_QUIT = 2, MENU_DISPLAY = 4 /* affichage à réappliquer */ };

void menu_open(int max_echelle);
int menu_key(MenuKey k);
/* souris en pixels du tampon du menu ; down/up : bouton gauche enfoncé / relâché pendant cet événement */
int menu_mouse(int x, int y, int down, int up, int wheel);
void menu_draw(uint32_t *px);                 /* MENU_W × MENU_H, ARGB non prémultiplié */
void menu_draw_toast(uint32_t *px, const char *text);   /* bulle discrète en bas à droite, fond transparent */
