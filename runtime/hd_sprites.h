/* Sprites HD, côté hôte : à partir des sprites que le jeu a dessinés (sprites.c) et de l'écran obtenu,
 * décide lesquels dessiner en HD et prépare leur rendu (gfx.h).
 *
 * Pour chaque pixel de l'écran 320×200, le sprite visible est le dernier dessiné dont le pixel est encore là
 * (même indice de palette à l'écran) ; un pixel recouvert ensuite (premier plan, autre sprite, texte,
 * panneau) reste au jeu. Un sprite est dessiné en HD si son image HD est chargée et à la bonne échelle ; sinon
 * il reste tel que le jeu l'a dessiné. Ses couleurs suivent la palette du jeu à cet instant (palette de la
 * pièce pour les planches d'objets partagées, fondus) : l'écart à la palette de l'export est corrigé par
 * indice d'origine, interpolé sur l'image HD. Les images HD (mods/<nom>/hd/SPRITES, hd/SHEETS) sont décodées par un fil de
 * chargement : un sprite qui apparaît est dessiné en basse résolution le temps du chargement, sans à-coup.
 * Les textures les moins récemment vues sont libérées au-delà d'un budget mémoire. */
#pragma once
#include <stdint.h>

void hds_init(void);
void hds_shutdown(void);
/* textures dont le chargement vient de se terminer : 1 si l'image doit être redessinée */
int hds_poll(void);
/* fb : écran 320×200 en indices ; dac : palette VGA 6 bits ; alpha : canal alpha de l'image du jeu
 * (0 = remplacé par du HD), mis à 0 là où un sprite HD est visible. bg : décor d'origine sous l'écran quand
 * le décor HD est affiché (ligne y = bg + y * bg_stride), sinon NULL. Prépare la liste pour gfx_draw.
 * enabled = 0 : aucun sprite HD. Renvoie le nombre de sprites dessinés en HD. */
int hds_compose(const uint8_t *fb, const uint8_t *dac, uint8_t *alpha, const uint8_t *bg, int bg_stride, int enabled);
