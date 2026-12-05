/* Parties sauvegardées depuis le menu F12, en nombre illimité, chacune avec sa miniature.
 * Un fichier par partie dans le dossier « parties » à côté de settings.ini :
 *   partie-AAAAMMJJ-HHMMSS.sav   sauvegardes faites par le joueur
 *   auto.sav                     sauvegarde automatique (aussi écrite dans SAVEGM.99, pour --charger 99)
 * Contenu : en-tête de 64 octets, les octets d'un SAVEGM.NN, puis l'image 320×200 du jeu (palette RVB et pixels).
 * Pour charger une partie, ses octets sont copiés dans SAVEGM.97 et le jeu la charge comme les siennes
 * (FN_PARTIE_CHARGE) : la logique de chargement reste celle du jeu. Format : docs/SETTINGS.md. */
#pragma once
#include <stdint.h>

#define SAVE_THUMB_W 320
#define SAVE_THUMB_H 200

typedef struct {
    char file[64];          /* nom du fichier dans saves_root() */
    int64_t time;           /* date de la sauvegarde (secondes depuis 1970) */
    int lieu;
    int is_auto;            /* 1 : auto.sav */
} SaveInfo;

void saves_set_root(const char *dir);     /* dossier des parties ; par défaut « parties » à côté de settings.ini */
const char *saves_root(void);

/* liste des parties : auto.sav d'abord, puis les plus récentes. Tableau alloué (free), *n entrées */
SaveInfo *saves_list(int *n);
/* 1 si l'on peut sauvegarder maintenant ; sinon why reçoit la raison */
int saves_can_save(char *why, size_t n);
/* nouvelle partie sauvegardée ; renvoie 1 si écrite (info : ce qui a été écrit, peut être NULL) */
int saves_write(SaveInfo *info);
/* sauvegarde automatique : auto.sav, appelée au changement de lieu */
void saves_write_auto(void);
/* miniature : palette RVB 8 bits (768 octets) et pixels 320×200 ; 1 si lue */
int saves_thumb(const char *file, uint8_t *pal, uint8_t *pixels);
/* chargement : le jeu change de lieu au prochain tour (menu fermé) ; 0 si le fichier est invalide */
int saves_load(const char *file);
int saves_delete(const char *file);

/* à chaque image (game_frame) : garde la dernière image du jeu bien visible (pas pendant un fondu au noir),
 * pour la miniature */
void saves_frame(void);
