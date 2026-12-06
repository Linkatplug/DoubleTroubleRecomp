/* Sprites HD : savoir exactement quels sprites le jeu dessine, d'où ils viennent, et où, à chaque image.
 *
 * Le jeu compose chaque image dans un tampon de 640 pixels de large (la pièce entière) : décor propre,
 * puis sprites par trois routines de décodage RLE (FN_SPR_DESSINE, FN_SPR_DESSINE_DERRIERE,
 * FN_SPR_DESSINE_PROFONDEUR : normal, « derrière le premier plan », avec profondeur), puis copie d'une
 * fenêtre 320×200 vers l'écran (FN_COPIE_ECRAN, défilement compris). Noms : addr.h.
 * Les sprites viennent de deux sources :
 *   - fichiers SPRITES\*.SPR, chargés tels quels en mémoire (animations, personnages, scènes) ;
 *   - planches PCX (BUD_1.PCX, SCROBJ10.PCX, POINTER.PCX…) : le jeu décode la planche dans le tampon
 *     ADR_TAMPON_PLANCHE (320 de large) puis découpe et encode chaque rectangle en RLE (FN_PLANCHE_DECOUPE).
 * Ces routines sont interceptées (overrides.c) ; dos.c signale chaque lecture de fichier. On sait donc,
 * pour l'image affichée : l'image d'origine de chaque sprite, sa position à l'écran et ses pixels.
 *
 * Images HD (dans mods/<nom>/hd/) :
 *   SPRITES/<NOM>.png   une planche par fichier SPR (puis <NOM>_P1.png… si plusieurs pages), images
 *                       rangées par spr_layout (même algorithme que tools/hd_export.py --sprites)
 *   SHEETS/<NOM>.png    la planche PCX entière agrandie (320×200 d'origine), transparente là où l'indice vaut 0 */
#pragma once
#include <stdint.h>

#define SPR_PAGE_W 1024          /* largeur maximale d'une page de planche SPR, en pixels d'origine */
#define SPR_PAGE_H 1024
#define SPR_PAD 8                /* marge transparente autour de chaque image dans une planche SPR */

typedef struct {
    char key[40];                /* image HD sans extension, relative à hd/ (SPRITES\A01_01, SHEETS\BUD_1) */
    int x, y, w, h;              /* rectangle à l'écran 320×200 (peut déborder) */
    const uint8_t *pix;          /* w × h indices de palette, 0 = transparent */
    int sx, sy;                  /* coin du sprite dans l'image HD, en pixels d'origine */
    int img_w, img_h;            /* taille de l'image HD en pixels d'origine (échelle = largeur PNG / img_w) */
    const uint8_t *ref_pal;      /* palette 8 bits de l'image HD exportée (fondus), ou NULL */
    int flip;                    /* dessiné en miroir (ADR_MIROIR) : pix est déjà retourné comme à l'écran,
                                  * la colonne x de l'écran est la colonne w - 1 - x de l'image HD */
} SprDraw;

void spr_reset(void);
/* dos.c : lecture de len octets du fichier rel (décalage fileoff) à l'adresse linéaire addr ; host = chemin réel */
void spr_file_read(const char *rel, const char *host, long fileoff, uint32_t addr, uint32_t len);
/* overrides.c */
void spr_blit(uint32_t dest, uint32_t src, int w, int h, int flip);   /* flip : miroir gauche-droite */
void spr_encode(uint32_t src, uint32_t dest, int w, int h, uint32_t len);
/* icône d'inventaire dessinée dans le tampon de la barre (ADR_TAMPON_BARRE, 320 de large) : reste notée tant
 * qu'elle est à l'écran */
void spr_blit_bar(uint32_t dest, uint32_t src, int w, int h);
void spr_present(uint32_t src);
/* hôte : sprites de la dernière image copiée à l'écran ; serial change à chaque image */
int spr_frame(const SprDraw **list, uint32_t *serial);
