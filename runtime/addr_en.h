/* Adresses de la version « en » du jeu, écrites par tools/port_addr.py depuis addr_fr.h (TUCKER.EXE).
 * Mêmes noms que addr_fr.h ; les commentaires restent ceux de la version française.
 *
 *
 * Tout ce que le runtime sait du code ou des données d'origine passe par ces noms : aucune adresse brute
 * ailleurs dans runtime/. Les autres versions (EN, DE, ES, PL) ont leur propre TUCKER.EXE, au code décalé :
 * les gérer reviendra à écrire un addr_xx.h avec les mêmes noms (et les listes overrides_*.txt
 * correspondantes), puis à le choisir dans addr.h.
 *
 * FN_xxx   : fonction du jeu, sous le nom que lui donne le recompilateur (F_ + adresse sur 8 chiffres).
 *            Une fonction remplacée doit aussi figurer dans overrides_tucker.txt ; l'originale reste
 *            appelable sous ORIG(FN_xxx).
 * ADR_xxx  : adresse linéaire d'une variable (segment de données) ou d'un point du code.
 * INTRO_xxx : idem pour INTRO.EXE (fonctions I_ + adresse). */
#pragma once

/* ================================================================== TUCKER.EXE : fonctions remplacées */
#define FN_INT386X                F_0002eac3   /* int386x (Watcom) : saute dans la table de stubs « int N ; ret » */

/* Module son (de FN_SON_INIT 0x114d4 à 0x122f9) : toutes ses fonctions qui appellent AIL sont remplacées */
#define FN_SON_INIT               F_000113b8   /* int son_init(void) -> 0 = succès (AIL_startup, pilote .DIG) */
#define FN_SON_FIN                F_0001147c   /* son_fin : arrête tous les canaux */
#define FN_BRUITAGE_JOUE          F_00011794   /* (eax = décalage du WAV dans la zone, edx = canal, ebx = volume) */
#define FN_BRUITAGE_ARRETE        F_000114f8   /* (eax = canal) */
#define FN_BRUITAGE_VOLUME        F_00011c5c   /* (eax = canal, edx = volume) */
#define FN_MUSIQUE_JOUE           F_00011af8   /* (eax = décalage du WAV, edx = canal, ebx = volume) */
#define FN_MUSIQUE_ARRETE         F_000114c0   /* (eax = canal) */
#define FN_MUSIQUE_VOLUME         F_00011c10   /* (eax = canal, edx = volume) */
#define FN_VOIX_JOUE              F_00011e04   /* (eax = numéro, edx = volume) : speech\samNNNN.wav */
#define FN_VOIX_SUITE             F_00011d54   /* remplissage du tampon de lecture en flux */
#define FN_VOIX_ARRETE            F_00011dc4
#define FN_MINUTEUR_DEBUT         F_00012028   /* AIL_register_timer à TUCKER_MINUTEUR_HZ -> poignée */
#define FN_MINUTEUR_FIN           F_0001207c
/* non remplacées, citées pour mémoire : chargement des WAV en mémoire (ne travaillent que si ADR_SOUND_ON = 1) */
#define FN_CHARGE_BRUITAGES       F_00011668
#define FN_CHARGE_MUSIQUES        F_000119cc

/* Dessin (sprites HD) */
#define FN_SPR_DESSINE            F_00010dfc   /* sprite RLE -> tampon de la pièce (eax = dest, edx = pixels, ebx = largeur, ecx = hauteur) */
#define FN_SPR_DESSINE_DERRIERE   F_00010f1c   /* idem, ne couvre pas les pixels du premier plan (indices >= 0xE0) */
#define FN_SPR_DESSINE_PROFONDEUR F_0001104c   /* idem, avec test de profondeur (2 paramètres sur la pile) */
#define FN_PLANCHE_DECOUPE        F_00010cd4   /* rectangle de ADR_TAMPON_PLANCHE -> RLE (eax = source, edx = dest, ebx, ecx) */
#define FN_BARRE_ICONE            F_00016e50   /* icône d'inventaire RLE -> tampon de la barre, 320 de large (eax = dest, edx = pixels, ebx, ecx) */
#define FN_COPIE_ECRAN            F_00010c6c   /* tampon de la pièce -> écran 320×200 (eax = première ligne, défilement compris) */

