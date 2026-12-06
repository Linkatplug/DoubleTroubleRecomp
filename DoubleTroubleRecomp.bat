@echo off
rem Joue sans le launcher et sans rien installer (archive de release : zig, SDL2 et bin\dtr-recomp.exe fournis).
rem La premiere fois, demande le dossier TUCKER du jeu (celui qui contient TUCKER.EXE), le traduit et le compile
rem avec build_zig.bat, puis lance le jeu. Ensuite : lance directement (recompile apres une mise a jour).
rem   DoubleTroubleRecomp.bat [DOSSIER_TUCKER] [--recompiler] [--langue fr^|en^|de^|es^|pl^|auto]
rem Messages dans la langue de Windows (fr, en, de, es, pl ; anglais sinon), sans accents. --langue la force et
rem la retient dans build\langue.txt ; --langue auto revient a la langue de Windows.
rem Meme role que DoubleTroubleRecomp.sh (Linux, AppImage), memes cles de messages. Voir docs\PORTABLE.md.
setlocal
rem dossier du script, note avant shift (qui decale aussi %0)
set "ICI=%~dp0"
cd /d "%ICI%"
set "JEU="
set "RECOMPILER=0"
set "LANGUE="
:args
if "%~1"=="" goto args_fin
if /i "%~1"=="--recompiler" ( set "RECOMPILER=1" & shift & goto args )
if /i "%~1"=="--langue" ( set "LANGUE=%~2" & shift & shift & goto args )
set "JEU=%~f1"
shift
goto args
:args_fin
if not exist build mkdir build

rem langue des messages : --langue (retenue), sinon celle retenue, sinon celle de Windows, sinon anglais
if /i "%LANGUE%"=="auto" (
  if exist build\langue.txt del build\langue.txt
  set "LANGUE="
)
set "CONNUE="
if defined LANGUE for %%l in (fr en de es pl) do if /i "%LANGUE%"=="%%l" set "CONNUE=1"
rem lignes separees : dans un bloc ( ), %M_BADLANG% serait lu avant d'etre rempli
if defined LANGUE if not defined CONNUE call :textes_en
if defined LANGUE if not defined CONNUE echo %M_BADLANG% %LANGUE%
if defined LANGUE if not defined CONNUE set "LANGUE="
if defined LANGUE > build\langue.txt echo %LANGUE%
if not defined LANGUE if exist build\langue.txt set /p LANGUE=<build\langue.txt
if not defined LANGUE for /f %%l in ('powershell -NoProfile -Command "(Get-UICulture).TwoLetterISOLanguageName"') do set "LANGUE=%%l"
set "CONNUE="
for %%l in (fr en de es pl) do if /i "%LANGUE%"=="%%l" set "CONNUE=1"
if not defined CONNUE set "LANGUE=en"
call :textes_%LANGUE%

set RECOMP=recomp\target\release\dtr-recomp.exe
if exist bin\dtr-recomp.exe set RECOMP=bin\dtr-recomp.exe
if not exist %RECOMP% ( echo %M_NORECOMP% %RECOMP% & pause & exit /b 1 )

rem dossier du jeu : argument, sinon celui de la derniere fois, sinon on le demande
if not defined JEU if exist build\dossier_jeu.txt set /p JEU=<build\dossier_jeu.txt
:verifier
if not defined JEU goto demander
if "%JEU:~-1%"=="\" set "JEU=%JEU:~0,-1%"
%RECOMP% --version-jeu "%JEU%" >nul 2>&1 && goto choisi
rem le dossier donne, ou son sous-dossier TUCKER
%RECOMP% --version-jeu "%JEU%\TUCKER" >nul 2>&1 && ( set "JEU=%JEU%\TUCKER" & goto choisi )
echo %M_NOTFOUND1% "%JEU%" %M_NOTFOUND2%
set "JEU="
:demander
echo %M_CHOOSE%
echo %M_ISO%
for /f "delims=" %%d in ('powershell -NoProfile -Command "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.FolderBrowserDialog; $f.Description = '%M_DIALOG%'; if ($f.ShowDialog() -eq 'OK') { $f.SelectedPath }"') do set "JEU=%%d"
if not defined JEU exit /b 0
goto verifier

:choisi
> build\dossier_jeu.txt echo %JEU%
for /f %%v in ('%RECOMP% --version-jeu "%JEU%"') do set VER=%%v
set B=build
if /i not "%VER%"=="fr" set B=build_%VER%
set SAVES=saves
if /i not "%VER%"=="fr" set SAVES=saves_%VER%

rem compilation : la premiere fois, apres une mise a jour (fichier VERSION), ou sur demande
set "MARQUE=dev"
if exist VERSION set /p MARQUE=<VERSION
set "FAITE="
if exist %B%\version.txt set /p FAITE=<%B%\version.txt
set "COMPILER=%RECOMPILER%"
if not exist %B%\tucker.exe set "COMPILER=1"
if not "%FAITE%"=="%MARQUE%" set "COMPILER=1"
if "%COMPILER%"=="1" (
  echo %M_BUILD1% %VER% %M_BUILD2%
  if exist %B%\tucker.exe del %B%\tucker.exe
  call "%ICI%build_zig.bat" "%JEU%" > build\compilation_%VER%.log 2>&1
  if not exist %B%\tucker.exe (
    echo %M_FAILED% build\compilation_%VER%.log
    pause
    exit /b 1
  )
  > %B%\version.txt echo %MARQUE%
)

