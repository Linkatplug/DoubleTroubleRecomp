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

/* Sous-titres : touche F2 des versions anglaise, espagnole, polonaise et allemande, absente de la version
 * française (qui affiche toujours le texte). ADR_SOUSTITRES vaut 1 si le texte des répliques est affiché ;
 * ADR_TEXTE_DUREE est alors la durée minimale d'une réplique (TUCKER_TEXTE_DUREE tours de jeu), sinon 1.
 * Adresses trouvées par le motif de la touche F2 (docs/VERSIONS.md), pas par port_addr.py. */
#if defined(DTR_ADDR_EN)
#define ADR_SOUSTITRES  0x46698
#define ADR_TEXTE_DUREE 0x420b0
#elif defined(DTR_ADDR_ES)
#define ADR_SOUSTITRES  0x467b8
#define ADR_TEXTE_DUREE 0x420b8
#elif defined(DTR_ADDR_DE)
#define ADR_SOUSTITRES  0x46838
#define ADR_TEXTE_DUREE 0x42138
#endif
#define TUCKER_TEXTE_DUREE 70

/* nom court de la version compilée : dossier des parties, clé game= des mods (mod.ini), en-tête des .sav.
 * Le polonais a le code de l'espagnol : build.bat ajoute DTR_VER_PL. */
#if defined(DTR_VER_PL)
#define DTR_VERSION "pl"
#elif defined(DTR_ADDR_EN)
#define DTR_VERSION "en"
#elif defined(DTR_ADDR_ES)
#define DTR_VERSION "es"
#elif defined(DTR_ADDR_DE)
#define DTR_VERSION "de"
#else
#define DTR_VERSION "fr"
#endif

/* fonction d'origine d'une fonction remplacée : ORIG(FN_COPIE_ECRAN) -> F_00010d88_orig */
#define ORIG(f) ORIG_(f)
#define ORIG_(f) f##_orig
