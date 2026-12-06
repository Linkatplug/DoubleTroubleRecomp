@echo off
rem Compile tucker-recomp avec MSVC (Build Tools 2022).
rem   build.bat               -> regenere le C (TUCKER.EXE et INTRO.EXE) puis compile build\tucker.exe et build\tucker_headless.exe
rem   build.bat DOSSIER       -> idem, avec les executables du jeu pris dans DOSSIER
rem   build.bat nogen [VER]   -> compile sans regenerer (C deja genere dans le dossier de sortie de la version VER, fr par defaut)
rem Dossier du jeu : parametre, sinon variable TUCKER_CD, sinon ..\extracted\iso\TUCKER
rem Version du jeu (fr, en, es, pl, de) : reconnue par l'empreinte de TUCKER.EXE (tools\version.py).
rem Sortie : build\ pour la version francaise, build_VER\ pour les autres (ex. build_en\tucker.exe).
setlocal
set ARG1=%~1
set VER=fr
cd /d "%~dp0"
if not defined VCINSTALLDIR call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul || exit /b 1
set SDL=third_party\SDL2-2.32.10
set ISO=..\extracted\iso\TUCKER
if defined TUCKER_CD set "ISO=%TUCKER_CD%"
if not "%ARG1%"=="" if /i not "%ARG1%"=="nogen" set "ISO=%ARG1%"

if /i "%ARG1%"=="nogen" (
  if not "%~2"=="" set "VER=%~2"
) else (
  if not exist "%ISO%\TUCKER.EXE" ( echo TUCKER.EXE introuvable dans "%ISO%" & exit /b 1 )
  for /f %%v in ('python -I tools\version.py "%ISO%"') do set VER=%%v
)
rem jeu d'adresses : la version polonaise a le code de l'espagnole
set ADDR=%VER%
if /i "%VER%"=="pl" set ADDR=es
set DEF=
if /i "%ADDR%"=="en" set DEF=/DDTR_ADDR_EN
if /i "%ADDR%"=="es" set DEF=/DDTR_ADDR_ES
if /i "%ADDR%"=="de" set DEF=/DDTR_ADDR_DE
if /i "%VER%"=="pl" set DEF=%DEF% /DDTR_VER_PL
if /i not "%ADDR%"=="fr" if not defined DEF ( echo version inconnue : %VER% & exit /b 1 )
set B=build
if /i not "%VER%"=="fr" set B=build_%VER%
echo Version du jeu : %VER% (adresses %ADDR%), sortie dans %B%\

if /i not "%ARG1%"=="nogen" (
  python -I tools\recomp.py "%ISO%\TUCKER.EXE" %B%\gen_tucker tucker F %ADDR% || exit /b 1
  python -I tools\recomp.py "%ISO%\INTRO.EXE" %B%\gen_intro intro I %ADDR% || exit /b 1
)
if not exist %B%\obj mkdir %B%\obj

set CFLAGS=/nologo /O2 /GS- /W3 /wd4146 /wd4244 /wd4018 /wd4102 /wd4101 /wd4189 /MP /utf-8 /Iruntime /I%B%\gen_tucker /I%B%\gen_intro /I%SDL%\include /D_CRT_SECURE_NO_WARNINGS %DEF% /Fo%B%\obj\
rem version inscrite dans les rapports de bug (commit, suivi de + si runtime a des modifications non commitees)
set COMMIT=inconnu
for /f %%c in ('git rev-parse --short HEAD 2^>nul') do set COMMIT=%%c
git diff --quiet HEAD -- runtime 2>nul || set COMMIT=%COMMIT%+
set CFLAGS=%CFLAGS% /DDTR_COMMIT=\"%COMMIT%\"
cl %CFLAGS% /c runtime\cpu.c runtime\fpu.c runtime\loader.c runtime\dos.c runtime\machine.c runtime\audio.c runtime\ail.c runtime\menu.c runtime\zones.c runtime\report.c runtime\saves.c runtime\crash.c runtime\mods.c runtime\hd.c runtime\png.c runtime\sprites.c runtime\overrides.c runtime\main.c %B%\gen_tucker\*.c %B%\gen_intro\*.c || exit /b 1
cl %CFLAGS% /c runtime\host_headless.c runtime\host_sdl.c runtime\gfx_gl.c runtime\hd_sprites.c runtime\dxt.c || exit /b 1

if not exist %B%\lib mkdir %B%\lib
lib /nologo /OUT:%B%\lib\jeu.lib %B%\obj\cpu.obj %B%\obj\fpu.obj %B%\obj\loader.obj %B%\obj\dos.obj %B%\obj\machine.obj %B%\obj\audio.obj %B%\obj\ail.obj %B%\obj\menu.obj %B%\obj\zones.obj %B%\obj\report.obj %B%\obj\saves.obj %B%\obj\crash.obj %B%\obj\mods.obj %B%\obj\hd.obj %B%\obj\png.obj %B%\obj\sprites.obj %B%\obj\overrides.obj %B%\obj\main.obj %B%\obj\tucker_*.obj %B%\obj\intro_*.obj || exit /b 1

link /nologo /STACK:67108864 /OUT:%B%\tucker_headless.exe %B%\obj\host_headless.obj %B%\lib\jeu.lib || exit /b 1
rem icone de l'exe (assets\icon, voir tools\make_icon.py) ; sans rc.exe, le jeu se compile sans icone
set RES=
rc /nologo /i assets\icon /fo %B%\obj\dtr.res assets\icon\dtr.rc >nul 2>&1 && set RES=%B%\obj\dtr.res
if not defined RES echo rc.exe indisponible : tucker.exe sans icone
link /nologo /STACK:67108864 /SUBSYSTEM:CONSOLE /OUT:%B%\tucker.exe %B%\obj\host_sdl.obj %B%\obj\gfx_gl.obj %B%\obj\hd_sprites.obj %B%\obj\dxt.obj %B%\lib\jeu.lib %RES% %SDL%\lib\x64\SDL2.lib opengl32.lib || exit /b 1
copy /y %SDL%\lib\x64\SDL2.dll %B%\ >nul
echo OK : %B%\tucker.exe et %B%\tucker_headless.exe (version %VER%)
