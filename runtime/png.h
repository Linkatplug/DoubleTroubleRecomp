/* Décodeur PNG minimal sans dépendance (inflate inclus) : 8 ou 16 bits par composante, niveaux de gris,
 * RVB, palette, avec ou sans alpha, non entrelacé. Suffisant pour les images des packs HD. */
#pragma once
#include <stdint.h>

/* renvoie un tableau w × h en 0xAARRGGBB (à libérer avec free), ou NULL ; err reçoit la raison */
uint32_t *png_load(const char *path, int *w, int *h, const char **err);
