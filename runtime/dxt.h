/* Compression DXT5 (BC3) des images de sprites HD, faite sur le fil de chargement : quatre fois moins de
 * mémoire qu'une texture RGBA, sans faire compresser le pilote sur le fil principal (à-coups).
 * C portable, sans dépendance. */
#pragma once
#include <stddef.h>
#include <stdint.h>

/* argb : w × h pixels 0xAARRGGBB. Renvoie les niveaux de mipmap compressés bout à bout (du plus grand au
 * 1 × 1), leur nombre dans *levels et la taille totale dans *size ; NULL si mémoire insuffisante.
 * Taille d'un niveau l × m : ((l + 3) / 4) * ((m + 3) / 4) * 16 octets. */
uint8_t *dxt5_mips(const uint32_t *argb, int w, int h, int *levels, size_t *size);
