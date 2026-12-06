# Construction du jeu avec make, hors de Windows (Linux, Steam Deck…) ; build.bat reste la voie Windows/MSVC.
#   make gen CD=DOSSIER   génère le C depuis TUCKER.EXE et INTRO.EXE du joueur (tools/recomp.py), puis compile
#   make                  compile sans régénérer (C déjà généré dans $(B)/gen_*)
#   make VER=en           autre version du jeu (fr, en, de, es, pl) : sortie dans build_en/…
#   make CC=clang         autre compilateur (gcc par défaut ; zig cc à venir, voir docs/PORTABLE.md)
#   make gen RECOMP=recomp/target/release/dtr-recomp   traducteur Rust (cargo build --release dans recomp/), sans Python
# Sortie : $(B)/tucker (SDL2 + OpenGL) et $(B)/tucker_headless (sans affichage, pour les essais).
# Dépendances : un compilateur C99, SDL2 (pkg-config sdl2), OpenGL (libGL).

VER ?= fr
CD ?= ../extracted/iso/TUCKER
PYTHON ?= python3
RECOMP ?= $(PYTHON) -I tools/recomp.py
PKG_CONFIG ?= pkg-config

# jeu d'adresses : la version polonaise a le code de l'espagnole
ADDR := $(if $(filter pl,$(VER)),es,$(VER))
DEF_fr :=
DEF_en := -DDTR_ADDR_EN
DEF_es := -DDTR_ADDR_ES
DEF_de := -DDTR_ADDR_DE
DEF := $(DEF_$(ADDR)) $(if $(filter pl,$(VER)),-DDTR_VER_PL)
B := $(if $(filter fr,$(VER)),build,build_$(VER))
O := $(B)/obj-unix

# version inscrite dans les rapports de bug (commit, suivi de + si runtime/ a des modifications non commitées)
COMMIT := $(shell git rev-parse --short HEAD 2>/dev/null || echo inconnu)$(shell git diff --quiet HEAD -- runtime 2>/dev/null || echo +)

# -fsigned-char : char est signé sur x86 mais pas sur ARM (le runtime le suppose signé, comme MSVC)
# -fwrapv et -fno-strict-aliasing : le C traduit suppose l'arithmétique et la mémoire « à la x86 »,
# comme MSVC qui n'exploite ni le débordement signé ni l'aliasing strict
CFLAGS ?= -O2
# -Wno-date-time : zig cc refuse __DATE__/__TIME__ par défaut (date de compilation des rapports de bug)
# (override : un CFLAGS donné en ligne de commande s'ajoute à ces options au lieu de les remplacer)
override CFLAGS += -std=gnu11 -fwrapv -fno-strict-aliasing -fsigned-char -Wno-unused-result -Wno-date-time -Wno-comment -Iruntime -I$(B)/gen_tucker -I$(B)/gen_intro \
          $(DEF) -DDTR_COMMIT=\"$(COMMIT)\"
SDL_CFLAGS := $(shell $(PKG_CONFIG) --cflags sdl2)
SDL_LIBS := $(shell $(PKG_CONFIG) --libs sdl2)
LDLIBS := -lm -lpthread

JEU := cpu fpu loader dos machine audio ail menu zones report saves crash mods hd png sprites overrides main
SDL_SRC := host_sdl gfx_gl hd_sprites dxt
GEN := $(wildcard $(B)/gen_tucker/*.c $(B)/gen_intro/*.c)
JEU_OBJ := $(JEU:%=$(O)/%.o) $(patsubst $(B)/%.c,$(O)/%.o,$(GEN))

all: $(B)/tucker $(B)/tucker_headless

$(B)/tucker_headless: $(O)/host_headless.o $(JEU_OBJ)
	$(CC) -o $@ $^ $(LDFLAGS) $(LDLIBS)

$(B)/tucker: $(SDL_SRC:%=$(O)/%.o) $(JEU_OBJ)
	$(CC) -o $@ $^ $(LDFLAGS) $(SDL_LIBS) -lGL $(LDLIBS)

$(O)/%.o: runtime/%.c runtime/*.h
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) $(SDL_CFLAGS) -c -o $@ $<

$(O)/gen_%.o: $(B)/gen_%.c
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) -c -o $@ $<

gen:
	$(RECOMP) "$(CD)/TUCKER.EXE" $(B)/gen_tucker tucker F $(ADDR)
	$(RECOMP) "$(CD)/INTRO.EXE" $(B)/gen_intro intro I $(ADDR)
	$(MAKE) all

clean:
	rm -rf $(O) $(B)/tucker $(B)/tucker_headless

.PHONY: all gen clean
