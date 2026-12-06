<p align="center"><img src="docs/images/logo-en.png" alt="DoubleTroubleRecomp"></p>

🇫🇷 [Français](README.md) · 🇺🇸 [English](README.en.md) · 🇩🇪 [Deutsch](README.de.md) · 🇪🇸 **Español** · 🇵🇱 [Polski](README.pl.md)

**Recompilación estática de *Bud Tucker in Double Trouble* (Merit Studios, DOS, 1996) a C nativo.**

Adiós a DOSBox: el código x86 original se traduce a C, se compila para Windows y se conecta a SDL2.
El objetivo es devolverle la vida al juego: nítido y fluido en pantallas grandes, de 1080p a 4K,
abierto a los mods, sin modificar ni redistribuir nunca los archivos originales del juego.

> ⚠️ En desarrollo. **Necesitas tener el juego original**: este repositorio no contiene ningún
> archivo del juego ni código generado a partir de sus ejecutables.

> 💿 **Versión compatible por ahora: el CD francés, como imagen ISO**, la de [esta página de Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (sección «Version ISO», allí se explica todo). Cómo comprobarlo: `TUCKER\TUCKER.EXE` ocupa **284 677 bytes**. Las versiones inglesa, alemana, española y polaca las reconoce el launcher y se compilan, pero aún están en pruebas (la española no tiene voces: sus frases se quedan en pantalla el tiempo de leerlas) ([detalles, en inglés](docs/TECHNIQUE.en.md#7-game-versions)). Las versiones inglesa (EE. UU.), alemana, española y polaca están en [esta página de MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Un archivo comprimido (`.zip`, `.rar`, `.7z`) no funciona tal cual: descomprímelo primero** (clic derecho → *Extraer todo*, o 7-Zip). Solo una imagen `.iso` se usa directamente.

> 📦 **Versión lista para usar**: la [Release v0.1.0](https://github.com/Linkatplug/DoubleTroubleRecomp/releases) contiene el proyecto con el launcher ya compilado (no hace falta instalar Rust). Es una foto del estado actual, estable, pero sin actualización automática: para las novedades, descarga la Release siguiente. Python, las Build Tools y SDL2 siguen siendo necesarios para compilar tu juego (el launcher se encarga). 🚧 **En curso**: una instalación más sencilla, sin todas estas herramientas que instalar (el traductor y un compilador incluidos con el proyecto), que servirá también para la versión de Linux y Steam Deck ([hoja de ruta, en inglés](docs/ROADMAP.en.md)).

> ⚠️ **Por ahora: fondos HD sí, sprites HD no.** Los fondos HD se ven bien, pero los personajes y
> objetos HD (sprites) todavía fallan: imágenes cortadas, algunos personajes no aparecen. Se
> recomienda jugar con un pack HD **con «Personajes y objetos» desmarcado** (en el launcher, o en el
> juego con F12).

### 📖 [Guía completa: instalar, compilar y jugar](docs/GUIDE.es.md)

Todo paso a paso, desde un PC vacío hasta el juego en 4K: herramientas que instalar, launcher,
filtros, pack HD, mods, partidas guardadas, solución de problemas. También en la
[wiki](https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki).

### 🎨 [Texturas HD: exportar, ampliar, retocar (en inglés)](docs/TEXTURES.en.md)

Pack de fondos HD en un clic con [Upscayl](https://upscayl.org) (gratuito, **se instala aparte**), o
con la herramienta que prefieras.

---

## Estado

| Parte | Estado |
|---|---|
| Traducción x86 → C (`TUCKER.EXE`: 960 funciones, `INTRO.EXE`: 540) | ✅ |
| Runtime: CPU, FPU x87, DOS/4GW, VGA, temporizador PIT | ✅ |
| Intro (logo de Merit, título, laboratorio) | ✅ |
| Juego: lugares, interfaz, verbos, desplazamiento | ✅ jugable, en pruebas |
| Sonido: mezclador SDL2, emulación del controlador AIL (efectos, música, voces) | ✅ |
| Cinemáticas | 🚧 |
| Menú de ajustes en el juego (F12), `settings.ini` compartido con el launcher | ✅ |
| Renderizado OpenGL, filtros (nítido, suave, xBR, CRT), formato 4:3 | ✅ |
| Mods y pack de fondos HD (Upscayl o cualquier herramienta) | ✅ |
| Sprites HD: personajes, objetos, cursor | ✅ experimental |
| Versiones del juego: francesa, inglesa (EE. UU.), alemana, española, polaca | ✅ FR; las demás en pruebas |
| Subtítulos (F2) en las versiones EN, DE, ES, PL | ✅ |
| Launcher: compilación, partidas por versión, mods, actualizaciones | ✅ |
| Informes de errores (F12 o cierre inesperado), aviso en GitHub | ✅ |

La hoja de ruta completa (en inglés): [docs/ROADMAP.en.md](docs/ROADMAP.en.md).

### 🔍 [Documentación técnica: lo que sabemos del juego (en inglés)](docs/TECHNIQUE.en.md)

El ejecutable, el bucle de juego, los formatos de archivo, el lenguaje de las cinemáticas, las
versiones del juego y cómo funciona la recompilación. El cuaderno completo de ingeniería inversa:
[docs/ANALYSE.en.md](docs/ANALYSE.en.md).

## Cómo funciona

```
TUCKER.EXE / INTRO.EXE  (LE, DOS/4GW, de la copia del jugador)
        │
        ▼  tools/recomp.py  (Capstone, descenso recursivo + reubicaciones)
build/gen_*/*.c  ─────────►  una función C por cada función x86
        │
        ▼  MSVC
runtime/  ── cpu, fpu, loader, dos, machine, audio, ail
          ── overrides.c   funciones del juego reescritas a mano (punto de entrada de los mods)
          ── host_sdl.c    ventana, teclado, ratón, sonido
        │
        ▼
build/tucker.exe
```

- **Traducción fiel**: cada instrucción se convierte en código C que actúa sobre el estado de la CPU
  emulada (registros, pila en memoria, flags calculados de forma diferida). Se conserva el
  comportamiento original.
- **Overrides**: `runtime/overrides_tucker.txt` y `runtime/overrides_intro.txt` enumeran las
  direcciones de las funciones sustituidas por C escrito a mano (`overrides.c`). La función original
  sigue disponible como `F_xxxxxxxx_orig`. El sonido, las llamadas al sistema y, más adelante, el
  renderizado y los mods pasan por ahí.

## Launcher (lo más fácil)

El launcher gráfico lo hace todo por ti: elegir el juego (carpeta, unidad o imagen `.iso`, montada
automáticamente), comprobar los requisitos, instalar `capstone` o descargar SDL2 en un clic, generar y
compilar, y luego lanzar el juego. También ajusta la imagen y el sonido (con vista previa de los
filtros), gestiona las partidas guardadas y los mods, y crea el pack HD. Está disponible en 5 idiomas:
francés, inglés, alemán, español y polaco.

<p align="center"><img src="docs/images/launcher-es-3-accueil.jpg" alt="El launcher" width="800"></p>

```bat
cd launcher
cargo build --release
target\release\DoubleTroubleLauncher.exe
```

Los ajustes se guardan en `%APPDATA%\DoubleTroubleRecomp\launcher.ini`.

## Compilar a mano

### Requisitos

- Windows 10/11 x64
- [Visual Studio Build Tools 2022](https://visualstudio.microsoft.com/downloads/) (herramientas C++)
- Python 3.12 con `capstone` 5: `pip install capstone`
- [SDL2 2.32.10](https://github.com/libsdl-org/SDL/releases) (`SDL2-devel-2.32.10-VC.zip`),
  descomprimido en `third_party/SDL2-2.32.10/`
- El juego original (CD o ISO), **versión francesa** (ver arriba)

### Archivos del juego

Por defecto, el proyecto busca:

| Opción | Por defecto | Contenido |
|---|---|---|
| `--cd` | `../extracted/iso/TUCKER` | archivos del CD (entre ellos `TUCKER.EXE`, `INTRO.EXE`) |
| `--hd` | `../Install/C/TUCKER` | archivos instalados en el disco |
| `--root` | `../Install/C` | raíz de la unidad «C:» que ve el juego |
| `--saves` | `saves` | partidas guardadas |

### Compilación

```bat
build.bat          :: genera el C a partir de los EXE del jugador y luego compila
build.bat nogen    :: recompila sin regenerar
```

Resultado: `build\tucker.exe` (SDL2) y `build\tucker_headless.exe` (sin pantalla, para pruebas).

## Ejecutar

```bat
build\tucker.exe --son
```

| Opción | Efecto |
|---|---|
| `--son` | activa el sonido |
| `--sans-intro` | salta la intro |
| `--intro` | reproduce solo la intro |
| `--resolution AxA` | tamaño de la ventana en píxeles (por ejemplo `1920x1080`) |
| `--echelle N` | antiguo ajuste ×N (por defecto 3: 960×720) |
| `--plein` | arranca en pantalla completa |
| `--filtre NOMBRE` | `nearest`, `smooth`, `xbr` o `crt` |
| `--sans-mods`, `--sans-hd` | sin mods, sin pack HD |
| `-v` | registro detallado |

**F11** o **Alt+Intro**: pantalla completa sí/no. **F10**: pack HD sí/no. **Espacio** (mantenido):
zonas clicables. **F2**: subtítulos (versiones inglesa, alemana, española, polaca). **F12**: menú de ajustes. Todas las opciones y claves de ajustes (en inglés):
[docs/SETTINGS.en.md](docs/SETTINGS.en.md). Mods y pack HD: [docs/TEXTURES.en.md](docs/TEXTURES.en.md)
(tutorial) y [docs/MODS.en.md](docs/MODS.en.md) (formato).

## Estructura

```
build.bat            script de compilación (MSVC)
tools/
  le.py              lector del formato LE (DOS/4GW)
  recomp.py          traductor x86 → C
runtime/             runtime C (CPU, DOS, hardware, sonido, hosts, overrides)
launcher/            launcher gráfico (Rust, egui)
assets/icon/         icono del proyecto (tools/make_icon.py)
docs/                guía, ajustes, mods, hoja de ruta
mods/                tus mods y packs HD (creados en local, excluidos del repositorio)
```

## Aviso legal

*Bud Tucker in Double Trouble* © 1996 Merit Studios. Este proyecto no está afiliado a ningún titular
de derechos. No contiene ni distribuye ningún archivo del juego ni código derivado de sus ejecutables:
el código C se genera en local, a partir de la copia del propio jugador, en `build/` (excluido del
repositorio).

## Licencia

Proyecto **de código abierto**, bajo la [licencia MIT](LICENSE): puedes tomar el código, modificarlo,
redistribuirlo o partir de él, libremente, **siempre que cites al autor** (LinkAtPlug) conservando el
aviso de copyright del archivo `LICENSE`.

La licencia cubre el código y la documentación del proyecto, no el juego (© 1996 Merit Studios), del
que no se proporciona ningún archivo. SDL2 (licencia zlib) y la fuente Bangers (SIL Open Font License)
conservan sus propias licencias.

☕ ¿Te gusta el proyecto? [Invítame a un café](https://buymeacoffee.com/linkatplug).