/* Parties sauvegardées (--charger) */
#define FN_PARTIE_CHARGE          F_00025370   /* charge SAVEGM.NN (eax = NN) : état du jeu, lieu demandé, palette au noir, planches de Bud */
#define FN_CHANGE_LIEU            F_000134c0   /* boucle principale, si un lieu est demandé : passe dans ce lieu */

/* ================================================================== TUCKER.EXE : code */
#define ADR_MINUTEUR_RAPPEL       0x12004u     /* fonction appelée par le minuteur du jeu */
#define TUCKER_MINUTEUR_HZ        46           /* fréquence de ce minuteur */
#define ADR_INT_STUBS             0x373ecu     /* table de stubs « int N ; ret » de FN_INT386X (pour mémoire) */

/* ================================================================== TUCKER.EXE : variables */
/* son */
#define ADR_SOUND_ON              0x41f60u     /* 1 = son actif : les chargements de WAV du jeu ne travaillent qu'à 1 */
#define ADR_SON_ZONE              0x464e8u     /* pointeur : début de la zone où le jeu charge ses WAV (fx, musiques) */
#define ADR_SON_ZONE_COPIE        0x464e4u     /* copie de ce pointeur, faite par son_init */
#define ADR_SON_PILOTE            0x4653cu     /* « pilote » AIL : seulement testé à zéro */
#define ADR_FX_BOUCLE             0x46aa0u     /* dword par canal de bruitage : type de son, 2, 5, 7 = en boucle */
#define ADR_MUS_BOUCLE            0x46f74u     /* dword par canal de musique : 2 = en boucle */
#define ADR_FX_EN_COURS           0x46510u     /* dword par canal de bruitage 0..6 : « en cours » */
#define ADR_MUS_EN_COURS          0x46508u     /* dword par musique 0..1 : « en cours » */
#define ADR_VOIX_EN_COURS         0x46504u     /* dword : voix « en cours » */
#define ADR_LECTEUR_CD            0x465e4u     /* octet : lecteur du CD (1 = A:), pour X:\tucker\speech\ */
/* affichage */
#define ADR_TAMPON_PLANCHE        0x46720u     /* pointeur : tampon 320 de large où le jeu décode les planches PCX */
#define ADR_TAMPON_PIECE          0x46724u     /* pointeur : tampon de la pièce, 640 de large (pour mémoire) */
#define ADR_DEFILEMENT            0x4671cu     /* défilement horizontal de la pièce (pour mémoire) */
#define ADR_TAMPON_BARRE          0x4672cu     /* pointeur : barre d'actions, 320 de large, recopiée chaque image sous la pièce (ligne 140) */
#define ADR_MIROIR                0x4d4bcu     /* dword : FN_SPR_DESSINE_PROFONDEUR dessine en miroir (colonne w - 1 - x) si non nul */
/* cadence : la boucle principale attend « while (tics < tics_par_image) ; » (boucle d'attente, WAIT_LOOP) */
#define ADR_TICS                  0x46500u     /* dword : +1 à chaque appel de ADR_MINUTEUR_RAPPEL (pour mémoire) */
#define ADR_TICS_PAR_IMAGE        0x4225cu     /* dword : tics par image du jeu (pour mémoire) */
/* souris */
#define ADR_SOURIS_X              0x46748u     /* position lue par int 33h fonction 3, en pixels 320×200 (pour mémoire) */
#define ADR_SOURIS_Y              0x4674au
/* verbe de la barre d'actions (0x15670) : 0..8 = lignes 2 à 10 de INFOBAR.TXT (Aller, Regarder, Parler, Ouvrir,
 * Fermer, Donner, Prendre, Déplacer, Utiliser) ; le clic droit le fait passer au suivant et le fige */
