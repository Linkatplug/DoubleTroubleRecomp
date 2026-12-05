/* Rendu OpenGL 3.3 : image du jeu filtrée par shaders (net, lissé, xBR, CRT) + surimpression du menu.
 * Le contexte GL doit être courant avant gfx_init (créé par l'hôte). Shaders écrits pour ce projet. */
#pragma once
#include <stdint.h>

typedef struct { int x, y, w, h; } GfxRect;   /* origine en haut à gauche, en pixels de sortie */

int gfx_init(void);                              /* 0 si OpenGL 3.3 indisponible ou shader invalide */
void gfx_shutdown(void);
void gfx_set_game(const uint32_t *argb, int w, int h);      /* image du jeu, 0xAARRGGBB (alpha 0 : décor HD visible) */
void gfx_set_overlay(const uint32_t *argb, int w, int h);   /* surimpression, alpha non prémultiplié */
GfxRect gfx_fit(int out_w, int out_h, int aspect_w, int aspect_h);   /* plus grand rectangle centré à ce format */
/* dessine une image complète (sans échange de tampons) :
 * game_aspect_h = 240 (4:3) ou 200 (pixels carrés) ; veil 0..1 assombrit tout ; overlay_alpha 0 = pas de surimpression */
void gfx_draw(int out_w, int out_h, int filter, int game_aspect_h, float veil, float overlay_alpha);

/* Pack HD : jusqu'à GFX_HD_PARTS images de décor côte à côte, chacune couvrant 320×200 pixels d'origine */
#define GFX_HD_PARTS 4
int gfx_hd_load(int part, const uint32_t *argb, int w, int h);   /* 0 si l'image est trop grande pour le GPU */
/* état de l'image suivante : offset = colonne d'origine affichée à gauche ; tint = facteur de couleur (fondus) */
void gfx_hd_frame(int active, int parts, int offset, const float tint[3]);
