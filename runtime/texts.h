/* Bulles affichées en jeu (en bas à droite), dans la langue de la version du jeu compilée (DTR_VERSION).
 * La police du menu couvre Latin-1 : pas de lettres polonaises accentuées (ł, ą…), d'où « TAK / NIE ». */
#pragma once
#include "addr.h"

enum { TXT_F12, TXT_NO_HD, TXT_HD_ON, TXT_HD_OFF, TXT_SUBS_ON, TXT_SUBS_OFF, TXT_COUNT };

static const char *const TXT[TXT_COUNT] = {
#if defined(DTR_VER_PL)
    "F12: ustawienia", "Brak pakietu HD", "HD: TAK (F10)", "HD: NIE (F10)", "Napisy: TAK (F2)", "Napisy: NIE (F2)",
#elif defined(DTR_ADDR_EN)
    "F12: settings", "No HD pack installed", "HD: on (F10)", "HD: off (F10)", "Subtitles: on (F2)", "Subtitles: off (F2)",
#elif defined(DTR_ADDR_ES)
    "F12: ajustes", "No hay ningún pack HD", "HD: activado (F10)", "HD: desactivado (F10)",
    "Subtítulos: activados (F2)", "Subtítulos: desactivados (F2)",
#elif defined(DTR_ADDR_DE)
    "F12: Einstellungen", "Kein HD-Paket installiert", "HD: an (F10)", "HD: aus (F10)",
    "Untertitel: an (F2)", "Untertitel: aus (F2)",
#else
    "F12 : réglages", "Aucun pack HD installé", "HD : activé (F10)", "HD : désactivé (F10)",
    "Sous-titres : activés (F2)", "Sous-titres : désactivés (F2)",
#endif
};