#define ADR_VERBE                 0x46f94u     /* dword : verbe courant */
/* zones cliquables du lieu courant (tables remplies au chargement du lieu, lues par les tests « sous la souris »
 * 0x1631c, 0x16450 et 0x206dc ; dword par entrée ; x en coordonnées de la pièce, écran = x - ADR_DEFILEMENT ;
 * le jeu ne cherche rien sous la ligne TUCKER_ZONES_Y_MAX) */
#define ADR_LIEU                  0x466d4u     /* dword : lieu courant */
#define TUCKER_ZONES_Y_MAX        140
#define ADR_ZONES_NB              0x46fbcu     /* zones fixes (DATA4.C) : nombre, 10 au plus */
#define ADR_ZONES_X               0x46fc0u
#define ADR_ZONES_Y               0x46fe8u
#define ADR_ZONES_L               0x47010u
#define ADR_ZONES_H               0x47038u
#define ADR_ZONES_LIEU            0x47088u     /* lieu de destination : non nul pour une sortie */
#define TUCKER_ZONES_MAX          10
#define ADR_OBJETS_NB             0x473d0u     /* objets du lieu (DATA3.C) : nombre */
#define ADR_OBJETS_ACTIF          0x4b030u     /* octet par objet : affiché */
#define ADR_OBJETS_TEXTE          0x4b044u     /* dword par objet : texte, 0 = pas cliquable */
#define ADR_OBJETS_GRAPHISME      0x471a0u     /* dword par objet : numéro de graphisme (DATA.C) */
#define TUCKER_OBJETS_MAX         20
#define ADR_GRAPH_X               0x48150u     /* dword par graphisme : rectangle dans la pièce */
#define ADR_GRAPH_Y               0x48920u
#define ADR_GRAPH_L               0x490f0u
#define ADR_GRAPH_H               0x498c0u
#define TUCKER_GRAPH_MAX          500
#define ADR_PERSOS_NB             0x4f7fcu     /* personnages du lieu (CHARPOS.C) : nombre, 8 au plus */
#define ADR_PERSOS_X              0x4f69cu
#define ADR_PERSOS_Y              0x4f6bcu
#define ADR_PERSOS_L              0x4f6dcu
#define ADR_PERSOS_H              0x4f6fcu
#define ADR_PERSOS_DRAPEAU        0x4f75cu     /* dword : drapeau à tester (0 = toujours présent)… */
#define ADR_PERSOS_DRAPEAU_VAL    0x4f77cu     /* …présent si drapeaux[drapeau] vaut ceci */
#define ADR_DRAPEAUX              0x474ccu     /* dword par drapeau du jeu */
#define TUCKER_PERSOS_MAX         8
/* parties sauvegardées */
#define ADR_LIEU_DEMANDE          0x46790u     /* dword : lieu où aller au prochain tour (0 = aucun) ; 1 au démarrage */
#define ADR_NB_PARTIES            0x466e8u     /* octet : nombre de parties (NOFILES.DTA, octet 0) */
#define ADR_DERNIERE_PARTIE       0x466e9u     /* octet : dernière partie utilisée (NOFILES.DTA, octet 4) */
#define TUCKER_PARTIE_TAILLE      2000         /* taille d'un SAVEGM.NN */
#define TUCKER_PARTIE_OFS_LIEU    0x730        /* dword dans SAVEGM.NN : lieu de la partie */
/* contenu d'un SAVEGM.NN (écrit par 0x25424) : dwords 0..299 = ADR_DRAPEAUX[i], 300..339 = [ADR_PARTIE_VARS2 + 4·i],
 * 340..459 = [ADR_PARTIE_VARS3 + 4·i], puis à 0x730 lieu, 0x734 x et 0x738 y de Bud, 0x73c ADR_PARTIE_73C,
 * 0x740 mot signé ADR_PARTIE_740 ; le reste n'est pas lu */
