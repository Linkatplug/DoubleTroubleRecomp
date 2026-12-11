<p align="center"><img src="docs/images/logo-en.png" alt="DoubleTroubleRecomp"></p>

🇺🇸 [English](README.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇪🇸 [Español](README.es.md) · 🇵🇱 **Polski**

**Statyczna rekompilacja gry *Bud Tucker in Double Trouble* (Merit Studios, DOS, 1996) do natywnego C.**

Koniec z DOSBoksem: oryginalny kod x86 jest tłumaczony na C, kompilowany na twój komputer i podłączony do SDL2.
Celem jest przywrócenie gry do życia: ostra i płynna na dużych ekranach, od 1080p do 4K, otwarta na mody, bez
modyfikowania i rozpowszechniania oryginalnych plików. **Windows, Linux, Steam Deck i 64-bitowy Linux ARM**
(Raspberry Pi, ClockworkPi).

<p align="center"><a href="https://www.youtube.com/watch?v=W6_eQepEjxk"><img src="https://img.youtube.com/vi/W6_eQepEjxk/maxresdefault.jpg" alt="Obejrzyj film (po angielsku)" width="640"></a><br>▶️ <b><a href="https://www.youtube.com/watch?v=W6_eQepEjxk">Obejrzyj film (po angielsku)</a></b></p>

> ⚠️ Prace w toku. **Musisz mieć oryginalną grę**: to repozytorium nie zawiera żadnych plików gry ani kodu
> wygenerowanego z jej plików wykonywalnych.

> 💿 **Potrzebna jest własna kopia gry.** Rozpoznawane wersje: **angielska (US)**, francuska, niemiecka, hiszpańska i polska. Gra nie jest już sprzedawana; można ją znaleźć na stronach z abandonware. **W naszym launcherze archiwum (`.zip`, `.rar`, `.7z`) nie działa bezpośrednio: najpierw je rozpakuj** (prawy przycisk → *Wyodrębnij wszystkie* albo 7-Zip). RecompLauncher przyjmuje bezpośrednio obraz `.iso` lub `.zip` płyty.

> 🎮 **Zgodne z [RecompLauncher](https://recomplauncher.com)**: instalacja i gra jednym kliknięciem, z pliku `.iso` lub `.zip` płyty. **[Poradnik: gra z RecompLauncherem (po angielsku)](https://github.com/Linkatplug/DoubleTroubleRecomp/wiki/RecompLauncher-EN)**

[![Get it on RecompLauncher](https://recomplauncher.com/assets/press/launcher/badge-dark.svg)](https://recomplauncher.com/game/doubletroublerecomp)

## Pobieranie

Wszystko jest na stronie [opublikowanych wersji](https://github.com/Linkatplug/DoubleTroubleRecomp/releases).
**Nic do instalowania**: kompilator (zig), tłumacz i SDL2 są dołączone, launcher też.

| Komputer | Release **v0.3.1** |
|---|---|
| **Windows 64-bit** | `DoubleTroubleRecomp-v0.3.1.zip`: rozpakuj i otwórz `DoubleTroubleLauncher.exe` |
| **Linux PC, Steam Deck** | `DoubleTroubleRecomp-v0.3.1-x86_64.AppImage` (albo `…-Linux-x64.tar.xz`, jako folder): otwiera launcher |
| **Linux ARM 64-bit** (Raspberry Pi, ClockworkPi) | `DoubleTroubleRecomp-v0.3.1-aarch64.AppImage` (albo `…-Linux-arm64.tar.xz`) |

Gra jest **tłumaczona i kompilowana na twoim komputerze, z twojej kopii**, w około minutę, tylko za pierwszym
razem. „Wersje wstępne” (`…-test…`) służą do wypróbowania nowości. Stara `v0.1.0` wymagała instalacji Pythona,
capstone i Build Tools: już nie.

### 🎮 Z [RecompLauncher](https://recomplauncher.com)

Grę można też zainstalować z RecompLaunchera, który zbiera rekompilacje gier: instalacja i aktualizacje jednym kliknięciem, zapisy kopiowane po każdej sesji, tryb Big Picture dla pada. Podaj mu swoją kopię (obraz `.iso`, `.zip` płyty lub folder): raz przygotuje i skompiluje grę, a potem **Graj** uruchamia ją od razu na pełnym ekranie. Ustawienia są na stronie gry. Aby wyeksportować obrazy lub zrobić pakiet HD, otwórz `DoubleTroubleLauncher` w folderze gry. **[Poradnik (po angielsku)](docs/AVEC_RECOMPLAUNCHER.en.md)**

> ⚠️ **Na razie: tła HD tak, sprite'y HD nie.** Tła HD wyglądają dobrze, ale postacie i przedmioty HD
> (sprite'y) wciąż mają błędy: ucięte obrazy, niektóre postacie się nie pojawiają. Najlepiej grać z pakietem HD
> **z odznaczonym „Postacie i przedmioty”** (w launcherze albo w grze klawiszem F12).

### 📖 [Pełny poradnik: instalacja i gra](docs/GUIDE.pl.md)

Wszystko krok po kroku: który plik wziąć, launcher w Windows, AppImage w Linuksie, Steam Deck i kontroler,
filtry, pakiet HD, mody, zapisy, rozwiązywanie problemów. Także na
[wiki](https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki).

### 🎨 [Tekstury HD: eksport, powiększanie, retusz (po angielsku)](docs/TEXTURES.en.md)

Pakiet teł HD jednym kliknięciem z [Upscayl](https://upscayl.org) (darmowy, **instalowany osobno**) albo
dowolnym narzędziem, w Windows, Linuksie, na Steam Decku i Raspberry Pi.

---

## Stan prac

| Część | Stan |
|---|---|
| Tłumaczenie x86 → C (`TUCKER.EXE`: 960 funkcji, `INTRO.EXE`: 540) | ✅ |
| Środowisko uruchomieniowe: CPU, FPU x87, DOS/4GW, VGA, zegar PIT | ✅ |
| Intro (logo Merit, tytuł, laboratorium) | ✅ |
| Gra: miejsca, interfejs, czasowniki, poruszanie się | ✅ grywalna |
| Dźwięk: mikser SDL2, emulowany sterownik AIL (efekty, muzyka, głosy) | ✅ |
| Przerywniki | 🚧 |
| Menu ustawień w grze (F12), `settings.ini` wspólny z launcherem | ✅ |
| Obraz OpenGL 3.3 lub OpenGL ES 3.0 (Raspberry Pi); filtry Ostry, Wygładzony, xBR, CRT; 4:3 | ✅ |
| Mody i pakiet teł HD (Upscayl lub dowolne narzędzie) | ✅ |
| Sprite'y HD: postacie, przedmioty, kursor | ✅ eksperymentalne |
| Wersje gry: angielska (US), francuska, niemiecka, hiszpańska, polska | ✅ |
| Napisy (F2) w wersjach EN, DE, ES, PL | ✅ |
| Kompilacja bez instalowania czegokolwiek: tłumacz w Rust, dołączony zig | ✅ |
| Launcher Windows i Linux: kompilacja, zapisy dla każdej wersji, mody, pakiet HD, aktualizacje | ✅ |
| Linux PC i 64-bitowy Linux ARM (AppImage, z launcherem) | ✅ |
| Steam Deck: pełny ekran, kontroler (koło czasowników, karta pomocy) | ✅ sprawdzony na prawdziwym Decku |
| Komunikaty poza launcherem w 5 językach (`--langue`) | ✅ |
| Raporty błędów (F12 lub awaria), zgłoszenie na GitHubie | ✅ |

Pełna mapa drogowa: [docs/ROADMAP.en.md](docs/ROADMAP.en.md).

### 🔍 [Dokumentacja techniczna: co wiemy o grze (po angielsku)](docs/TECHNIQUE.en.md)

## Jak to działa

```
TUCKER.EXE / INTRO.EXE  (LE, DOS/4GW, gracza)
        │
        ▼  dtr-recomp  (tłumacz w Rust, Capstone; albo tools/recomp.py w Pythonie)
build/gen_*/*.c  ─────────►  jedna funkcja C na funkcję x86
        │
        ▼  zig cc (dołączony); albo MSVC, gcc
runtime/  ── cpu, fpu, loader, dos, machine, audio, ail
          ── overrides.c   funkcje gry przepisane ręcznie (punkt zaczepienia modów)
          ── host_sdl.c    okno, klawiatura, mysz, kontroler, dźwięk
        │
        ▼
build/tucker.exe  (build/tucker w Linuksie)
```

## Launcher (Windows i Linux)

Graficzny launcher robi wszystko za ciebie: wybór gry (folder, napęd lub obraz `.iso` montowany
automatycznie), sprawdzenie wymagań, generowanie i kompilacja, a potem uruchomienie gry. Ustawia też obraz i
dźwięk (z podglądem filtrów), zarządza zapisami i modami oraz tworzy pakiet HD. W 5 językach.

<p align="center"><img src="docs/images/launcher-pl-3-accueil.jpg" alt="Launcher" width="800"></p>

Jest gotowy w release: w Windows kliknij dwukrotnie `DoubleTroubleLauncher.exe`; w Linuksie i na Steam Decku
otwórz AppImage, która go otworzy. Kompiluje dołączonym zig; MSVC zostaje opcją dla programistów. Jego wersja
widnieje na pasku tytułu. Bez launchera `DoubleTroubleRecomp.bat` (Windows) i AppImage z `--sans-launcher`
(Linux) pytają o folder gry, kompilują i uruchamiają grę; ich komunikaty idą za językiem systemu (`--langue pl`
go wymusza).

## Kompilacja ze źródeł

Dla programistów. Szczegóły w [poradniku, sekcja 14](docs/GUIDE.pl.md#14-kompilacja-ze-źródeł).

| System | Polecenie | Wymaga |
|---|---|---|
| Windows | `build_zig.bat FOLDER_GRY` | zig 0.14.1 w `third_party\zig`, SDL2 2.32.10 w `third_party\SDL2-2.32.10`, tłumacza (`cargo build --release` w `recomp\`) |
| Windows | `build.bat FOLDER_GRY` | Build Tools 2022 (MSVC), Python 3.12 z `capstone`, SDL2 |
| Linux | `sh build_zig.sh FOLDER_GRY` | zig, nagłówki SDL2, tłumacz; albo `make gen CD=FOLDER` z gcc, `libsdl2-dev`, Pythonem i `capstone` |

`… nogen [VER]` kompiluje bez ponownego tłumaczenia. Wynik: `build\tucker.exe` (albo `build_<ver>\` dla innych
wersji gry). Opcje gry: [docs/SETTINGS.en.md](docs/SETTINGS.en.md). Mody i pakiet HD:
[docs/TEXTURES.en.md](docs/TEXTURES.en.md) i [docs/MODS.en.md](docs/MODS.en.md).

**F11** lub **Alt+Enter**: pełny ekran. **F10**: pakiet HD wł. / wył. **Spacja** (przytrzymana): klikalne
strefy. **F2**: napisy. **F12**: menu ustawień. Kontrolery są obsługiwane (zob. poradnik).

## Informacje prawne

*Bud Tucker in Double Trouble* © 1996 Merit Studios. Ten projekt nie jest powiązany z żadnym posiadaczem praw.
Nie zawiera ani nie rozpowszechnia żadnych plików gry ani kodu pochodzącego z jej plików wykonywalnych: kod C
jest generowany lokalnie, z kopii gracza, w `build/` (poza repozytorium).

## Licencja

Projekt **open source** na [licencji MIT](LICENSE): możesz swobodnie wykorzystywać kod, zmieniać go,
rozpowszechniać lub budować na nim, **pod warunkiem wskazania autora** (LinkAtPlug) i zachowania informacji o
prawach autorskich z pliku `LICENSE`.

Licencja obejmuje kod i dokumentację projektu, nie grę (© 1996 Merit Studios), której pliki nie są dostarczane.
Narzędzia dołączone do release zachowują własne licencje: SDL2 (zlib), zig (MIT), Capstone, wbudowany w tłumacza
(BSD), i czcionka Bangers (SIL Open Font License).

☕ Podoba ci się projekt? [Postaw mi kawę](https://buymeacoffee.com/linkatplug).
