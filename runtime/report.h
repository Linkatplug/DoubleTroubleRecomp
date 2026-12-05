/* Rapports de bug : un dossier par rapport, écrit sur ce PC (rien n'est envoyé).
 * Contenu : rapport.txt (type, commentaire, lieu, positions, zones, réglages, mods), jeu.bmp (image 320×200),
 * ecran.bmp (capture de la fenêtre, si l'hôte la fournit), SAVEGM.98 (partie à l'instant du rapport),
 * settings.ini et memoire.bin (variables du jeu, pour l'analyse). Voir docs/SETTINGS.md. */
#pragma once
#include <stdint.h>

enum { BUG_GRAPHISME, BUG_HD, BUG_SON, BUG_TEXTE, BUG_ZONE, BUG_BLOCAGE, BUG_PLANTAGE, BUG_AUTRE, BUG_COUNT };
extern const char *const bug_types[BUG_COUNT];

void report_set_root(const char *dir);   /* dossier des rapports ; par défaut « rapports » à côté de settings.ini */
const char *report_root(void);
/* écrit un rapport et renvoie le chemin de son dossier (tampon statique), ou NULL.
 * screen : capture de la fenêtre en RVB, lignes de bas en haut (comme glReadPixels), ou NULL ;
 * detail : texte ajouté au rapport (cause d'un plantage), ou NULL */
const char *report_write(int type, const char *comment, const uint8_t *screen, int sw, int sh, const char *detail);

/* la partie telle que la sauvegarde du jeu l'écrirait maintenant (TUCKER_PARTIE_TAILLE octets) */
void game_state_snapshot(uint8_t *buf);

/* plantages (crash.c) : l'hôte fenêtré appelle crash_install ; rt_fatal appelle crash_fatal (sans effet sinon) */
void crash_install(void);
void crash_fatal(const char *why);