rem lancement, avec les memes arguments que le launcher (sans installation DOS : tout vient du dossier du jeu)
for %%p in ("%JEU%\..") do set "RACINE=%%~fp"
if "%RACINE:~-1%"=="\" set "RACINE=%RACINE%."
if not exist %SAVES% mkdir %SAVES%
start "" "%B%\tucker.exe" --cd "%JEU%" --exe "%JEU%\TUCKER.EXE" --hd "%JEU%" --root "%RACINE%" --saves "%SAVES%" --son
exit /b 0

rem --- messages, une langue par etiquette (memes cles que tools\appimage\AppRun) ---
:textes_fr
set "M_NORECOMP=Traducteur introuvable :"
set "M_NOTFOUND1=Pas de TUCKER.EXE reconnu dans"
set "M_NOTFOUND2=- CD retire, ou image .iso plus ouverte ?"
set "M_CHOOSE=Choisissez le dossier TUCKER du jeu, celui qui contient TUCKER.EXE."
set "M_ISO=Une image .iso : double-cliquez dessus pour l'ouvrir dans un lecteur, puis choisissez TUCKER dedans."
set "M_DIALOG=Dossier TUCKER du jeu - celui qui contient TUCKER.EXE"
set "M_BUILD1=Traduction et compilation du jeu, version"
set "M_BUILD2=- environ une minute la premiere fois..."
set "M_FAILED=La compilation a echoue. Journal :"
set "M_BADLANG=Langue inconnue, choix possibles : fr, en, de, es, pl, auto :"
goto :eof

:textes_en
set "M_NORECOMP=Translator not found:"
set "M_NOTFOUND1=No recognized TUCKER.EXE in"
set "M_NOTFOUND2=- CD removed, or .iso image no longer open?"
set "M_CHOOSE=Choose the game's TUCKER folder, the one containing TUCKER.EXE."
set "M_ISO=An .iso image: double-click it to open it as a drive, then choose TUCKER inside."
set "M_DIALOG=TUCKER folder of the game - the one containing TUCKER.EXE"
set "M_BUILD1=Translating and compiling the game, version"
set "M_BUILD2=- about one minute the first time..."
set "M_FAILED=Compilation failed. Log:"
set "M_BADLANG=Unknown language, possible choices: fr, en, de, es, pl, auto:"
goto :eof

:textes_de
set "M_NORECOMP=Uebersetzer nicht gefunden:"
set "M_NOTFOUND1=Keine erkannte TUCKER.EXE in"
set "M_NOTFOUND2=- CD entfernt oder .iso-Abbild nicht mehr geoeffnet?"
set "M_CHOOSE=Waehlen Sie den Ordner TUCKER des Spiels, der TUCKER.EXE enthaelt."
set "M_ISO=Ein .iso-Abbild: Doppelklicken Sie darauf, um es als Laufwerk zu oeffnen, und waehlen Sie dann TUCKER darin."
set "M_DIALOG=Ordner TUCKER des Spiels - der TUCKER.EXE enthaelt"
set "M_BUILD1=Uebersetzung und Kompilierung des Spiels, Version"
set "M_BUILD2=- beim ersten Mal etwa eine Minute..."
set "M_FAILED=Die Kompilierung ist fehlgeschlagen. Protokoll:"
set "M_BADLANG=Unbekannte Sprache, moegliche Werte: fr, en, de, es, pl, auto:"
goto :eof

:textes_es
set "M_NORECOMP=Traductor no encontrado:"
set "M_NOTFOUND1=No se reconoce ningun TUCKER.EXE en"
set "M_NOTFOUND2=- CD retirado, o imagen .iso ya no abierta?"
set "M_CHOOSE=Elija la carpeta TUCKER del juego, la que contiene TUCKER.EXE."
set "M_ISO=Una imagen .iso: haga doble clic en ella para abrirla como unidad y luego elija TUCKER dentro."
set "M_DIALOG=Carpeta TUCKER del juego - la que contiene TUCKER.EXE"
set "M_BUILD1=Traduccion y compilacion del juego, version"
set "M_BUILD2=- alrededor de un minuto la primera vez..."
set "M_FAILED=La compilacion ha fallado. Registro:"
set "M_BADLANG=Idioma desconocido, valores posibles: fr, en, de, es, pl, auto:"
goto :eof

:textes_pl
set "M_NORECOMP=Nie znaleziono tlumacza:"
set "M_NOTFOUND1=Nie rozpoznano TUCKER.EXE w"
set "M_NOTFOUND2=- CD wyjete albo obraz .iso juz nie jest otwarty?"
set "M_CHOOSE=Wybierz folder TUCKER gry, ten, ktory zawiera TUCKER.EXE."
set "M_ISO=Obraz .iso: kliknij go dwukrotnie, aby otworzyc go jako naped, a potem wybierz w nim TUCKER."
set "M_DIALOG=Folder TUCKER gry - ten, ktory zawiera TUCKER.EXE"
set "M_BUILD1=Tlumaczenie i kompilacja gry, wersja"
set "M_BUILD2=- za pierwszym razem okolo minuty..."
set "M_FAILED=Kompilacja nie powiodla sie. Dziennik:"
set "M_BADLANG=Nieznany jezyk, mozliwe wartosci: fr, en, de, es, pl, auto:"
goto :eof
