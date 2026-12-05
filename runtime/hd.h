/* Pack HD : remplace à l'écran les décors du jeu par des images haute définition fournies par les mods.
 *
 * Principe (aucune connaissance du moteur du jeu n'est nécessaire) : quand le jeu ouvre une image PCX pour
 * laquelle un mod fournit un PNG HD, on décode le PCX d'origine. À chaque image, on cherche ce décor (et son
 * décalage de défilement, pour les pièces en plusieurs morceaux LOCxxA, LOCxxB…) dans l'écran 320×200 du jeu :
 * les pixels identiques au décor d'origine sont remplacés par l'image HD, les autres (personnages, objets,
 * panneau, textes) restent ceux du jeu. Les fondus de palette sont reportés sur l'image HD. */
#pragma once
#include <stdint.h>

#define HD_MAX_PARTS 4
/* Barre d'actions et panneaux du jeu (PANEL1.PCX : verbes en texte, PANEL2.PCX : en icônes) : le jeu en copie des
 * bandes de lignes entières sous le décor (lignes HD_PANEL_Y0 à 199), parfois plusieurs bandes de planches
 * différentes l'une sur l'autre (panneau d'options). Chaque ligne d'écran est rapprochée d'une ligne de planche. */
#define HD_PANELS 2
#define HD_PANEL_Y0 140
#define HD_MAX_RUNS 12

typedef struct {
    int y0, y1;                    /* lignes d'écran [y0, y1) */
    int sheet;                     /* 0 = PANEL1, 1 = PANEL2 */
    int src_y;                     /* ligne de la planche affichée en y0 */
} HdRun;

typedef struct {
    int active;                    /* 1 : dessiner l'image HD sous l'image du jeu */
    int set_id;                    /* change quand le jeu d'images change : textures à recharger */
    int parts;                     /* morceaux côte à côte, de gauche à droite (320 pixels d'origine chacun) */
    const char *png[HD_MAX_PARTS]; /* chemins des PNG HD */
    int offset;                    /* défilement : colonne d'origine affichée à gauche de l'écran */
    float tint[3];                 /* multiplicateur de couleur (fondus) */
    const uint8_t *bg;             /* décor d'origine sous l'écran (indices), ligne y = bg + y * bg_stride */
    int bg_stride;
    /* barre d'actions et panneaux HD */
    int panel_id;                  /* change quand une planche HD est chargée : textures à recharger */
    const char *panel_png[HD_PANELS];   /* NULL si la planche n'a pas d'image HD */
    int nruns;
    HdRun runs[HD_MAX_RUNS];
    float panel_tint[3];
} HdFrame;

void hd_set_enabled(int on);                 /* décors HD */
void hd_set_panel_enabled(int on);           /* barre d'actions et panneaux HD */
int hd_enabled(void);
void hd_reset(void);
int hd_read_pcx(const char *path, uint8_t *pix, uint8_t *pal);   /* PCX 320×200 8 bits : 1 si lu */
void hd_file_opened(const char *rel, const char *host_path);   /* appelé par dos.c à chaque ouverture */
/* fb : écran 320×200 en indices ; dac : palette VGA 6 bits ; mask : 320×200, 0 = HD, 255 = pixel du jeu.
 * 1 si un décor HD (out->active) ou une bande de panneau HD (out->nruns) est à l'écran ; mask est alors rempli. */
int hd_compose(const uint8_t *fb, const uint8_t *dac, uint8_t *mask, HdFrame *out);
