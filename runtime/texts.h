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

/* bulles en bas à droite (host_toast) ; TXT_NO_GL : fenêtre d'erreur au démarrage */
enum { TXT_F12, TXT_NO_HD, TXT_HD_ON, TXT_HD_OFF, TXT_SUBS_ON, TXT_SUBS_OFF, TXT_NO_GL, TXT_COUNT };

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
    TR("Ni OpenGL 3.3 ni OpenGL ES 3.0 ne sont disponibles : la carte graphique ou son pilote ne convient pas.\n\n"
       "Installez ou mettez à jour le pilote graphique (Mesa). Sur un Raspberry Pi, il faut le pilote KMS "
       "(dtoverlay=vc4-kms-v3d).",
       "Neither OpenGL 3.3 nor OpenGL ES 3.0 is available: the graphics card or its driver is not suitable.\n\n"
       "Install or update the graphics driver (Mesa). On a Raspberry Pi, the KMS driver is needed "
       "(dtoverlay=vc4-kms-v3d).",
       "No hay OpenGL 3.3 ni OpenGL ES 3.0: la tarjeta gráfica o su controlador no sirve.\n\n"
       "Instale o actualice el controlador gráfico (Mesa). En una Raspberry Pi hace falta el controlador KMS "
       "(dtoverlay=vc4-kms-v3d).",
       "Weder OpenGL 3.3 noch OpenGL ES 3.0 ist verfügbar: Grafikkarte oder Treiber sind ungeeignet.\n\n"
       "Installieren oder aktualisieren Sie den Grafiktreiber (Mesa). Auf einem Raspberry Pi wird der KMS-Treiber "
       "benötigt (dtoverlay=vc4-kms-v3d).",
       "Brak OpenGL 3.3 i OpenGL ES 3.0: karta graficzna lub jej sterownik nie wystarcza.\n\n"
       "Zainstaluj lub zaktualizuj sterownik graficzny (Mesa). Na Raspberry Pi potrzebny jest sterownik KMS "
       "(dtoverlay=vc4-kms-v3d)."),
};
