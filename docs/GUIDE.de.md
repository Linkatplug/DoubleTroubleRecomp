<p align="center"><img src="images/title-guide.png" alt="Vollständige Anleitung: installieren, kompilieren, in 4K spielen"></p>

# Vollständige Anleitung: installieren, kompilieren und spielen

🇫🇷 [Français](GUIDE.md) · 🇺🇸 [English](GUIDE.en.md) · 🇩🇪 **Deutsch** · 🇪🇸 [Español](GUIDE.es.md) · 🇵🇱 [Polski](GUIDE.pl.md)

Diese Anleitung beginnt mit einem Windows-PC, auf dem nichts installiert ist, und führt Sie bis zum
Spiel im Vollbild, mit Filtern, HD-Paket und Mods. Rechnen Sie mit etwa einer halben Stunde, vor
allem für die Downloads.

> ℹ️ Die technischen Dokumente (Einstellungen, Mods, HD-Texturen, Roadmap) gibt es nur auf
> Französisch und Englisch: Die Links unten führen zur englischen Version.

## ⚡ Kurzfassung

| Schritt | Was | Details |
|:---:|---|---|
| **1** | Build Tools 2022 (C++), Python 3.12 (PATH-Häkchen) und Rust installieren | [Abschnitt 2](#2-die-werkzeuge-installieren) |
| **2** | Das Projekt holen: `git clone` oder ZIP | [Abschnitt 3](#3-das-projekt-holen) |
| **3** | Den Launcher kompilieren und öffnen: `cargo build --release` | [Abschnitt 5](#5-mit-dem-launcher-empfohlen) |
| **4** | Im Launcher: Spiel wählen, dann **Erzeugen und kompilieren** | [Abschnitt 5](#ersteinrichtung) |
| **5** | **SPIELEN**! Danach, wenn Sie möchten, das HD-Paket erstellen | [Abschnitte 8 und 9](#8-ein-schönes-bild-auf-großem-bildschirm) |

- [1. Was Sie brauchen](#1-was-sie-brauchen)
- [2. Die Werkzeuge installieren](#2-die-werkzeuge-installieren)
- [3. Das Projekt holen](#3-das-projekt-holen)
- [4. Das Originalspiel vorbereiten](#4-das-originalspiel-vorbereiten)
- [5. Mit dem Launcher (empfohlen)](#5-mit-dem-launcher-empfohlen)
- [6. Ohne Launcher (Kommandozeile)](#6-ohne-launcher-kommandozeile)
- [7. Im Spiel](#7-im-spiel)
- [8. Ein schönes Bild auf großem Bildschirm](#8-ein-schönes-bild-auf-großem-bildschirm)
- [9. HD-Hintergrundpaket](#9-hd-hintergrundpaket)
- [10. Mods](#10-mods)
- [11. Spielstände](#11-spielstände)
- [12. Funktionsweise](#12-funktionsweise)
- [13. Fehlerbehebung](#13-fehlerbehebung)
- [14. Aktualisieren, deinstallieren](#14-aktualisieren-deinstallieren)

---

## 1. Was Sie brauchen

| | |
|---|---|
| **Das Originalspiel** | *Bud Tucker in Double Trouble* (Merit Studios, 1996): die CD, ihr `.iso`-Abbild oder eine Kopie ihrer Dateien, **französische Version** (siehe [§ 4](#4-das-originalspiel-vorbereiten)). Das Projekt liefert **keine** Spieldateien mit. |
| **System** | Windows 10 oder 11, 64 Bit. |
| **Grafik** | OpenGL 3.3: jede Grafikkarte oder jeder Grafikchip der letzten zehn Jahre. |
| **Festplatte** | Etwa 8 GB für die Werkzeuge (vor allem Visual Studio Build Tools), 700 MB für das kompilierte Projekt mit dem Launcher und etwa 350 MB pro HD-Paket. |

Das Spiel wird nicht emuliert: Sein Code wird in C übersetzt und auf Ihrem PC kompiliert, deshalb
brauchen Sie einen Compiler. Die Übersetzung erfolgt **aus Ihrer eigenen Kopie**: Nichts vom Spiel
geht über das Internet.

## 2. Die Werkzeuge installieren

Installieren Sie sie in dieser Reihenfolge. Doppelklicken Sie auf jedes Installationsprogramm und
behalten Sie die Standardeinstellungen, sofern nicht anders angegeben.

| Werkzeug | Wozu | Wo |
|---|---|---|
| **Visual Studio Build Tools 2022** | Der C-Compiler von Microsoft (MSVC). Rust nutzt ihn ebenfalls. | [visualstudio.microsoft.com/downloads](https://visualstudio.microsoft.com/downloads/), Abschnitt „Tools for Visual Studio“ |
| **Python 3.12** | Führt den Übersetzer x86 → C aus (`tools/recomp.py`). | [python.org/downloads](https://www.python.org/downloads/) |
| **Rust** | Kompiliert den Launcher. | [rustup.rs](https://rustup.rs/) (`rustup-init.exe`) |
| **Git** *(optional)* | Um das Projekt zu holen und zu aktualisieren. | [git-scm.com](https://git-scm.com/download/win) |
| **Upscayl** *(optional)* | Um das HD-Paket (Hintergründe, Figuren und Objekte) mit einem Klick zu erstellen. Nicht im Projekt enthalten: Installieren Sie es, wenn Sie das HD-Paket möchten ([Details](TEXTURES.en.md#1-install-upscayl)). | [upscayl.org](https://upscayl.org) |

Achten Sie auf Folgendes:

- **Build Tools**: Setzen Sie im Installationsprogramm das Häkchen bei der Workload
  **„Desktopentwicklung mit C++“** („Desktop development with C++“). Sie enthält MSVC v143 und das
  Windows SDK. Mehr wird nicht benötigt.
- **Python**: Setzen Sie auf dem ersten Bildschirm das Häkchen bei **„Add python.exe to PATH“**.
  Ohne dieses finden weder der Launcher noch `build.bat` Python. Das Modul `capstone` lässt sich
  danach mit einem Klick im Launcher installieren (oder mit `python -m pip install capstone`).
- **Rust**: `rustup-init.exe` bietet die Standardinstallation an (Taste **1**, Eingabe). Es prüft,
  ob die Build Tools vorhanden sind: Installieren Sie diese zuerst.
- **SDL2** (die Bibliothek für Fenster, Tastatur und Ton) muss nicht von Hand installiert werden:
  Der Launcher lädt sie in das Projekt herunter.

Nach der Installation **schließen und öffnen** Sie Ihre PowerShell-Fenster erneut, damit sie die neuen
Programme sehen.

## 3. Das Projekt holen

Mit Git, in PowerShell, an einem beliebigen Ort:

```powershell
git clone https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp.git
cd DoubleTroubleRecomp
```

Ohne Git: Verwenden Sie auf der Seite des Repositorys die Schaltfläche **Download** (oder *Code →
ZIP*) und entpacken Sie das Archiv. Meiden Sie synchronisierte Ordner (OneDrive): Das Kompilieren
ist dort langsam.

## 4. Das Originalspiel vorbereiten

> 💿 **Derzeit unterstützte Version: die französische CD als ISO-Abbild**, die auf [dieser Abandonware-France-Seite](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (Abschnitt „Version ISO“, dort ist alles erklärt). So prüfen Sie es: `TUCKER\TUCKER.EXE` ist **284 677 Bytes** groß. Die englische, deutsche, spanische und polnische Version erkennt der Launcher und kompiliert sie, sie sind aber noch im Test (die spanische hat keine Sprachausgabe: Ihre Dialogzeilen bleiben lange genug zum Lesen stehen) ([Details](TECHNIQUE.en.md#7-game-versions)). Die englische (US), deutsche, spanische und polnische Version finden Sie auf [dieser MyAbandonware-Seite](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Ein Archiv (`.zip`, `.rar`, `.7z`) funktioniert so nicht: Entpacken Sie es zuerst** (Rechtsklick → *Alle extrahieren* oder 7-Zip). Nur ein `.iso`-Abbild lässt sich direkt verwenden.

Das Projekt braucht den Ordner, der **`TUCKER.EXE`** und **`INTRO.EXE`** enthält, zusammen mit den
übrigen Dateien der CD (Bilder, Töne, Videos). Drei Möglichkeiten:

1. **Eine Kopie auf der Festplatte (empfohlen)**: Kopieren Sie den Ordner `TUCKER` der CD, zum
   Beispiel nach `C:\Spiele\TUCKER`. Zum Spielen brauchen Sie die CD dann nicht mehr.
2. **Die CD im Laufwerk**: Wählen Sie das Laufwerk, zum Beispiel `D:\`. Der Launcher findet den
   Unterordner `TUCKER` selbst. Die CD muss während des Spielens im Laufwerk bleiben.
3. **Ein `.iso`-Abbild**: Der Launcher bindet es bei jedem Start automatisch ein (Windows kann das
   ohne zusätzliche Software). Ein `.zip`-, `.rar`- oder `.7z`-Archiv lässt sich so nicht öffnen:
   Entpacken Sie es zuerst und wählen Sie dann das `.iso`-Abbild oder den Ordner `TUCKER` darin.

*Erweitert*: Wenn Sie auch den Ordner `C:\TUCKER` haben, den die ursprüngliche DOS-Installation
angelegt hat, können Sie ihn im Launcher angeben („Erweitert: Installationsordner“). Das ist
optional: Andernfalls liest das Spiel alles von der CD oder ihrer Kopie.

## 5. Mit dem Launcher (empfohlen)

### Den Launcher kompilieren und öffnen

Einmalig, in PowerShell, im Projektordner:

```powershell
cd launcher
cargo build --release
.\target\release\DoubleTroubleLauncher.exe
```

Die erste Kompilierung lädt die Rust-Bibliotheken herunter und dauert einige Minuten. Danach starten
Sie direkt `launcher\target\release\DoubleTroubleLauncher.exe` (Sie können eine Verknüpfung auf dem
Desktop anlegen).

Der Launcher spricht 5 Sprachen: Französisch, Englisch, Deutsch, Spanisch und Polnisch. Sie wählen
sie oben rechts im Menü **Language** (mit Flagge). Die Musik des Launchers folgt der Sprache: Jede
Sprache hat ihre Version des Titelsongs.

### Ersteinrichtung

Beim ersten Start öffnet sich die Einrichtung in drei Schritten. Links die Schritte, rechts das
Spiel, das sich noch nicht starten lässt:

<p align="center"><img src="images/launcher-de-1-premier-lancement.jpg" alt="Erster Start: Das Spiel ist noch nicht gefunden" width="900"></p>

1. **Originalspiel**: **Ordner…** (Kopie oder CD-Laufwerk) oder **ISO-Abbild…**. Der grüne Punkt
   „Spiel gefunden“ bestätigt, dass `TUCKER.EXE` und `INTRO.EXE` vorhanden sind.
2. **Voraussetzungen**: Python, capstone, MSVC und SDL2 werden geprüft.
   - capstone fehlt: **Installieren (pip)**;
   - SDL2 fehlt: **Herunterladen** (offizielles Archiv SDL 2.32.10, entpackt nach `third_party\`);
   - Python oder MSVC nicht gefunden: Zurück zu [Schritt 2](#2-die-werkzeuge-installieren), dann **Prüfen**.
3. **Kompilierung**:
   - **Spielversion**: die Sprache Ihrer CD, automatisch erkannt anhand von `TUCKER.EXE` und
     `INTRO.EXE` (Französisch, Englisch, Deutsch, Spanisch oder Polnisch). Jede Version wird in
     einem eigenen Ordner kompiliert: `build\` für die französische, `build_en\`, `build_de\`…
     für die anderen, und **SPIELEN** startet die des gewählten Spiels. Eine unbekannte
     `TUCKER.EXE` wird rot angezeigt.
   - **Erzeugen und kompilieren**: Der Launcher übersetzt `TUCKER.EXE` und `INTRO.EXE` in C (etwa
     1 500 Funktionen) und kompiliert dann. Das dauert eine bis fünf Minuten; das **Protokoll**
     zeigt den Fortschritt. Am Ende: „Spiel kompiliert“.

**Nur neu kompilieren** ist für Projektaktualisierungen gedacht, die nur die Laufzeit betreffen: Es
erzeugt das C nicht neu.

Nach den drei Schritten ist alles grün:

<p align="center"><img src="images/launcher-de-2-configuration.jpg" alt="Einrichtung abgeschlossen: Spiel gefunden, Voraussetzungen vorhanden, Spiel kompiliert" width="900"></p>

Klicken Sie dann auf **Einrichtung einklappen** (unten rechts): Die Hauptseite erscheint.
**Einrichten** öffnet die Einrichtung jederzeit wieder.

<p align="center"><img src="images/launcher-de-3-accueil.jpg" alt="Hauptseite des Launchers" width="900"></p>

### Spielen

<p align="center"><img src="images/launcher-de-carte-jouer.jpg" alt="Karte Spielbereit" width="900"></p>

- **Ton**, **Intro überspringen**, **Ausführliches Protokoll**: Startoptionen.
- **Mein Spiel fortsetzen**: Startet direkt mit einem Spielstand, ohne Intro und Spielmenü.
  Standardmäßig der zuletzt gespielte; in der Liste darunter können Sie einen anderen wählen (mit
  Vorschaubild), und der Launcher zeigt unter **SPIELEN** an, welcher Spielstand geladen wird.
- **Anzeige**: Vollbild, Filter, Format 4:3, vertikale Synchronisation, Fensterauflösung (1280 × 960,
  1920 × 1080…).
- **Spiel**: Dialoge per Klick überspringen (ein Linksklick beendet die laufende Zeile),
  Gehgeschwindigkeit von Bud (normal, × 1,5 oder × 2, nur wenn er auf Ihren Befehl läuft).
- **Lautstärke**: Gesamt, Musik, Stimmen, Effekte.
- **SPIELEN** startet das Spiel. Der Launcher bleibt offen und aktualisiert sich, wenn Sie das Spiel
  beenden.

Die Anzeige- und Lautstärkeeinstellungen sind **dieselben wie im F12-Menü des Spiels**: Was Sie auf
der einen Seite ändern, erscheint auf der anderen (Datei `%APPDATA%\DoubleTroubleRecomp\settings.ini`).

Weitere Karten der Hauptseite:

- **Vorschau**: eine Vorschau eines Hintergrunds mit dem gewählten Filter, berechnet wie im Spiel.
  Bei aktivem HD-Paket zeigt die Vorschau den HD-Hintergrund (Plakette „HD“). Die Hintergründe
  wechseln alle 7 Sekunden.
  - **Zoom ×4**: mit Häkchen ein Ausschnitt in der Größe eines 1280 Pixel breiten Fensters; ohne
    Häkchen das ganze Bild.
  - **Vergleichen**: links das Original (rohe Pixel), rechts das Spielbild (Filter oder HD). Ziehen
    Sie die gelbe Trennlinie oder klicken Sie ins Bild, um sie zu setzen.

<p align="center"><img src="images/launcher-de-carte-apercu.jpg" alt="Filtervorschau" width="900"></p>

- **Spielstände**: siehe [Abschnitt 11](#11-spielstände).
- **Mods & HD-Hintergründe**: siehe [Abschnitte 9](#9-hd-hintergrundpaket) und [10](#10-mods).

Der Launcher speichert seine eigenen Einstellungen (Sprache, Spielordner, Optionen, Fenstergröße) in
`%APPDATA%\DoubleTroubleRecomp\launcher.ini`.

## 6. Ohne Launcher (Kommandozeile)

Für Freunde des Terminals. Dieselben Voraussetzungen; SDL2 von Hand installieren: Archiv
[`SDL2-devel-2.32.10-VC.zip`](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10),
so entpackt, dass `third_party\SDL2-2.32.10\include\SDL.h` existiert.

```powershell
python -m pip install capstone
.\build.bat C:\Spiele\TUCKER
```

`build.bat` findet die am Standardort installierten Build Tools 2022 selbst. Varianten:

| Befehl | Wirkung |
|---|---|
| `build.bat ORDNER` | erzeugt das C aus `ORDNER\TUCKER.EXE` und `INTRO.EXE` und kompiliert dann |
| `build.bat` | ebenso, mit der Variable `TUCKER_CD`, sonst `..\extracted\iso\TUCKER` |
| `build.bat nogen` | kompiliert neu, ohne das C neu zu erzeugen |

Ergebnis: `build\tucker.exe`. Zum Spielen:

```powershell
.\build\tucker.exe --cd C:\Spiele\TUCKER --hd C:\Spiele\TUCKER --root C:\Spiele --son
```

Wichtigste Optionen (die Optionsnamen sind französisch; vollständige Liste in [SETTINGS.en.md](SETTINGS.en.md)):

| Option | Wirkung |
|---|---|
| `--cd ORDNER` | Dateien der CD (oder ihrer Kopie) |
| `--hd ORDNER` | DOS-Installationsordner `TUCKER` (andernfalls den CD-Ordner wiederverwenden) |
| `--root ORDNER` | Wurzel des vom Spiel gesehenen Laufwerks „C:“ (der übergeordnete Ordner von `--hd`) |
| `--saves ORDNER` | Ordner der Spielstände (Standard: `saves`) |
| `--son` | aktiviert den Ton |
| `--sans-intro` / `--intro` | überspringt das Intro / spielt nur das Intro |
| `--charger N` | startet direkt mit dem Spielstand `SAVEGM.N`, ohne Intro (neuere Engine, siehe Abschnitt 11) |
| `--plein`, `--fenetre` | Vollbild, Fenster |
| `--resolution BxH` | Fenster mit B × H Pixeln (zum Beispiel `--resolution 1920x1080`); `--echelle N`: alte Einstellung ×N |
| `--filtre nearest\|smooth\|xbr\|crt` | Bildfilter |
| `--sans-mods`, `--sans-hd` | ohne Mods, ohne HD-Paket |
| `-v` | ausführliches Protokoll |

Die Anzeigeoptionen gelten nur für die Sitzung; dauerhafte Einstellungen stehen in `settings.ini`.

## 7. Im Spiel

| Taste | Wirkung |
|---|---|
| **F12** | Einstellungsmenü mit drei Registerkarten: **Ton** (Gesamtlautstärke, Musik, Stimmen, Geräusche), **Anzeige** (Vollbild, Fenstergröße, Filter, 4:3, unscharfe Ränder auf Breitbildschirmen, Synchronisation, klickbare Bereiche, HD-Paket: Hintergründe, Figuren und Objekte, Aktionsleiste), **Spiel** (Dialoge per Klick überspringen, Gehtempo von Bud, Untertitel, automatisches Speichern, **Spiel speichern**, gespeicherte Spiele). Unten: **Fortsetzen**, **Fehler melden**, **Spiel beenden** |
| Im F12-Menü | **Tab** / **Umschalt+Tab** oder **Bild↑** / **Bild↓**: Registerkarte; **Pfeiltasten**: wählen und einstellen; **Eingabe** oder **Leertaste**: bestätigen; **Esc**: zurück zum Spiel |
| **Esc** | schließt das F12-Menü (sonst die Taste des Originalspiels) |
| **F11** oder **Alt+Eingabe** | Vollbild / Fenster |
| **F10** | HD-Paket ein/aus, mit Überblendung (zum Vergleich mit dem Originalbild); eine Blase bestätigt es |
| **F2** | Untertitel ein/aus, in der englischen, deutschen, spanischen und polnischen Version (die französische zeigt sie immer); eine Blase bestätigt es. Der Zustand beim Start wird in F12, Registerkarte Spiel, „Untertitel (F2)“ eingestellt: *Auto* zeigt sie, wenn das Spiel keine Sprachausgabe hat (spanische Version) |
| **Leertaste** (gedrückt halten) | zeigt die klickbaren Bereiche des Raums: Ausgänge in Cyan, Objekte in Grün, Figuren in Rosa, der Rest in Gelb (abschaltbar: Launcher oder F12) |
| Maus | wie im Originalspiel: Verben unten, Klick zum Handeln |

Das F12-Menü speichert seine Änderungen beim Schließen (das Menü selbst ist vorerst auf
Französisch). Das Spiel speichert und lädt über sein eigenes Menü, wie 1996.

## 8. Ein schönes Bild auf großem Bildschirm

Das Spiel zeichnet sein Bild immer in 320×200; die Grafikkarte vergrößert es dann mit einem Filter:

<p align="center"><img src="images/filtres-en.jpg" alt="Vergleich der Filter Scharf, Geglättet, xBR, CRT und des HD-Pakets" width="900"></p>

| Filter | Aussehen | Tipp |
|---|---|---|
| **Scharf** (`nearest`) | rohe Pixel | originalgetreu, sehr „Pixel-Art“ |
| **Geglättet** (`smooth`) | klare Pixel, weichere Kanten | der beste Kompromiss für Puristen |
| **xBR** | neu gezeichnete Konturen, „gezeichneter“ Look | sehr schön auf 1440p- oder 4K-Bildschirmen |
| **CRT** | simulierter Röhrenbildschirm | Nostalgie; zeigt das HD-Paket nicht an |

- **Format 4:3**: Das Originalbild war für einen 4:3-Bildschirm gedacht (Pixel höher als breit).
  Lassen Sie es für korrekte Proportionen aktiviert; deaktivieren Sie es für quadratische Pixel.
- **Vollbild** nutzt die Desktopauflösung, ohne den Videomodus zu wechseln. Das Bild wird mit
  schwarzen Balken an den Seiten zentriert.
- **Vertikale Synchronisation** beseitigt Bildrisse, falls Sie welche sehen.
- Auf einem 1080p-, 1440p- oder 4K-Bildschirm probieren Sie **xBR** oder **Geglättet** mit
  aktivem **HD-Paket**.

## 9. HD-Hintergrundpaket

> 🎨 **Vollständige Anleitung (auf Englisch): [HD textures](TEXTURES.en.md)**: Upscayl installieren,
> Hintergründe exportieren, mit dem Werkzeug Ihrer Wahl hochskalieren, von Hand nachbearbeiten,
> Fehlerbehebung.

Das HD-Paket ersetzt auf dem Bildschirm die Raumhintergründe (320×200) durch hochauflösende Bilder
und, falls das Paket sie enthält, Bud, die Figuren, die Objekte und den Mauszeiger
([HD-Sprites](TEXTURES.en.md#i-hd-characters-and-objects-sprites)). Auch die Aktionsleiste (Verben
und Hintergrund) wird HD; die Texte bleiben die des Spiels. Die Bilder werden **auf Ihrem PC aus
Ihrer Kopie** erstellt: Nichts wird heruntergeladen oder verbreitet.

> ⚠️ **Derzeit: HD-Hintergründe ja, HD-Sprites nein.** Die HD-Hintergründe sehen gut aus, aber
> HD-Figuren und -Objekte (Sprites) sind noch fehlerhaft: abgeschnittene Bilder, manche Figuren
> erscheinen nicht. Es wird empfohlen, mit einem HD-Paket **ohne Häkchen bei „Figuren und
> Objekte“** zu spielen (im Launcher oder im Spiel mit F12).

<p align="center"><img src="images/launcher-de-carte-mods.jpg" alt="Karte Mods & HD-Hintergründe" width="900"></p>

### Mit Upscayl (am einfachsten)

1. Installieren Sie [Upscayl](https://upscayl.org) ([Schritt für Schritt](TEXTURES.en.md#1-install-upscayl)).
   Solange es fehlt, zeigt der Launcher einen gelben Kasten „Upscayl ist nicht installiert“.
2. Im Launcher, Karte **Mods & HD-Hintergründe**, „HD-Paket mit Upscayl erstellen“: Wählen Sie ein
   Modell, lassen Sie **Hintergründe**, **Zwischensequenzen** und **Aktionsleiste** angehakt, dann
   **Paket erstellen**. Die 148 Bilder (122 Hintergründe, 24 Bilder der Zwischensequenzen, die
   Aktionsleiste) werden in wenigen Minuten ×4 hochskaliert. **Figuren und Objekte**
   (experimentell, standardmäßig nicht angehakt) fügt mehrere tausend Bilder hinzu und dauert
   deutlich länger. Alles landet in `mods\hd_upscayl` (oder `mods\hd_upscayl_<Modell>`), mit
   **einem Modell für das ganze Paket**. Entfernen Sie das Häkchen bei **Ein Modell für alles**, um
   pro Teil ein Modell zu wählen (zusammengesetztes Paket, in `mods\hd_perso`). Die Schaltfläche
   **Stoppen** (daneben oder in der unteren Leiste) unterbricht die Erstellung; **Reparieren**
   erstellt dann die leeren Bilder neu. Für ein vorhandenes Hintergrundpaket: Schaltfläche
   **+ HD-Sprites** in seiner Zeile. Die 24 Standbilder der Zwischensequenzen (Pyramide, Karten,
   Zeitungen…) werden mit den Hintergründen erstellt. **Schließen Sie während der Erstellung Spiele
   und 3D-Programme**: Upscayl belastet die Grafikkarte stark. Fehlen nach einem Absturz Bilder,
   Schaltfläche **Reparieren** in der Zeile des Pakets.
3. Achten Sie darauf, dass **Mods aktivieren**, **HD-Paket** und **Hintergründe** angehakt sind
   (entfernen Sie vorerst das Häkchen bei **Figuren und Objekte**: siehe Kasten oben), dann spielen.
   Jedes Kästchen lässt sich einzeln abschalten, im Spiel auch mit F12.

**Ein Paket pro Spielversion**: Die Bilder sind nicht in jeder Version gleich (in Hintergründe,
Zeitungen, Karten und Aktionsleiste gezeichnete Texte: von 28 Bildern auf Englisch bis fast 80 auf
Deutsch und Polnisch). Ein Paket funktioniert daher nur mit der Version, aus der es stammt: Der
Launcher graut es bei einem anderen Spiel aus („andere Spielversion“) und legt die Pakete der anderen
Versionen in eigenen Ordnern an (`hd_upscayl_de`…).

Die Modelle ergeben unterschiedliche Looks; Sie können mehrere erstellen und mit dem Kästchen jedes
Mods wechseln:

| Modell | Aussehen |
|---|---|
| `digital-art-4x` (Standard) | saubere Farbflächen, klare Konturen: passt zum Cartoon-Stil des Spiels |
| `high-fidelity-4x` | nah am Original, behält das Pixel-Dithering |
| `remacri-4x` | scharf und detailreich, eher für Fotos gedacht |
| `ultrasharp-4x` | sehr scharf, kann Fehler betonen |
| `ultramix-balanced-4x` | weicherer Kompromiss |
| `upscayl-lite-4x`, `upscayl-standard-4x` | Allzweck; „lite“ ist schneller |

Kommandozeile: `python tools\hd_export.py C:\Spiele\TUCKER mods\hd_upscayl\hd --upscayl [MODELL]`.

### Mit dem Werkzeug Ihrer Wahl

1. Launcher: **Original-Bilder exportieren** (ein Fenster fasst zusammen, was passiert; **Stoppen**
   unterbricht den Export). Die Hintergründe (PNG 320×200) landen in `mods\_decors_originaux`
   (das `_` sorgt dafür, dass das Spiel den Ordner ignoriert), danach die Figuren und Objekte in
   dessen Unterordnern `SHEETS` und `SPRITES` (2–3 Minuten). Der Ordner öffnet sich am Ende.
2. Skalieren Sie sie mit dem Werkzeug Ihrer Wahl hoch: Upscayl, chaiNNer, waifu2x, Topaz,
   Nachbearbeitung von Hand…
3. Launcher: Namen eingeben, dann **Neuer Mod**. Der Ordner `mods\<Name>\hd\` wird angelegt und
   öffnet sich.
4. Legen Sie die hochskalierten Bilder dort **mit demselben Namen und Unterordner** ab (`LOC01.png`,
   `SHEETS\BUD_1.png`, `SPRITES\A01_04.png`), dann **Aktualisieren**.

Regeln für die Bilder:

- derselbe Bildausschnitt wie im Original: das ganze Bild 320×200, einschließlich des unteren Teils;
- beliebige Größe im Seitenverhältnis 16:10: 1280×800 (×4) ist eine gute Wahl, 2560×1600 geht auch;
- alle Teile eines Raums (`LOC03A`, `LOC03B`…) haben dieselbe Größe;
- PNG in RGB oder RGBA (Alpha wird ignoriert), ohne Interlacing;
- ein unvollständiges Paket funktioniert: Ein Hintergrund ohne PNG bleibt in 320×200.

Schritt für Schritt, Nachbearbeitung und Fehlerbehebung: [TEXTURES.en.md](TEXTURES.en.md).
Technische Details: [MODS.en.md](MODS.en.md).

## 10. Mods

Ein Mod ist ein Ordner in `mods\` im Hauptverzeichnis des Projekts:

```
mods\
  mein_mod\
    mod.ini        Name, Autor, Beschreibung (vom Launcher angezeigt)
    hd\            HD-Hintergründe (LOC01.png…), HD-Sprites (SHEETS\, SPRITES\)
    files\         ersetzte Spieldateien (gleicher Name und Pfad wie auf der CD)
```

- Die Mods werden in alphabetischer Reihenfolge angewendet; bei derselben Datei gewinnt der letzte.
  Stellen Sie `10_`, `20_` voran, um die Reihenfolge festzulegen.
- Ein Ordner, dessen Name mit `_` oder `.` beginnt, wird ignoriert.
- Im Launcher hat jeder Mod sein Kästchen; **Mods aktivieren** schaltet alle ab. Änderungen an den
  Mods gelten ab dem nächsten Start; das HD-Paket lässt sich im Spiel auch mit F12 einstellen, und
  F10 schaltet es ein oder aus.

`mod.ini`:

```ini
[mod]
name=Mein Mod
author=Ich
description=Was der Mod macht
```

Vollständiges Format: [MODS.en.md](MODS.en.md).

## 11. Spielstände

Die Spielstände liegen im Ordner `saves\` des Projekts (`SAVEGM.01`, `SAVEGM.02`… und
`NOFILES.DTA`). Die Karte **Spielstände** des Launchers listet sie mit einem Vorschaubild des Orts
und dem Datum auf:

<p align="center"><img src="images/launcher-de-carte-sauvegardes.jpg" alt="Karte Spielstände" width="900"></p>

Sie können dort außerdem:

- einen Spielstand **löschen**: Eine Kopie wird aufbewahrt, und die folgenden Spielstände werden so
  neu nummeriert, wie das Spiel es erwartet;
- eine **Sicherung** aller Spielstände anlegen (`saves\backups\`);
- eine Sicherung **wiederherstellen**: Die aktuellen Spielstände werden vorher kopiert;
- **den Ordner öffnen**;
- einen Spielstand **spielen**: Die gelbe Schaltfläche startet das Spiel direkt mit diesem Spielstand.

**Automatische Speicherung**: Das Spiel speichert außerdem selbst beim Verlassen jedes Orts, in
`SAVEGM.99`, getrennt von Ihren Spielständen (es ersetzt sie nie). Sie erscheint oben in der Karte,
gelb umrandet, mit ihrer Schaltfläche **Spielen**. **Mein Spiel fortsetzen** wählt sie, wenn sie
neuer ist als Ihr letzter Spielstand. Ein Kästchen auf der Karte (oder F12, Reiter Jeu) schaltet sie
ab. Der Platz `SAVEGM.98` wird von der Schaltfläche **Nachspielen** der Fehlerberichte genutzt.

**Spielstände aus dem F12-Menü**: Im Spiel legt F12, Reiter Jeu, **Sauvegarder la partie** (Spiel
speichern) jedes Mal einen neuen Spielstand an, ohne Begrenzung und ohne etwas zu überschreiben,
zusammen mit einem Bild des Spiels in diesem Moment. Die Karte **Spielstände aus dem F12-Menü** des
Launchers listet sie auf (neueste zuerst), mit diesem Bild, dem Ort und dem Datum: **Spielen** startet
das Spiel damit, **Löschen** verschiebt die Datei nach einer Bestätigung in den Papierkorb. Sie
liegen in `%APPDATA%\DoubleTroubleRecomp\parties` (`parties\de`… für die anderen Spielversionen), getrennt von den Spielständen des Originalspiels;
zum Laden nutzt der Launcher (wie das F12-Menü) den reservierten Platz `SAVEGM.97`.

**Jede Spielversion hat ihre Spielstände**: Jede Version hat ihren Ordner, damit keine die
Spielstände einer anderen überschreibt: `saves\` für die französische, `saves_en\`, `saves_de\`,
`saves_es\`, `saves_pl\` für die anderen. Der Launcher zeigt die des gewählten Spiels. Die der
anderen Versionen stehen im eingeklappten Abschnitt **Spielstände anderer Versionen**: **Spielen**
startet das Spiel damit, ohne ihn zu kopieren, **Hierher kopieren** fügt ihn Ihren Spielständen unter
einer neuen Nummer hinzu (nichts wird überschrieben). Ein Spielstand einer anderen Version lässt sich
laden; das Spiel zeigt eventuell zuerst den Kapiteltitel.

Das Laden beim Start (diese Schaltfläche und **Mein Spiel fortsetzen**) braucht eine Engine, die die
Option `--charger` kennt: Ist das kompilierte Spiel älter, sagt der Launcher es Ihnen; kompilieren
Sie es nach der Aktualisierung des Projekts einfach neu.

Diese Aktionen sind gesperrt, solange das Spiel läuft. Um Ihre Spielstände zu behalten, sichern Sie
den Ordner `saves\`.

## 12. Funktionsweise

```
TUCKER.EXE / INTRO.EXE  (Ihre Kopie, LE-Format für DOS/4GW)
        │  tools/recomp.py: Disassemblierung (Capstone), eine C-Funktion pro x86-Funktion
        ▼
build/gen_*/*.c  +  runtime/ (CPU, FPU, DOS, VGA, Ton, Menü, Mods, HD-Paket)
        │  MSVC
        ▼
build/tucker.exe  ── SDL2 (Fenster, Tastatur, Maus, Ton) + OpenGL (Filter, HD-Hintergründe)
```

- **Statische Rekompilierung**: Jede x86-Anweisung wird zu C, das auf einer emulierten CPU arbeitet
  (Register, Stack, Flags). Das ursprüngliche Verhalten bleibt erhalten, mit der Geschwindigkeit
  eines nativen Programms.
- **Laufzeit**: Sie ersetzt, was das Spiel von DOS und einem PC von 1996 erwartete: DOS/4GW-Speicher,
  Dateien, Timer, VGA-Karte, Soundkarte (emulierter AIL-Treiber).
- **Overrides**: Manche Spielfunktionen sind von Hand in C neu geschrieben (`runtime/overrides.c`).
  Moderner Ton, Anzeige, Mods und HD-Paket laufen darüber.
- **Rechtliches**: Das Repository enthält keine Spieldateien und keinen aus seinen ausführbaren
  Dateien erzeugten Code. All das entsteht auf Ihrem PC, in `build\` und `mods\`, die vom Repository
  ausgeschlossen sind.

Roadmap (auf Englisch): [ROADMAP.en.md](ROADMAP.en.md).

## 13. Fehlerbehebung

| Problem | Lösung |
|---|---|
| **„Spiel nicht gefunden“** | Der gewählte Ordner muss `TUCKER.EXE` und `INTRO.EXE` enthalten oder einen Unterordner `TUCKER`, der sie enthält. |
| **Python „nicht im PATH“**, oder `python` öffnet den Microsoft Store | Installieren Sie Python von python.org neu, mit Häkchen bei „Add python.exe to PATH“. Oder schalten Sie die Aliase ab unter *Einstellungen → Apps → Erweiterte App-Einstellungen → App-Ausführungsaliase* (python.exe, python3.exe). Öffnen Sie den Launcher erneut. |
| **MSVC nicht gefunden** | Installieren Sie die Build Tools 2022 mit „Desktopentwicklung mit C++“. Wenn Sie es später hinzufügen: Visual Studio Installer erneut starten → **Ändern**. |
| **`cargo build`: `link.exe` nicht gefunden** | Dieselbe Ursache: Build Tools fehlen. |
| **`cargo` nicht gefunden** | Rust ist nicht installiert, oder das Terminal wurde vor der Installation geöffnet: Öffnen Sie es erneut. |
| **Download von SDL2 schlägt fehl** | Laden Sie `SDL2-devel-2.32.10-VC.zip` von Hand herunter und entpacken Sie es nach `third_party\` (es muss `third_party\SDL2-2.32.10\include\SDL.h` geben), dann **Prüfen**. |
| **Kompilierung schlägt fehl** | Öffnen Sie das **Protokoll**, dann **Kopieren**, und hängen Sie den Text an Ihre Meldung an. **Erzeugen und kompilieren** beginnt von vorn. |
| **Kein Ton** | Setzen Sie im Launcher das Häkchen bei **Ton** (Option `--son`) und prüfen Sie die Lautstärken (F12). |
| **Schwarzer Bildschirm oder das Spiel öffnet sich nicht** | Aktualisieren Sie den Grafiktreiber (OpenGL 3.3 erforderlich). Setzen Sie das Häkchen bei **Ausführliches Protokoll** und starten Sie neu: Das Protokoll des Launchers zeigt die Ursache. |
| **„Spiel beendet, Code 0“** | Das ist ein normales Ende (Sie haben das Spiel verlassen). |
| **Keine HD-Hintergründe** | Prüfen Sie **Mods aktivieren**, **HD-Paket**, **Hintergründe** und das Kästchen des Mods; der Filter **CRT** zeigt immer die Original-Hintergründe. |
| **Bild zu klein / zu groß** | Fensterauflösung im Launcher oder mit F12, oder Vollbild (F11). |
| **Seltsame Einstellungen** | Löschen Sie `%APPDATA%\DoubleTroubleRecomp\settings.ini`: Das Spiel startet wieder mit den Standardwerten. |

Ein Problem melden: im Spiel **F12 → Signaler un bug** (Fehler melden). Wählen Sie die Art des
Fehlers, fügen Sie bei Bedarf einen Kommentar hinzu, dann **Écrire le rapport** (Bericht schreiben).
Das Spiel legt einen Ordner mit einem Bildschirmfoto, dem Spielzustand in diesem Moment und Ihren
Einstellungen an (nichts wird gesendet). Bei einem Absturz schreibt es selbst einen Bericht (Kästchen
**Rapport automatique si le jeu plante**).

Im Launcher listet die Karte **Fehlerberichte** (unter Spielstände) die letzten Berichte auf:

<p align="center"><img src="images/launcher-de-carte-rapports.jpg" alt="Karte Fehlerberichte" width="720"></p>

- **Nachspielen** startet das Spiel mit dem Spielstand des Berichts, im Moment des Fehlers;
- **Melden** öffnet das Fehlerformular des Projekts auf GitHub, bereits mit dem Bericht ausgefüllt
  (Typ, Kommentar, Ort, Version), und zeigt sein Zip im Explorer: Ziehen Sie das Zip in das Formular,
  prüfen Sie es, ergänzen Sie Windows-Version und Grafikkarte und veröffentlichen Sie es;
- **Zip** erstellt ein Zip zum Anhängen an Ihre Nachricht;
- **Öffnen** zeigt den Ordner;
- **Löschen** verschiebt den Bericht in den Papierkorb.

Nichts wird von selbst gesendet: Zum Veröffentlichen braucht man ein (kostenloses) GitHub-Konto, das
hält Spam fern. Ohne Launcher öffnen Sie
[ein neues Issue](https://github.com/Linkatplug/DoubleTroubleRecomp/issues/new?template=bug.yml),
füllen das Formular aus und ziehen das Zip des Berichts hinein (Rechtsklick auf seinen Ordner →
*Komprimieren*). Der Inhalt des Ordners ist in [SETTINGS.en.md](SETTINGS.en.md#bug-reports) beschrieben.

## 14. Aktualisieren, deinstallieren

**Aktualisieren**: Beim Start prüft der Launcher, ob es auf dem Zweig `main` des Repositorys
Neuerungen gibt (Karte **Aktualisierungen**, Kästchen **Beim Start prüfen**). Er sagt, was sich
geändert hat, der Launcher, die Spiel-Engine oder nur die Dokumentation: Das eine kann sich ohne das
andere ändern.

1. **Aktualisieren** holt die Neuerungen (`git pull`);
2. wenn sich der Launcher geändert hat: **Launcher neu kompilieren** (ein bis zwei Minuten), dann
   **Launcher neu starten**;
3. wenn sich die Spiel-Engine geändert hat: **Spiel neu kompilieren**.

Dazu muss das Projekt mit `git clone` geholt worden sein (Abschnitt 3), ohne von Hand geänderte
Dateien. Sonst von Hand:

```powershell
git pull
cd launcher
cargo build --release
```

Dann im Launcher: **Einrichten → Erzeugen und kompilieren**.

**Deinstallieren**: Löschen Sie den Projektordner (behalten Sie `saves\` und `mods\`, wenn sie Ihnen
wichtig sind) und den Ordner `%APPDATA%\DoubleTroubleRecomp`. Die Werkzeuge (Build Tools, Python,
Rust, Upscayl) deinstallieren Sie über *Einstellungen → Apps*.
