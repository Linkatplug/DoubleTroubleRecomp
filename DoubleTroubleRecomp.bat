@echo off
rem Joue sans le launcher et sans rien installer (archive de release : zig, SDL2 et bin\dtr-recomp.exe fournis).
rem La premiere fois, demande le dossier TUCKER du jeu (celui qui contient TUCKER.EXE), le traduit et le compile
rem avec build_zig.bat, puis lance le jeu. Ensuite : lance directement (recompile apres une mise a jour).
rem   DoubleTroubleRecomp.bat [DOSSIER_TUCKER] [--recompiler]
rem Meme role que DoubleTroubleRecomp.sh (Linux, AppImage). Voir docs\PORTABLE.md.
setlocal
rem dossier du script, note avant shift (qui decale aussi %0)
set "ICI=%~dp0"
cd /d "%ICI%"
set "JEU="
set "RECOMPILER=0"
:args
if "%~1"=="" goto args_fin
if /i "%~1"=="--recompiler" ( set "RECOMPILER=1" ) else ( set "JEU=%~f1" )
shift
goto args
:args_fin

set RECOMP=recomp\target\release\dtr-recomp.exe
if exist bin\dtr-recomp.exe set RECOMP=bin\dtr-recomp.exe
if not exist %RECOMP% ( echo Traducteur introuvable : %RECOMP% & pause & exit /b 1 )
if not exist build mkdir build

rem dossier du jeu : argument, sinon celui de la derniere fois, sinon on le demande
if not defined JEU if exist build\dossier_jeu.txt set /p JEU=<build\dossier_jeu.txt
:verifier
if not defined JEU goto demander
if "%JEU:~-1%"=="\" set "JEU=%JEU:~0,-1%"
%RECOMP% --version-jeu "%JEU%" >nul 2>&1 && goto choisi
rem le dossier donne, ou son sous-dossier TUCKER
%RECOMP% --version-jeu "%JEU%\TUCKER" >nul 2>&1 && ( set "JEU=%JEU%\TUCKER" & goto choisi )
echo Pas de TUCKER.EXE reconnu dans "%JEU%" ^(CD retire, ou image .iso plus ouverte ?^).
set "JEU="
:demander
echo Choisissez le dossier TUCKER du jeu ^(celui qui contient TUCKER.EXE^).
echo Une image .iso : double-cliquez dessus pour l'ouvrir dans un lecteur, puis choisissez TUCKER dedans.
for /f "delims=" %%d in ('powershell -NoProfile -Command "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.FolderBrowserDialog; $f.Description = 'Dossier TUCKER du jeu (celui qui contient TUCKER.EXE)'; if ($f.ShowDialog() -eq 'OK') { $f.SelectedPath }"') do set "JEU=%%d"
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
  echo Traduction et compilation du jeu ^(version %VER%^), environ une minute la premiere fois...
  if exist %B%\tucker.exe del %B%\tucker.exe
  call "%ICI%build_zig.bat" "%JEU%" > build\compilation_%VER%.log 2>&1
  if not exist %B%\tucker.exe (
    echo La compilation a echoue. Journal : build\compilation_%VER%.log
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