#define ADR_PARTIE_VARS2          0x4ae04u
#define ADR_PARTIE_VARS3          0x4ab44u
#define ADR_BUD_X                 0x43ddcu     /* dword */
#define ADR_BUD_Y                 0x43de0u     /* dword */
#define ADR_PARTIE_73C            0x4b354u     /* dword */
#define ADR_PARTIE_740            0x4b358u     /* mot signé */
/* Bud et la parole (0x17B80, 0x19056) */
#define ADR_BUD_ETAT              0x4d4b0u     /* dword : 0 arrêt, 1..4 marche, 5 action, 6 parle */
#define ADR_BUD_SCRIPT            0x4d4a8u     /* dword : 1 pendant un script CSDATA (scène) */
#define ADR_PAROLE_DUREE          0x4e964u     /* dword : > 0 tant qu'une bulle est affichée (prolongée tant que la voix joue) */
#define ADR_PAROLE_QUI            0x4f8bcu     /* dword : qui parle (99 = Bud) */
#define TUCKER_NOFILES_TAILLE     10           /* taille de NOFILES.DTA */
#define TUCKER_PARTIE_AUTO        99           /* SAVEGM.99 : sauvegarde automatique (hors NOFILES.DTA, invisible du jeu) */
#define TUCKER_PARTIE_RAPPORT     98           /* SAVEGM.98 : partie jointe aux rapports de bug */
#define TUCKER_PARTIE_MENU        97           /* SAVEGM.97 : partie du menu F12 en cours de chargement (saves.c) */

/* ================================================================== INTRO.EXE */
#define INTRO_FN_INT386X          I_000222a4   /* int386x, même bibliothèque Watcom que FN_INT386X */
/* API AIL de Miles, émulée par ail.c */
#define INTRO_FN_AIL_STARTUP                   I_00014cf9
#define INTRO_FN_AIL_SHUTDOWN                  I_00014e75
#define INTRO_FN_AIL_SET_PREFERENCE            I_00014f08
#define INTRO_FN_AIL_INSTALL_DIG_INI           I_00016032
#define INTRO_FN_AIL_ALLOCATE_SAMPLE_HANDLE    I_0001626a
#define INTRO_FN_AIL_RELEASE_SAMPLE_HANDLE     I_00016448
#define INTRO_FN_AIL_INIT_SAMPLE               I_000164b5
#define INTRO_FN_AIL_SET_SAMPLE_FILE           I_00016522
#define INTRO_FN_AIL_SET_SAMPLE_TYPE           I_000166aa
#define INTRO_FN_AIL_START_SAMPLE              I_0001672c
#define INTRO_FN_AIL_STOP_SAMPLE               I_00016799
#define INTRO_FN_AIL_SET_SAMPLE_PLAYBACK_RATE  I_000168e0
#define INTRO_FN_AIL_SET_SAMPLE_VOLUME         I_00016956
#define INTRO_FN_AIL_SET_SAMPLE_LOOP_COUNT     I_00016a42
#define INTRO_FN_AIL_SAMPLE_STATUS             I_00016ab8
#define INTRO_FN_AIL_MINIMUM_SAMPLE_BUFFER_SIZE I_00017036
#define INTRO_FN_AIL_SAMPLE_BUFFER_READY       I_0001712f
#define INTRO_FN_AIL_LOAD_SAMPLE_BUFFER        I_00017214
/* canaux AIL de l'intro */
#define INTRO_ADR_CANAL_MUSIQUE   0x35f80u     /* poignée du canal de musique */
#define INTRO_ADR_CANAL_NARRATION 0x35f70u     /* poignée du flux audio\*.raw (narration) */
#define INTRO_ADR_CANAUX_FX       0x35e14u     /* poignées des bruitages (dword par canal, pour mémoire) */
/* cadence : attentes listées dans attentes_intro.txt (pour mémoire) */
#define INTRO_ADR_TICS_HORLOGE    0x327b5u     /* word : +1 par le gestionnaire d'IRQ 0 de l'intro */
#define INTRO_FN_SERVICE_SON      I_00010483   /* entretien du son, appelé à chaque tour des attentes */
