@echo off
rem Compile tucker-recomp sans MSVC ni Python : traducteur Rust (recomp\) et zig (third_party\zig).
rem Memes arguments et memes sorties que build.bat, qui reste la voie MSVC :
rem   build_zig.bat               -> regenere le C (TUCKER.EXE et INTRO.EXE) puis compile build\tucker.exe et build\tucker_headless.exe
rem   build_zig.bat DOSSIER       -> idem, avec les executables du jeu pris dans DOSSIER
rem   build_zig.bat nogen [VER]   -> compile sans regenerer (C deja genere dans le dossier de sortie de la version VER, fr par defaut)
rem Prerequis (voir docs\PORTABLE.md) : third_party\zig\zig.exe (zig 0.14.1), third_party\SDL2-2.32.10,
rem bin\dtr-recomp.exe (release) ou recomp\target\release\dtr-recomp.exe (cargo build --release dans recomp\).
rem DTR_ZIG et DTR_RECOMP remplacent zig et le traducteur.
rem Cache de zig dans build\zig-cache (premiere compilation : ~25 s de plus pour la bibliotheque C mingw).
setlocal EnableDelayedExpansion
set ARG1=%~1
set VER=fr
cd /d "%~dp0"
set ZIG=third_party\zig\zig.exe
if defined DTR_ZIG set "ZIG=%DTR_ZIG%"
rem traducteur : celui de la release (bin\) sinon celui compile par cargo
set RECOMP=recomp\target\release\dtr-recomp.exe
if exist bin\dtr-recomp.exe set RECOMP=bin\dtr-recomp.exe
if defined DTR_RECOMP set "RECOMP=%DTR_RECOMP%"
set SDL=third_party\SDL2-2.32.10
if not exist %ZIG% ( echo zig not found: %ZIG% & exit /b 1 )
if not exist %SDL%\include\SDL.h ( echo SDL2 not found: %SDL% & exit /b 1 )
set ISO=..\extracted\iso\TUCKER
if defined TUCKER_CD set "ISO=%TUCKER_CD%"
if not "%ARG1%"=="" if /i not "%ARG1%"=="nogen" set "ISO=%ARG1%"

if /i "%ARG1%"=="nogen" (
  if not "%~2"=="" set "VER=%~2"
) else (
  if not exist %RECOMP% ( echo translator not found: %RECOMP% ^(cargo build --release in recomp^) & exit /b 1 )
  if not exist "%ISO%\TUCKER.EXE" ( echo TUCKER.EXE not found in "%ISO%" & exit /b 1 )
  for /f %%v in ('%RECOMP% --version-jeu "%ISO%"') do set VER=%%v
)
rem jeu d'adresses : la version polonaise a le code de l'espagnole
set ADDR=%VER%
if /i "%VER%"=="pl" set ADDR=es
set DEF=
if /i "%ADDR%"=="en" set DEF=-DDTR_ADDR_EN
if /i "%ADDR%"=="es" set DEF=-DDTR_ADDR_ES
if /i "%ADDR%"=="de" set DEF=-DDTR_ADDR_DE
if /i "%VER%"=="pl" set DEF=%DEF% -DDTR_VER_PL
if /i not "%ADDR%"=="fr" if not defined DEF ( echo unknown version: %VER% & exit /b 1 )
set B=build
if /i not "%VER%"=="fr" set B=build_%VER%
echo Version du jeu : %VER% (adresses %ADDR%), sortie dans %B%\

if /i not "%ARG1%"=="nogen" (
  %RECOMP% "%ISO%\TUCKER.EXE" %B%\gen_tucker tucker F %ADDR% || exit /b 1
  %RECOMP% "%ISO%\INTRO.EXE" %B%\gen_intro intro I %ADDR% || exit /b 1
)
if not exist build\zig-cache mkdir build\zig-cache
set ZIG_GLOBAL_CACHE_DIR=%CD%\build\zig-cache
set ZIG_LOCAL_CACHE_DIR=%CD%\build\zig-cache

rem version inscrite dans les rapports de bug (commit, suivi de + si runtime a des modifications non commitees)
set COMMIT=inconnu
for /f %%c in ('git rev-parse --short HEAD 2^>nul') do set COMMIT=%%c
git diff --quiet HEAD -- runtime 2>nul || set COMMIT=%COMMIT%+
rem archive de release (pas de .git) : version ecrite par tools\paquet_release.sh
if exist VERSION set /p COMMIT=<VERSION

rem zig ne developpe pas les jokers : liste des fichiers C
set JEU=
for %%f in (cpu fpu loader dos machine audio ail menu zones report saves crash mods hd png sprites overrides main) do set JEU=!JEU! runtime\%%f.c
for %%f in (%B%\gen_tucker\*.c %B%\gen_intro\*.c) do set JEU=!JEU! %%f
rem barre de progression du launcher (DTR_PROGRESSION=1) : nombre de fichiers C, puis zig --verbose-cc
rem annonce chaque fichier compile (host_headless + JEU + host_sdl, gfx_gl, hd_sprites, dxt)
set VCC=
set /a NF=5
for %%f in (!JEU!) do set /a NF+=1
if "%DTR_PROGRESSION%"=="1" set VCC=--verbose-cc
if "%DTR_PROGRESSION%"=="1" echo @fichiers !NF!

rem -fwrapv -fno-strict-aliasing : le C traduit suppose l'arithmetique et la memoire "a la x86", comme MSVC ;
rem -Wno-date-time : zig refuse __DATE__/__TIME__ par defaut (date de compilation des rapports de bug)
set ZFLAGS=-target x86_64-windows-gnu -O ReleaseFast -fstrip -lc --stack 67108864
set CFLAGS=-cflags -std=gnu11 -fwrapv -fno-strict-aliasing -Wno-date-time -Wno-comment -w --
rem memes options pour les deux executables : le second reprend les objets du premier dans le cache de zig
set INC=-Iruntime -I%SDL%\include -I%B%\gen_tucker -I%B%\gen_intro -D_CRT_SECURE_NO_WARNINGS %DEF% -DDTR_COMMIT=\"%COMMIT%\"

%ZIG% build-exe %ZFLAGS% %VCC% --name tucker_headless -femit-bin=%B%\tucker_headless.exe %CFLAGS% runtime\host_headless.c %JEU% %INC% || exit /b 1
%ZIG% build-exe %ZFLAGS% %VCC% --name tucker -femit-bin=%B%\tucker.exe %CFLAGS% runtime\host_sdl.c runtime\gfx_gl.c runtime\hd_sprites.c runtime\dxt.c %JEU% assets\icon\dtr.rc %INC% -L%SDL%\lib\x64 -lSDL2 -lopengl32 || exit /b 1
copy /y %SDL%\lib\x64\SDL2.dll %B%\ >nul
echo OK : %B%\tucker.exe et %B%\tucker_headless.exe (version %VER%, zig)
