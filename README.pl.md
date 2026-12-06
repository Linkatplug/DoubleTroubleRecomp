<p align="center"><img src="docs/images/logo-en.png" alt="DoubleTroubleRecomp"></p>

🇫🇷 [Français](README.md) · 🇺🇸 [English](README.en.md) · 🇩🇪 [Deutsch](README.de.md) · 🇪🇸 [Español](README.es.md) · 🇵🇱 **Polski**

**Statyczna rekompilacja gry *Bud Tucker in Double Trouble* (Merit Studios, DOS, 1996) do natywnego C.**

Koniec z DOSBoksem: oryginalny kod x86 jest tłumaczony na C, kompilowany dla Windows i podłączony do
SDL2. Celem jest przywrócenie gry do życia: ostra i płynna na dużych ekranach, od 1080p do 4K, otwarta
na mody, bez modyfikowania i rozpowszechniania oryginalnych plików gry.

> ⚠️ Prace w toku. **Musisz mieć oryginalną grę**: to repozytorium nie zawiera żadnych plików gry
> ani kodu wygenerowanego z jej plików wykonywalnych.

> 💿 **Obecnie obsługiwana wersja: francuskie CD jako obraz ISO**, ta z [tej strony Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (sekcja „Version ISO”, tam wszystko jest wyjaśnione). Jak sprawdzić: `TUCKER\TUCKER.EXE` ma **284 677 bajtów**. Wersje angielską, niemiecką, hiszpańską i polską launcher rozpoznaje i kompiluje, ale są jeszcze w testach (hiszpańska nie ma głosów: jej kwestie zostają na ekranie na tyle długo, by je przeczytać) ([szczegóły, po angielsku](docs/TECHNIQUE.en.md#7-game-versions)). Wersje angielską (USA), niemiecką, hiszpańską i polską znajdziesz na [tej stronie MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Archiwum (`.zip`, `.rar`, `.7z`) nie zadziała bezpośrednio: najpierw je rozpakuj** (prawy klik → *Wyodrębnij wszystkie* albo 7-Zip). Bezpośrednio działa tylko obraz `.iso`.

> 📦 **Wersja gotowa do użycia**: [Release v0.1.0](https://github.com/Linkatplug/DoubleTroubleRecomp/releases) zawiera projekt z już skompilowanym launcherem (nie trzeba instalować Rusta). To migawka obecnego stanu, stabilna, ale bez automatycznych aktualizacji: po nowości pobierz kolejną Release. Python, Build Tools i SDL2 są nadal potrzebne do skompilowania gry (launcher się tym zajmie). 🚧 **W toku**: prostsza instalacja, bez instalowania tych wszystkich narzędzi (tłumacz i kompilator dostarczone z projektem), która posłuży też wersji na Linuksa i Steam Decka ([plan, po angielsku](docs/ROADMAP.en.md)).

> ⚠️ **Na razie: tła HD tak, sprite'y HD nie.** Tła HD wyglądają dobrze, ale postacie i przedmioty HD
> (sprite'y) wciąż mają błędy: ucięte obrazki, niektóre postacie się nie pojawiają. Zalecamy grać
> z pakietem HD **z odznaczonym „Postacie i przedmioty”** (w launcherze lub w grze klawiszem F12).

### 📖 [Pełny poradnik: instalacja, kompilacja i gra](docs/GUIDE.pl.md)

Wszystko krok po kroku, od pustego komputera do gry w 4K: narzędzia do zainstalowania, launcher,
filtry, pakiet HD, mody, zapisy gry, rozwiązywanie problemów. Także na
[wiki](https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki).

### 🎨 [Tekstury HD: eksport, powiększanie, retusz (po angielsku)](docs/TEXTURES.en.md)

Pakiet teł HD jednym kliknięciem z [Upscayl](https://upscayl.org) (darmowy, **instalowany osobno**)
albo dowolnym innym narzędziem.

---

## Stan prac

| Część | Stan |
|---|---|
| Tłumaczenie x86 → C (`TUCKER.EXE`: 960 funkcji, `INTRO.EXE`: 540) | ✅ |
| Środowisko uruchomieniowe: CPU, FPU x87, DOS/4GW, VGA, zegar PIT | ✅ |
| Intro (logo Merit, tytuł, laboratorium) | ✅ |
| Gra: lokacje, interfejs, czasowniki, chodzenie | ✅ grywalna, w testach |
| Dźwięk: mikser SDL2, emulacja sterownika AIL (efekty, muzyka, mowa) | ✅ |
| Przerywniki filmowe | 🚧 |
| Menu ustawień w grze (F12), `settings.ini` wspólny z launcherem | ✅ |
| Renderowanie OpenGL, filtry (ostry, gładki, xBR, CRT), format 4:3 | ✅ |
| Mody i pakiet teł HD (Upscayl lub dowolne narzędzie) | ✅ |
| Sprite'y HD: postacie, przedmioty, kursor | ✅ eksperymentalne |
| Wersje gry: francuska, angielska (USA), niemiecka, hiszpańska, polska | ✅ FR; pozostałe w testach |
| Napisy (F2) w wersjach EN, DE, ES, PL | ✅ |
| Launcher: kompilacja, zapisy dla każdej wersji, mody, aktualizacje | ✅ |
| Raporty błędów (F12 lub awaria), zgłaszanie na GitHubie | ✅ |

Pełna mapa drogowa (po angielsku): [docs/ROADMAP.en.md](docs/ROADMAP.en.md).

### 🔍 [Dokumentacja techniczna: co wiemy o grze (po angielsku)](docs/TECHNIQUE.en.md)

Plik wykonywalny, pętla gry, formaty plików, język przerywników, wersje gry i działanie rekompilacji.
Pełny notatnik inżynierii wstecznej: [docs/ANALYSE.en.md](docs/ANALYSE.en.md).

## Jak to działa

```
TUCKER.EXE / INTRO.EXE  (LE, DOS/4GW, z kopii gracza)
        │
        ▼  tools/recomp.py  (Capstone, zejście rekurencyjne + relokacje)
build/gen_*/*.c  ─────────►  jedna funkcja C na każdą funkcję x86
        │
        ▼  MSVC
runtime/  ── cpu, fpu, loader, dos, machine, audio, ail
          ── overrides.c   funkcje gry przepisane ręcznie (punkt zaczepienia modów)
          ── host_sdl.c    okno, klawiatura, mysz, dźwięk
        │
        ▼
build/tucker.exe
```

- **Wierne tłumaczenie**: każda instrukcja staje się kodem C działającym na stanie emulowanego CPU
  (rejestry, stos w pamięci, flagi liczone leniwie). Oryginalne zachowanie zostaje zachowane.
- **Overrides**: `runtime/overrides_tucker.txt` i `runtime/overrides_intro.txt` zawierają adresy
  funkcji zastąpionych ręcznie napisanym C (`overrides.c`). Oryginalna funkcja pozostaje dostępna jako
  `F_xxxxxxxx_orig`. Przez ten mechanizm przechodzi dźwięk, wywołania systemowe, a później
  renderowanie i mody.

## Launcher (najprościej)

Graficzny launcher zrobi wszystko za ciebie: wybór gry (folder, napęd lub obraz `.iso`, montowany
automatycznie), sprawdzenie wymagań, instalacja `capstone` lub pobranie SDL2 jednym kliknięciem,
generowanie i kompilacja, a potem uruchomienie gry. Ustawia też obraz i dźwięk (z podglądem filtrów),
zarządza zapisami gry i modami oraz tworzy pakiet HD. Jest dostępny w 5 językach: francuskim,
angielskim, niemieckim, hiszpańskim i polskim.

<p align="center"><img src="docs/images/launcher-pl-3-accueil.jpg" alt="Launcher" width="800"></p>

```bat
cd launcher
cargo build --release
target\release\DoubleTroubleLauncher.exe
```

Ustawienia są zapisywane w `%APPDATA%\DoubleTroubleRecomp\launcher.ini`.

## Ręczna kompilacja

### Wymagania

- Windows 10/11 x64
- [Visual Studio Build Tools 2022](https://visualstudio.microsoft.com/downloads/) (narzędzia C++)
- Python 3.12 z `capstone` 5: `pip install capstone`
- [SDL2 2.32.10](https://github.com/libsdl-org/SDL/releases) (`SDL2-devel-2.32.10-VC.zip`),
  rozpakowany do `third_party/SDL2-2.32.10/`
- Oryginalna gra (CD lub ISO), **wersja francuska** (patrz wyżej)

### Pliki gry

Domyślnie projekt szuka:

| Opcja | Domyślnie | Zawartość |
|---|---|---|
| `--cd` | `../extracted/iso/TUCKER` | pliki z CD (w tym `TUCKER.EXE`, `INTRO.EXE`) |
| `--hd` | `../Install/C/TUCKER` | pliki zainstalowane na dysku |
| `--root` | `../Install/C` | katalog główny dysku „C:” widzianego przez grę |
| `--saves` | `saves` | zapisy gry |

### Kompilacja

```bat
build.bat          :: generuje C z plików EXE gracza, potem kompiluje
build.bat nogen    :: kompiluje ponownie bez generowania
```

Wynik: `build\tucker.exe` (SDL2) i `build\tucker_headless.exe` (bez obrazu, do testów).

## Uruchamianie

```bat
build\tucker.exe --son
```

| Opcja | Działanie |
|---|---|
| `--son` | włącza dźwięk |
| `--sans-intro` | pomija intro |
| `--intro` | odtwarza tylko intro |
| `--resolution SxW` | rozmiar okna w pikselach (na przykład `1920x1080`) |
| `--echelle N` | dawne ustawienie ×N (domyślnie 3: 960×720) |
| `--plein` | uruchamia na pełnym ekranie |
| `--filtre NAZWA` | `nearest`, `smooth`, `xbr` lub `crt` |
| `--sans-mods`, `--sans-hd` | bez modów, bez pakietu HD |
| `-v` | szczegółowy dziennik |

**F11** lub **Alt+Enter**: pełny ekran wł./wył. **F10**: pakiet HD wł./wył. **Spacja**
(przytrzymana): klikalne obszary. **F2**: napisy (wersje angielska, niemiecka, hiszpańska, polska). **F12**: menu ustawień. Wszystkie opcje i klucze ustawień (po
angielsku): [docs/SETTINGS.en.md](docs/SETTINGS.en.md). Mody i pakiet HD: [docs/TEXTURES.en.md](docs/TEXTURES.en.md)
(samouczek) i [docs/MODS.en.md](docs/MODS.en.md) (format).

## Struktura

```
build.bat            skrypt kompilacji (MSVC)
tools/
  le.py              czytnik formatu LE (DOS/4GW)
  recomp.py          tłumacz x86 → C
runtime/             środowisko C (CPU, DOS, sprzęt, dźwięk, hosty, overrides)
launcher/            graficzny launcher (Rust, egui)
assets/icon/         ikona projektu (tools/make_icon.py)
docs/                poradnik, ustawienia, mody, mapa drogowa
mods/                twoje mody i pakiety HD (tworzone lokalnie, wyłączone z repozytorium)
```

## Informacje prawne

*Bud Tucker in Double Trouble* © 1996 Merit Studios. Ten projekt nie jest powiązany z żadnym
posiadaczem praw. Nie zawiera ani nie rozpowszechnia żadnych plików gry ani kodu pochodzącego z jej
plików wykonywalnych: kod C jest generowany lokalnie, z własnej kopii gracza, w `build/` (wyłączonym
z repozytorium).

## Licencja

Projekt **open source** na [licencji MIT](LICENSE): możesz swobodnie brać kod, zmieniać go,
rozpowszechniać lub na nim budować, **pod warunkiem podania autora** (LinkAtPlug) przez zachowanie
informacji o prawach autorskich z pliku `LICENSE`.

Licencja obejmuje kod i dokumentację projektu, a nie grę (© 1996 Merit Studios), z której nie jest
dostarczany żaden plik. SDL2 (licencja zlib) i czcionka Bangers (SIL Open Font License) zachowują
własne licencje.

☕ Podoba ci się projekt? [Postaw mi kawę](https://buymeacoffee.com/linkatplug).
