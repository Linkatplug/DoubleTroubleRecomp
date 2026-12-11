<p align="center"><img src="docs/images/logo-en.png" alt="DoubleTroubleRecomp"></p>

🇺🇸 [English](README.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇪🇸 **Español** · 🇵🇱 [Polski](README.pl.md)

**Recompilación estática de *Bud Tucker in Double Trouble* (Merit Studios, DOS, 1996) a C nativo.**

Adiós a DOSBox: el código x86 original se traduce a C, se compila para tu máquina y se conecta a SDL2. El
objetivo es devolverle la vida al juego: nítido y fluido en pantallas grandes, de 1080p a 4K, abierto a los
mods, sin modificar ni redistribuir nunca los archivos originales. **Windows, Linux, Steam Deck y Linux ARM de
64 bits** (Raspberry Pi, ClockworkPi).

<p align="center"><a href="https://www.youtube.com/watch?v=W6_eQepEjxk"><img src="https://img.youtube.com/vi/W6_eQepEjxk/maxresdefault.jpg" alt="Ver el vídeo (en inglés)" width="640"></a><br>▶️ <b><a href="https://www.youtube.com/watch?v=W6_eQepEjxk">Ver el vídeo (en inglés)</a></b></p>

> ⚠️ En desarrollo. **Necesitas tener el juego original**: este repositorio no contiene ningún archivo del
> juego ni código generado a partir de sus ejecutables.

> 💿 **Necesitas tu propia copia del juego.** Versiones reconocidas: **inglesa (US)**, francesa, alemana, española y polaca. El juego ya no se vende; se encuentra en los sitios de abandonware. **Con nuestro launcher, un archivo comprimido (`.zip`, `.rar`, `.7z`) no funciona tal cual: descomprímelo primero** (clic derecho → *Extraer todo*, o 7-Zip). RecompLauncher acepta directamente la imagen `.iso` o el `.zip` del CD.

> 🎮 **Compatible con [RecompLauncher](https://recomplauncher.com)**: instalar y jugar con un clic, desde el `.iso` o el `.zip` de tu CD. **[Tutorial: jugar con RecompLauncher (inglés)](https://github.com/Linkatplug/DoubleTroubleRecomp/wiki/RecompLauncher-EN)**

[![Get it on RecompLauncher](https://recomplauncher.com/assets/press/launcher/badge-dark.svg)](https://recomplauncher.com/game/doubletroublerecomp)

## Descargar

Todo está en la página de [versiones publicadas](https://github.com/Linkatplug/DoubleTroubleRecomp/releases).
**Nada que instalar**: el compilador (zig), el traductor y SDL2 vienen incluidos, y el launcher también.

| Máquina | Release **v0.3.1** |
|---|---|
| **Windows 64 bits** | `DoubleTroubleRecomp-v0.3.1.zip`: descomprimir y abrir `DoubleTroubleLauncher.exe` |
| **Linux PC, Steam Deck** | `DoubleTroubleRecomp-v0.3.1-x86_64.AppImage` (o `…-Linux-x64.tar.xz`, en carpeta): abre el launcher |
| **Linux ARM 64 bits** (Raspberry Pi, ClockworkPi) | `DoubleTroubleRecomp-v0.3.1-aarch64.AppImage` (o `…-Linux-arm64.tar.xz`) |

El juego se **traduce y compila en tu máquina, a partir de tu copia**, en alrededor de un minuto, solo la
primera vez. Las «versiones preliminares» (`…-test…`) sirven para probar las novedades. La antigua `v0.1.0`
pedía instalar Python, capstone y las Build Tools: ya no.

### 🎮 Con [RecompLauncher](https://recomplauncher.com)

El juego también se instala desde RecompLauncher, que reúne recomps de juegos: instalación y actualizaciones con un clic, partidas copiadas tras cada sesión, modo Big Picture con mando. Dale tu copia (imagen `.iso`, `.zip` del CD o carpeta): prepara y compila el juego una vez, y luego **Jugar** lo abre directamente, a pantalla completa. Los ajustes están en la página del juego. Para exportar las imágenes o crear un pack HD, abre `DoubleTroubleLauncher` en la carpeta del juego. **[Guía (inglés)](docs/AVEC_RECOMPLAUNCHER.en.md)**

> ⚠️ **Por ahora: fondos HD sí, sprites HD no.** Los fondos HD quedan bien, pero los personajes y objetos HD
> (sprites) siguen con errores: imágenes cortadas, algunos personajes no aparecen. Es mejor jugar con un pack HD
> **desmarcando «Personajes y objetos»** (en el launcher, o en el juego con F12).

### 📖 [Guía completa: instalar y jugar](docs/GUIDE.es.md)

Todo paso a paso: qué archivo tomar, el launcher en Windows, la AppImage en Linux, la Steam Deck y el mando,
los filtros, el pack HD, los mods, las partidas guardadas, la solución de problemas. También en el
[wiki](https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/wiki).

### 🎨 [Texturas HD: exportar, ampliar, retocar (en inglés)](docs/TEXTURES.en.md)

Pack de fondos HD en un clic con [Upscayl](https://upscayl.org) (gratuito, **se instala aparte**), o con la
herramienta que prefieras, en Windows, Linux, la Steam Deck y la Raspberry Pi.

---

## Estado

| Parte | Estado |
|---|---|
| Traducción x86 → C (`TUCKER.EXE`: 960 funciones, `INTRO.EXE`: 540) | ✅ |
| Runtime: CPU, FPU x87, DOS/4GW, VGA, temporizador PIT | ✅ |
| Intro (logo de Merit, título, laboratorio) | ✅ |
| Juego: lugares, interfaz, verbos, desplazamientos | ✅ jugable |
| Sonido: mezclador SDL2, controlador AIL emulado (efectos, música, voces) | ✅ |
| Cinemáticas | 🚧 |
| Menú de ajustes en el juego (F12), `settings.ini` compartido con el launcher | ✅ |
| Imagen OpenGL 3.3 u OpenGL ES 3.0 (Raspberry Pi); filtros Nítido, Suavizado, xBR, CRT; 4:3 | ✅ |
| Mods y pack de fondos HD (Upscayl o cualquier herramienta) | ✅ |
| Sprites HD: personajes, objetos, cursor | ✅ experimental |
| Versiones del juego: inglesa (US), francesa, alemana, española, polaca | ✅ |
| Subtítulos (F2) en las versiones EN, DE, ES, PL | ✅ |
| Compilar sin instalar nada: traductor en Rust, zig incluido | ✅ |
| Launcher Windows y Linux: compilación, partidas por versión, mods, pack HD, actualizaciones | ✅ |
| Linux PC y Linux ARM de 64 bits (AppImage, con launcher) | ✅ |
| Steam Deck: pantalla completa, mando (rueda de verbos, tarjeta de ayuda) | ✅ probado en una Deck real |
| Mensajes fuera del launcher en 5 idiomas (`--langue`) | ✅ |
| Informes de errores (F12 o cierre inesperado), aviso en GitHub | ✅ |

La hoja de ruta completa: [docs/ROADMAP.en.md](docs/ROADMAP.en.md).

### 🔍 [Documentación técnica: lo que sabemos del juego (en inglés)](docs/TECHNIQUE.en.md)

## Cómo funciona

```
TUCKER.EXE / INTRO.EXE  (LE, DOS/4GW, los del jugador)
        │
        ▼  dtr-recomp  (traductor en Rust, Capstone; o tools/recomp.py en Python)
build/gen_*/*.c  ─────────►  una función C por función x86
        │
        ▼  zig cc (incluido); o MSVC, gcc
runtime/  ── cpu, fpu, loader, dos, machine, audio, ail
          ── overrides.c   funciones del juego reescritas a mano (enganche de los mods)
          ── host_sdl.c    ventana, teclado, ratón, mando, sonido
        │
        ▼
build/tucker.exe  (build/tucker en Linux)
```

## Launcher (Windows y Linux)

El launcher gráfico lo hace todo por ti: elegir el juego (carpeta, unidad o imagen `.iso` montada
automáticamente), comprobar los requisitos, generar y compilar, y luego iniciar el juego. También ajusta la
imagen y el sonido (con vista previa de los filtros), gestiona las partidas guardadas y los mods y crea el pack
HD. En 5 idiomas.

<p align="center"><img src="docs/images/launcher-es-3-accueil.jpg" alt="El launcher" width="800"></p>

Viene listo en la release: en Windows, doble clic en `DoubleTroubleLauncher.exe`; en Linux y en la Steam Deck,
abre la AppImage, que lo abre. Compila con el zig incluido; MSVC sigue siendo una opción para desarrolladores.
Su versión aparece en su barra de título. Sin el launcher, `DoubleTroubleRecomp.bat` (Windows) y la AppImage
con `--sans-launcher` (Linux) piden la carpeta del juego, compilan e inician el juego; sus mensajes siguen el
idioma del sistema (`--langue es` para forzarlo).

## Compilar desde el código fuente

Para desarrolladores. Detalles en la [guía, sección 14](docs/GUIDE.es.md#14-compilar-desde-el-código-fuente).

| Sistema | Comando | Necesita |
|---|---|---|
| Windows | `build_zig.bat CARPETA_DEL_JUEGO` | zig 0.14.1 en `third_party\zig`, SDL2 2.32.10 en `third_party\SDL2-2.32.10`, el traductor (`cargo build --release` en `recomp\`) |
| Windows | `build.bat CARPETA_DEL_JUEGO` | Build Tools 2022 (MSVC), Python 3.12 con `capstone`, SDL2 |
| Linux | `sh build_zig.sh CARPETA_DEL_JUEGO` | zig, cabeceras SDL2, el traductor; o `make gen CD=CARPETA` con gcc, `libsdl2-dev`, Python y `capstone` |

`… nogen [VER]` recompila sin volver a traducir. Resultado: `build\tucker.exe` (o `build_<ver>\` para las demás
versiones del juego). Opciones del juego: [docs/SETTINGS.en.md](docs/SETTINGS.en.md). Mods y pack HD:
[docs/TEXTURES.en.md](docs/TEXTURES.en.md) y [docs/MODS.en.md](docs/MODS.en.md).

**F11** o **Alt+Intro**: pantalla completa. **F10**: pack HD sí / no. **Espacio** (mantenido): zonas clicables.
**F2**: subtítulos. **F12**: menú de ajustes. Los mandos están soportados (ver la guía).

## Aviso legal

*Bud Tucker in Double Trouble* © 1996 Merit Studios. Este proyecto no está afiliado a ningún titular de
derechos. No contiene ni distribuye ningún archivo del juego ni código derivado de sus ejecutables: el C se
genera localmente, a partir de la copia del jugador, en `build/` (fuera del repositorio).

## Licencia

Proyecto **de código abierto**, bajo [licencia MIT](LICENSE): puedes reutilizar el código, modificarlo,
redistribuirlo o partir de él libremente, **siempre que menciones al autor** (LinkAtPlug) conservando el aviso de
copyright del archivo `LICENSE`.

La licencia cubre el código y la documentación del proyecto, no el juego (© 1996 Merit Studios), del que no se
proporciona ningún archivo. Las herramientas incluidas en las releases conservan su propia licencia: SDL2
(zlib), zig (MIT), Capstone, integrado en el traductor (BSD), y la fuente Bangers (SIL Open Font License).

☕ ¿Te gusta el proyecto? [Invítame a un café](https://buymeacoffee.com/linkatplug).
