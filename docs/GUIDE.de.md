<p align="center"><img src="images/title-guide.png" alt="Vollständige Anleitung: installieren, kompilieren, in 4K spielen"></p>

# Vollständige Anleitung: installieren und spielen

🇫🇷 [Français](GUIDE.md) · 🇺🇸 [English](GUIDE.en.md) · 🇩🇪 **Deutsch** · 🇪🇸 [Español](GUIDE.es.md) · 🇵🇱 [Polski](GUIDE.pl.md)

Diese Anleitung führt vom Download bis zum Spiel im Vollbild, mit Filtern, HD-Paket und Mods, unter Windows,
unter Linux, auf dem Steam Deck und auf einem Raspberry Pi. **Es gibt nichts zu installieren**: Compiler,
Übersetzer und SDL2 werden mit dem Spiel geliefert. Rechnen Sie mit wenigen Minuten.

> ℹ️ Die technischen Dokumente (Einstellungen, Mods, HD-Texturen, Roadmap) gibt es nur auf Französisch und
> Englisch: Die Links unten führen zur englischen Version.

## ⚡ Kurzfassung

| Schritt | Windows | Linux, Steam Deck, Raspberry Pi |
|:---:|---|---|
| **1** | `DoubleTroubleRecomp-<Version>.zip` herunterladen und entpacken | Das AppImage (`x86_64` oder `aarch64`) herunterladen und ausführbar machen |
| **2** | `DoubleTroubleLauncher.exe` öffnen, den Spielordner wählen | Das AppImage öffnen: Der Launcher öffnet sich, den Spielordner wählen |
| **3** | **Erzeugen und kompilieren** (beim ersten Mal etwa 1 Min.), dann **SPIELEN** | **Erzeugen und kompilieren** (beim ersten Mal etwa 1 Min.), dann **SPIELEN** |

