/* Adresses du jeu : point d'entrée unique. Le runtime n'utilise que les noms définis ici (FN_xxx, ADR_xxx,
 * INTRO_xxx), jamais d'adresse brute.
 *
 * Une seule version est prise en charge pour l'instant : le CD français (addr_fr.h). Ajouter une langue :
 * écrire addr_xx.h avec les mêmes noms, les listes overrides_*.txt correspondantes, et la choisir ici. */
#pragma once
#include "addr_fr.h"

/* fonction d'origine d'une fonction remplacée : ORIG(FN_COPIE_ECRAN) -> F_00010d88_orig */
#define ORIG(f) ORIG_(f)
#define ORIG_(f) f##_orig
