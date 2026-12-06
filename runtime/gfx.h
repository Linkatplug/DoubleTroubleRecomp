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
/* fondu : copie l'image telle que gfx_draw la dessinerait maintenant (sans surimpression), puis la pose
 * par-dessus les images suivantes avec l'opacité donnée (0 : plus de fondu). 0 si la copie est impossible. */
int gfx_snapshot(int out_w, int out_h, int filter, int game_aspect_h);
void gfx_snapshot_alpha(float a);
/* rapport de bug : la même image, relue en RVB (out_w × out_h × 3 octets, lignes de bas en haut) ; 0 si impossible */
int gfx_capture(int out_w, int out_h, int filter, int game_aspect_h, uint8_t *rgb);

/* Écran large : bords remplis par l'image du jeu floutée et assombrie (1) au lieu de bandes noires (0) */
void gfx_set_backdrop(int on);

/* Pack HD : jusqu'à GFX_HD_PARTS images de décor côte à côte, chacune couvrant 320×200 pixels d'origine */
#define GFX_HD_PARTS 4
int gfx_hd_load(int part, const uint32_t *argb, int w, int h);   /* 0 si l'image est trop grande pour le GPU */
/* état de l'image suivante : offset = colonne d'origine affichée à gauche ; tint = facteur de couleur (fondus) */
void gfx_hd_frame(int active, int parts, int offset, const float tint[3]);

/* Barre d'actions HD : planches PANEL1/PANEL2 (320×200 d'origine), dessinées par bandes de lignes sur le décor */
#define GFX_PANELS 2
#define GFX_PANEL_RUNS 12
typedef struct { int y0, y1, sheet, src_y; } GfxRun;   /* lignes d'écran [y0, y1) ← planche, à partir de src_y */
int gfx_panel_load(int sheet, const uint32_t *argb, int w, int h);   /* argb NULL : planche retirée */
void gfx_panel_frame(int n, const GfxRun *runs, const float tint[3]); /* n = 0 : pas de barre HD */

/* Sprites HD : une texture par image HD (planche de sprites), puis la liste des sprites de l'image suivante,
 * dessinés dans l'ordre sur le décor, sous l'image du jeu. */
#define GFX_SPR_TEX 128                  /* textures de sprites chargées en même temps */
#define GFX_SPR_MAX 160                  /* sprites par image */
#define GFX_MASK_W 1024                  /* atlas : un texel RGBA par pixel d'origine */
#define GFX_MASK_H 1024
typedef struct {
    int tex;                             /* poignée de gfx_spr_tex_load */
    float x, y, w, h;                    /* rectangle à l'écran, en pixels d'origine 320×200 */
    float u0, v0, u1, v1;                /* même rectangle dans la texture (0..1) */
    int mx, my;                          /* coin du sprite dans l'atlas (w × h texels) */
    int alpha_fix;                       /* 0 : alpha du PNG tel quel ; 1 : alpha d'après la forme d'origine lissée */
    float inset_u, inset_v;              /* marge lue à l'intérieur du rectangle (alpha_fix), en unités de texture */
} GfxSprite;
int gfx_spr_tex_load(const uint32_t *argb, int w, int h);   /* poignée > 0, ou 0 (trop grande, plus de place) */
/* même chose avec une image déjà compressée en DXT5 (dxt5_mips), si gfx_spr_dxt_supported() */
int gfx_spr_dxt_supported(void);
int gfx_spr_tex_load_dxt5(const uint8_t *data, int w, int h, int levels);
void gfx_spr_tex_free(int tex);
/* atlas : GFX_MASK_W texels de large (octets R, G, B, A), mask_rows lignes utiles ; par pixel d'origine,
 * A = 255 si le sprite HD peut s'y montrer, RGB = (correction de couleur + 255) / 2, la correction étant
 * couleur de la palette du jeu - couleur de l'export ; opac : même disposition, un octet par pixel d'origine,
 * 255 si le sprite d'origine y est opaque ; n = 0 : pas de sprite HD */
void gfx_spr_frame(const GfxSprite *list, int n, const uint8_t *atlas, const uint8_t *opac, int mask_rows);
