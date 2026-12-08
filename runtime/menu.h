/* Réglages (fichier settings.ini partagé avec le launcher) et menu en surimpression (F12).
 * Indépendant de SDL : l'hôte fournit les touches et la souris, le menu dessine dans un tampon ARGB
 * de MENU_W × MENU_H pixels (4:3), que l'hôte affiche par-dessus l'image du jeu.
 * Clés et valeurs du fichier : docs/SETTINGS.md. */
#pragma once
#include <stdint.h>

#define MENU_W 960
#define MENU_H 720

enum { VOL_GENERAL, VOL_MUSIQUE, VOL_VOIX, VOL_BRUITAGES, VOL_COUNT };
enum { FILTER_NEAREST, FILTER_SMOOTH, FILTER_XBR, FILTER_CRT, FILTER_COUNT };

typedef struct {
    int vol[VOL_COUNT];     /* 0..100 % (courbe perceptive appliquée au mixeur) */
    int fullscreen;         /* 0/1 */
    int window_scale;       /* fenêtre de 320 × window_scale pixels de large (si window_width = 0) */
    int window_width;       /* taille de la fenêtre en pixels (0 : window_scale) ; réduite si elle dépasse l'écran */
    int window_height;
    int filter;             /* FILTER_* */
    int aspect_43;          /* 1 = 320×200 étiré en 4:3 comme sur un écran VGA, 0 = pixels carrés */
    int vsync;              /* 0/1 */
    int wide_fill;          /* 0/1 : écran large, bords remplis par l'image floutée au lieu de bandes noires */
    int hotspots;           /* 0/1 : maintenir Espace montre les zones cliquables du lieu */
    int crash_report;       /* 0/1 : rapport de bug écrit tout seul si le jeu plante (report.h) */
    int autosave;           /* 0/1 : sauvegarde automatique (SAVEGM.99) à chaque changement de lieu */
    int skip_speech;        /* 0/1 : un clic pendant une réplique la passe */
    int walk_speed;         /* 0 normale, 1 ×1,5, 2 ×2 : marche de Bud demandée par le joueur */
    int subtitles;          /* 0 auto (affichés si le jeu n'a pas de voix), 1 oui, 2 non ; versions EN/ES/PL/DE */
    int hd_pack;            /* 0/1 : pack HD des mods (interrupteur général des trois suivants) */
    int hd_decors;          /* 0/1 : décors HD */
    int hd_sprites;         /* 0/1 : personnages et objets HD (sprites) */
    int hd_panel;           /* 0/1 : barre d'actions et panneaux du jeu HD (PANEL1/PANEL2) */
    int mods_enabled;       /* 0/1 : 0 = aucun mod (ni fichiers remplacés, ni pack HD) */
    char mods_dir[260];     /* dossier des mods ; vide = « mods » à côté de l'exécutable */
    char mods_disabled[512];/* noms de mods désactivés, séparés par des virgules */
} Settings;

extern Settings settings;
extern const char *const filter_names[FILTER_COUNT];   /* valeurs de la clé filter */

void settings_defaults(void);
const char *settings_default_path(void);      /* $RECOMPLAUNCHER_DATA/settings.ini, sinon %APPDATA%\DoubleTroubleRecomp\, ~/.config/... */
int settings_load(const char *path);          /* 1 si lu */
int settings_save(const char *path);          /* réécrit les valeurs en gardant le reste du fichier */
/* réglage imposé pour cette session (ligne de commande) : n'est pas écrit dans le fichier,
 * sauf si le joueur le change ensuite dans le menu. 0 si clé ou valeur inconnue. */
int settings_override(const char *key, const char *value);
void settings_apply_audio(void);              /* settings.vol → audio_volume / audio_master */
extern int menu_hd_available;                 /* nombre d'images HD fournies par les mods (0 : option grisée) */

typedef enum { MK_UP, MK_DOWN, MK_LEFT, MK_RIGHT, MK_OK, MK_BACK, MK_HOME, MK_END, MK_ERASE, MK_PREV_TAB, MK_NEXT_TAB } MenuKey;

/* ce que l'hôte doit faire après un événement */
enum { MENU_STAY = 0, MENU_CLOSE = 1, MENU_QUIT = 2, MENU_DISPLAY = 4 /* affichage à réappliquer */,
       MENU_REPORT = 8 /* écrire le rapport de bug, puis menu_report_done */, MENU_OPEN_DIR = 16 /* ouvrir menu_report_dir() */ };

/* screen : résolution de l'écran ; usable : place disponible pour la fenêtre (sans barre des tâches ni titre),
 * en pixels ; sert à la liste des tailles de fenêtre */
void menu_open(int screen_w, int screen_h, int usable_w, int usable_h);
int menu_key(MenuKey k);
/* souris en pixels du tampon du menu ; down/up : bouton gauche enfoncé / relâché pendant cet événement */
int menu_mouse(int x, int y, int down, int up, int wheel);
void menu_draw(uint32_t *px);                 /* MENU_W × MENU_H, ARGB non prémultiplié, fond transparent */
void menu_draw_toast(uint32_t *px, const char *text);   /* bulle discrète en bas à droite, fond transparent */
/* roulette des verbes (manette) : n noms UTF-8 en cercle, le premier en haut puis dans le sens des aiguilles
 * d'une montre ; sel : verbe visé (-1 : aucun), cur : verbe courant du jeu (-1 : aucun) */
void menu_draw_wheel(uint32_t *px, const char *const *names, int n, int sel, int cur);
/* manette : famille pour le nom des boutons (-1 : pas de manette ; les lignes d'aide du menu parlent alors du
 * clavier), et carte d'aide des boutons en jeu */
enum { PAD_XBOX, PAD_PLAYSTATION, PAD_NINTENDO, PAD_FAMILIES };
extern int menu_pad_family;
void menu_draw_pad_help(uint32_t *px);
/* page « Signaler un bug » : saisie du commentaire (texte UTF-8 de l'hôte, Espace compris quand le champ attend du texte) */
int menu_text_wanted(void);
void menu_text(const char *utf8);
int menu_report_type(void);                   /* BUG_* de report.h */
const char *menu_report_comment(void);
void menu_report_done(const char *dir);       /* après MENU_REPORT : dossier écrit, ou NULL si échec */
const char *menu_report_dir(void);
/* zones cliquables (Espace) : cadres de couleur par type, plus une légende ; une zone de jeu (x, y) en pixels
 * 320×200 tombe au point (gx + x·sx, gy + y·sy) du tampon */
struct Zone;
void menu_draw_zones(uint32_t *px, const struct Zone *z, int n, float gx, float gy, float sx, float sy);