Details: [Abschnitt 3](#3-das-projekt-holen) für die Wahl der Datei, [Abschnitt 4](#4-windows-der-launcher) für Windows, [Abschnitt 6](#6-linux-pc) für Linux.

- [1. Was Sie brauchen](#1-was-sie-brauchen)
- [2. Das Originalspiel vorbereiten](#2-das-originalspiel-vorbereiten)
- [3. Das Projekt holen](#3-das-projekt-holen)
- [4. Windows: der Launcher](#4-windows-der-launcher)
- [5. Windows ohne Launcher](#5-windows-ohne-launcher)
- [6. Linux (PC)](#6-linux-pc)
- [7. Steam Deck](#7-steam-deck)
- [8. ARM-Linux: Raspberry Pi, ClockworkPi](#8-arm-linux-raspberry-pi-clockworkpi)
- [9. Im Spiel: Tastatur und Controller](#9-im-spiel-tastatur-und-controller)
- [10. Ein schönes Bild auf großem Bildschirm](#10-ein-schönes-bild-auf-großem-bildschirm)
- [11. HD-Hintergrundpaket](#11-hd-hintergrundpaket)
- [12. Mods](#12-mods)
- [13. Spielstände](#13-spielstände)
- [14. Aus dem Quellcode kompilieren](#14-aus-dem-quellcode-kompilieren)
- [15. Funktionsweise](#15-funktionsweise)
- [16. Fehlerbehebung](#16-fehlerbehebung)
- [17. Aktualisieren, deinstallieren](#17-aktualisieren-deinstallieren)

---

## 1. Was Sie brauchen

| | |
|---|---|
| **Das Originalspiel** | *Bud Tucker in Double Trouble* (Merit Studios, 1996): die CD, ihr `.iso`-Abbild oder eine Kopie ihrer Dateien, am besten die **französische Version** (siehe [§ 2](#2-das-originalspiel-vorbereiten)). Das Projekt liefert **keine** Spieldateien. |
| **System** | **64 Bit**: Windows 10 oder 11; Linux-PC (`x86_64`), Steam Deck inklusive; ARM-Linux (`aarch64`), zum Beispiel Raspberry Pi OS 64 Bit. Keine 32-Bit-Systeme. |
| **Grafikkarte** | OpenGL 3.3 (jede Grafikkarte oder jeder Grafikchip der letzten zehn Jahre) oder OpenGL ES 3.0 (Raspberry Pi und andere ARM-Chips). |
| **Linux** | SDL2 (2.0.14 oder neuer) und OpenGL, auf fast jedem Desktop schon vorhanden. Fehlen sie, bieten AppImage und Launcher die Installation an. |
| **Speicherplatz** | Etwa 300 MB für das entpackte Projekt (mit Compiler), 100 MB mehr nach dem ersten Kompilieren und etwa 350 MB pro HD-Paket. |

Das Spiel wird nicht emuliert: Sein Code wird nach C übersetzt und dann auf Ihrem Rechner kompiliert. Darum
liefert das Projekt einen Compiler (zig) mit. Die Übersetzung erfolgt **aus Ihrer Kopie**: Nichts vom Spiel
geht über das Internet.

## 2. Das Originalspiel vorbereiten

> 💿 **Derzeit unterstützte Version: die französische CD als ISO-Abbild**, die auf [dieser Abandonware-France-Seite](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (Abschnitt „Version ISO“, dort ist alles erklärt). So prüfen Sie es: `TUCKER\TUCKER.EXE` ist **284 677 Bytes** groß. Die englische, deutsche, spanische und polnische Version werden erkannt und kompiliert, sind aber noch im Test (die spanische hat keine Sprachausgabe: Ihre Sätze bleiben lange genug zum Lesen stehen) ([Details](TECHNIQUE.en.md#7-game-versions)). Die englische (US), deutsche, spanische und polnische Version gibt es auf [dieser MyAbandonware-Seite](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Ein Archiv (`.zip`, `.rar`, `.7z`) funktioniert nicht direkt: Entpacken Sie es zuerst** (Rechtsklick → *Alle extrahieren* oder 7-Zip).

Das Projekt braucht den **Ordner `TUCKER`**, der **`TUCKER.EXE`** und **`INTRO.EXE`** enthält, mit den übrigen
Dateien der CD (Bilder, Töne, Videos). Sie können auch den Ordner angeben, der ihn enthält.

1. **Eine Kopie auf der Festplatte (empfohlen und überall am einfachsten)**: Entpacken Sie das `.iso`-Abbild
   (Rechtsklick → *Entpacken*, 7-Zip, Ark unter Linux) oder kopieren Sie den Ordner `TUCKER` der CD, zum
   Beispiel nach `C:\Spiele\TUCKER`. Sie brauchen dann weder CD noch Abbild zum Spielen.
2. **Die CD im Laufwerk** (Windows): Wählen Sie das Laufwerk, zum Beispiel `D:\`. Der Launcher findet den
   Unterordner `TUCKER` selbst. Die CD muss während des Spiels im Laufwerk bleiben.
3. **Ein `.iso`-Abbild**:
   - mit dem Launcher wählen Sie es direkt: Er hängt es bei jedem Start selbst ein (unter Linux über
     `udisksctl`);
   - ohne Launcher hängen Sie es unter Linux ein (Doppelklick im Dateimanager) und wählen dann seinen Ordner
     `TUCKER`. Das Spiel liest seine Dateien bei jeder Partie: Das Abbild muss **vor jedem Start wieder
     eingehängt** werden. Entpacken ist besser (Punkt 1).
4. **Englische, deutsche, spanische Version**: Sie stammen aus einem Installationsprogramm. Entpacken Sie das
   Archiv und wählen Sie dann den installierten Ordner `TUCKER`.

*Erweitert (Launcher)*: Haben Sie auch den Ordner `C:\TUCKER` der ursprünglichen DOS-Installation, können
Sie ihn angeben („Erweitert: Installationsordner“). Das ist freiwillig.

## 3. Das Projekt holen

Alles finden Sie auf der Seite der [veröffentlichten Versionen](https://github.com/Linkatplug/DoubleTroubleRecomp/releases).
Nehmen Sie die Datei für Ihren Rechner:

| Rechner | Datei |
|---|---|
| Windows 64 Bit | **`DoubleTroubleRecomp-<Version>.zip`** |
| Linux-PC 64 Bit, Steam Deck | **`DoubleTroubleRecomp-<Version>-x86_64.AppImage`** (oder `…-Linux-x64.tar.xz`, als Ordner) |
| ARM-Linux 64 Bit: Raspberry Pi, ClockworkPi | **`DoubleTroubleRecomp-<Version>-aarch64.AppImage`** (oder `…-Linux-arm64.tar.xz`, als Ordner) |

Unter Linux sagt `uname -m`, welche: `x86_64` oder `aarch64`.

Diese Anleitung beschreibt die **Version `v0.2.0`** und neuere. „Vorabversionen“ (`…-test…`) dienen zum
Ausprobieren von Neuerungen vor ihrer Veröffentlichung: Ihre Seite sagt, was schon getestet ist und was nicht.

> 📜 **Alte Version `v0.1.0`**: Sie lief nur unter Windows und verlangte die Installation der **Visual Studio
> Build Tools 2022**, von **Python 3.12** und dem Modul `capstone`. Seit `v0.2.0` nichts mehr davon: Nehmen
> Sie die neueste Version.

**Windows**: Entpacken Sie das Zip **außerhalb von OneDrive** (zum Beispiel nach `C:\Spiele`): In einem
synchronisierten Ordner ist das Kompilieren langsam. Behalten Sie das ganze Archiv: Compiler
(`third_party\zig`), Übersetzer (`bin\`) und SDL2 gehören dazu.

**Linux**: Das AppImage ist eine einzige Datei, legen Sie sie ab, wo Sie möchten (zum Beispiel `~/Spiele`).
Das Archiv `.tar.xz` enthält dasselbe als Ordner.

**Entwickler**: Der Quellcode kommt per Git, siehe [Abschnitt 14](#14-aus-dem-quellcode-kompilieren). Ein mit `git clone` geholtes
Projekt kann sich auch aus dem Launcher aktualisieren ([Abschnitt 17](#17-aktualisieren-deinstallieren)).

## 4. Windows: der Launcher

Doppelklicken Sie auf **`DoubleTroubleLauncher.exe`** im Hauptverzeichnis des entpackten Ordners. Windows
zeigt vielleicht „Der Computer wurde durch Windows geschützt“: Die Datei ist nicht signiert. Klicken Sie auf
**Weitere Informationen**, dann **Trotzdem ausführen**.

Derselbe Launcher existiert **unter Linux**: Das AppImage öffnet ihn ([Abschnitt 6](#6-linux-pc)). Alles Folgende
gilt für beide Systeme; Unterschiede werden unterwegs genannt.

Die **Version des Launchers** steht in seiner Titelleiste (`launcher v0.2.0`), die des kompilierten Spiels
neben „Spiel kompiliert“. Das Spiel zeigt seine eigene im Titel seines Fensters.

Der Launcher spricht 5 Sprachen: Französisch, Englisch, Deutsch, Spanisch und Polnisch. Die Sprache wählen Sie
oben rechts im Menü **Language** (mit Flagge). Die Musik des Launchers folgt der Sprache: Jede Sprache hat ihre
Version des Titelsongs (vorerst nur unter Windows).

### Ersteinrichtung

Beim ersten Start öffnet sich die Einrichtung in drei Schritten. Links die Schritte, rechts das Spiel, das sich
noch nicht starten lässt:

<p align="center"><img src="images/launcher-de-1-premier-lancement.jpg" alt="Erster Start: Das Spiel ist noch nicht gefunden" width="900"></p>

1. **Originalspiel**: **Ordner…** (Kopie oder CD-Laufwerk) oder **ISO-Abbild…**. Der grüne Punkt „Spiel
   gefunden“ bestätigt, dass `TUCKER.EXE` und `INTRO.EXE` da sind.
2. **Voraussetzungen**: **zig**, der **Übersetzer** und **SDL2** werden geprüft (unter Linux auch **OpenGL**).
   Sie sind im Zip und im AppImage enthalten: Die Punkte sind sofort grün. Unter Windows heißt ein roter Punkt,
   dass das Archiv nicht vollständig entpackt wurde: Entpacken Sie es noch einmal ganz. Fehlen unter Linux
   SDL2 oder OpenGL im System, zeigt der Launcher den Installationsbefehl, und die Schaltfläche
   **Installieren…** führt ihn nach Ihrem Passwort aus.
   - *Optional: mit MSVC kompilieren (build.bat)* (Windows): für Entwickler, die Build Tools, Python und
     capstone installiert haben. Gleiches Ergebnis; lassen Sie das Kästchen leer.
3. **Kompilierung**:
   - **Spielversion**: die Sprache Ihrer CD, selbst erkannt an `TUCKER.EXE` und `INTRO.EXE` (Französisch,
     Englisch, Deutsch, Spanisch oder Polnisch). Jede Version wird in ihrem eigenen Ordner kompiliert:
     `build\` für die französische, `build_en\`, `build_de\`… für die anderen, und **SPIELEN** startet die des
     gewählten Spiels. Eine unbekannte `TUCKER.EXE` wird rot gemeldet.
   - **Erzeugen und kompilieren**: Der Launcher übersetzt `TUCKER.EXE` und `INTRO.EXE` nach C (etwa 1 500
     Funktionen) und kompiliert dann. **Beim ersten Mal etwa eine Minute** (der Compiler bereitet einmalig
     seine C-Bibliothek vor), danach 10 bis 20 Sekunden, zum Beispiel für eine andere Spielversion. Das
     **Protokoll** zeigt den Fortschritt. Am Ende: „Spiel kompiliert“.

**Nur neu kompilieren** dient nach einer Projektaktualisierung, die nur die Laufzeit betrifft: Es erzeugt das
C nicht neu.

Alles ist grün, wenn die drei Schritte erledigt sind:

<p align="center"><img src="images/launcher-de-2-configuration.jpg" alt="Einrichtung fertig: Spiel gefunden, Voraussetzungen vorhanden, Spiel kompiliert" width="900"></p>

> Die Bildschirmfotos stammen von einem früheren Launcher: Seine Karte **Voraussetzungen** zeigt Python,
> capstone und MSVC, heute ersetzt durch zig, den Übersetzer und SDL2.

Klicken Sie dann auf **Einrichtung einklappen** (unten rechts): Die Hauptseite erscheint. **Einrichten**
öffnet sie jederzeit wieder.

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
der einen Seite ändern, erscheint auf der anderen (Datei `%APPDATA%\DoubleTroubleRecomp\settings.ini`, unter
Linux `~/.config/DoubleTroubleRecomp/settings.ini`).

Weitere Karten der Hauptseite:

- **Vorschau**: eine Vorschau eines Hintergrunds mit dem gewählten Filter, berechnet wie im Spiel.
  Bei aktivem HD-Paket zeigt die Vorschau den HD-Hintergrund (Plakette „HD“). Die Hintergründe
  wechseln alle 7 Sekunden.
  - **Zoom ×4**: mit Häkchen ein Ausschnitt in der Größe eines 1280 Pixel breiten Fensters; ohne
    Häkchen das ganze Bild.
  - **Vergleichen**: links das Original (rohe Pixel), rechts das Spielbild (Filter oder HD). Ziehen
    Sie die gelbe Trennlinie oder klicken Sie ins Bild, um sie zu setzen.

<p align="center"><img src="images/launcher-de-carte-apercu.jpg" alt="Filtervorschau" width="900"></p>

- **Spielstände**: siehe [Abschnitt 13](#13-spielstände).
- **Mods & HD-Hintergründe**: siehe [Abschnitte 11](#11-hd-hintergrundpaket) und [12](#12-mods).

Der Launcher speichert seine eigenen Einstellungen (Sprache, Spielordner, Optionen, Fenstergröße) in
`%APPDATA%\DoubleTroubleRecomp\launcher.ini` (unter Linux `~/.config/DoubleTroubleRecomp/launcher.ini`).

## 5. Windows ohne Launcher

Das Zip enthält auch **`DoubleTroubleRecomp.bat`**, einen Starter ohne Fenster:

1. Doppelklicken Sie darauf;
2. beim ersten Mal fragt er nach dem Ordner `TUCKER` (Auswahlfenster), kompiliert (etwa 1 Min.) und startet
   dann das Spiel;
3. die nächsten Male startet er das Spiel direkt, mit demselben Ordner.

Er kompiliert neu, wenn sich die Projektversion ändert. Sie können ihm auch den Ordner geben:
`DoubleTroubleRecomp.bat C:\Spiele\TUCKER`, und `--recompiler` erzwingt ein neues Kompilieren. Seine Meldungen
folgen der Windows-Sprache (Französisch, Englisch, Deutsch, Spanisch, Polnisch; sonst Englisch);
`--langue de` (oder `fr`, `en`, `es`, `pl`) erzwingt sie und merkt sie sich, `--langue auto` kehrt zur
Windows-Sprache zurück. Die Spielstände sind dieselben wie mit dem Launcher (`saves\` oder `saves_en\`… für die
anderen Versionen). Das Kompilierprotokoll steht in `build\compilation_<Version>.log`.

Einstellungen nehmen Sie dann im Spiel vor, mit **F12** ([Abschnitt 9](#9-im-spiel-tastatur-und-controller)).

## 6. Linux (PC)

**Mit dem AppImage** (`…-x86_64.AppImage`):

1. Machen Sie es ausführbar: Rechtsklick → *Eigenschaften* → *Berechtigungen* → „Ausführbar“, oder im Terminal
   `chmod +x DoubleTroubleRecomp-*.AppImage`.
2. Öffnen Sie es (Doppelklick). **Der Launcher öffnet sich**: derselbe wie unter Windows
   ([Abschnitt 4](#4-windows-der-launcher)). Wählen Sie den Ordner `TUCKER` (**Ordner…**, oder tippen Sie den Pfad ins Feld),
   dann **Erzeugen und kompilieren** (beim ersten Mal etwa 1 Min.) und **SPIELEN**.

**Ohne Launcher** (Direktmodus): `--sans-launcher` (siehe Tabelle unten). Das AppImage fragt dann in einem
Fenster nach dem Ordner `TUCKER`, kompiliert (Fortschrittsbalken) und startet das Spiel; die nächsten Male
startet es direkt. Das tut es auch, wenn sich der Launcher nicht öffnen lässt, oder in einem Terminal ohne
Bildschirm. Spielstände, kompiliertes Spiel und Mods sind mit und ohne Launcher **dieselben**.

Was das AppImage zuerst tut:
- Es prüft, dass das System 64 Bit hat und die Datei zum Rechner passt (`x86_64` oder `aarch64`), sonst sagt
  es, welche Sie nehmen müssen;
- fehlen **SDL2 oder OpenGL**, bietet es die Installation an, zeigt den Befehl (`apt`, `dnf`, `zypper` oder
  `pacman` je nach Distribution) und fragt nach Ihrer Zustimmung, dann nach dem Administratorpasswort. Ohne
  Ihre Zustimmung wird nichts installiert.

Optionen, aus einem Terminal:

| Befehl | Wirkung |
|---|---|
| `./DoubleTroubleRecomp-…-x86_64.AppImage --sans-launcher` | Direktmodus: fragt nach dem Ordner, kompiliert, startet das Spiel |
| `… --cd /pfad/TUCKER` | Direktmodus mit angegebenem Spielordner (nützlich ohne zenity oder kdialog) |
| `… --recompiler` | Direktmodus, mit erzwungenem neuen Kompilieren |
| `… --langue de` | Sprache der Meldungen des AppImage (`fr`, `en`, `de`, `es`, `pl` oder `auto`: die des Systems), gemerkt |
| andere Optionen | gehen an das Spiel (`--plein`, `--filtre xbr`, `-v`… siehe [SETTINGS.en.md](SETTINGS.en.md)) |

Wo die Dateien liegen:

| Was | Wo |
|---|---|
| kompiliertes Spiel, Spielstände (`saves/`, `saves_en/`…), Mods und HD-Pakete (`mods/`), gemerkter Spielordner (`cd.txt`), Protokolle (`compilation.log`, `jeu.log`, `launcher.log`) | `~/.local/share/DoubleTroubleRecomp` |
| Einstellungen (`settings.ini`, `launcher.ini`), Spielstände des F12-Menüs, Fehlerberichte | `~/.config/DoubleTroubleRecomp` |

**Mit dem Archiv** (`…-Linux-x64.tar.xz`, als Ordner, ohne AppImage): `tar -xJf
DoubleTroubleRecomp-…-Linux-x64.tar.xz`, dann `./DoubleTroubleRecomp/DoubleTroubleRecomp.sh`. Es tut dasselbe
wie das AppImage (Launcher, gleiche Optionen, gleiche Ordner).

## 7. Steam Deck

1. Wechseln Sie in den **Desktop-Modus** (Steam-Taste → *Ein/Aus* → *Zum Desktop wechseln*).
2. Kopieren Sie das AppImage **`x86_64`** und den Ordner `TUCKER` des Spiels auf das Deck (USB-Stick, SD-Karte,
   Netzwerk).
3. Rechtsklick auf das AppImage → *Eigenschaften* → *Berechtigungen* → **„Ausführbar“** ankreuzen.
4. Doppelklicken Sie auf das AppImage: Der Launcher öffnet sich. Wählen Sie den Ordner `TUCKER`, dann
   **Erzeugen und kompilieren** (etwa 1 Min.) und **SPIELEN**. Den Launcher bedienen Sie mit dem Trackpad oder
   dem Touchscreen.
5. Für den **Spielmodus**: Rechtsklick auf das AppImage → **„Zu Steam hinzufügen“**. Das Spiel erscheint in der
   Bibliothek, Sammlung „Nicht-Steam“. Öffnen Sie es zuerst einmal im Desktop-Modus: Dort wählt man den Ordner
   und dort wird das Spiel kompiliert.
6. Im Spielmodus lässt sich der Launcher nicht mit dem Controller bedienen: Um **direkt ins Spiel** zu gehen,
   öffnen Sie die Eigenschaften der Verknüpfung in Steam und tragen `--sans-launcher` unter
   **Startoptionen** ein.

Auf dem Deck startet das Spiel **im Vollbild (1280 × 800) mit dem Filter „Geglättet“**, solange Sie diese
Einstellungen nicht ändern (F12). Es ist komplett mit dem Controller spielbar ([Abschnitt 9](#9-im-spiel-tastatur-und-controller)); das
rechte Trackpad bleibt eine Maus. Um **einen Spielstand zu benennen**, öffnet **Steam + X** die Tastatur von
Steam: Das Spiel hat keine Bildschirmtastatur.

> 🧪 Das Steam Deck wird unterstützt, ist aber **noch nicht auf einem echten Deck getestet**: Einstellungen und
> Controller wurden auf einem PC geprüft. Rückmeldungen sind willkommen ([Abschnitt 16](#16-fehlerbehebung)).

## 8. ARM-Linux: Raspberry Pi, ClockworkPi

Wie auf einem Linux-PC ([Abschnitt 6](#6-linux-pc)), mit dem AppImage **`aarch64`** (oder dem Archiv
`…-Linux-arm64.tar.xz`).

- **64-Bit-System nötig**: `uname -m` muss `aarch64` anzeigen. Nehmen Sie auf dem Raspberry Pi das
  **64-Bit**-Raspberry-Pi-OS (Bullseye oder neuer). Auf einem 32-Bit-System sagt das AppImage das und empfiehlt
  die 64-Bit-Version.
- **Darstellung**: Das Spiel wechselt selbst zu OpenGL ES 3.0, wenn OpenGL 3.3 fehlt, wie beim Raspberry Pi.
  Nichts einzustellen.
- **Kompilieren**: beim ersten Mal etwa eine Minute (51 s auf einem Raspberry Pi Compute Module 5).
- **Filter**: „Scharf“, „Geglättet“ und „CRT“ laufen flüssig; **xBR** funktioniert, ist auf einem Pi aber etwas
  langsam.
- **Launcher**: Das AppImage öffnet ihn wie auf einem PC. Lässt er sich nicht öffnen, wechselt es in den
  Direktmodus (Ordner, Kompilieren, Spiel).
- **HD-Paket**: Upscayl gibt es nicht für ARM. Erstellen Sie das Paket auf einem PC und kopieren Sie es
  ([HD-Texturen, je nach Rechner](TEXTURES.en.md#2-depending-on-your-machine)).

> 🧪 Das Spiel wurde auf einem ClockworkPi getestet (Raspberry Pi Compute Module 5, Raspberry Pi OS Bookworm).
> Der ARM-Launcher, das HD-Paket und andere Modelle (Pi 4, Pi 5) sind noch nicht getestet.

## 9. Im Spiel: Tastatur und Controller

| Taste | Wirkung |
|---|---|
| **F12** | Einstellungsmenü in der Sprache der Spielversion, mit drei Registerkarten: **Ton** (Gesamtlautstärke, Musik, Stimmen, Geräusche), **Anzeige** (Vollbild, Fenstergröße, Filter, 4:3, unscharfe Ränder auf Breitbildschirmen, Synchronisation, Klickzonen, HD-Paket: Hintergründe, Figuren und Objekte, Aktionsleiste), **Spiel** (Dialoge per Klick überspringen, Laufgeschwindigkeit, Untertitel, automatisch speichern, **Spiel speichern**, gespeicherte Spiele). Unten: **Weiter**, **Fehler melden**, **Spiel beenden** |
| Im F12-Menü | **Tab** / **Umschalt+Tab** oder **Bild↑** / **Bild↓**: Registerkarte; **Pfeiltasten**: wählen und einstellen; **Eingabe** oder **Leertaste**: bestätigen; **Esc**: zurück zum Spiel |
| **Esc** | schließt das F12-Menü (sonst die Taste des Originalspiels) |
| **F11** oder **Alt+Eingabe** | Vollbild / Fenster |
| **F10** | HD-Paket ein/aus, mit Überblendung (zum Vergleich mit dem Originalbild); eine Blase bestätigt es |
| **F2** | Untertitel ein/aus, in der englischen, deutschen, spanischen und polnischen Version (die französische zeigt sie immer); eine Blase bestätigt es. Der Zustand beim Start wird in F12, Registerkarte Spiel, „Untertitel (F2)“ eingestellt: *Auto* zeigt sie, wenn das Spiel keine Sprachausgabe hat (spanische Version) |
| **Leertaste** (gedrückt halten) | zeigt die klickbaren Bereiche des Raums: Ausgänge in Cyan, Objekte in Grün, Figuren in Rosa, der Rest in Gelb (abschaltbar: Launcher oder F12); überspringt auch die laufende Zeile (**Esc**: die ganze Zwischensequenz) |
| Maus | wie im Originalspiel: Verben unten, Klick zum Handeln |

**Controller** (Xbox, PlayStation, Nintendo, Steam Deck, jederzeit anschließbar). Das Spiel ist komplett mit
dem Controller spielbar:

| Taste (Xbox / Deck) | Im Spiel | Im F12-Menü |
|---|---|---|
| Linker Stick | Cursor, je nach Neigung schneller oder langsamer | wählen, einstellen |
| Rechter Stick | langsamer Cursor zum Zielen | — |
| **A** | Linksklick (handeln) | bestätigen |
| **B** | Rechtsklick (nächstes Verb) | zurück |
| **Y** (gehalten) | **Verbrad**: mit dem Stick ein Verb anpeilen, Y loslassen zum Wählen (B bricht ab) | — |
| **X** oder **LT** (gehalten) | wie Leertaste: anklickbare Bereiche, Zeile übersprungen | X: Spielstand löschen |
| **LB** / **RB** | Cursor auf die Inventarfelder und seine Pfeile | vorheriger / nächster Reiter |
| **Start** (☰) | F12-Menü | Menü schließen |
| **Select** (⧉) | Esc; **gehalten: Hilfekarte der Tasten** | — |
| Steuerkreuz oben | Vollbild oder Fenster (F11) | wählen, einstellen |
| Steuerkreuz unten | Untertitel (F2, Versionen EN, DE, ES, PL) | wählen, einstellen |
| Steuerkreuz rechts | HD-Paket an oder aus (F10) | einstellen |

Die Hilfekarte erscheint auch 5 Sekunden lang, wenn der erste Controller angeschlossen wird. Die Tastennamen
folgen dem Controller: Kreuz, Kreis, Quadrat, Dreieck, L1, R1 bei PlayStation; A, B, X, Y, L, R, +, − bei
Nintendo. Die französische Version hat kein F2: Sie zeigt den Text der Sätze immer, mit der Sprachausgabe.

Das F12-Menü speichert seine Änderungen beim Schließen. Das Spiel speichert und lädt über sein eigenes Menü, wie 1996.

## 10. Ein schönes Bild auf großem Bildschirm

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

Auf dem Steam Deck ist der Standardfilter **Geglättet**; auf einem Raspberry Pi ist **xBR** etwas langsam.

## 11. HD-Hintergrundpaket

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

> 🐍 **Ein Paket zu erstellen braucht noch Python 3**, zusätzlich zu Upscayl: unter Windows
> [python.org](https://www.python.org/downloads/) („Add python.exe to PATH“ angekreuzt); unter Linux `python3`,
> fast immer schon vorhanden. Ohne Python sind **Paket erstellen** und **Original-Bilder exportieren**
> ausgegraut, mit einem erklärenden Satz. **Mit einem fertigen Paket zu spielen braucht kein Python.** Windows,
> Linux, Steam Deck, Raspberry Pi: wie es auf jedem Rechner geht, steht in
> [HD-Texturen, je nach Rechner](TEXTURES.en.md#2-depending-on-your-machine).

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

**Unter Linux** ist der Mod-Ordner `~/.local/share/DoubleTroubleRecomp/mods/`. Ein auf einem anderen Rechner
erstelltes Paket wird so, wie es ist, dorthin kopiert (der ganze Ordner, zum Beispiel `hd_upscayl`), wenn es von
derselben Spielversion stammt.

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

## 12. Mods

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

Unter Linux ist der Mod-Ordner `~/.local/share/DoubleTroubleRecomp/mods/`.

## 13. Spielstände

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
neuer ist als Ihr letzter Spielstand. Ein Kästchen auf der Karte (oder F12, Reiter Spiel) schaltet sie
ab. Der Platz `SAVEGM.98` wird von der Schaltfläche **Nachspielen** der Fehlerberichte genutzt.

**Spielstände aus dem F12-Menü**: Im Spiel legt F12, Reiter Spiel, **Spiel speichern**
jedes Mal einen neuen Spielstand an, ohne Begrenzung und ohne etwas zu überschreiben,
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

Unter Linux liegen die Spielstände in `~/.local/share/DoubleTroubleRecomp/saves/` (`saves_en/`… für die
anderen Versionen), die des F12-Menüs in `~/.config/DoubleTroubleRecomp/parties`.

## 14. Aus dem Quellcode kompilieren

Für Entwickler oder um das Projekt tagesaktuell zu verfolgen. Holen Sie den Code mit Git:

```powershell
git clone https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp.git
cd DoubleTroubleRecomp
```

(Spiegel: `https://github.com/Linkatplug/DoubleTroubleRecomp.git`.)

**Windows, mit zig (ohne MSVC oder Python)**:

| Was | Wo | Wie |
|---|---|---|
| zig 0.14.1 | `third_party\zig\zig.exe` | [ziglang.org/download](https://ziglang.org/download/), Archiv `zig-x86_64-windows-0.14.1.zip`, entpackt und in `zig` umbenannt |
| SDL2 2.32.10 | `third_party\SDL2-2.32.10\` | Archiv [`SDL2-devel-2.32.10-VC.zip`](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10), entpackt in `third_party\` |
| der Übersetzer `dtr-recomp` | `recomp\target\release\dtr-recomp.exe` | [Rust](https://rustup.rs/), dann `cargo build --release` in `recomp\` |

```powershell
.\build_zig.bat C:\Spiele\TUCKER     # übersetzt, dann kompiliert
.\build_zig.bat nogen [VER]          # kompiliert ohne neue Übersetzung (VER: fr standardmäßig, en, de, es, pl)
```

**Windows, mit MSVC**: Visual Studio Build Tools 2022 („Desktopentwicklung mit C++“), Python 3.12 (PATH
angekreuzt) mit `python -m pip install capstone` und SDL2 wie oben. Gleiche Argumente:
`.\build.bat C:\Spiele\TUCKER`, `.\build.bat nogen [VER]`. Beide Wege ergeben pixelgenau dieselben Bilder.

**Linux**:

```sh
sh build_zig.sh /pfad/TUCKER     # zig (third_party/zig-linux oder PATH), SDL2-Header, dtr-recomp
make gen CD=/pfad/TUCKER         # oder gcc, make, libsdl2-dev, Python und capstone
```

**Ergebnis**: `build\tucker.exe` (`build/tucker` unter Linux) für die französische Version, `build_en\`,
`build_de\`… für die anderen, und `tucker_headless`, ohne Anzeige, für Tests. Zum Spielen:

```powershell
.\build\tucker.exe --cd C:\Spiele\TUCKER --son
```

Die wichtigsten Optionen (`--cd`, `--saves`, `--son`, `--sans-intro`, `--charger N`, `--plein`,
`--resolution BxH`, `--filtre`, `--sans-mods`, `--sans-hd`, `-v`) sind in [SETTINGS.en.md](SETTINGS.en.md)
beschrieben. Anzeigeoptionen gelten nur für die Sitzung; dauerhafte Einstellungen stehen in `settings.ini`.

**Der Launcher** wird mit Rust kompiliert: `cargo build --release` in `launcher\`, dann
`launcher\target\release\DoubleTroubleLauncher.exe` (unter Linux `launcher/target/release/DoubleTroubleLauncher`).
Er findet zig, den Übersetzer und SDL2 im Projekt selbst, und MSVC, wenn es installiert ist. Unter Linux, für
einen Launcher, der auch auf älteren Systemen läuft (glibc 2.28), binden Sie ihn mit zig:
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=$PWD/../tools/zig_linker.sh cargo build --release`.

## 15. Funktionsweise

```
TUCKER.EXE / INTRO.EXE  (Ihre Kopie, LE-Format für DOS/4GW)
        │  dtr-recomp (Rust): Disassemblierung (Capstone), eine C-Funktion pro x86-Funktion
        ▼
build/gen_*/*.c  +  runtime/ (Prozessor, FPU, DOS, VGA, Ton, Menü, Mods, HD-Paket)
        │  zig (mitgeliefert) oder MSVC, gcc
        ▼
build/tucker.exe  ── SDL2 (Fenster, Tastatur, Maus, Controller, Ton) + OpenGL oder OpenGL ES (Filter, HD-Hintergründe)
```

- **Statische Rekompilierung**: Jede x86-Anweisung wird zu C, das auf einen emulierten Prozessor wirkt
  (Register, Stapel, Flags). Das ursprüngliche Verhalten bleibt erhalten, mit der Geschwindigkeit eines
  nativen Programms.
- **Laufzeit**: Sie ersetzt, was das Spiel von DOS und dem PC von 1996 erwartete: DOS/4GW-Speicher, Dateien,
  Zeitgeber, VGA-Karte, Soundkarte (emulierter AIL-Treiber).
- **Ersetzungen**: Einige Spielfunktionen sind von Hand in C neu geschrieben (`runtime/overrides.c`). Dort
  docken moderner Ton, Anzeige, Controller, Mods und HD-Paket an.
- **Rechtliches**: Das Repository und die veröffentlichten Dateien enthalten weder Spieldateien noch aus seinen
  Programmen erzeugten Code. All das entsteht auf Ihrem Rechner, in `build\` und `mods\`.

Roadmap: [ROADMAP.en.md](ROADMAP.en.md).

## 16. Fehlerbehebung

| Problem | Lösung |
|---|---|
| **„Spiel nicht gefunden“** | Der gewählte Ordner muss `TUCKER.EXE` und `INTRO.EXE` enthalten oder einen Unterordner `TUCKER`, der sie enthält. Ein Archiv `.zip`, `.rar` oder `.7z` muss zuerst entpackt werden. |
| **„Der Computer wurde durch Windows geschützt“** | Der Launcher ist nicht signiert: **Weitere Informationen**, dann **Trotzdem ausführen**. |
| **Rote Voraussetzungen (zig, Übersetzer oder SDL2)** | Das Archiv wurde nicht vollständig entpackt, oder ein Virenschutz hat eine Datei entfernt. Entpacken Sie das ganze Zip erneut, außerhalb von OneDrive. |
| **Das Kompilieren schlägt fehl** | Öffnen Sie das **Protokoll**, dann **Kopieren**, und fügen Sie den Text Ihrer Meldung bei (ohne Launcher: `build\compilation_<Version>.log`; unter Linux: `~/.local/share/DoubleTroubleRecomp/compilation.log`). **Erzeugen und kompilieren** fängt von vorn an. |
| **Das erste Kompilieren dauert lange** | Das ist normal: etwa eine Minute, nur einmal. Die nächsten dauern wenige Sekunden. |
| **Linux: Das AppImage öffnet sich nicht** | Machen Sie es ausführbar ([Abschnitt 6](#6-linux-pc)). „Fehler im Format für exec“: falsche Datei für den Rechner (`x86_64` oder `aarch64`, siehe `uname -m`). |
| **Linux: kein Fenster zur Ordnerwahl** | Weder zenity noch kdialog sind installiert: Tippen Sie den Pfad ins Feld des Launchers, oder starten Sie das AppImage im Terminal mit `--cd /pfad/TUCKER`. |
| **Linux: Der Launcher öffnet sich nicht** | Das AppImage wechselt dann in den Direktmodus und startet das Spiel. Die Ursache steht in `~/.local/share/DoubleTroubleRecomp/launcher.log`. `--sans-launcher` erspart den Versuch. |
| **Linux: SDL2 oder OpenGL fehlt** | Nehmen Sie die vom AppImage oder Launcher angebotene Installation an, oder führen Sie den angezeigten Befehl selbst aus. |
| **Meldungen des AppImage oder der `.bat` in einer anderen Sprache** | Sie folgen der Systemsprache. `--langue de` (oder `fr`, `en`, `es`, `pl`) ändert sie und merkt sie sich. |
| **„Weder OpenGL 3.3 noch OpenGL ES 3.0“** | Grafikkarte oder Treiber sind zu alt. Aktualisieren Sie den Treiber; unter Linux installieren Sie die Mesa-Treiber Ihrer Distribution. |
| **Kein Ton** | Kreuzen Sie **Ton** im Launcher an (Option `--son`) und prüfen Sie die Lautstärken (F12). |
| **Schwarzer Bildschirm oder das Spiel öffnet sich nicht** | Aktualisieren Sie den Grafiktreiber. Kreuzen Sie **Ausführliches Protokoll** an und starten Sie neu: Das Protokoll des Launchers zeigt die Ursache (unter Linux: `jeu.log`). |
| **„jeu terminé, code 0“** | Das ist ein normales Ende (Sie haben das Spiel verlassen). |
| **Keine HD-Hintergründe** | Prüfen Sie **Mods aktivieren**, **HD-Paket**, **Hintergründe** und das Kästchen des Mods; der Filter **CRT** zeigt immer die Originalhintergründe. |
| **„Paket erstellen“ ist ausgegraut** | Sie brauchen Python 3 ([Abschnitt 11](#11-hd-hintergrundpaket)) und Upscayl, und ein gefundenes Spiel. |
| **Bild zu klein / zu groß** | Fensterauflösung im Launcher oder in F12, oder Vollbild (F11). |
| **Seltsame Einstellungen** | Löschen Sie `settings.ini` (`%APPDATA%\DoubleTroubleRecomp\`, unter Linux `~/.config/DoubleTroubleRecomp/`): Das Spiel beginnt wieder mit den Standardwerten. |
| **Alte Version v0.1.0: Python oder MSVC nicht gefunden** | Wechseln Sie zur neuesten Version, die beides nicht braucht. |

Ein Problem melden: im Spiel **F12 → Fehler melden**. Wählen Sie die Art des
Fehlers, fügen Sie bei Bedarf einen Kommentar hinzu, dann **Bericht schreiben**.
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

## 17. Aktualisieren, deinstallieren

**Aktualisieren (Zip oder AppImage)**: Laden Sie die neue Version von der Seite der
[veröffentlichten Versionen](https://github.com/Linkatplug/DoubleTroubleRecomp/releases) herunter. Die Karte
**Aktualisierungen** des Launchers zeigt die installierte Version und einen Link zu dieser Seite.
- **Windows**: Entpacken Sie das neue Zip in einen neuen Ordner und kopieren Sie Ihre Ordner `saves\` (und
  `saves_en\`…) und `mods\` hinein. Das Spiel wird beim ersten Start neu kompiliert. Die Einstellungen in
  `%APPDATA%\DoubleTroubleRecomp` bleiben.
- **Linux**: Ersetzen Sie das AppImage. Es kompiliert selbst neu, wenn sich seine Version ändert; Spielstände,
  Mods und Einstellungen bleiben (sie liegen in Ihrem Benutzerordner).

**Ein mit `git clone` geholtes Projekt aktualisieren**: Der Launcher schaut beim Start, ob es auf dem Zweig
`main` des Repositorys Neues gibt (Karte **Aktualisierungen**, Kästchen **Beim Start prüfen**). Er sagt, was
sich geändert hat: der Launcher, die Spiel-Engine oder nur die Dokumentation.

1. **Aktualisieren** holt die Neuerungen (`git pull`);
2. hat sich der Launcher geändert: **Launcher neu kompilieren** (ein bis zwei Minuten, Rust nötig), dann
   **Launcher neu starten**;
3. hat sich die Spiel-Engine geändert: **Spiel neu kompilieren**.

Dazu darf keine verfolgte Datei von Hand geändert worden sein. Sonst von Hand:

```powershell
git pull
cd launcher
cargo build --release
```

Dann im Launcher: **Einrichten → Erzeugen und kompilieren**.

**Deinstallieren**:
- **Windows**: Löschen Sie den Projektordner (behalten Sie `saves\` und `mods\`, wenn sie Ihnen wichtig sind)
  und den Ordner `%APPDATA%\DoubleTroubleRecomp`. Upscayl und Python, falls installiert, entfernen Sie über
  *Einstellungen → Apps*.
- **Linux**: Löschen Sie das AppImage, dann `~/.local/share/DoubleTroubleRecomp` (kompiliertes Spiel,
  Spielstände, Mods) und `~/.config/DoubleTroubleRecomp` (Einstellungen).
