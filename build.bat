@echo off
rem Compile tucker-recomp avec MSVC (Build Tools 2022).
rem   build.bat            -> regenere le C (TUCKER.EXE et INTRO.EXE) puis compile build\tucker.exe et build\tucker_headless.exe
rem   build.bat nogen      -> compile sans regenerer
setlocal
cd /d "%~dp0"
if not defined VCINSTALLDIR call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul || exit /b 1
set SDL=third_party\SDL2-2.32.10
set ISO=..\extracted\iso\TUCKER

if /i not "%1"=="nogen" (
  python -I tools\recomp.py "%ISO%\TUCKER.EXE" build\gen_tucker tucker F || exit /b 1
  python -I tools\recomp.py "%ISO%\INTRO.EXE" build\gen_intro intro I || exit /b 1
)
if not exist build\obj mkdir build\obj

set CFLAGS=/nologo /O2 /GS- /W3 /wd4146 /wd4244 /wd4018 /wd4102 /wd4101 /wd4189 /MP /utf-8 /Iruntime /Ibuild\gen_tucker /Ibuild\gen_intro /I%SDL%\include /D_CRT_SECURE_NO_WARNINGS /Fobuild\obj\
cl %CFLAGS% /c runtime\cpu.c runtime\fpu.c runtime\loader.c runtime\dos.c runtime\machine.c runtime\audio.c runtime\ail.c runtime\menu.c runtime\overrides.c runtime\main.c build\gen_tucker\*.c build\gen_intro\*.c || exit /b 1
cl %CFLAGS% /c runtime\host_headless.c runtime\host_sdl.c || exit /b 1

if not exist build\lib mkdir build\lib
lib /nologo /OUT:build\lib\jeu.lib build\obj\cpu.obj build\obj\fpu.obj build\obj\loader.obj build\obj\dos.obj build\obj\machine.obj build\obj\audio.obj build\obj\ail.obj build\obj\menu.obj build\obj\overrides.obj build\obj\main.obj build\obj\tucker_*.obj build\obj\intro_*.obj || exit /b 1

link /nologo /STACK:67108864 /OUT:build\tucker_headless.exe build\obj\host_headless.obj build\lib\jeu.lib || exit /b 1
link /nologo /STACK:67108864 /SUBSYSTEM:CONSOLE /OUT:build\tucker.exe build\obj\host_sdl.obj build\lib\jeu.lib %SDL%\lib\x64\SDL2.lib || exit /b 1
copy /y %SDL%\lib\x64\SDL2.dll build\ >nul
echo OK : build\tucker.exe et build\tucker_headless.exe
