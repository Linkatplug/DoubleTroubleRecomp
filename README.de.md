<p align="center"><img src="docs/images/logo-en.png" alt="DoubleTroubleRecomp"></p>

🇫🇷 [Français](README.md) · 🇺🇸 [English](README.en.md) · 🇩🇪 **Deutsch** · 🇪🇸 [Español](README.es.md) · 🇵🇱 [Polski](README.pl.md)

**Statische Rekompilierung von *Bud Tucker in Double Trouble* (Merit Studios, DOS, 1996) in nativen C-Code.**

Kein DOSBox mehr: Der ursprüngliche x86-Code wird in C übersetzt, für Windows kompiliert und an
SDL2 angebunden. Ziel ist es, das Spiel wiederzubeleben: scharf und flüssig auf großen
Bildschirmen, von 1080p bis 4K, offen für Mods, ohne die Originaldateien des Spiels jemals zu
verändern oder weiterzugeben.

> ⚠️ In Arbeit. **Sie müssen das Originalspiel besitzen**: Dieses Repository enthält keine
> Spieldateien und keinen aus seinen ausführbaren Dateien erzeugten Code.

> 💿 **Derzeit unterstützte Version: die französische CD als ISO-Abbild**, die auf [dieser Abandonware-France-Seite](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (Abschnitt „Version ISO“, dort ist alles erklärt). So prüfen Sie es: `TUCKER\TUCKER.EXE` ist **284 677 Bytes** groß. Die englische, deutsche, spanische und polnische Version erkennt der Launcher und kompiliert sie, sie sind aber noch im Test (die spanische hat keine Sprachausgabe: Ihre Dialogzeilen bleiben lange genug zum Lesen stehen) ([Details, auf Englisch](docs/TECHNIQUE.en.md#7-game-versions)). Die englische (US), deutsche, spanische und polnische Version finden Sie auf [dieser MyAbandonware-Seite](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Ein Archiv (`.zip`, `.rar`, `.7z`) funktioniert so nicht: Entpacken Sie es zuerst** (Rechtsklick → *Alle extrahieren* oder 7-Zip). Nur ein `.iso`-Abbild lässt sich direkt verwenden.

> 📦 **Fertige Version**: Die [Release v0.1.0](https://github.com/Linkatplug/DoubleTroubleRecomp/releases) enthält das Projekt mit bereits kompiliertem Launcher (Rust muss nicht installiert werden). Sie ist eine Momentaufnahme des aktuellen Stands, stabil, aber ohne automatische Aktualisierung: Für Neuerungen laden Sie die nächste Release herunter. Python, die Build Tools und SDL2 werden weiterhin zum Kompilieren Ihres Spiels gebraucht (der Launcher kümmert sich darum). 🚧 **In Arbeit**: eine einfachere Installation ohne all diese Werkzeuge (Übersetzer und Compiler werden mit dem Projekt geliefert), die auch der Portierung auf Linux und Steam Deck dient ([Roadmap, auf Englisch](docs/ROADMAP.en.md)).

> ⚠️ **Derzeit: HD-Hintergründe ja, HD-Sprites nein.** Die HD-Hintergründe sehen gut aus, aber
> HD-Figuren und -Objekte (Sprites) sind noch fehlerhaft: abgeschnittene Bilder, manche Figuren
> erscheinen nicht. Es wird empfohlen, mit einem HD-Paket **ohne Häkchen bei „Figuren und
> Objekte“** zu spielen (im Launcher oder im Spiel mit F12).

### 📖 [Vollständige Anleitung: installieren, kompilieren, spielen](docs/GUIDE.de.md)

Alles Schritt für Schritt, vom leeren PC bis zum Spiel in 4K: zu installierende Werkzeuge,
Launcher, Filter, HD-Paket, Mods, Spielstände, Fehlerbehebung. Auch im
[Wiki](https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki).

### 🎨 [HD-Texturen: exportieren, hochskalieren, nachbearbeiten (auf Englisch)](docs/TEXTURES.en.md)

HD-Hintergrundpaket mit einem Klick mit [Upscayl](https://upscayl.org) (kostenlos, **separat zu
installieren**) oder mit dem Werkzeug Ihrer Wahl.

---

## Stand

| Teil | Stand |
|---|---|
| Übersetzung x86 → C (`TUCKER.EXE`: 960 Funktionen, `INTRO.EXE`: 540) | ✅ |
| Laufzeit: CPU, x87-FPU, DOS/4GW, VGA, PIT-Timer | ✅ |
| Intro (Merit-Logo, Titel, Labor) | ✅ |
| Spiel: Orte, Oberfläche, Verben, Laufen | ✅ spielbar, im Test |
| Ton: SDL2-Mixer, Emulation des AIL-Treibers (Effekte, Musik, Sprache) | ✅ |
| Zwischensequenzen | 🚧 |
| Einstellungsmenü im Spiel (F12), `settings.ini` gemeinsam mit dem Launcher | ✅ |
| OpenGL-Darstellung, Filter (scharf, weich, xBR, CRT), 4:3-Format | ✅ |
| Mods und HD-Hintergrundpaket (Upscayl oder beliebiges Werkzeug) | ✅ |
| HD-Sprites: Figuren, Objekte, Mauszeiger | ✅ experimentell |
| Spielversionen: Französisch, Englisch (US), Deutsch, Spanisch, Polnisch | ✅ FR; andere im Test |
| Untertitel (F2) in den Versionen EN, DE, ES, PL | ✅ |
| Launcher: Kompilierung, Spielstände pro Version, Mods, Aktualisierungen | ✅ |
| Fehlerberichte (F12 oder Absturz), Meldung auf GitHub | ✅ |

Die vollständige Roadmap (auf Englisch): [docs/ROADMAP.en.md](docs/ROADMAP.en.md).

### 🔍 [Technische Dokumentation: was wir über das Spiel wissen (auf Englisch)](docs/TECHNIQUE.en.md)

Die ausführbare Datei, die Spielschleife, die Dateiformate, die Sprache der Zwischensequenzen, die
Spielversionen und wie die Rekompilierung funktioniert. Das vollständige Reverse-Engineering-Notizbuch:
[docs/ANALYSE.en.md](docs/ANALYSE.en.md).

## Funktionsweise

```
TUCKER.EXE / INTRO.EXE  (LE, DOS/4GW, aus der Kopie des Spielers)
        │
        ▼  tools/recomp.py  (Capstone, rekursiver Abstieg + Relokationen)
build/gen_*/*.c  ─────────►  eine C-Funktion pro x86-Funktion
        │
        ▼  MSVC
runtime/  ── cpu, fpu, loader, dos, machine, audio, ail
          ── overrides.c   von Hand neu geschriebene Spielfunktionen (Einstiegspunkt für Mods)
          ── host_sdl.c    Fenster, Tastatur, Maus, Ton
        │
        ▼
build/tucker.exe
```

- **Getreue Übersetzung**: Jede Anweisung wird zu C-Code, der auf den emulierten CPU-Zustand wirkt
  (Register, Stack im Speicher, verzögert berechnete Flags). Das ursprüngliche Verhalten bleibt erhalten.
- **Overrides**: `runtime/overrides_tucker.txt` und `runtime/overrides_intro.txt` listen die Adressen
  der Funktionen auf, die durch handgeschriebenen C-Code (`overrides.c`) ersetzt werden. Die
  Originalfunktion bleibt als `F_xxxxxxxx_orig` verfügbar. Ton, Systemaufrufe und später Darstellung
  und Mods laufen alle darüber.

## Launcher (am einfachsten)

Der grafische Launcher erledigt alles für Sie: Spiel auswählen (Ordner, Laufwerk oder `.iso`-Abbild,
automatisch eingebunden), Voraussetzungen prüfen, `capstone` installieren oder SDL2 mit einem Klick
herunterladen, erzeugen und kompilieren, dann das Spiel starten. Er stellt außerdem Bild und Ton ein
(mit Filtervorschau), verwaltet Spielstände und Mods und erstellt das HD-Paket. Er ist in 5 Sprachen
verfügbar: Französisch, Englisch, Deutsch, Spanisch und Polnisch.

<p align="center"><img src="docs/images/launcher-de-3-accueil.jpg" alt="Der Launcher" width="800"></p>

```bat
cd launcher
cargo build --release
target\release\DoubleTroubleLauncher.exe
```

Die Einstellungen werden in `%APPDATA%\DoubleTroubleRecomp\launcher.ini` gespeichert.

## Von Hand kompilieren

### Voraussetzungen

- Windows 10/11 x64
- [Visual Studio Build Tools 2022](https://visualstudio.microsoft.com/downloads/) (C++-Werkzeuge)
- Python 3.12 mit `capstone` 5: `pip install capstone`
- [SDL2 2.32.10](https://github.com/libsdl-org/SDL/releases) (`SDL2-devel-2.32.10-VC.zip`),
  entpackt nach `third_party/SDL2-2.32.10/`
- Das Originalspiel (CD oder ISO), **französische Version** (siehe oben)

### Spieldateien

Standardmäßig sucht das Projekt nach:

| Option | Standard | Inhalt |
|---|---|---|
| `--cd` | `../extracted/iso/TUCKER` | Dateien der CD (darunter `TUCKER.EXE`, `INTRO.EXE`) |
| `--hd` | `../Install/C/TUCKER` | auf der Festplatte installierte Dateien |
| `--root` | `../Install/C` | Wurzel des vom Spiel gesehenen Laufwerks „C:“ |
| `--saves` | `saves` | Spielstände |

### Kompilieren

```bat
build.bat          :: erzeugt das C aus den EXE-Dateien des Spielers und kompiliert dann
build.bat nogen    :: kompiliert neu, ohne neu zu erzeugen
```

Ergebnis: `build\tucker.exe` (SDL2) und `build\tucker_headless.exe` (ohne Anzeige, für Tests).

## Starten

```bat
build\tucker.exe --son
```

| Option | Wirkung |
|---|---|
| `--son` | aktiviert den Ton |
| `--sans-intro` | überspringt das Intro |
| `--intro` | spielt nur das Intro |
| `--resolution BxH` | Fenstergröße in Pixeln (zum Beispiel `1920x1080`) |
| `--echelle N` | alte Einstellung ×N (Standard 3: 960×720) |
| `--plein` | startet im Vollbild |
| `--filtre NAME` | `nearest`, `smooth`, `xbr` oder `crt` |
| `--sans-mods`, `--sans-hd` | ohne Mods, ohne HD-Paket |
| `-v` | ausführliches Protokoll |

**F11** oder **Alt+Eingabe**: Vollbild ein/aus. **F10**: HD-Paket ein/aus. **Leertaste** (gedrückt
halten): anklickbare Bereiche. **F2**: Untertitel (englische, deutsche, spanische, polnische Version). **F12**: Einstellungsmenü. Alle Optionen und Einstellungsschlüssel (auf
Englisch): [docs/SETTINGS.en.md](docs/SETTINGS.en.md). Mods und HD-Paket: [docs/TEXTURES.en.md](docs/TEXTURES.en.md)
(Anleitung) und [docs/MODS.en.md](docs/MODS.en.md) (Format).

## Aufbau

```
build.bat            Build-Skript (MSVC)
tools/
  le.py              Leser für das LE-Format (DOS/4GW)
  recomp.py          Übersetzer x86 → C
runtime/             C-Laufzeit (CPU, DOS, Hardware, Ton, Hosts, Overrides)
launcher/            grafischer Launcher (Rust, egui)
assets/icon/         Projektsymbol (tools/make_icon.py)
docs/                Anleitung, Einstellungen, Mods, Roadmap
mods/                Ihre Mods und HD-Pakete (lokal erstellt, vom Repository ausgeschlossen)
```

## Rechtliches

*Bud Tucker in Double Trouble* © 1996 Merit Studios. Dieses Projekt steht in keiner Verbindung zu
den Rechteinhabern. Es enthält und verbreitet weder Spieldateien noch aus seinen ausführbaren
Dateien abgeleiteten Code: Der C-Code wird lokal aus der eigenen Kopie des Spielers in `build/`
erzeugt (vom Repository ausgeschlossen).

## Lizenz

**Open-Source**-Projekt unter der [MIT-Lizenz](LICENSE): Sie dürfen den Code übernehmen, ändern,
weitergeben oder darauf aufbauen, frei, **solange Sie den Autor nennen** (LinkAtPlug), indem Sie den
Urheberrechtshinweis der Datei `LICENSE` beibehalten.

Die Lizenz gilt für den Code und die Dokumentation des Projekts, nicht für das Spiel (© 1996 Merit
Studios), von dem keine Datei mitgeliefert wird. SDL2 (zlib-Lizenz) und die Schrift Bangers (SIL Open
Font License) behalten ihre eigenen Lizenzen.

☕ Gefällt Ihnen das Projekt? [Spendieren Sie mir einen Kaffee](https://buymeacoffee.com/linkatplug).
