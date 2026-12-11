<p align="center"><img src="docs/images/logo-en.png" alt="DoubleTroubleRecomp"></p>

🇺🇸 [English](README.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 **Deutsch** · 🇪🇸 [Español](README.es.md) · 🇵🇱 [Polski](README.pl.md)

**Statische Rekompilierung von *Bud Tucker in Double Trouble* (Merit Studios, DOS, 1996) in nativen C-Code.**

Kein DOSBox mehr: Der ursprüngliche x86-Code wird in C übersetzt, für Ihren Rechner kompiliert und an SDL2
angebunden. Ziel ist es, das Spiel wiederzubeleben: scharf und flüssig auf großen Bildschirmen, von 1080p bis
4K, offen für Mods, ohne die Originaldateien jemals zu verändern oder weiterzugeben. **Windows, Linux, Steam
Deck und ARM-Linux 64 Bit** (Raspberry Pi, ClockworkPi).

<p align="center"><a href="https://www.youtube.com/watch?v=W6_eQepEjxk"><img src="https://img.youtube.com/vi/W6_eQepEjxk/maxresdefault.jpg" alt="Video ansehen (auf Englisch)" width="640"></a><br>▶️ <b><a href="https://www.youtube.com/watch?v=W6_eQepEjxk">Video ansehen (auf Englisch)</a></b></p>

> ⚠️ In Arbeit. **Sie müssen das Originalspiel besitzen**: Dieses Repository enthält keine Spieldateien und
> keinen aus seinen Programmen erzeugten Code.

> 💿 **Sie brauchen Ihre eigene Kopie des Spiels.** Erkannte Versionen: **Englisch (US)**, Französisch, Deutsch, Spanisch und Polnisch. Das Spiel wird nicht mehr verkauft; man findet es auf Abandonware-Seiten. **Mit unserem Launcher funktioniert ein Archiv (`.zip`, `.rar`, `.7z`) nicht direkt: Entpacken Sie es zuerst** (Rechtsklick → *Alle extrahieren* oder 7-Zip). RecompLauncher nimmt das `.iso`-Abbild oder das `.zip` der CD direkt an.

> 🎮 **Kompatibel mit [RecompLauncher](https://recomplauncher.com)**: mit einem Klick installieren und spielen, aus dem `.iso` oder `.zip` Ihrer CD. **[Anleitung: mit RecompLauncher spielen (Englisch)](https://github.com/Linkatplug/DoubleTroubleRecomp/wiki/RecompLauncher-EN)**

[![Get it on RecompLauncher](https://recomplauncher.com/assets/press/launcher/badge-dark.svg)](https://recomplauncher.com/game/doubletroublerecomp)

## Herunterladen

Alles finden Sie auf der Seite der [veröffentlichten Versionen](https://github.com/Linkatplug/DoubleTroubleRecomp/releases).
**Nichts zu installieren**: Compiler (zig), Übersetzer und SDL2 sind dabei, der Launcher auch.

| Rechner | Release **v0.3.1** |
|---|---|
| **Windows 64 Bit** | `DoubleTroubleRecomp-v0.3.1.zip`: entpacken, dann `DoubleTroubleLauncher.exe` öffnen |
| **Linux-PC, Steam Deck** | `DoubleTroubleRecomp-v0.3.1-x86_64.AppImage` (oder `…-Linux-x64.tar.xz`, als Ordner): Es öffnet den Launcher |
| **ARM-Linux 64 Bit** (Raspberry Pi, ClockworkPi) | `DoubleTroubleRecomp-v0.3.1-aarch64.AppImage` (oder `…-Linux-arm64.tar.xz`) |

Das Spiel wird **auf Ihrem Rechner aus Ihrer Kopie übersetzt und kompiliert**, in etwa einer Minute, nur beim
ersten Mal. „Vorabversionen“ (`…-test…`) dienen zum Ausprobieren von Neuerungen. Die alte `v0.1.0` verlangte
Python, capstone und die Build Tools: Das ist vorbei.

### 🎮 Mit [RecompLauncher](https://recomplauncher.com)

Das Spiel lässt sich auch über RecompLauncher installieren, der Spiel-Recomps sammelt: Installation und Updates mit einem Klick, Spielstände nach jeder Sitzung gesichert, Big-Picture-Modus für Controller. Geben Sie ihm Ihre Kopie (`.iso`-Abbild, `.zip` der CD oder Ordner): Er richtet das Spiel einmal ein und kompiliert es, danach startet **Spielen** es direkt im Vollbild. Die Einstellungen stehen auf der Seite des Spiels. Um die Bilder zu exportieren oder ein HD-Paket zu erstellen, öffnen Sie `DoubleTroubleLauncher` im Ordner des Spiels. **[Anleitung (Englisch)](docs/AVEC_RECOMPLAUNCHER.en.md)**

> ⚠️ **Derzeit: HD-Hintergründe ja, HD-Sprites nein.** Die HD-Hintergründe sehen gut aus, aber HD-Figuren und
> -Objekte (Sprites) sind noch fehlerhaft: abgeschnittene Bilder, manche Figuren erscheinen nicht. Spielen Sie
> am besten mit einem HD-Paket **ohne „Figuren und Objekte“** (im Launcher oder im Spiel mit F12).

### 📖 [Vollständige Anleitung: installieren und spielen](docs/GUIDE.de.md)

Alles Schritt für Schritt: welche Datei, der Launcher unter Windows, das AppImage unter Linux, das Steam Deck
und der Controller, Filter, HD-Paket, Mods, Spielstände, Fehlerbehebung. Auch im
[Wiki](https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki).

### 🎨 [HD-Texturen: exportieren, hochskalieren, nachbearbeiten (auf Englisch)](docs/TEXTURES.en.md)

HD-Hintergrundpaket mit einem Klick mit [Upscayl](https://upscayl.org) (kostenlos, **separat zu installieren**)
oder mit dem Werkzeug Ihrer Wahl, unter Windows, Linux, auf dem Steam Deck und dem Raspberry Pi.

---

## Stand

| Teil | Stand |
|---|---|
| Übersetzung x86 → C (`TUCKER.EXE`: 960 Funktionen, `INTRO.EXE`: 540) | ✅ |
| Laufzeit: CPU, x87-FPU, DOS/4GW, VGA, PIT-Zeitgeber | ✅ |
| Intro (Merit-Logo, Titel, Labor) | ✅ |
| Spiel: Orte, Oberfläche, Verben, Bewegung | ✅ spielbar |
| Ton: SDL2-Mixer, emulierter AIL-Treiber (Geräusche, Musik, Stimmen) | ✅ |
| Zwischensequenzen | 🚧 |
| Einstellungsmenü im Spiel (F12), `settings.ini` mit dem Launcher geteilt | ✅ |
| Darstellung OpenGL 3.3 oder OpenGL ES 3.0 (Raspberry Pi); Filter Scharf, Geglättet, xBR, CRT; 4:3 | ✅ |
| Mods und HD-Hintergrundpaket (Upscayl oder beliebiges Werkzeug) | ✅ |
| HD-Sprites: Figuren, Objekte, Cursor | ✅ experimentell |
| Spielversionen: Englisch (US), Französisch, Deutsch, Spanisch, Polnisch | ✅ |
| Untertitel (F2) in den Versionen EN, DE, ES, PL | ✅ |
| Kompilieren ohne Installation: Übersetzer in Rust, zig mitgeliefert | ✅ |
| Launcher Windows und Linux: Kompilieren, Spielstände je Version, Mods, HD-Paket, Aktualisierungen | ✅ |
| Linux-PC und ARM-Linux 64 Bit (AppImage, mit Launcher) | ✅ |
| Steam Deck: Vollbild, Controller (Verbrad, Hilfekarte) | ✅ auf einem echten Deck getestet |
| Meldungen außerhalb des Launchers in 5 Sprachen (`--langue`) | ✅ |
| Fehlerberichte (F12 oder Absturz), Meldung auf GitHub | ✅ |

Die vollständige Roadmap: [docs/ROADMAP.en.md](docs/ROADMAP.en.md).

### 🔍 [Technische Dokumentation: was wir über das Spiel wissen (auf Englisch)](docs/TECHNIQUE.en.md)

## Funktionsweise

```
TUCKER.EXE / INTRO.EXE  (LE, DOS/4GW, die des Spielers)
        │
        ▼  dtr-recomp  (Übersetzer in Rust, Capstone; oder tools/recomp.py in Python)
build/gen_*/*.c  ─────────►  eine C-Funktion pro x86-Funktion
        │
        ▼  zig cc (mitgeliefert); oder MSVC, gcc
runtime/  ── cpu, fpu, loader, dos, machine, audio, ail
          ── overrides.c   von Hand neu geschriebene Spielfunktionen (Mod-Anschluss)
          ── host_sdl.c    Fenster, Tastatur, Maus, Controller, Ton
        │
        ▼
build/tucker.exe  (build/tucker unter Linux)
```

## Launcher (Windows und Linux)

Der grafische Launcher erledigt alles für Sie: Spiel wählen (Ordner, Laufwerk oder `.iso`-Abbild, automatisch
eingehängt), Voraussetzungen prüfen, erzeugen und kompilieren, dann das Spiel starten. Er stellt auch Anzeige
und Ton ein (mit Filtervorschau), verwaltet Spielstände und Mods und erstellt das HD-Paket. In 5 Sprachen.

<p align="center"><img src="docs/images/launcher-de-3-accueil.jpg" alt="Der Launcher" width="800"></p>

Er ist im Release fertig dabei: unter Windows `DoubleTroubleLauncher.exe` doppelklicken; unter Linux und auf
dem Steam Deck das AppImage öffnen, das ihn öffnet. Er kompiliert mit dem mitgelieferten zig; MSVC bleibt für
Entwickler als Option. Seine Version steht in seiner Titelleiste. Ohne Launcher fragen `DoubleTroubleRecomp.bat`
(Windows) und das AppImage mit `--sans-launcher` (Linux) nach dem Spielordner, kompilieren und starten das
Spiel; ihre Meldungen folgen der Systemsprache (`--langue de` erzwingt sie).

## Aus dem Quellcode kompilieren

Für Entwickler. Details in der [Anleitung, Abschnitt 14](docs/GUIDE.de.md#14-aus-dem-quellcode-kompilieren).

| System | Befehl | Braucht |
|---|---|---|
| Windows | `build_zig.bat SPIELORDNER` | zig 0.14.1 in `third_party\zig`, SDL2 2.32.10 in `third_party\SDL2-2.32.10`, den Übersetzer (`cargo build --release` in `recomp\`) |
| Windows | `build.bat SPIELORDNER` | Build Tools 2022 (MSVC), Python 3.12 mit `capstone`, SDL2 |
| Linux | `sh build_zig.sh SPIELORDNER` | zig, SDL2-Header, den Übersetzer; oder `make gen CD=ORDNER` mit gcc, `libsdl2-dev`, Python und `capstone` |

`… nogen [VER]` kompiliert ohne neue Übersetzung. Ergebnis: `build\tucker.exe` (oder `build_<ver>\` für die
anderen Spielversionen). Optionen des Spiels: [docs/SETTINGS.en.md](docs/SETTINGS.en.md). Mods und HD-Paket:
[docs/TEXTURES.en.md](docs/TEXTURES.en.md) und [docs/MODS.en.md](docs/MODS.en.md).

**F11** oder **Alt+Eingabe**: Vollbild. **F10**: HD-Paket an / aus. **Leertaste** (gehalten): anklickbare
Bereiche. **F2**: Untertitel. **F12**: Einstellungsmenü. Controller werden unterstützt (siehe Anleitung).

## Rechtliches

*Bud Tucker in Double Trouble* © 1996 Merit Studios. Dieses Projekt ist mit keinem Rechteinhaber verbunden. Es
enthält und verbreitet keine Spieldateien und keinen aus seinen Programmen abgeleiteten Code: Das C wird lokal
aus der Kopie des Spielers in `build/` erzeugt (nicht im Repository).

## Lizenz

**Open-Source**-Projekt unter der [MIT-Lizenz](LICENSE): Sie dürfen den Code frei übernehmen, ändern, weitergeben
oder darauf aufbauen, **solange Sie den Autor nennen** (LinkAtPlug) und den Urheberrechtshinweis der Datei
`LICENSE` behalten.

Die Lizenz gilt für Code und Dokumentation des Projekts, nicht für das Spiel (© 1996 Merit Studios), von dem
keine Datei geliefert wird. Die in den Releases mitgelieferten Werkzeuge behalten ihre eigene Lizenz: SDL2 (zlib),
zig (MIT), Capstone, im Übersetzer enthalten (BSD), und die Schrift Bangers (SIL Open Font License).

☕ Gefällt Ihnen das Projekt? [Spendieren Sie mir einen Kaffee](https://buymeacoffee.com/linkatplug).
