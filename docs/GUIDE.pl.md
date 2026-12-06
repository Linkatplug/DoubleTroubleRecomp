<p align="center"><img src="images/title-guide.png" alt="Pełny poradnik: instalacja, kompilacja, gra w 4K"></p>

# Pełny poradnik: instalacja, kompilacja i gra

🇫🇷 [Français](GUIDE.md) · 🇺🇸 [English](GUIDE.en.md) · 🇩🇪 [Deutsch](GUIDE.de.md) · 🇪🇸 [Español](GUIDE.es.md) · 🇵🇱 **Polski**

Ten poradnik zaczyna od komputera z Windows, na którym nic nie jest zainstalowane, i prowadzi aż do
gry na pełnym ekranie, z filtrami, pakietem HD i modami. Licz na około pół godziny, głównie na
pobieranie.

> ℹ️ Dokumenty techniczne (ustawienia, mody, tekstury HD, mapa drogowa) istnieją tylko po francusku
> i angielsku: linki poniżej prowadzą do wersji angielskiej.

## ⚡ W skrócie

| Krok | Co | Szczegóły |
|:---:|---|---|
| **1** | Zainstaluj Build Tools 2022 (C++), Python 3.12 (pole PATH) i Rust | [sekcja 2](#2-instalacja-narzędzi) |
| **2** | Pobierz projekt: `git clone` lub ZIP | [sekcja 3](#3-pobranie-projektu) |
| **3** | Skompiluj i otwórz launcher: `cargo build --release` | [sekcja 5](#5-z-launcherem-zalecane) |
| **4** | W launcherze: wybierz grę, potem **Wygeneruj i skompiluj** | [sekcja 5](#pierwsza-konfiguracja) |
| **5** | **GRAJ**! Potem, jeśli chcesz, utwórz pakiet HD | [sekcje 8 i 9](#8-piękny-obraz-na-dużym-ekranie) |

- [1. Czego potrzebujesz](#1-czego-potrzebujesz)
- [2. Instalacja narzędzi](#2-instalacja-narzędzi)
- [3. Pobranie projektu](#3-pobranie-projektu)
- [4. Przygotowanie oryginalnej gry](#4-przygotowanie-oryginalnej-gry)
- [5. Z launcherem (zalecane)](#5-z-launcherem-zalecane)
- [6. Bez launchera (wiersz poleceń)](#6-bez-launchera-wiersz-poleceń)
- [7. W grze](#7-w-grze)
- [8. Piękny obraz na dużym ekranie](#8-piękny-obraz-na-dużym-ekranie)
- [9. Pakiet teł HD](#9-pakiet-teł-hd)
- [10. Mody](#10-mody)
- [11. Zapisy gry](#11-zapisy-gry)
- [12. Jak to działa](#12-jak-to-działa)
- [13. Rozwiązywanie problemów](#13-rozwiązywanie-problemów)
- [14. Aktualizacja, odinstalowanie](#14-aktualizacja-odinstalowanie)

---

## 1. Czego potrzebujesz

| | |
|---|---|
| **Oryginalna gra** | *Bud Tucker in Double Trouble* (Merit Studios, 1996): płyta CD, jej obraz `.iso` lub kopia jej plików, **wersja francuska** (patrz [§ 4](#4-przygotowanie-oryginalnej-gry)). Projekt **nie** zawiera żadnych plików gry. |
| **System** | Windows 10 lub 11, 64-bitowy. |
| **Grafika** | Zgodna z OpenGL 3.3: każda karta lub układ graficzny z ostatnich dziesięciu lat. |
| **Dysk** | Około 8 GB na narzędzia (głównie Visual Studio Build Tools), 700 MB na skompilowany projekt z launcherem i około 350 MB na każdy pakiet HD. |

Gra nie jest emulowana: jej kod jest tłumaczony na C i kompilowany na twoim komputerze, dlatego
potrzebny jest kompilator. Tłumaczenie powstaje **z twojej własnej kopii**: nic z gry nie przechodzi
przez Internet.

## 2. Instalacja narzędzi

Zainstaluj je w tej kolejności. Kliknij dwukrotnie każdy instalator i zostaw ustawienia domyślne,
chyba że napisano inaczej.

| Narzędzie | Po co | Gdzie |
|---|---|---|
| **Visual Studio Build Tools 2022** | Kompilator C od Microsoftu (MSVC). Rust też go używa. | [visualstudio.microsoft.com/downloads](https://visualstudio.microsoft.com/downloads/), sekcja „Tools for Visual Studio” |
| **Python 3.12** | Uruchamia tłumacza x86 → C (`tools/recomp.py`). | [python.org/downloads](https://www.python.org/downloads/) |
| **Rust** | Kompiluje launcher. | [rustup.rs](https://rustup.rs/) (`rustup-init.exe`) |
| **Git** *(opcjonalnie)* | Do pobrania projektu i jego aktualizacji. | [git-scm.com](https://git-scm.com/download/win) |
| **Upscayl** *(opcjonalnie)* | Do utworzenia pakietu HD (tła, postacie i przedmioty) jednym kliknięciem. Nie jest dołączony do projektu: zainstaluj go, jeśli chcesz pakiet HD ([szczegóły](TEXTURES.en.md#1-install-upscayl)). | [upscayl.org](https://upscayl.org) |

Zwróć uwagę na:

- **Build Tools**: w instalatorze zaznacz pakiet roboczy **„Programowanie aplikacji klasycznych
  w języku C++”** („Desktop development with C++”). Zawiera MSVC v143 i Windows SDK. Nic więcej nie
  jest potrzebne.
- **Python**: na pierwszym ekranie zaznacz **„Add python.exe to PATH”**. Bez tego ani launcher, ani
  `build.bat` nie znajdą Pythona. Moduł `capstone` można potem zainstalować jednym kliknięciem
  z launchera (albo poleceniem `python -m pip install capstone`).
- **Rust**: `rustup-init.exe` proponuje instalację domyślną (klawisz **1**, Enter). Sprawdza, czy są
  Build Tools: zainstaluj je najpierw.
- **SDL2** (biblioteka okna, klawiatury i dźwięku) nie wymaga ręcznej instalacji: launcher pobiera
  ją do projektu.

Po instalacji **zamknij i otwórz ponownie** okna PowerShell, żeby widziały nowe programy.

## 3. Pobranie projektu

Z Gitem, w PowerShell, w dowolnym miejscu:

```powershell
git clone https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp.git
cd DoubleTroubleRecomp
```

Bez Gita: na stronie repozytorium użyj przycisku **Download** (lub *Code → ZIP*) i rozpakuj archiwum.
Unikaj folderów synchronizowanych (OneDrive): kompilacja jest tam powolna.

## 4. Przygotowanie oryginalnej gry

> 💿 **Obecnie obsługiwana wersja: francuskie CD jako obraz ISO**, ta z [tej strony Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (sekcja „Version ISO”, tam wszystko jest wyjaśnione). Jak sprawdzić: `TUCKER\TUCKER.EXE` ma **284 677 bajtów**. Wersje angielską, niemiecką, hiszpańską i polską launcher rozpoznaje i kompiluje, ale są jeszcze w testach (hiszpańska nie ma głosów: jej kwestie zostają na ekranie na tyle długo, by je przeczytać) ([szczegóły](TECHNIQUE.en.md#7-game-versions)). Wersje angielską (USA), niemiecką, hiszpańską i polską znajdziesz na [tej stronie MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Archiwum (`.zip`, `.rar`, `.7z`) nie zadziała bezpośrednio: najpierw je rozpakuj** (prawy klik → *Wyodrębnij wszystkie* albo 7-Zip). Bezpośrednio działa tylko obraz `.iso`.

Projekt potrzebuje folderu zawierającego **`TUCKER.EXE`** i **`INTRO.EXE`** razem z pozostałymi
plikami z CD (obrazy, dźwięki, filmy). Trzy możliwości:

1. **Kopia na dysku (zalecane)**: skopiuj folder `TUCKER` z płyty, na przykład do
   `C:\Gry\TUCKER`. Do gry nie będziesz potrzebować płyty.
2. **Płyta w napędzie**: wybierz napęd, na przykład `D:\`. Launcher sam znajdzie podfolder
   `TUCKER`. Płyta musi zostać w napędzie podczas gry.
3. **Obraz `.iso`**: launcher montuje go automatycznie przy każdym uruchomieniu (Windows robi to bez
   dodatkowego oprogramowania). Archiwum `.zip`, `.rar` lub `.7z` nie otworzy się w ten sposób:
   najpierw je rozpakuj, potem wybierz obraz `.iso` albo folder `TUCKER` ze środka.

*Zaawansowane*: jeśli masz też folder `C:\TUCKER` utworzony przez oryginalną instalację DOS, możesz
go wskazać w launcherze („Zaawansowane: folder instalacji”). To opcjonalne: w przeciwnym razie gra
czyta wszystko z płyty lub jej kopii.

## 5. Z launcherem (zalecane)

### Kompilacja i otwarcie launchera

Jednorazowo, w PowerShell, w folderze projektu:

```powershell
cd launcher
cargo build --release
.\target\release\DoubleTroubleLauncher.exe
```

Pierwsza kompilacja pobiera biblioteki Rusta i trwa kilka minut. Potem uruchamiaj bezpośrednio
`launcher\target\release\DoubleTroubleLauncher.exe` (możesz utworzyć skrót na pulpicie).

Launcher mówi w 5 językach: francuskim, angielskim, niemieckim, hiszpańskim i polskim. Wybierasz go
w prawym górnym rogu, w menu **Language** (z flagą). Muzyka launchera podąża za językiem: każdy
język ma własną wersję piosenki tytułowej.

### Pierwsza konfiguracja

Przy pierwszym uruchomieniu otwiera się konfiguracja w trzech krokach. Po lewej kroki, po prawej
gra, której nie da się jeszcze uruchomić:

<p align="center"><img src="images/launcher-pl-1-premier-lancement.jpg" alt="Pierwsze uruchomienie: gra nie została jeszcze znaleziona" width="900"></p>

1. **Oryginalna gra**: **Folder…** (kopia lub napęd CD) albo **Obraz ISO…**. Zielona kropka „Gra
   znaleziona” potwierdza, że `TUCKER.EXE` i `INTRO.EXE` są na miejscu.
2. **Wymagania**: sprawdzane są Python, capstone, MSVC i SDL2.
   - brak capstone: **Zainstaluj (pip)**;
   - brak SDL2: **Pobierz** (oficjalne archiwum SDL 2.32.10, rozpakowane do `third_party\`);
   - nie znaleziono Pythona lub MSVC: wróć do [kroku 2](#2-instalacja-narzędzi), potem **Sprawdź**.
3. **Kompilacja**:
   - **Wersja gry**: język twojej płyty, rozpoznawany automatycznie na podstawie `TUCKER.EXE`
     i `INTRO.EXE` (francuska, angielska, niemiecka, hiszpańska lub polska). Każda wersja jest
     kompilowana we własnym folderze: `build\` dla francuskiej, `build_en\`, `build_de\`… dla
     pozostałych, a **GRAJ** uruchamia wersję wybranej gry. Nieznany `TUCKER.EXE` jest oznaczany
     na czerwono.
   - **Wygeneruj i skompiluj**: launcher tłumaczy `TUCKER.EXE` i `INTRO.EXE` na C (około 1500
     funkcji), a potem kompiluje. Trwa to od jednej do pięciu minut; **Dziennik** pokazuje postęp.
     Na koniec: „Gra skompilowana”.

**Tylko skompiluj ponownie** służy do aktualizacji projektu, które dotyczą tylko środowiska
uruchomieniowego: nie generuje ponownie kodu C.

Po trzech krokach wszystko jest zielone:

<p align="center"><img src="images/launcher-pl-2-configuration.jpg" alt="Konfiguracja zakończona: gra znaleziona, wymagania spełnione, gra skompilowana" width="900"></p>

Kliknij wtedy **Zwiń konfigurację** (na dole po prawej): pojawia się strona główna. **Konfiguruj**
otwiera ją ponownie w każdej chwili.

<p align="center"><img src="images/launcher-pl-3-accueil.jpg" alt="Strona główna launchera" width="900"></p>

### Gra

<p align="center"><img src="images/launcher-pl-carte-jouer.jpg" alt="Karta Gotowe do gry" width="900"></p>

- **Dźwięk**, **Pomiń intro**, **Szczegółowy dziennik**: opcje uruchamiania.
- **Wznów moją grę**: startuje bezpośrednio od zapisu gry, z pominięciem intro i menu gry. Domyślnie
  ostatnio grany; lista poniżej pozwala wybrać inny (z miniaturą), a launcher pokazuje pod **GRAJ**,
  który zapis zostanie wczytany.
- **Obraz**: pełny ekran, filtr, format 4:3, synchronizacja pionowa, rozdzielczość okna
  (1280 × 960, 1920 × 1080…).
- **Gra**: pomijanie dialogów kliknięciem (lewy przycisk przerywa bieżącą kwestię), szybkość chodu
  Buda (normalna, × 1,5 lub × 2, tylko gdy idzie na twoje polecenie).
- **Głośność**: ogólna, muzyka, głosy, efekty.
- **GRAJ** uruchamia grę. Launcher zostaje otwarty i odświeża się po wyjściu z gry.

Ustawienia obrazu i głośności są **takie same jak w menu F12 w grze**: co zmienisz po jednej stronie,
pojawi się po drugiej (plik `%APPDATA%\DoubleTroubleRecomp\settings.ini`).

Inne karty strony głównej:

- **Podgląd**: podgląd tła z wybranym filtrem, liczony tak jak w grze. Przy aktywnym pakiecie HD
  podgląd pokazuje tło HD (plakietka „HD”). Tła zmieniają się co 7 sekund.
  - **Zoom ×4**: zaznaczony pokazuje fragment w rozmiarze okna o szerokości 1280 pikseli;
    odznaczony pokazuje cały obraz.
  - **Porównaj**: oryginał (surowe piksele) po lewej, obraz gry (filtr lub HD) po prawej. Przeciągnij
    żółtą linię albo kliknij w obraz, żeby ją ustawić.

<p align="center"><img src="images/launcher-pl-carte-apercu.jpg" alt="Podgląd filtrów" width="900"></p>

- **Zapisy gry**: patrz [sekcja 11](#11-zapisy-gry).
- **Mody i tła HD**: patrz [sekcje 9](#9-pakiet-teł-hd) i [10](#10-mody).

Launcher zapisuje własne wybory (język, folder gry, opcje, rozmiar okna) w
`%APPDATA%\DoubleTroubleRecomp\launcher.ini`.

## 6. Bez launchera (wiersz poleceń)

Dla miłośników terminala. Te same wymagania; SDL2 zainstaluj ręcznie: archiwum
[`SDL2-devel-2.32.10-VC.zip`](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10),
rozpakowane tak, aby istniał plik `third_party\SDL2-2.32.10\include\SDL.h`.

```powershell
python -m pip install capstone
.\build.bat C:\Gry\TUCKER
```

`build.bat` sam znajduje Build Tools 2022 zainstalowane w domyślnym miejscu. Warianty:

| Polecenie | Działanie |
|---|---|
| `build.bat FOLDER` | generuje C z `FOLDER\TUCKER.EXE` i `INTRO.EXE`, potem kompiluje |
| `build.bat` | to samo, z użyciem zmiennej `TUCKER_CD`, a jeśli jej nie ma, `..\extracted\iso\TUCKER` |
| `build.bat nogen` | kompiluje ponownie bez generowania C |

Wynik: `build\tucker.exe`. Żeby zagrać:

```powershell
.\build\tucker.exe --cd C:\Gry\TUCKER --hd C:\Gry\TUCKER --root C:\Gry --son
```

Najważniejsze opcje (nazwy opcji są po francusku; pełna lista w [SETTINGS.en.md](SETTINGS.en.md)):

| Opcja | Działanie |
|---|---|
| `--cd FOLDER` | pliki z CD (lub ich kopii) |
| `--hd FOLDER` | folder instalacji DOS `TUCKER` (w przeciwnym razie używany jest folder CD) |
| `--root FOLDER` | katalog główny dysku „C:” widzianego przez grę (folder nadrzędny `--hd`) |
| `--saves FOLDER` | folder zapisów gry (domyślnie: `saves`) |
| `--son` | włącza dźwięk |
| `--sans-intro` / `--intro` | pomija intro / odtwarza tylko intro |
| `--charger N` | startuje bezpośrednio od zapisu `SAVEGM.N`, bez intro (nowszy silnik, patrz sekcja 11) |
| `--plein`, `--fenetre` | pełny ekran, okno |
| `--resolution SxW` | okno o rozmiarze S × W pikseli (na przykład `--resolution 1920x1080`); `--echelle N`: dawne ustawienie ×N |
| `--filtre nearest\|smooth\|xbr\|crt` | filtr obrazu |
| `--sans-mods`, `--sans-hd` | bez modów, bez pakietu HD |
| `-v` | szczegółowy dziennik |

Opcje obrazu obowiązują tylko w danej sesji; trwałe ustawienia są w `settings.ini`.

## 7. W grze

| Klawisz | Działanie |
|---|---|
| **F12** | menu ustawień w trzech kartach: **Dźwięk** (głośność ogólna, muzyka, głosy, efekty), **Obraz** (pełny ekran, rozmiar okna, filtr, 4:3, rozmyte krawędzie na szerokich ekranach, synchronizacja, obszary klikalne, pakiet HD: tła, postacie i przedmioty, pasek akcji), **Gra** (pomijanie dialogów kliknięciem, szybkość chodu Buda, napisy, autozapis, **Zapisz grę**, zapisane gry). Na dole: **Wznów**, **Zgłoś błąd**, **Wyjdź z gry** |
| W menu F12 | **Tab** / **Shift+Tab** lub **Page Up** / **Page Down**: karta; **strzałki**: wybór i regulacja; **Enter** lub **Spacja**: zatwierdzenie; **Esc**: powrót do gry |
| **Esc** | zamyka menu F12 (w przeciwnym razie klawisz oryginalnej gry) |
| **F11** lub **Alt+Enter** | pełny ekran / okno |
| **F10** | pakiet HD wł./wył., z przejściem (do porównania z oryginalnym obrazem); potwierdza to dymek |
| **F2** | napisy wł./wył., w wersjach angielskiej, niemieckiej, hiszpańskiej i polskiej (francuska zawsze je pokazuje); potwierdza to dymek. Stan przy starcie ustawia się w F12, karta Gra, „Napisy (F2)”: *Auto* pokazuje je, gdy gra nie ma głosów (wersja hiszpańska) |
| **Spacja** (przytrzymana) | pokazuje klikalne obszary pomieszczenia: wyjścia na turkusowo, przedmioty na zielono, postacie na różowo, resztę na żółto (można wyłączyć: launcher lub F12) |
| Mysz | jak w oryginalnej grze: czasowniki na dole, kliknięcie, by działać |

Menu F12 zapisuje zmiany przy zamknięciu (samo menu jest na razie po francusku). Gra zapisuje
i wczytuje stan przez własne menu, jak w 1996 roku.

## 8. Piękny obraz na dużym ekranie

Gra zawsze rysuje obraz w rozdzielczości 320×200; karta graficzna powiększa go następnie filtrem:

<p align="center"><img src="images/filtres-en.jpg" alt="Porównanie filtrów Ostry, Wygładzony, xBR, CRT i pakietu HD" width="900"></p>

| Filtr | Wygląd | Rada |
|---|---|---|
| **Ostry** (`nearest`) | surowe piksele | wierny oryginałowi, bardzo „pixel art” |
| **Wygładzony** (`smooth`) | wyraźne piksele, zmiękczone krawędzie | najlepszy kompromis dla purystów |
| **xBR** | przerysowane kontury, wygląd „rysunku” | bardzo ładny na ekranie 1440p lub 4K |
| **CRT** | symulowany ekran kineskopowy | nostalgia; nie pokazuje pakietu HD |

- **Format 4:3**: oryginalny obraz był robiony dla ekranu 4:3 (piksele wyższe niż szersze). Zostaw
  włączony, aby proporcje były poprawne; wyłącz, aby mieć kwadratowe piksele.
- **Pełny ekran** używa rozdzielczości pulpitu, bez zmiany trybu wideo. Obraz jest wyśrodkowany,
  z czarnymi pasami po bokach.
- **Synchronizacja pionowa** usuwa rozrywanie obrazu, jeśli je widzisz.
- Na ekranie 1080p, 1440p lub 4K wypróbuj **xBR** lub **Wygładzony** z włączonym **pakietem HD**.

## 9. Pakiet teł HD

> 🎨 **Pełny samouczek (po angielsku): [HD textures](TEXTURES.en.md)**: instalacja Upscayl, eksport
> teł, powiększanie wybranym narzędziem, ręczny retusz, rozwiązywanie problemów.

Pakiet HD zastępuje na ekranie tła pomieszczeń (320×200) obrazami wysokiej rozdzielczości, a jeśli
pakiet je zawiera, także Buda, postacie, przedmioty i kursor
([sprite'y HD](TEXTURES.en.md#i-hd-characters-and-objects-sprites)). Pasek akcji (czasowniki i tło)
też przechodzi na HD; teksty pozostają oryginalne. Obrazy powstają **na twoim komputerze, z twojej
kopii**: nic nie jest pobierane ani rozpowszechniane.

> ⚠️ **Na razie: tła HD tak, sprite'y HD nie.** Tła HD wyglądają dobrze, ale postacie i przedmioty HD
> (sprite'y) wciąż mają błędy: ucięte obrazki, niektóre postacie się nie pojawiają. Zalecamy grać
> z pakietem HD **z odznaczonym „Postacie i przedmioty”** (w launcherze lub w grze klawiszem F12).

<p align="center"><img src="images/launcher-pl-carte-mods.jpg" alt="Karta Mody i tła HD" width="900"></p>

### Z Upscayl (najprościej)

1. Zainstaluj [Upscayl](https://upscayl.org) ([krok po kroku](TEXTURES.en.md#1-install-upscayl)).
   Dopóki go brak, launcher pokazuje żółte pole „Upscayl nie jest zainstalowany”.
2. W launcherze, karta **Mody i tła HD**, „Utwórz pakiet HD za pomocą Upscayl”: wybierz model,
   zostaw zaznaczone **Tła**, **Przerywniki** i **Pasek akcji**, potem **Utwórz pakiet**. 148 obrazów
   (122 tła, 24 obrazy przerywników, pasek akcji) zostaje powiększonych ×4 w kilka minut. **Postacie
   i przedmioty** (eksperymentalne, domyślnie odznaczone) dodaje kilka tysięcy obrazów i trwa
   znacznie dłużej. Wszystko trafia do `mods\hd_upscayl` (lub `mods\hd_upscayl_<model>`), z **jednym
   modelem dla całego pakietu**. Odznacz **Jeden model do wszystkiego**, aby wybrać model dla każdej
   części (pakiet złożony, w `mods\hd_perso`). Przycisk **Zatrzymaj** (obok lub na dolnym pasku)
   przerywa tworzenie; **Napraw** odtwarza potem puste obrazy. Dla istniejącego pakietu teł: przycisk
   **+ sprite'y HD** w jego wierszu. 24 nieruchome obrazy przerywników (piramida, mapy, gazety…)
   powstają razem z tłami. **Podczas tworzenia zamknij gry i aplikacje 3D**: Upscayl mocno obciąża
   kartę graficzną. Jeśli po awarii brakuje obrazów, użyj przycisku **Napraw** w wierszu pakietu.
3. Upewnij się, że **Włącz mody**, **Pakiet HD** i **Tła** są zaznaczone (na razie odznacz
   **Postacie i przedmioty**: patrz ramka wyżej), i graj. Każde pole można wyłączyć osobno, w grze
   także klawiszem F12.

**Jeden pakiet na wersję gry**: obrazy nie są takie same w każdej wersji (teksty narysowane na tłach,
w gazetach, na mapach, na pasku akcji: od 28 obrazów po angielsku do prawie 80 po niemiecku
i polsku). Pakiet działa więc tylko z wersją, z której pochodzi: launcher wyszarza go przy innej grze
(„inna wersja gry”) i tworzy pakiety pozostałych wersji we własnych folderach (`hd_upscayl_pl`…).

Modele dają różny wygląd; możesz utworzyć kilka i przełączać je polem wyboru każdego moda:

| Model | Wygląd |
|---|---|
| `digital-art-4x` (domyślny) | czyste jednolite kolory, ostre kontury: pasuje do kreskówkowego stylu gry |
| `high-fidelity-4x` | bliski oryginałowi, zachowuje dithering pikseli |
| `remacri-4x` | ostry i szczegółowy, raczej do zdjęć |
| `ultrasharp-4x` | bardzo ostry, może uwydatniać wady |
| `ultramix-balanced-4x` | łagodniejszy kompromis |
| `upscayl-lite-4x`, `upscayl-standard-4x` | ogólnego przeznaczenia; „lite” jest szybszy |

Wiersz poleceń: `python tools\hd_export.py C:\Gry\TUCKER mods\hd_upscayl\hd --upscayl [MODEL]`.

### Dowolnym narzędziem

1. Launcher: **Eksportuj oryginalne obrazy** (okno podsumowuje, co się stanie; **Zatrzymaj**
   przerywa eksport). Tła (PNG 320×200) trafiają do `mods\_decors_originaux` (znak `_` sprawia, że
   gra ignoruje ten folder), a potem postacie i przedmioty do jego podfolderów `SHEETS` i `SPRITES`
   (2–3 minuty). Na koniec folder się otwiera.
2. Powiększ je czym chcesz: Upscayl, chaiNNer, waifu2x, Topaz, ręczny retusz…
3. Launcher: wpisz nazwę, potem **Nowy mod**. Folder `mods\<nazwa>\hd\` zostaje utworzony
   i otwarty.
4. Umieść tam powiększone obrazy **pod tą samą nazwą i w tym samym podfolderze** (`LOC01.png`,
   `SHEETS\BUD_1.png`, `SPRITES\A01_04.png`), potem **Odśwież**.

Zasady dla obrazów:

- ten sam kadr co oryginał: cały obraz 320×200, łącznie z dolną częścią;
- dowolny rozmiar w proporcjach 16:10: 1280×800 (×4) to dobry wybór, 2560×1600 też działa;
- wszystkie części jednego pomieszczenia (`LOC03A`, `LOC03B`…) mają ten sam rozmiar;
- PNG RGB lub RGBA (kanał alfa jest ignorowany), bez przeplotu;
- częściowy pakiet działa: tło bez PNG zostaje w 320×200.

Krok po kroku, retusz i rozwiązywanie problemów: [TEXTURES.en.md](TEXTURES.en.md). Szczegóły
techniczne: [MODS.en.md](MODS.en.md).

## 10. Mody

Mod to folder w `mods\` w katalogu głównym projektu:

```
mods\
  moj_mod\
    mod.ini        nazwa, autor, opis (wyświetlane przez launcher)
    hd\            tła HD (LOC01.png…), sprite'y HD (SHEETS\, SPRITES\)
    files\         zastąpione pliki gry (ta sama nazwa i ścieżka co na CD)
```

- Mody są stosowane w kolejności alfabetycznej; dla tego samego pliku wygrywa ostatni. Dodaj
  przedrostek `10_`, `20_`, aby ustalić kolejność.
- Folder, którego nazwa zaczyna się od `_` lub `.`, jest ignorowany.
- W launcherze każdy mod ma swoje pole wyboru; **Włącz mody** wyłącza je wszystkie. Zmiany w modach
  działają od następnego uruchomienia; pakiet HD można też ustawić w grze klawiszem F12, a F10 go
  włącza lub wyłącza.

`mod.ini`:

```ini
[mod]
name=Mój mod
author=Ja
description=Co robi mod
```

Pełny format: [MODS.en.md](MODS.en.md).

## 11. Zapisy gry

Zapisy gry są przechowywane w folderze `saves\` projektu (`SAVEGM.01`, `SAVEGM.02`… i
`NOFILES.DTA`). Karta **Zapisy gry** w launcherze pokazuje je z miniaturą miejsca i datą:

<p align="center"><img src="images/launcher-pl-carte-sauvegardes.jpg" alt="Karta Zapisy gry" width="900"></p>

Pozwala też:

- **usunąć** zapis: kopia zostaje zachowana, a kolejne zapisy są przenumerowane tak, jak oczekuje
  tego gra;
- zrobić **kopię zapasową** wszystkich zapisów (`saves\backups\`);
- **przywrócić** kopię: bieżące zapisy są najpierw kopiowane;
- **otworzyć folder**;
- **zagrać** zapis: żółty przycisk uruchamia grę bezpośrednio od tego zapisu.

**Automatyczny zapis**: gra zapisuje też sama przy opuszczaniu każdego miejsca, w `SAVEGM.99`,
osobno od twoich zapisów (nigdy ich nie zastępuje). Pojawia się na górze karty, w żółtej ramce,
z własnym przyciskiem **Graj**. **Wznów moją grę** wybiera go, gdy jest nowszy niż twój ostatni
zapis. Pole na karcie (lub F12, zakładka Jeu) go wyłącza. Miejsce `SAVEGM.98` jest używane przez
przycisk **Zagraj ponownie** w raportach błędów.

**Zapisy z menu F12**: w grze F12, zakładka Jeu, **Sauvegarder la partie** (zapisz grę) tworzy za
każdym razem nowy zapis, bez limitu i bez nadpisywania czegokolwiek, razem z obrazem gry w tej
chwili. Karta **Zapisy z menu F12** w launcherze pokazuje je (najnowsze na górze) z tym obrazem,
miejscem i datą: **Graj** uruchamia od niego grę, **Usuń** przenosi plik do kosza po potwierdzeniu.
Są przechowywane w `%APPDATA%\DoubleTroubleRecomp\parties` (`parties\pl`… dla pozostałych wersji gry), osobno od zapisów oryginalnej gry; aby
wczytać jeden z nich, launcher (podobnie jak menu F12) korzysta z zarezerwowanego miejsca
`SAVEGM.97`.

**Każda wersja gry ma własne zapisy**: każda wersja ma swój folder, żeby żadna nie nadpisywała zapisów
innej: `saves\` dla francuskiej, `saves_en\`, `saves_de\`, `saves_es\`, `saves_pl\` dla
pozostałych. Launcher pokazuje zapisy wybranej gry. Zapisy innych wersji są w zwiniętej sekcji
**Zapisy z innych wersji**: **Graj** uruchamia od niego grę bez kopiowania, **Kopiuj tutaj** dodaje go
do twoich zapisów pod nowym numerem (nic nie zostaje nadpisane). Zapis z innej wersji się wczyta; gra
może tylko najpierw pokazać tytuł rozdziału.

Wczytywanie przy starcie (ten przycisk i **Wznów moją grę**) wymaga silnika znającego opcję
`--charger`: jeśli skompilowana gra jest starsza, launcher o tym powie; wystarczy ją ponownie
skompilować po aktualizacji projektu.

Te działania są zablokowane, gdy gra jest uruchomiona. Aby zachować swoje zapisy, zrób kopię folderu
`saves\`.

## 12. Jak to działa

```
TUCKER.EXE / INTRO.EXE  (twoja kopia, format LE dla DOS/4GW)
        │  tools/recomp.py: deasemblacja (Capstone), jedna funkcja C na każdą funkcję x86
        ▼
build/gen_*/*.c  +  runtime/ (CPU, FPU, DOS, VGA, dźwięk, menu, mody, pakiet HD)
        │  MSVC
        ▼
build/tucker.exe  ── SDL2 (okno, klawiatura, mysz, dźwięk) + OpenGL (filtry, tła HD)
```

- **Rekompilacja statyczna**: każda instrukcja x86 staje się kodem C działającym na emulowanym CPU
  (rejestry, stos, flagi). Oryginalne zachowanie zostaje zachowane, z szybkością natywnego programu.
- **Środowisko uruchomieniowe**: zastępuje to, czego gra oczekiwała od DOS-u i komputera z 1996
  roku: pamięć DOS/4GW, pliki, zegar, karta VGA, karta dźwiękowa (emulowany sterownik AIL).
- **Overrides**: niektóre funkcje gry są przepisane ręcznie w C (`runtime/overrides.c`). Przez nie
  przechodzi nowoczesny dźwięk, obraz, mody i pakiet HD.
- **Kwestie prawne**: repozytorium nie zawiera żadnych plików gry ani kodu wygenerowanego z jej
  plików wykonywalnych. Wszystko to powstaje na twoim komputerze, w `build\` i `mods\`, wyłączonych
  z repozytorium.

Mapa drogowa (po angielsku): [ROADMAP.en.md](ROADMAP.en.md).

## 13. Rozwiązywanie problemów

| Problem | Rozwiązanie |
|---|---|
| **„Nie znaleziono gry”** | Wybrany folder musi zawierać `TUCKER.EXE` i `INTRO.EXE` albo podfolder `TUCKER`, który je zawiera. |
| **Python „brak w PATH”** albo `python` otwiera Microsoft Store | Zainstaluj ponownie Pythona z python.org z zaznaczonym „Add python.exe to PATH”. Albo wyłącz aliasy w *Ustawienia → Aplikacje → Zaawansowane ustawienia aplikacji → Aliasy wykonywania aplikacji* (python.exe, python3.exe). Otwórz ponownie launcher. |
| **Nie znaleziono MSVC** | Zainstaluj Build Tools 2022 z „Programowanie aplikacji klasycznych w języku C++”. Jeśli dodajesz to później, uruchom ponownie Visual Studio Installer → **Modyfikuj**. |
| **`cargo build`: nie znaleziono `link.exe`** | Ta sama przyczyna: brak Build Tools. |
| **Nie znaleziono `cargo`** | Rust nie jest zainstalowany albo terminal otwarto przed instalacją: otwórz go ponownie. |
| **Pobieranie SDL2 się nie udaje** | Pobierz ręcznie `SDL2-devel-2.32.10-VC.zip` i rozpakuj do `third_party\` (musi istnieć `third_party\SDL2-2.32.10\include\SDL.h`), potem **Sprawdź**. |
| **Kompilacja się nie udaje** | Otwórz **Dziennik**, potem **Kopiuj**, i dołącz tekst do zgłoszenia. **Wygeneruj i skompiluj** zaczyna od zera. |
| **Brak dźwięku** | Zaznacz **Dźwięk** w launcherze (opcja `--son`) i sprawdź głośności (F12). |
| **Czarny ekran albo gra się nie otwiera** | Zaktualizuj sterownik karty graficznej (wymagany OpenGL 3.3). Zaznacz **Szczegółowy dziennik** i uruchom ponownie: dziennik launchera pokaże przyczynę. |
| **„gra zakończona, kod 0”** | To normalne zakończenie (gra została zamknięta). |
| **Brak teł HD** | Sprawdź **Włącz mody**, **Pakiet HD**, **Tła** i pole wyboru moda; filtr **CRT** zawsze pokazuje oryginalne tła. |
| **Obraz za mały / za duży** | Rozdzielczość okna w launcherze lub w F12 albo pełny ekran (F11). |
| **Dziwne ustawienia** | Usuń `%APPDATA%\DoubleTroubleRecomp\settings.ini`: gra wróci do ustawień domyślnych. |

Aby zgłosić problem: w grze **F12 → Signaler un bug** (zgłoś błąd). Wybierz rodzaj błędu, dodaj
komentarz, jeśli chcesz, potem **Écrire le rapport** (napisz raport). Gra tworzy folder ze zrzutem
ekranu, stanem gry w tej chwili i twoimi ustawieniami (nic nie jest wysyłane). Gdy gra się zawiesi,
sama pisze raport (pole **Rapport automatique si le jeu plante**).

W launcherze karta **Raporty błędów** (pod Zapisy gry) pokazuje ostatnie raporty:

<p align="center"><img src="images/launcher-pl-carte-rapports.jpg" alt="Karta Raporty błędów" width="720"></p>

- **Zagraj ponownie** uruchamia grę od zapisu z raportu, w chwili wystąpienia błędu;
- **Zgłoś** otwiera formularz błędów projektu na GitHubie, już wypełniony raportem (typ, komentarz,
  miejsce, wersja), i pokazuje jego zip w Eksploratorze: przeciągnij zip do formularza, sprawdź,
  dopisz wersję Windows i kartę graficzną, potem opublikuj;
- **Zip** tworzy plik zip do dołączenia do wiadomości;
- **Otwórz** pokazuje folder;
- **Usuń** przenosi raport do kosza.

Nic nie jest wysyłane samo: opublikowanie zgłoszenia wymaga (darmowego) konta GitHub, co chroni
przed spamem. Bez launchera otwórz
[nowe zgłoszenie](https://github.com/Linkatplug/DoubleTroubleRecomp/issues/new?template=bug.yml),
wypełnij formularz i przeciągnij do niego zip raportu (prawy klik na jego folderze → *Kompresuj*).
Zawartość folderu jest opisana w [SETTINGS.en.md](SETTINGS.en.md#bug-reports).

## 14. Aktualizacja, odinstalowanie

**Aktualizacja**: przy starcie launcher sprawdza, czy na gałęzi `main` repozytorium jest coś nowego
(karta **Aktualizacje**, pole **Sprawdzaj przy starcie**). Mówi, co się zmieniło: launcher, silnik
gry czy tylko dokumentacja; jedno może się zmienić bez drugiego.

1. **Aktualizuj** pobiera zmiany (`git pull`);
2. jeśli zmienił się launcher: **Skompiluj launcher ponownie** (minuta lub dwie), potem **Uruchom
   launcher ponownie**;
3. jeśli zmienił się silnik gry: **Skompiluj grę ponownie**.

Projekt musi być pobrany przez `git clone` (rozdział 3), bez plików zmienionych ręcznie. W przeciwnym
razie ręcznie:

```powershell
git pull
cd launcher
cargo build --release
```

Potem w launcherze: **Konfiguruj → Wygeneruj i skompiluj**.

**Odinstalowanie**: usuń folder projektu (zachowaj `saves\` i `mods\`, jeśli ci na nich zależy)
oraz folder `%APPDATA%\DoubleTroubleRecomp`. Narzędzia (Build Tools, Python, Rust, Upscayl)
odinstalujesz w *Ustawienia → Aplikacje*.
