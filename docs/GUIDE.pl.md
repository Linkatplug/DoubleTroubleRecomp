<p align="center"><img src="images/title-guide.png" alt="Pełny poradnik: instalacja, kompilacja, gra w 4K"></p>

# Pełny poradnik: instalacja i gra

🇫🇷 [Français](GUIDE.md) · 🇺🇸 [English](GUIDE.en.md) · 🇩🇪 [Deutsch](GUIDE.de.md) · 🇪🇸 [Español](GUIDE.es.md) · 🇵🇱 **Polski**

Ten poradnik prowadzi od pobrania aż do gry na pełnym ekranie, z filtrami, pakietem HD i modami, w Windows,
w Linuksie, na Steam Decku i na Raspberry Pi. **Nie trzeba niczego instalować**: kompilator, tłumacz i SDL2 są
dołączone do gry. Licz na kilka minut.

> ℹ️ Dokumenty techniczne (ustawienia, mody, tekstury HD, mapa drogowa) istnieją tylko po francusku i
> angielsku: linki poniżej prowadzą do wersji angielskiej.

## ⚡ W skrócie

| Krok | Windows | Linux, Steam Deck, Raspberry Pi |
|:---:|---|---|
| **1** | Pobierz `DoubleTroubleRecomp-<wersja>.zip` i rozpakuj | Pobierz AppImage (`x86_64` lub `aarch64`) i nadaj jej prawo wykonywania |
| **2** | Otwórz `DoubleTroubleLauncher.exe`, wybierz folder gry | Otwórz AppImage: otworzy się launcher, wybierz folder gry |
| **3** | **Wygeneruj i skompiluj** (za pierwszym razem około 1 min), potem **GRAJ** | **Wygeneruj i skompiluj** (za pierwszym razem około 1 min), potem **GRAJ** |

