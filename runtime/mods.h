/* Mods : dossiers mods/<nom>/ dont les fichiers remplacent ceux du jeu, sans toucher aux originaux.
 *   mods/<nom>/files/...   même nom et même chemin relatif que dans le jeu (LOC01.PCX, SPEECH/SAM0001.WAV)
 *   mods/<nom>/hd/...      images HD : <NOM_DU_PCX>.png (LOC01.png, LOC03A.png)
 *   mods/<nom>/mod.ini     facultatif (nom affiché, auteur, description) : lu par le launcher
 * Les mods sont pris dans l'ordre alphabétique de leur dossier ; pour un même fichier, le dernier l'emporte.
 * Détails : docs/MODS.md. */
#pragma once
#include <stddef.h>

/* parcourt dir ; disabled = noms de dossiers séparés par des virgules (peut être NULL) ; renvoie le nombre de mods actifs */
int mods_init(const char *dir, const char *disabled);
void mods_shutdown(void);
/* rel : chemin relatif dans le jeu, séparateur '\\' ou '/', casse indifférente. 1 + chemin hôte si un mod le remplace */
int mods_find_file(const char *rel, char *out, size_t n);
/* name : nom de fichier du jeu sans dossier ni extension (LOC01). 1 + chemin du PNG HD le plus prioritaire */
int mods_find_hd(const char *name, char *out, size_t n);
/* même chose, avec les options du mod qui fournit l'image (mod.ini) */
#define MODS_HD_PNG_ALPHA 1                    /* png_alpha=1 : la transparence des PNG de sprites HD fait foi */
int mods_find_hd_flags(const char *name, char *out, size_t n, int *flags);
int mods_count(void);
int mods_hd_count(void);                       /* nombre d'images HD indexées */
const char *mods_name(int i);
