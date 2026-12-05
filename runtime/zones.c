/* Zones cliquables du lieu courant : mêmes tables et mêmes tests que les routines « sous la souris »
 * du jeu (0x206dc personnages, 0x16450 objets, 0x1631c zones fixes). Lecture seule de la mémoire. */
#include <stdint.h>
#include <string.h>
#include "cpu.h"
#include "rt.h"
#include "addr.h"
#include "zones.h"

static int add(Zone *z, int n, int max, int x, int y, int w, int h, int kind, int scroll)
{
    if (n >= max || w <= 0 || h <= 0 || w > 2000 || h > 400) return n;
    x -= scroll;
    int x1 = x + w, y1 = y + h;
    if (x < 0) x = 0;
    if (y < 0) y = 0;
    if (x1 > 320) x1 = 320;
    if (y1 > TUCKER_ZONES_Y_MAX) y1 = TUCKER_ZONES_Y_MAX;
    if (x1 - x < 2 || y1 - y < 2) return n;
    z[n] = (Zone){ x, y, x1 - x, y1 - y, kind };
    return n + 1;
}

#define AT(base, i) ((int32_t)RD32((base) + 4u * (uint32_t)(i)))

int zones_read(Zone *z, int max)
{
    if (!M || !rt_cfg.in_game) return 0;                   /* mémoire pas allouée, ou intro en cours */
    int n = 0, scroll = (int)(int32_t)RD32(ADR_DEFILEMENT);
    if (scroll < 0 || scroll > 2000) scroll = 0;

    uint32_t nz = RD32(ADR_ZONES_NB);
    if (nz > TUCKER_ZONES_MAX) nz = 0;
    for (uint32_t i = 0; i < nz; i++)
        n = add(z, n, max, AT(ADR_ZONES_X, i), AT(ADR_ZONES_Y, i), AT(ADR_ZONES_L, i), AT(ADR_ZONES_H, i),
                AT(ADR_ZONES_LIEU, i) ? ZONE_SORTIE : ZONE_DECOR, scroll);

    uint32_t no = RD32(ADR_OBJETS_NB);
    if (no > TUCKER_OBJETS_MAX) no = 0;
    for (uint32_t i = 0; i < no; i++) {
        if (!RD8(ADR_OBJETS_ACTIF + i) || !AT(ADR_OBJETS_TEXTE, i)) continue;
        uint32_t g = (uint32_t)AT(ADR_OBJETS_GRAPHISME, i);
        if (g >= TUCKER_GRAPH_MAX) continue;
        n = add(z, n, max, AT(ADR_GRAPH_X, g), AT(ADR_GRAPH_Y, g), AT(ADR_GRAPH_L, g), AT(ADR_GRAPH_H, g),
                ZONE_OBJET, scroll);
    }

    uint32_t np = RD32(ADR_PERSOS_NB);
    if (np > TUCKER_PERSOS_MAX) np = 0;
    for (uint32_t i = 0; i < np; i++) {
        int32_t f = AT(ADR_PERSOS_DRAPEAU, i);
        if (f && (f < 0 || f > 1000 || AT(ADR_DRAPEAUX, f) != AT(ADR_PERSOS_DRAPEAU_VAL, i))) continue;
        n = add(z, n, max, AT(ADR_PERSOS_X, i), AT(ADR_PERSOS_Y, i), AT(ADR_PERSOS_L, i), AT(ADR_PERSOS_H, i),
                ZONE_PERSO, scroll);
    }
    return n;
}
