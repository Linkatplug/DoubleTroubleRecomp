/* Textes affichés par le runtime (menu F12, bulles), dans la langue de la version du jeu compilée (DTR_VERSION).
 * TR(fr, en, es, de, pl) garde, à la compilation, le texte de cette langue : une compilation par version, comme
 * pour les adresses (addr.h). La police du menu (tools/gen_font.py) couvre les lettres de ces cinq langues. */
#pragma once
#include "addr.h"

#if defined(DTR_VER_PL)
#define TR(fr, en, es, de, pl) pl
#elif defined(DTR_ADDR_EN)
#define TR(fr, en, es, de, pl) en
#elif defined(DTR_ADDR_ES)
#define TR(fr, en, es, de, pl) es
#elif defined(DTR_ADDR_DE)
#define TR(fr, en, es, de, pl) de
#else
#define TR(fr, en, es, de, pl) fr
#endif

/* bulles en bas à droite (host_toast) */
enum { TXT_F12, TXT_NO_HD, TXT_HD_ON, TXT_HD_OFF, TXT_SUBS_ON, TXT_SUBS_OFF, TXT_COUNT };

static const char *const TXT[TXT_COUNT] = {
    TR("F12 : réglages", "F12: settings", "F12: ajustes", "F12: Einstellungen", "F12: ustawienia"),
    TR("Aucun pack HD installé", "No HD pack installed", "No hay ningún pack HD", "Kein HD-Paket installiert",
       "Brak pakietu HD"),
    TR("HD : activé (F10)", "HD: on (F10)", "HD: activado (F10)", "HD: an (F10)", "HD: włączone (F10)"),
    TR("HD : désactivé (F10)", "HD: off (F10)", "HD: desactivado (F10)", "HD: aus (F10)", "HD: wyłączone (F10)"),
    TR("Sous-titres : activés (F2)", "Subtitles: on (F2)", "Subtítulos: activados (F2)", "Untertitel: an (F2)",
       "Napisy: włączone (F2)"),
    TR("Sous-titres : désactivés (F2)", "Subtitles: off (F2)", "Subtítulos: desactivados (F2)", "Untertitel: aus (F2)",
       "Napisy: wyłączone (F2)"),
};