Szczegóły: [sekcja 3](#3-pobranie-projektu) — wybór pliku, [sekcja 4](#4-windows-launcher) — Windows, [sekcja 6](#6-linux-pc) — Linux.

- [1. Czego potrzebujesz](#1-czego-potrzebujesz)
- [2. Przygotowanie oryginalnej gry](#2-przygotowanie-oryginalnej-gry)
- [3. Pobranie projektu](#3-pobranie-projektu)
- [4. Windows: launcher](#4-windows-launcher)
- [5. Windows bez launchera](#5-windows-bez-launchera)
- [6. Linux (PC)](#6-linux-pc)
- [7. Steam Deck](#7-steam-deck)
- [8. Linux ARM: Raspberry Pi, ClockworkPi](#8-linux-arm-raspberry-pi-clockworkpi)
- [9. W grze: klawiatura i kontroler](#9-w-grze-klawiatura-i-kontroler)
- [10. Piękny obraz na dużym ekranie](#10-piękny-obraz-na-dużym-ekranie)
- [11. Pakiet teł HD](#11-pakiet-teł-hd)
- [12. Mody](#12-mody)
- [13. Zapisy gry](#13-zapisy-gry)
- [14. Kompilacja ze źródeł](#14-kompilacja-ze-źródeł)
- [15. Jak to działa](#15-jak-to-działa)
- [16. Rozwiązywanie problemów](#16-rozwiązywanie-problemów)
- [17. Aktualizacja, odinstalowanie](#17-aktualizacja-odinstalowanie)

---

## 1. Czego potrzebujesz

| | |
|---|---|
| **Oryginalna gra** | *Bud Tucker in Double Trouble* (Merit Studios, 1996): płyta CD, jej obraz `.iso` lub kopia jej plików, najlepiej **wersja francuska** (zob. [§ 2](#2-przygotowanie-oryginalnej-gry)). Projekt **nie** dostarcza żadnych plików gry. |
| **System** | **64-bitowy**: Windows 10 lub 11; Linux PC (`x86_64`), także Steam Deck; Linux ARM (`aarch64`), na przykład 64-bitowy Raspberry Pi OS. Bez systemów 32-bitowych. |
| **Karta graficzna** | OpenGL 3.3 (każda karta lub układ graficzny z ostatnich dziesięciu lat) albo OpenGL ES 3.0 (Raspberry Pi i inne układy ARM). |
| **Linux** | SDL2 (2.0.14 lub nowsza) i OpenGL, prawie zawsze już obecne. Jeśli ich brakuje, AppImage i launcher proponują instalację. |
| **Dysk** | Około 300 MB na rozpakowany projekt (z kompilatorem), 100 MB więcej po pierwszej kompilacji i około 350 MB na pakiet HD. |

Gra nie jest emulowana: jej kod jest tłumaczony na C, a potem kompilowany na twoim komputerze. Dlatego projekt
zawiera kompilator (zig). Tłumaczenie odbywa się **z twojej kopii**: nic z gry nie przechodzi przez Internet.

## 2. Przygotowanie oryginalnej gry

> 💿 **Obecnie obsługiwana wersja: francuskie CD jako obraz ISO**, ta z [tej strony Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (sekcja „Version ISO”, tam wszystko jest wyjaśnione). Jak sprawdzić: `TUCKER\TUCKER.EXE` ma **284 677 bajtów**. Wersje angielska, niemiecka, hiszpańska i polska są rozpoznawane i kompilowane, ale wciąż w testach (hiszpańska nie ma głosów: jej kwestie zostają na ekranie na czas czytania) ([szczegóły](TECHNIQUE.en.md#7-game-versions)). Wersje angielska (US), niemiecka, hiszpańska i polska są na [tej stronie MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Archiwum (`.zip`, `.rar`, `.7z`) nie działa bezpośrednio: najpierw je rozpakuj** (prawy przycisk → *Wyodrębnij wszystkie* albo 7-Zip).

Projekt potrzebuje **folderu `TUCKER`**, tego, który zawiera **`TUCKER.EXE`** i **`INTRO.EXE`**, razem z innymi
plikami z płyty (obrazy, dźwięki, filmy). Możesz też podać folder, który go zawiera.

1. **Kopia na dysku (zalecane i wszędzie najprostsze)**: rozpakuj obraz `.iso` (prawy przycisk → *Wyodrębnij*,
   7-Zip, Ark w Linuksie) albo skopiuj folder `TUCKER` z płyty, na przykład do `C:\Gry\TUCKER`. Płyta ani obraz
   nie będą już potrzebne do gry.
2. **Płyta w napędzie** (Windows): wybierz napęd, na przykład `D:\`. Launcher sam znajdzie podfolder `TUCKER`.
   Płyta musi zostać w napędzie podczas gry.
3. **Obraz `.iso`**:
   - z launcherem wybierz go bezpośrednio: sam go zamontuje przy każdym uruchomieniu (w Linuksie przez
     `udisksctl`);
   - bez launchera, w Linuksie, zamontuj go (dwuklik w menedżerze plików) i wybierz jego folder `TUCKER`. Gra
     czyta pliki przy każdej rozgrywce: obraz trzeba będzie **montować ponownie przed każdym uruchomieniem**.
     Lepiej go rozpakować (punkt 1).
4. **Wersje angielska, niemiecka, hiszpańska**: pochodzą z instalatora. Rozpakuj archiwum i wybierz
   zainstalowany folder `TUCKER`.

*Zaawansowane (launcher)*: jeśli masz też folder `C:\TUCKER` utworzony przez oryginalną instalację DOS, możesz go
wskazać („Zaawansowane: folder instalacji”). To opcjonalne.

## 3. Pobranie projektu

Wszystko jest na stronie [opublikowanych wersji](https://github.com/Linkatplug/DoubleTroubleRecomp/releases).
Weź plik dla swojego komputera:

| Komputer | Plik |
|---|---|
| Windows 64-bit | **`DoubleTroubleRecomp-<wersja>.zip`** |
| Linux PC 64-bit, Steam Deck | **`DoubleTroubleRecomp-<wersja>-x86_64.AppImage`** (albo `…-Linux-x64.tar.xz`, jako folder) |
| Linux ARM 64-bit: Raspberry Pi, ClockworkPi | **`DoubleTroubleRecomp-<wersja>-aarch64.AppImage`** (albo `…-Linux-arm64.tar.xz`, jako folder) |

W Linuksie `uname -m` mówi, który wziąć: `x86_64` czy `aarch64`.

Ten poradnik opisuje **wersję `v0.2.0`** i nowsze. „Wersje wstępne” (`…-test…`) służą do wypróbowania nowości
przed ich wydaniem: ich strona mówi, co zostało sprawdzone, a co jeszcze nie.

> 📜 **Stara wersja `v0.1.0`**: działała tylko w Windows i wymagała instalacji **Visual Studio Build Tools
> 2022**, **Pythona 3.12** i modułu `capstone`. Od `v0.2.0` nic z tego nie jest potrzebne: weź najnowszą
> wersję.

**Windows**: rozpakuj zip **poza OneDrive** (na przykład do `C:\Gry`): kompilacja w synchronizowanym folderze
jest wolna. Zachowaj całe archiwum: kompilator (`third_party\zig`), tłumacz (`bin\`) i SDL2 są jego częścią.

**Linux**: AppImage to jeden plik, trzymaj go, gdzie chcesz (na przykład `~/Gry`). Archiwum `.tar.xz` zawiera
to samo jako folder.

**Programiści**: kod źródłowy pobiera się przez Git, zob. [sekcja 14](#14-kompilacja-ze-źródeł). Projekt pobrany przez
`git clone` może też aktualizować się z launchera ([sekcja 17](#17-aktualizacja-odinstalowanie)).

## 4. Windows: launcher

Kliknij dwukrotnie **`DoubleTroubleLauncher.exe`** w głównym katalogu rozpakowanego folderu. Windows może
pokazać „System Windows ochronił ten komputer”: plik nie jest podpisany. Kliknij **Więcej informacji**, a potem
**Uruchom mimo to**.

Ten sam launcher istnieje **w Linuksie**: otwiera go AppImage ([sekcja 6](#6-linux-pc)). Wszystko poniżej dotyczy
obu systemów; różnice są podane po drodze.

**Wersja launchera** widnieje na jego pasku tytułu (`launcher v0.2.0`), a wersja skompilowanej gry obok „Gra
skompilowana”. Gra pokazuje swoją w tytule swojego okna.

Launcher mówi w 5 językach: francuskim, angielskim, niemieckim, hiszpańskim i polskim. Język wybiera się w
prawym górnym rogu, w menu **Language** (z flagą). Muzyka launchera zależy od języka: każdy język ma swoją
wersję piosenki tytułowej (na razie tylko w Windows).

### Pierwsza konfiguracja

Przy pierwszym uruchomieniu konfiguracja otwiera się w trzech krokach. Po lewej kroki, po prawej gra, której
nie da się jeszcze uruchomić:

<p align="center"><img src="images/launcher-pl-1-premier-lancement.jpg" alt="Pierwsze uruchomienie: gra nie została jeszcze znaleziona" width="900"></p>

1. **Oryginalna gra**: **Folder…** (kopia lub napęd CD) albo **Obraz ISO…**. Zielona kropka „Gra znaleziona”
   potwierdza, że `TUCKER.EXE` i `INTRO.EXE` są na miejscu.
2. **Wymagania**: sprawdzane są **zig**, **tłumacz** i **SDL2** (w Linuksie także **OpenGL**). Są dołączone do
   zipa i AppImage: kropki są od razu zielone. W Windows czerwona kropka oznacza, że archiwum nie zostało
   rozpakowane w całości: rozpakuj je jeszcze raz w całości. Jeśli w Linuksie systemowi brakuje SDL2 lub OpenGL,
   launcher pokazuje polecenie instalacji, a przycisk **Zainstaluj…** uruchamia je po podaniu hasła.
   - *Opcjonalnie: kompilacja przez MSVC (build.bat)* (Windows): dla programistów, którzy zainstalowali Build
     Tools, Pythona i capstone. Ten sam wynik; zostaw pole niezaznaczone.
3. **Kompilacja**:
   - **Wersja gry**: język twojej płyty, rozpoznawany automatycznie na podstawie `TUCKER.EXE` i `INTRO.EXE`
     (francuska, angielska, niemiecka, hiszpańska lub polska). Każda wersja jest kompilowana we własnym
     folderze: `build\` dla francuskiej, `build_en\`, `build_de\`… dla pozostałych, a **GRAJ** uruchamia wersję
     wybranej gry. Nieznany `TUCKER.EXE` jest oznaczany na czerwono.
   - **Wygeneruj i skompiluj**: launcher tłumaczy `TUCKER.EXE` i `INTRO.EXE` na C (około 1500 funkcji), a potem
     kompiluje. **Za pierwszym razem około minuty** (kompilator raz na zawsze przygotowuje swoją bibliotekę C),
     potem od 10 do 20 sekund, na przykład dla innej wersji gry. **Dziennik** pokazuje postęp. Na końcu: „Gra
     skompilowana”.

**Tylko skompiluj ponownie** służy po aktualizacji projektu, która dotyczy tylko środowiska uruchomieniowego:
nie generuje C od nowa.

Wszystko jest zielone, gdy trzy kroki są zrobione:

<p align="center"><img src="images/launcher-pl-2-configuration.jpg" alt="Konfiguracja zakończona: gra znaleziona, wymagania spełnione, gra skompilowana" width="900"></p>

> Zrzuty ekranu pochodzą z wcześniejszego launchera: jego karta **Wymagania** pokazuje Pythona, capstone i
> MSVC, dziś zastąpione przez zig, tłumacza i SDL2.

Kliknij wtedy **Zwiń konfigurację** (w prawym dolnym rogu): pojawi się strona główna. **Konfiguruj** otwiera ją
ponownie w każdej chwili.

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
pojawi się po drugiej (plik `%APPDATA%\DoubleTroubleRecomp\settings.ini`, w Linuksie
`~/.config/DoubleTroubleRecomp/settings.ini`).

Inne karty strony głównej:

- **Podgląd**: podgląd tła z wybranym filtrem, liczony tak jak w grze. Przy aktywnym pakiecie HD
  podgląd pokazuje tło HD (plakietka „HD”). Tła zmieniają się co 7 sekund.
  - **Zoom ×4**: zaznaczony pokazuje fragment w rozmiarze okna o szerokości 1280 pikseli;
    odznaczony pokazuje cały obraz.
  - **Porównaj**: oryginał (surowe piksele) po lewej, obraz gry (filtr lub HD) po prawej. Przeciągnij
    żółtą linię albo kliknij w obraz, żeby ją ustawić.

<p align="center"><img src="images/launcher-pl-carte-apercu.jpg" alt="Podgląd filtrów" width="900"></p>

- **Zapisy gry**: patrz [sekcja 13](#13-zapisy-gry).
- **Mody i tła HD**: patrz [sekcje 11](#11-pakiet-teł-hd) i [12](#12-mody).

Launcher zapisuje własne wybory (język, folder gry, opcje, rozmiar okna) w
`%APPDATA%\DoubleTroubleRecomp\launcher.ini` (w Linuksie `~/.config/DoubleTroubleRecomp/launcher.ini`).

## 5. Windows bez launchera

Zip zawiera też **`DoubleTroubleRecomp.bat`**, uruchamiacz bez okna:

1. kliknij go dwukrotnie;
2. za pierwszym razem pyta o folder `TUCKER` (okno wyboru), kompiluje (około 1 min), a potem uruchamia grę;
3. kolejnym razem uruchamia grę od razu, z tym samym folderem.

Sam kompiluje ponownie, gdy zmienia się wersja projektu. Możesz też podać mu folder:
`DoubleTroubleRecomp.bat C:\Gry\TUCKER`, a `--recompiler` wymusza nową kompilację. Jego komunikaty idą za
językiem Windows (francuski, angielski, niemiecki, hiszpański, polski; w innym przypadku angielski);
`--langue pl` (albo `fr`, `en`, `de`, `es`) wymusza język i go zapamiętuje, `--langue auto` wraca do języka
Windows. Zapisy gry są te same co z launcherem (`saves\` lub `saves_en\`… dla innych wersji). Dziennik
kompilacji jest w `build\compilation_<wersja>.log`.

Ustawienia zmienia się wtedy w grze, klawiszem **F12** ([sekcja 9](#9-w-grze-klawiatura-i-kontroler)).

## 6. Linux (PC)

**Z AppImage** (`…-x86_64.AppImage`):

1. Nadaj jej prawo wykonywania: prawy przycisk → *Właściwości* → *Uprawnienia* → „Zezwól na uruchamianie” (lub
   „Wykonywalny”), albo w terminalu `chmod +x DoubleTroubleRecomp-*.AppImage`.
2. Otwórz ją (dwuklik). **Otwiera się launcher**: ten sam co w Windows ([sekcja 4](#4-windows-launcher)). Wybierz folder
   `TUCKER` (**Folder…** albo wpisz ścieżkę w polu), potem **Wygeneruj i skompiluj** (za pierwszym razem około
   1 min) i **GRAJ**.

**Bez launchera** (tryb bezpośredni): `--sans-launcher` (zob. tabela niżej). AppImage pyta wtedy w oknie o
folder `TUCKER`, kompiluje (pasek postępu) i uruchamia grę; kolejnym razem uruchamia ją od razu. Robi tak też,
gdy launcher nie może się otworzyć, albo w terminalu bez ekranu. Zapisy, skompilowana gra i mody są **te same**
z launcherem i bez niego.

Co AppImage robi najpierw:
- sprawdza, czy system jest 64-bitowy i czy plik pasuje do komputera (`x86_64` lub `aarch64`); jeśli nie, mówi,
  który wziąć;
- jeśli **brakuje SDL2 lub OpenGL**, proponuje instalację, pokazuje polecenie (`apt`, `dnf`, `zypper` lub
  `pacman`, zależnie od dystrybucji) i prosi o twoją zgodę, potem o hasło administratora. Bez twojej zgody nic
  nie jest instalowane.

Opcje, z terminala:

| Polecenie | Działanie |
|---|---|
| `./DoubleTroubleRecomp-…-x86_64.AppImage --sans-launcher` | tryb bezpośredni: pyta o folder, kompiluje, uruchamia grę |
| `… --cd /sciezka/TUCKER` | tryb bezpośredni, z podanym folderem gry (przydatne bez zenity i kdialog) |
| `… --recompiler` | tryb bezpośredni, z wymuszoną nową kompilacją |
| `… --langue pl` | język komunikatów AppImage (`fr`, `en`, `de`, `es`, `pl` lub `auto`: język systemu), zapamiętywany |
| inne opcje | przekazywane grze (`--plein`, `--filtre xbr`, `-v`… zob. [SETTINGS.en.md](SETTINGS.en.md)) |

Gdzie są pliki:

| Co | Gdzie |
|---|---|
| skompilowana gra, zapisy (`saves/`, `saves_en/`…), mody i pakiety HD (`mods/`), zapamiętany folder gry (`cd.txt`), dzienniki (`compilation.log`, `jeu.log`, `launcher.log`) | `~/.local/share/DoubleTroubleRecomp` |
| ustawienia (`settings.ini`, `launcher.ini`), zapisy z menu F12, raporty błędów | `~/.config/DoubleTroubleRecomp` |

**Z archiwum** (`…-Linux-x64.tar.xz`, jako folder, bez AppImage): `tar -xJf
DoubleTroubleRecomp-…-Linux-x64.tar.xz`, potem `./DoubleTroubleRecomp/DoubleTroubleRecomp.sh`. Działa tak samo jak
AppImage (launcher, te same opcje, te same foldery).

## 7. Steam Deck

1. Przejdź do **trybu pulpitu** (przycisk Steam → *Zasilanie* → *Przełącz na pulpit*).
2. Skopiuj na Decka AppImage **`x86_64`** i folder `TUCKER` gry (pendrive, karta SD, sieć).
3. Prawy przycisk na AppImage → *Właściwości* → *Uprawnienia* → zaznacz **„Wykonywalny”**.
4. Kliknij dwukrotnie AppImage: otworzy się launcher. Wybierz folder `TUCKER`, potem **Wygeneruj i skompiluj**
   (około 1 min) i **GRAJ**. Launcher obsługuje się gładzikiem lub ekranem dotykowym.
5. Dla **trybu gry**: prawy przycisk na AppImage → **„Dodaj do Steam”**. Gra pojawi się w bibliotece, w kolekcji
   „Spoza Steam”. Najpierw otwórz ją raz w trybie pulpitu: tam wybiera się folder i kompiluje grę.
6. W trybie gry launchera nie da się obsłużyć kontrolerem: aby przejść **od razu do gry**, otwórz właściwości
   skrótu w Steam i wpisz `--sans-launcher` w **Opcjach uruchamiania**.

Na Decku gra startuje **na pełnym ekranie (1280 × 800) z filtrem „Wygładzony”**, dopóki nie zmienisz tych
ustawień (F12). Można w nią grać w całości kontrolerem ([sekcja 9](#9-w-grze-klawiatura-i-kontroler)); prawy gładzik zostaje myszą. Aby
**nazwać zapis**, **Steam + X** otwiera klawiaturę Steam: gra nie ma klawiatury ekranowej.

> 🧪 Steam Deck jest obsługiwany, ale **jeszcze nie sprawdzony na prawdziwym Decku**: ustawienia i kontroler
> sprawdzono na PC. Twoje uwagi są mile widziane ([sekcja 16](#16-rozwiązywanie-problemów)).

## 8. Linux ARM: Raspberry Pi, ClockworkPi

Jak na komputerze z Linuksem ([sekcja 6](#6-linux-pc)), z AppImage **`aarch64`** (albo archiwum
`…-Linux-arm64.tar.xz`).

- **Wymagany system 64-bitowy**: `uname -m` musi pokazać `aarch64`. Na Raspberry Pi weź **64-bitowy**
  Raspberry Pi OS (Bullseye lub nowszy). Na systemie 32-bitowym AppImage to mówi i zaleca wersję 64-bitową.
- **Obraz**: gra sama przechodzi na OpenGL ES 3.0, gdy brakuje OpenGL 3.3, jak na Raspberry Pi. Nic do
  ustawiania.
- **Kompilacja**: za pierwszym razem około minuty (51 s na Raspberry Pi Compute Module 5).
- **Filtry**: „Ostry”, „Wygładzony” i „CRT” działają płynnie; **xBR** działa, ale na Pi trochę wolno.
- **Launcher**: AppImage otwiera go jak na PC. Jeśli nie może się otworzyć, przechodzi w tryb bezpośredni
  (folder, kompilacja, gra).
- **Pakiet HD**: Upscayl nie istnieje dla ARM. Utwórz pakiet na PC i skopiuj go
  ([tekstury HD, zależnie od komputera](TEXTURES.en.md#2-depending-on-your-machine)).

> 🧪 Gra została sprawdzona na ClockworkPi (Raspberry Pi Compute Module 5, Raspberry Pi OS Bookworm). Launcher
> ARM, pakiet HD i inne modele (Pi 4, Pi 5) nie były jeszcze sprawdzane.

## 9. W grze: klawiatura i kontroler

| Klawisz | Działanie |
|---|---|
| **F12** | menu ustawień w języku wersji gry, w trzech kartach: **Dźwięk** (głośność ogólna, muzyka, głosy, efekty), **Obraz** (pełny ekran, rozmiar okna, filtr, 4:3, rozmyte krawędzie na szerokich ekranach, synchronizacja, strefy klikalne, pakiet HD: tła, postacie i przedmioty, pasek akcji), **Gra** (pomijanie dialogów kliknięciem, szybkość chodu Buda, napisy, autozapis, **Zapisz grę**, zapisane gry). Na dole: **Wznów**, **Zgłoś błąd**, **Wyjdź z gry** |
| W menu F12 | **Tab** / **Shift+Tab** lub **Page Up** / **Page Down**: karta; **strzałki**: wybór i regulacja; **Enter** lub **Spacja**: zatwierdzenie; **Esc**: powrót do gry |
| **Esc** | zamyka menu F12 (w przeciwnym razie klawisz oryginalnej gry) |
| **F11** lub **Alt+Enter** | pełny ekran / okno |
| **F10** | pakiet HD wł./wył., z przejściem (do porównania z oryginalnym obrazem); potwierdza to dymek |
| **F2** | napisy wł./wył., w wersjach angielskiej, niemieckiej, hiszpańskiej i polskiej (francuska zawsze je pokazuje); potwierdza to dymek. Stan przy starcie ustawia się w F12, karta Gra, „Napisy (F2)”: *Auto* pokazuje je, gdy gra nie ma głosów (wersja hiszpańska) |
| **Spacja** (przytrzymana) | pokazuje klikalne obszary pomieszczenia: wyjścia na turkusowo, przedmioty na zielono, postacie na różowo, resztę na żółto (można wyłączyć: launcher lub F12); pomija też bieżącą kwestię (**Esc**: cały przerywnik) |
| Mysz | jak w oryginalnej grze: czasowniki na dole, kliknięcie, by działać |

**Kontroler** (Xbox, PlayStation, Nintendo, Steam Deck, podłączany w dowolnej chwili). W grę można grać w
całości kontrolerem:

| Przycisk (Xbox / Deck) | W grze | W menu F12 |
|---|---|---|
| Lewa gałka | kursor, szybciej lub wolniej zależnie od wychylenia | wybór, regulacja |
| Prawa gałka | wolny kursor do celowania | — |
| **A** | lewy klik (działanie) | zatwierdzenie |
| **B** | prawy klik (następny czasownik) | powrót |
| **Y** (przytrzymany) | **koło czasowników**: wyceluj gałką w czasownik, puść Y, aby go wybrać (B anuluje) | — |
| **X** lub **LT** (przytrzymane) | jak Spacja: klikalne strefy, pominięta kwestia | X: usunięcie zapisu |
| **LB** / **RB** | kursor na polach ekwipunku i jego strzałkach | poprzednia / następna karta |
| **Start** (☰) | menu F12 | zamknięcie menu |
| **Select** (⧉) | Esc; **przytrzymany: karta pomocy przycisków** | — |
| Krzyżak w górę | pełny ekran lub okno (F11) | wybór, regulacja |
| Krzyżak w dół | napisy (F2, wersje EN, DE, ES, PL) | wybór, regulacja |
| Krzyżak w prawo | pakiet HD włączony lub nie (F10) | regulacja |

Karta pomocy pojawia się też na 5 sekund po podłączeniu pierwszego kontrolera. Nazwy przycisków idą za
kontrolerem: Krzyżyk, Kółko, Kwadrat, Trójkąt, L1, R1 na PlayStation; A, B, X, Y, L, R, +, − na Nintendo. Wersja
francuska nie ma F2: zawsze pokazuje tekst kwestii, razem z głosem.

Menu F12 zapisuje zmiany przy zamknięciu. Gra zapisuje
i wczytuje stan przez własne menu, jak w 1996 roku.

## 10. Piękny obraz na dużym ekranie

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

Na Steam Decku domyślny filtr to **Wygładzony**; na Raspberry Pi **xBR** jest trochę wolny.

## 11. Pakiet teł HD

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

> 🐍 **Tworzenie pakietu wciąż wymaga Pythona 3**, oprócz Upscayl: w Windows
> [python.org](https://www.python.org/downloads/) (zaznaczone „Add python.exe to PATH”); w Linuksie `python3`,
> prawie zawsze już obecny. Bez Pythona przyciski **Utwórz pakiet** i **Eksportuj oryginalne obrazy** są
> wyszarzone, ze zdaniem wyjaśniającym dlaczego. **Gra z gotowym pakietem nie wymaga Pythona.** Windows, Linux,
> Steam Deck, Raspberry Pi: jak to zrobić na każdym komputerze, w
> [tekstury HD, zależnie od komputera](TEXTURES.en.md#2-depending-on-your-machine).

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

**W Linuksie** folder modów to `~/.local/share/DoubleTroubleRecomp/mods/`. Pakiet zrobiony na innym komputerze
kopiuje się tam bez zmian (cały folder, na przykład `hd_upscayl`), jeśli pochodzi z tej samej wersji gry.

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

## 12. Mody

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

W Linuksie folder modów to `~/.local/share/DoubleTroubleRecomp/mods/`.

## 13. Zapisy gry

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
zapis. Pole na karcie (lub F12, karta Gra) go wyłącza. Miejsce `SAVEGM.98` jest używane przez
przycisk **Zagraj ponownie** w raportach błędów.

**Zapisy z menu F12**: w grze F12, karta Gra, **Zapisz grę** tworzy za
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

W Linuksie zapisy gry są w `~/.local/share/DoubleTroubleRecomp/saves/` (`saves_en/`… dla innych wersji), a zapisy
z menu F12 w `~/.config/DoubleTroubleRecomp/parties`.

## 14. Kompilacja ze źródeł

Dla programistów albo żeby śledzić projekt na bieżąco. Pobierz kod przez Git:

```powershell
git clone https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp.git
cd DoubleTroubleRecomp
```

(Kopia lustrzana: `https://github.com/Linkatplug/DoubleTroubleRecomp.git`.)

**Windows, z zig (bez MSVC i Pythona)**:

| Co | Gdzie | Jak |
|---|---|---|
| zig 0.14.1 | `third_party\zig\zig.exe` | [ziglang.org/download](https://ziglang.org/download/), archiwum `zig-x86_64-windows-0.14.1.zip`, rozpakowane i przemianowane na `zig` |
| SDL2 2.32.10 | `third_party\SDL2-2.32.10\` | archiwum [`SDL2-devel-2.32.10-VC.zip`](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10), rozpakowane do `third_party\` |
| tłumacz `dtr-recomp` | `recomp\target\release\dtr-recomp.exe` | [Rust](https://rustup.rs/), potem `cargo build --release` w `recomp\` |

```powershell
.\build_zig.bat C:\Gry\TUCKER     # tłumaczy, potem kompiluje
.\build_zig.bat nogen [VER]       # kompiluje bez ponownego tłumaczenia (VER: domyślnie fr, en, de, es, pl)
```

**Windows, z MSVC**: Visual Studio Build Tools 2022 („Programowanie aplikacji klasycznych w języku C++”), Python
3.12 (zaznaczony PATH) z `python -m pip install capstone`, i SDL2 jak wyżej. Te same argumenty:
`.\build.bat C:\Gry\TUCKER`, `.\build.bat nogen [VER]`. Obie drogi dają co do piksela te same obrazy.

**Linux**:

```sh
sh build_zig.sh /sciezka/TUCKER     # zig (third_party/zig-linux lub PATH), nagłówki SDL2, dtr-recomp
make gen CD=/sciezka/TUCKER         # albo gcc, make, libsdl2-dev, Python i capstone
```

**Wynik**: `build\tucker.exe` (`build/tucker` w Linuksie) dla wersji francuskiej, `build_en\`, `build_de\`… dla
pozostałych, oraz `tucker_headless`, bez obrazu, do testów. Aby zagrać:

```powershell
.\build\tucker.exe --cd C:\Gry\TUCKER --son
```

Najważniejsze opcje (`--cd`, `--saves`, `--son`, `--sans-intro`, `--charger N`, `--plein`,
`--resolution SxW`, `--filtre`, `--sans-mods`, `--sans-hd`, `-v`) są opisane w [SETTINGS.en.md](SETTINGS.en.md).
Opcje obrazu obowiązują tylko w danej sesji; trwałe ustawienia są w `settings.ini`.

**Launcher** kompiluje się Rustem: `cargo build --release` w `launcher\`, potem
`launcher\target\release\DoubleTroubleLauncher.exe` (w Linuksie `launcher/target/release/DoubleTroubleLauncher`).
Sam znajduje w projekcie zig, tłumacza i SDL2, a także MSVC, jeśli jest zainstalowane. W Linuksie, aby launcher
działał też na starszych systemach (glibc 2.28), zlinkuj go przez zig:
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=$PWD/../tools/zig_linker.sh cargo build --release`.

## 15. Jak to działa

```
TUCKER.EXE / INTRO.EXE  (twoja kopia, format LE dla DOS/4GW)
        │  dtr-recomp (Rust): deasemblacja (Capstone), jedna funkcja C na funkcję x86
        ▼
build/gen_*/*.c  +  runtime/ (procesor, FPU, DOS, VGA, dźwięk, menu, mody, pakiet HD)
        │  zig (dołączony) albo MSVC, gcc
        ▼
build/tucker.exe  ── SDL2 (okno, klawiatura, mysz, kontroler, dźwięk) + OpenGL lub OpenGL ES (filtry, tła HD)
```

- **Statyczna rekompilacja**: każda instrukcja x86 staje się kodem C działającym na emulowanym procesorze
  (rejestry, stos, flagi). Oryginalne zachowanie zostaje zachowane, z szybkością natywnego programu.
- **Środowisko uruchomieniowe**: zastępuje to, czego gra oczekiwała od DOS-u i PC z 1996 roku: pamięć DOS/4GW,
  pliki, zegar, kartę VGA, kartę dźwiękową (emulowany sterownik AIL).
- **Zamienniki**: niektóre funkcje gry są przepisane ręcznie w C (`runtime/overrides.c`). Tędy przechodzą
  nowoczesny dźwięk, obraz, kontroler, mody i pakiet HD.
- **Kwestie prawne**: repozytorium i opublikowane pliki nie zawierają żadnego pliku gry ani kodu wygenerowanego
  z jej programów. Wszystko to powstaje na twoim komputerze, w `build\` i `mods\`.

Mapa drogowa: [ROADMAP.en.md](ROADMAP.en.md).

## 16. Rozwiązywanie problemów

| Problem | Rozwiązanie |
|---|---|
| **„Nie znaleziono gry”** | Wybrany folder musi zawierać `TUCKER.EXE` i `INTRO.EXE` albo podfolder `TUCKER`, który je zawiera. Archiwum `.zip`, `.rar` lub `.7z` trzeba najpierw rozpakować. |
| **„System Windows ochronił ten komputer”** | Launcher nie jest podpisany: **Więcej informacji**, potem **Uruchom mimo to**. |
| **Czerwone wymagania (zig, tłumacz lub SDL2)** | Archiwum nie zostało rozpakowane w całości albo program antywirusowy usunął plik. Rozpakuj cały zip ponownie, poza OneDrive. |
| **Kompilacja się nie udaje** | Otwórz **Dziennik**, potem **Kopiuj**, i dołącz tekst do zgłoszenia (bez launchera: `build\compilation_<wersja>.log`; w Linuksie: `~/.local/share/DoubleTroubleRecomp/compilation.log`). **Wygeneruj i skompiluj** zaczyna od nowa. |
| **Pierwsza kompilacja trwa długo** | To normalne: około minuty, tylko raz. Kolejne trwają kilka sekund. |
| **Linux: AppImage się nie otwiera** | Nadaj jej prawo wykonywania ([sekcja 6](#6-linux-pc)). „Błąd formatu pliku wykonywalnego”: to nie ten plik dla komputera (`x86_64` lub `aarch64`, zob. `uname -m`). |
| **Linux: brak okna do wyboru folderu** | Nie ma ani zenity, ani kdialog: wpisz ścieżkę w polu launchera albo uruchom AppImage w terminalu z `--cd /sciezka/TUCKER`. |
| **Linux: launcher się nie otwiera** | AppImage przechodzi wtedy w tryb bezpośredni i uruchamia grę. Przyczyna jest w `~/.local/share/DoubleTroubleRecomp/launcher.log`. `--sans-launcher` pomija próbę. |
| **Linux: brak SDL2 lub OpenGL** | Przyjmij instalację proponowaną przez AppImage lub launcher albo sam uruchom pokazane polecenie. |
| **Komunikaty AppImage lub `.bat` w innym języku** | Idą za językiem systemu. `--langue pl` (albo `fr`, `en`, `de`, `es`) zmienia go i zapamiętuje. |
| **„Ani OpenGL 3.3, ani OpenGL ES 3.0”** | Karta graficzna lub jej sterownik jest za stary. Zaktualizuj sterownik; w Linuksie zainstaluj sterowniki Mesa swojej dystrybucji. |
| **Brak dźwięku** | Zaznacz **Dźwięk** w launcherze (opcja `--son`) i sprawdź głośności (F12). |
| **Czarny ekran albo gra się nie otwiera** | Zaktualizuj sterownik grafiki. Zaznacz **Szczegółowy dziennik** i uruchom ponownie: dziennik launchera pokaże przyczynę (w Linuksie: `jeu.log`). |
| **„jeu terminé, code 0”** | To normalne zakończenie (wyszedłeś z gry). |
| **Brak teł HD** | Sprawdź **Włącz mody**, **Pakiet HD**, **Tła** i pole moda; filtr **CRT** zawsze pokazuje oryginalne tła. |
| **„Utwórz pakiet” jest wyszarzony** | Potrzebny jest Python 3 ([sekcja 11](#11-pakiet-teł-hd)) i Upscayl oraz znaleziona gra. |
| **Obraz za mały / za duży** | Rozdzielczość okna w launcherze lub F12, albo pełny ekran (F11). |
| **Dziwne ustawienia** | Usuń `settings.ini` (`%APPDATA%\DoubleTroubleRecomp\`, w Linuksie `~/.config/DoubleTroubleRecomp/`): gra wróci do wartości domyślnych. |
| **Stara wersja v0.1.0: nie znaleziono Pythona lub MSVC** | Przejdź na najnowszą wersję, która ich nie potrzebuje. |

Aby zgłosić problem: w grze **F12 → Zgłoś błąd**. Wybierz rodzaj błędu, dodaj
komentarz, jeśli chcesz, potem **Zapisz raport**. Gra tworzy folder ze zrzutem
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

## 17. Aktualizacja, odinstalowanie

**Aktualizacja (zip lub AppImage)**: pobierz nową wersję ze strony
[opublikowanych wersji](https://github.com/Linkatplug/DoubleTroubleRecomp/releases). Karta **Aktualizacje**
launchera pokazuje zainstalowaną wersję i link do tej strony.
- **Windows**: rozpakuj nowy zip do nowego folderu i skopiuj do niego swoje foldery `saves\` (i `saves_en\`…) oraz
  `mods\`. Gra skompiluje się przy pierwszym uruchomieniu. Ustawienia, w `%APPDATA%\DoubleTroubleRecomp`, zostają.
- **Linux**: zastąp AppImage. Sama kompiluje ponownie, gdy zmienia się jej wersja; zapisy, mody i ustawienia
  zostają (są w twoim folderze domowym).

**Aktualizacja projektu pobranego przez `git clone`**: launcher sprawdza przy starcie, czy na gałęzi `main`
repozytorium jest coś nowego (karta **Aktualizacje**, pole **Sprawdzaj przy starcie**). Mówi, co się zmieniło:
launcher, silnik gry czy tylko dokumentacja.

1. **Aktualizuj** pobiera nowości (`git pull`);
2. jeśli zmienił się launcher: **Skompiluj launcher ponownie** (minuta lub dwie, potrzebny Rust), potem
   **Uruchom launcher ponownie**;
3. jeśli zmienił się silnik gry: **Skompiluj grę ponownie**.

Żaden śledzony plik nie może być zmieniony ręcznie. W przeciwnym razie ręcznie:

```powershell
git pull
cd launcher
cargo build --release
```

Potem w launcherze: **Konfiguruj → Wygeneruj i skompiluj**.

**Odinstalowanie**:
- **Windows**: usuń folder projektu (zachowaj `saves\` i `mods\`, jeśli ci na nich zależy) i folder
  `%APPDATA%\DoubleTroubleRecomp`. Upscayl i Pythona, jeśli je zainstalowałeś, usuwa się w
  *Ustawienia → Aplikacje*.
- **Linux**: usuń AppImage, potem `~/.local/share/DoubleTroubleRecomp` (skompilowana gra, zapisy, mody) i
  `~/.config/DoubleTroubleRecomp` (ustawienia).
