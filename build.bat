@echo off
rem Compile tucker-recomp avec MSVC (Build Tools 2022).
rem   build.bat               -> regenere le C (TUCKER.EXE et INTRO.EXE) puis compile build\tucker.exe et build\tucker_headless.exe
rem   build.bat DOSSIER       -> idem, avec les executables du jeu pris dans DOSSIER
rem   build.bat nogen         -> compile sans regenerer (C deja genere dans build\gen_tucker et build\gen_intro)
rem Dossier du jeu : parametre, sinon variable TUCKER_CD, sinon ..\extracted\iso\TUCKER
setlocal
set ARG1=%~1
cd /d "%~dp0"
if not defined VCINSTALLDIR call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul || exit /b 1
set SDL=third_party\SDL2-2.32.10
set ISO=..\extracted\iso\TUCKER
if defined TUCKER_CD set "ISO=%TUCKER_CD%"
if not "%ARG1%"=="" if /i not "%ARG1%"=="nogen" set "ISO=%ARG1%"

if /i not "%ARG1%"=="nogen" (
  if not exist "%ISO%\TUCKER.EXE" ( echo TUCKER.EXE introuvable dans "%ISO%" & exit /b 1 )
  python -I tools\recomp.py "%ISO%\TUCKER.EXE" build\gen_tucker tucker F || exit /b 1
  python -I tools\recomp.py "%ISO%\INTRO.EXE" build\gen_intro intro I || exit /b 1
)
if not exist build\obj mkdir build\obj

set CFLAGS=/nologo /O2 /GS- /W3 /wd4146 /wd4244 /wd4018 /wd4102 /wd4101 /wd4189 /MP /utf-8 /Iruntime /Ibuild\gen_tucker /Ibuild\gen_intro /I%SDL%\include /D_CRT_SECURE_NO_WARNINGS /Fobuild\obj\
rem version inscrite dans les rapports de bug (commit, suivi de + si runtime a des modifications non commitees)
set COMMIT=inconnu
for /f %%c in ('git rev-parse --short HEAD 2^>nul') do set COMMIT=%%c
git diff --quiet HEAD -- runtime 2>nul || set COMMIT=%COMMIT%+
set CFLAGS=%CFLAGS% /DDTR_COMMIT=\"%COMMIT%\"
cl %CFLAGS% /c runtime\cpu.c runtime\fpu.c runtime\loader.c runtime\dos.c runtime\machine.c runtime\audio.c runtime\ail.c runtime\menu.c runtime\zones.c runtime\report.c runtime\saves.c runtime\crash.c runtime\mods.c runtime\hd.c runtime\png.c runtime\sprites.c runtime\overrides.c runtime\main.c build\gen_tucker\*.c build\gen_intro\*.c || exit /b 1
cl %CFLAGS% /c runtime\host_headless.c runtime\host_sdl.c runtime\gfx_gl.c runtime\hd_sprites.c runtime\dxt.c || exit /b 1

if not exist build\lib mkdir build\lib
lib /nologo /OUT:build\lib\jeu.lib build\obj\cpu.obj build\obj\fpu.obj build\obj\loader.obj build\obj\dos.obj build\obj\machine.obj build\obj\audio.obj build\obj\ail.obj build\obj\menu.obj build\obj\zones.obj build\obj\report.obj build\obj\saves.obj build\obj\crash.obj build\obj\mods.obj build\obj\hd.obj build\obj\png.obj build\obj\sprites.obj build\obj\overrides.obj build\obj\main.obj build\obj\tucker_*.obj build\obj\intro_*.obj || exit /b 1

link /nologo /STACK:67108864 /OUT:build\tucker_headless.exe build\obj\host_headless.obj build\lib\jeu.lib || exit /b 1
rem icone de l'exe (assets\icon, voir tools\make_icon.py) ; sans rc.exe, le jeu se compile sans icone
set RES=
rc /nologo /i assets\icon /fo build\obj\dtr.res assets\icon\dtr.rc >nul 2>&1 && set RES=build\obj\dtr.res
if not defined RES echo rc.exe indisponible : tucker.exe sans icone
link /nologo /STACK:67108864 /SUBSYSTEM:CONSOLE /OUT:build\tucker.exe build\obj\host_sdl.obj build\obj\gfx_gl.obj build\obj\hd_sprites.obj build\obj\dxt.obj build\lib\jeu.lib %RES% %SDL%\lib\x64\SDL2.lib opengl32.lib || exit /b 1
copy /y %SDL%\lib\x64\SDL2.dll build\ >nul
echo OK : build\tucker.exe et build\tucker_headless.exe
