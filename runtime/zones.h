/* Zones cliquables du lieu courant, lues dans les tables du jeu (aide « maintenir Espace »). */
#pragma once

enum { ZONE_DECOR, ZONE_SORTIE, ZONE_OBJET, ZONE_PERSO };
typedef struct Zone { int x, y, w, h, kind; } Zone;   /* pixels d'écran 320×200, déjà rognés à la zone de jeu */
#define ZONES_MAX 40

int zones_read(Zone *z, int max);   /* nombre de zones écrites */
