/* Adresses du jeu : point d'entrée unique. Le runtime n'utilise que les noms définis ici (FN_xxx, ADR_xxx,
 * INTRO_xxx), jamais d'adresse brute.
 *
 * Une version du jeu par compilation, choisie par build.bat d'après l'empreinte de TUCKER.EXE (tools/version.py) :
 *   DTR_ADDR_EN : version anglaise ; DTR_ADDR_ES : espagnole et polonaise (même code) ; DTR_ADDR_DE : allemande ;
 *   sinon le CD français (addr_fr.h, la référence).
 * Les addr_xx.h sont écrits par tools/port_addr.py depuis addr_fr.h : on y ajoute un nom en l'ajoutant à
 * addr_fr.h, puis en relançant port_addr.py. */
#pragma once
#if defined(DTR_ADDR_EN)
#include "addr_en.h"
#elif defined(DTR_ADDR_ES)
#include "addr_es.h"
#elif defined(DTR_ADDR_DE)
#include "addr_de.h"
#else
#include "addr_fr.h"
#endif

/* fonction d'origine d'une fonction remplacée : ORIG(FN_COPIE_ECRAN) -> F_00010d88_orig */
#define ORIG(f) ORIG_(f)
#define ORIG_(f) f##_orig
