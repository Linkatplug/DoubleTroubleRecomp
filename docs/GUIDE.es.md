<p align="center"><img src="images/title-guide.png" alt="Guía completa: instalar, compilar, jugar en 4K"></p>

# Guía completa: instalar y jugar

🇫🇷 [Français](GUIDE.md) · 🇺🇸 [English](GUIDE.en.md) · 🇩🇪 [Deutsch](GUIDE.de.md) · 🇪🇸 **Español** · 🇵🇱 [Polski](GUIDE.pl.md)

Esta guía va de la descarga hasta el juego en pantalla completa, con filtros, pack HD y mods, en Windows, en
Linux, en la Steam Deck y en una Raspberry Pi. **No hay nada que instalar**: el compilador, el traductor y SDL2
vienen con el juego. Calcula unos minutos.

> ℹ️ Los documentos técnicos (ajustes, mods, texturas HD, hoja de ruta) solo existen en francés e inglés: los
> enlaces de abajo llevan a la versión inglesa.

## ⚡ En resumen

| Paso | Windows | Linux, Steam Deck, Raspberry Pi |
|:---:|---|---|
| **1** | Descargar `DoubleTroubleRecomp-<versión>.zip` y descomprimirlo | Descargar la AppImage (`x86_64` o `aarch64`) y hacerla ejecutable |
| **2** | Abrir `DoubleTroubleLauncher.exe`, elegir la carpeta del juego | Abrir la AppImage: se abre el launcher, elegir la carpeta del juego |
| **3** | **Generar y compilar** (alrededor de 1 min la primera vez), luego **JUGAR** | **Generar y compilar** (alrededor de 1 min la primera vez), luego **JUGAR** |

Detalles: [sección 3](#3-obtener-el-proyecto) para elegir el archivo, [sección 4](#4-windows-el-launcher) para Windows, [sección 6](#6-linux-pc) para Linux.

- [1. Lo que necesitas](#1-lo-que-necesitas)
- [2. Preparar el juego original](#2-preparar-el-juego-original)
- [3. Obtener el proyecto](#3-obtener-el-proyecto)
- [4. Windows: el launcher](#4-windows-el-launcher)
- [5. Windows sin el launcher](#5-windows-sin-el-launcher)
- [6. Linux (PC)](#6-linux-pc)
- [7. Steam Deck](#7-steam-deck)
- [8. Linux ARM: Raspberry Pi, ClockworkPi](#8-linux-arm-raspberry-pi-clockworkpi)
- [9. En el juego: teclado y mando](#9-en-el-juego-teclado-y-mando)
- [10. Una imagen bonita en pantalla grande](#10-una-imagen-bonita-en-pantalla-grande)
- [11. Pack de fondos HD](#11-pack-de-fondos-hd)
- [12. Mods](#12-mods)
- [13. Partidas guardadas](#13-partidas-guardadas)
- [14. Compilar desde el código fuente](#14-compilar-desde-el-código-fuente)
- [15. Cómo funciona](#15-cómo-funciona)
- [16. Solución de problemas](#16-solución-de-problemas)
- [17. Actualizar, desinstalar](#17-actualizar-desinstalar)

---

## 1. Lo que necesitas

| | |
|---|---|
| **El juego original** | *Bud Tucker in Double Trouble* (Merit Studios, 1996): el CD, su imagen `.iso` o una copia de sus archivos, preferiblemente la **versión francesa** (ver [§ 2](#2-preparar-el-juego-original)). El proyecto **no** incluye ningún archivo del juego. |
| **Sistema** | **64 bits**: Windows 10 u 11; Linux PC (`x86_64`), Steam Deck incluida; Linux ARM (`aarch64`), por ejemplo Raspberry Pi OS de 64 bits. Sin sistemas de 32 bits. |
| **Tarjeta gráfica** | OpenGL 3.3 (cualquier tarjeta o chip gráfico de los últimos diez años) u OpenGL ES 3.0 (Raspberry Pi y otros chips ARM). |
| **Linux** | SDL2 (2.0.14 o más reciente) y OpenGL, ya presentes en casi todos los escritorios. Si faltan, la AppImage y el launcher proponen instalarlos. |
| **Disco** | Unos 300 MB para el proyecto descomprimido (compilador incluido), 100 MB más tras la primera compilación y unos 350 MB por pack HD. |

El juego no se emula: su código se traduce a C y luego se compila en tu máquina. Por eso el proyecto trae un
compilador (zig). La traducción se hace **a partir de tu copia**: nada del juego pasa por Internet.

## 2. Preparar el juego original

> 💿 **Versión compatible por ahora: el CD francés, como imagen ISO**, la de [esta página de Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (sección «Version ISO», allí se explica todo). Cómo comprobarlo: `TUCKER\TUCKER.EXE` ocupa **284 677 bytes**. Las versiones inglesa, alemana, española y polaca se reconocen y se compilan, pero siguen en pruebas (la española no tiene voces: sus frases se quedan en pantalla el tiempo de leerlas) ([detalles](TECHNIQUE.en.md#7-game-versions)). Las versiones inglesa (US), alemana, española y polaca están en [esta página de MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Un archivo comprimido (`.zip`, `.rar`, `.7z`) no funciona tal cual: descomprímelo primero** (clic derecho → *Extraer todo*, o 7-Zip).

El proyecto necesita la **carpeta `TUCKER`**, la que contiene **`TUCKER.EXE`** e **`INTRO.EXE`**, con los demás
archivos del CD (imágenes, sonidos, vídeos). También puedes indicar la carpeta que la contiene.

1. **Una copia en el disco (recomendado, y lo más sencillo en todas partes)**: descomprime la imagen `.iso`
   (clic derecho → *Extraer*, 7-Zip, Ark en Linux) o copia la carpeta `TUCKER` del CD, por ejemplo en
   `C:\Juegos\TUCKER`. Ya no necesitarás el CD ni la imagen para jugar.
2. **El CD en el lector** (Windows): elige la unidad, por ejemplo `D:\`. El launcher encuentra solo la subcarpeta
   `TUCKER`. El CD debe quedarse en el lector durante la partida.
3. **Una imagen `.iso`**:
   - con el launcher, elígela directamente: la monta solo en cada inicio (en Linux, mediante `udisksctl`);
   - sin el launcher, en Linux, móntala (doble clic en el gestor de archivos) y elige su carpeta `TUCKER`. El
     juego lee sus archivos en cada partida: habrá que **montar la imagen de nuevo antes de cada inicio**. Es
     mejor descomprimirla (punto 1).
4. **Versiones inglesa, alemana, española**: vienen de un instalador. Descomprime el archivo y elige la carpeta
   `TUCKER` instalada.

*Avanzado (launcher)*: si también tienes la carpeta `C:\TUCKER` creada por la instalación DOS original, puedes
indicarla («Avanzado: carpeta de instalación»). Es opcional.

## 3. Obtener el proyecto

Todo está en la página de [versiones publicadas](https://github.com/Linkatplug/DoubleTroubleRecomp/releases).
Toma el archivo de tu máquina:

| Máquina | Archivo |
|---|---|
| Windows 64 bits | **`DoubleTroubleRecomp-<versión>.zip`** |
| Linux PC 64 bits, Steam Deck | **`DoubleTroubleRecomp-<versión>-x86_64.AppImage`** (o `…-Linux-x64.tar.xz`, en carpeta) |
| Linux ARM 64 bits: Raspberry Pi, ClockworkPi | **`DoubleTroubleRecomp-<versión>-aarch64.AppImage`** (o `…-Linux-arm64.tar.xz`, en carpeta) |

En Linux, `uname -m` dice cuál tomar: `x86_64` o `aarch64`.

Esta guía describe la **versión `v0.2.0`** y las siguientes. Las «versiones preliminares» (`…-test…`) sirven
para probar las novedades antes de su salida: su página dice qué se ha probado y qué no todavía.

> 📜 **Versión antigua `v0.1.0`**: solo funcionaba en Windows y pedía instalar las **Visual Studio Build Tools
> 2022**, **Python 3.12** y el módulo `capstone`. Desde la `v0.2.0`, nada de eso: toma la última versión.

**Windows**: descomprime el zip **fuera de OneDrive** (por ejemplo en `C:\Juegos`): compilar en una carpeta
sincronizada es lento. Conserva todo el archivo: el compilador (`third_party\zig`), el traductor (`bin\`) y
SDL2 forman parte de él.

**Linux**: la AppImage es un único archivo, guárdalo donde quieras (por ejemplo `~/Juegos`). El archivo
`.tar.xz` contiene lo mismo en carpeta.

**Desarrolladores**: el código fuente se obtiene con Git, ver la [sección 14](#14-compilar-desde-el-código-fuente). Un proyecto obtenido con
`git clone` también puede actualizarse desde el launcher ([sección 17](#17-actualizar-desinstalar)).

## 4. Windows: el launcher

Haz doble clic en **`DoubleTroubleLauncher.exe`**, en la raíz de la carpeta descomprimida. Windows puede
mostrar «Windows protegió su PC»: el archivo no está firmado. Haz clic en **Más información** y luego en
**Ejecutar de todas formas**.

El mismo launcher existe **en Linux**: la AppImage lo abre ([sección 6](#6-linux-pc)). Todo lo que sigue vale para
los dos sistemas; las diferencias se indican por el camino.

La **versión del launcher** aparece en su barra de título (`launcher v0.2.0`), y la del juego compilado junto a
«Juego compilado». El juego también muestra la suya en el título de su ventana.

El launcher habla 5 idiomas: francés, inglés, alemán, español y polaco. El idioma se elige arriba a la derecha,
en el menú **Language** (con bandera). La música del launcher sigue el idioma: cada idioma tiene su versión de
la canción del título (por ahora solo en Windows).

### Primera configuración

En el primer inicio, la configuración se abre en tres pasos. A la izquierda, los pasos; a la derecha, el
juego, que todavía no se puede iniciar:

<p align="center"><img src="images/launcher-es-1-premier-lancement.jpg" alt="Primer inicio: el juego todavía no se ha encontrado" width="900"></p>

1. **Juego original**: **Carpeta…** (copia o lector de CD) o **Imagen ISO…**. El punto verde «Juego encontrado»
   confirma que `TUCKER.EXE` e `INTRO.EXE` están ahí.
2. **Requisitos**: se comprueban **zig**, el **traductor** y **SDL2** (en Linux, también **OpenGL**). Vienen en
   el zip y en la AppImage: los puntos están en verde enseguida. En Windows, un punto rojo significa que el
   archivo no se descomprimió entero: vuelve a descomprimirlo completo. En Linux, si al sistema le faltan SDL2
   u OpenGL, el launcher muestra el comando de instalación, y el botón **Instalar…** lo ejecuta tras tu
   contraseña.
   - *Opcional: compilar con MSVC (build.bat)* (Windows): para desarrolladores que instalaron las Build Tools,
     Python y capstone. Mismo resultado; deja la casilla sin marcar.
3. **Compilación**:
   - **Versión del juego**: el idioma de tu CD, reconocido solo a partir de `TUCKER.EXE` e `INTRO.EXE`
     (francés, inglés, alemán, español o polaco). Cada versión se compila en su propia carpeta: `build\` para la
     francesa, `build_en\`, `build_de\`… para las demás, y **JUGAR** inicia la del juego elegido. Un
     `TUCKER.EXE` desconocido se señala en rojo.
   - **Generar y compilar**: el launcher traduce `TUCKER.EXE` e `INTRO.EXE` a C (unas 1 500 funciones) y luego
     compila. **Alrededor de un minuto la primera vez** (el compilador prepara su biblioteca C de una vez por
     todas), después de 10 a 20 segundos, por ejemplo para otra versión del juego. El **Registro** muestra el
     avance. Al final: «Juego compilado».

**Solo recompilar** sirve tras una actualización del proyecto que solo toca el runtime: no regenera el C.

Todo está en verde cuando se han hecho los tres pasos:

<p align="center"><img src="images/launcher-es-2-configuration.jpg" alt="Configuración terminada: juego encontrado, requisitos presentes, juego compilado" width="900"></p>

> Las capturas vienen de un launcher anterior: su tarjeta **Requisitos** muestra Python, capstone y MSVC, hoy
> sustituidos por zig, el traductor y SDL2.

Haz clic entonces en **Plegar la configuración** (abajo a la derecha): aparece la página principal.
**Configurar** la vuelve a abrir en cualquier momento.

<p align="center"><img src="images/launcher-es-3-accueil.jpg" alt="Página principal del launcher" width="900"></p>

### Jugar

<p align="center"><img src="images/launcher-es-carte-jouer.jpg" alt="Tarjeta Listo para jugar" width="900"></p>

- **Sonido**, **Saltar la intro**, **Registro detallado**: opciones de inicio.
- **Continuar mi partida**: arranca directamente en una partida guardada, sin la intro ni el menú del
  juego. Por defecto, la última jugada; la lista de debajo permite elegir otra (con su miniatura), y
  el launcher indica bajo **JUGAR** qué partida se cargará.
- **Pantalla**: pantalla completa, filtro, formato 4:3, sincronización vertical, resolución de la
  ventana (1280 × 960, 1920 × 1080…).
- **Juego**: saltar los diálogos con un clic (un clic izquierdo corta la frase en curso), velocidad
  al caminar de Bud (normal, × 1,5 o × 2, solo cuando camina porque tú se lo pides).
- **Volumen**: general, música, voces, efectos.
- **JUGAR** lanza el juego. El launcher sigue abierto y se actualiza cuando sales.

Los ajustes de pantalla y volumen son **los mismos que los del menú F12 del juego**: lo que cambias
en un lado aparece en el otro (archivo `%APPDATA%\DoubleTroubleRecomp\settings.ini`, en Linux
`~/.config/DoubleTroubleRecomp/settings.ini`).

Otras tarjetas de la página principal:

- **Vista previa**: una vista previa de un fondo con el filtro elegido, calculada como en el juego.
  Con un pack HD activo, la vista previa muestra el fondo HD (distintivo «HD»). Los fondos cambian
  cada 7 segundos.
  - **Zoom ×4**: marcado, un detalle al tamaño de una ventana de 1280 píxeles de ancho; desmarcado,
    la imagen entera.
  - **Comparar**: el original (píxeles en bruto) a la izquierda, la imagen del juego (filtro o HD) a
    la derecha. Arrastra la línea amarilla, o haz clic en la imagen para colocarla.

<p align="center"><img src="images/launcher-es-carte-apercu.jpg" alt="Vista previa de los filtros" width="900"></p>

- **Partidas guardadas**: ver la [sección 13](#13-partidas-guardadas).
- **Mods y fondos HD**: ver las [secciones 11](#11-pack-de-fondos-hd) y [12](#12-mods).

El launcher guarda sus propias opciones (idioma, carpeta del juego, opciones, tamaño de la ventana)
en `%APPDATA%\DoubleTroubleRecomp\launcher.ini` (en Linux `~/.config/DoubleTroubleRecomp/launcher.ini`).

## 5. Windows sin el launcher

El zip también contiene **`DoubleTroubleRecomp.bat`**, un lanzador sin ventana:

1. haz doble clic en él;
2. la primera vez, pide la carpeta `TUCKER` (ventana de selección), compila (alrededor de 1 min) y luego inicia
   el juego;
3. las veces siguientes, inicia el juego directamente, con la misma carpeta.

Recompila solo cuando cambia la versión del proyecto. También puedes darle la carpeta:
`DoubleTroubleRecomp.bat C:\Juegos\TUCKER`, y `--recompiler` fuerza una nueva compilación. Sus mensajes siguen el
idioma de Windows (francés, inglés, alemán, español, polaco; inglés si no); `--langue es` (o `fr`, `en`, `de`,
`pl`) lo fuerza y lo recuerda, `--langue auto` vuelve al idioma de Windows. Las partidas guardadas son las mismas
que con el launcher (`saves\`, o `saves_en\`… para las demás versiones). El registro de compilación está en
`build\compilation_<versión>.log`.

Los ajustes se hacen entonces en el juego, con **F12** ([sección 9](#9-en-el-juego-teclado-y-mando)).

## 6. Linux (PC)

**Con la AppImage** (`…-x86_64.AppImage`):

1. Hazla ejecutable: clic derecho → *Propiedades* → *Permisos* → «Permitir ejecutar» (o «Es ejecutable»), o en
   un terminal `chmod +x DoubleTroubleRecomp-*.AppImage`.
2. Ábrela (doble clic). **Se abre el launcher**: es el mismo que en Windows ([sección 4](#4-windows-el-launcher)). Elige la
   carpeta `TUCKER` (**Carpeta…**, o escribe su ruta en la casilla), luego **Generar y compilar** (alrededor de
   1 min la primera vez) y **JUGAR**.

**Sin el launcher** (modo directo): `--sans-launcher` (ver la tabla de abajo). La AppImage pide entonces la
carpeta `TUCKER` en una ventana, compila (barra de progreso) e inicia el juego; las veces siguientes, lo inicia
directamente. También lo hace si el launcher no puede abrirse, o en un terminal sin pantalla. Las partidas
guardadas, el juego compilado y los mods son **los mismos** con o sin launcher.

Lo que hace la AppImage antes de nada:
- comprueba que el sistema es de 64 bits y que el archivo corresponde a la máquina (`x86_64` o `aarch64`); si no,
  dice cuál tomar;
- si **faltan SDL2 u OpenGL**, propone instalarlos, muestra el comando (`apt`, `dnf`, `zypper` o `pacman` según
  la distribución) y pide tu acuerdo, luego la contraseña de administrador. Sin tu acuerdo, no se instala nada.

Opciones, desde un terminal:

| Comando | Efecto |
|---|---|
| `./DoubleTroubleRecomp-…-x86_64.AppImage --sans-launcher` | modo directo: pide la carpeta, compila, inicia el juego |
| `… --cd /ruta/TUCKER` | modo directo, con la carpeta del juego indicada (útil sin zenity ni kdialog) |
| `… --recompiler` | modo directo, forzando una nueva compilación |
| `… --langue es` | idioma de los mensajes de la AppImage (`fr`, `en`, `de`, `es`, `pl`, o `auto`: el del sistema), recordado |
| otras opciones | pasan al juego (`--plein`, `--filtre xbr`, `-v`… ver [SETTINGS.en.md](SETTINGS.en.md)) |

Dónde están los archivos:

| Qué | Dónde |
|---|---|
| juego compilado, partidas guardadas (`saves/`, `saves_en/`…), mods y packs HD (`mods/`), carpeta del juego recordada (`cd.txt`), registros (`compilation.log`, `jeu.log`, `launcher.log`) | `~/.local/share/DoubleTroubleRecomp` |
| ajustes (`settings.ini`, `launcher.ini`), partidas del menú F12, informes de errores | `~/.config/DoubleTroubleRecomp` |

**Con el archivo** (`…-Linux-x64.tar.xz`, en carpeta, sin AppImage): `tar -xJf
DoubleTroubleRecomp-…-Linux-x64.tar.xz`, luego `./DoubleTroubleRecomp/DoubleTroubleRecomp.sh`. Hace lo mismo que
la AppImage (launcher, mismas opciones, mismas carpetas).

## 7. Steam Deck

1. Pasa al **modo Escritorio** (botón Steam → *Apagar* → *Cambiar a escritorio*).
2. Copia en la Deck la AppImage **`x86_64`** y la carpeta `TUCKER` del juego (memoria USB, tarjeta SD, red).
3. Clic derecho en la AppImage → *Propiedades* → *Permisos* → marca **«Es ejecutable»**.
4. Haz doble clic en la AppImage: se abre el launcher. Elige la carpeta `TUCKER`, luego **Generar y compilar**
   (alrededor de 1 min) y **JUGAR**. El launcher se maneja con el trackpad o la pantalla táctil.
5. Para el **modo Juego**: clic derecho en la AppImage → **«Añadir a Steam»**. El juego aparece en la
   biblioteca, colección «No Steam». Ábrelo primero una vez en modo Escritorio: ahí se elige la carpeta y se
   compila el juego.
6. En modo Juego, el launcher no se maneja con el mando: para ir **directamente al juego**, abre las propiedades
   del acceso directo en Steam y pon `--sans-launcher` en **Opciones de lanzamiento**.

En la Deck, el juego se inicia **en pantalla completa (1280 × 800) con el filtro «Suavizado»**, mientras no
cambies esos ajustes (F12). Se juega por completo con el mando ([sección 9](#9-en-el-juego-teclado-y-mando)); el trackpad derecho sigue
siendo un ratón. Para **poner nombre a una partida**, **Steam + X** abre el teclado de Steam: el juego no tiene
teclado en pantalla.

> 🧪 La Steam Deck está soportada, pero **todavía no se ha probado en una Deck real**: los ajustes y el mando se
> comprobaron en un PC. Tus comentarios son bienvenidos ([sección 16](#16-solución-de-problemas)).

## 8. Linux ARM: Raspberry Pi, ClockworkPi

Como en un PC Linux ([sección 6](#6-linux-pc)), con la AppImage **`aarch64`** (o el archivo
`…-Linux-arm64.tar.xz`).

- **Sistema de 64 bits obligatorio**: `uname -m` debe mostrar `aarch64`. En una Raspberry Pi, usa Raspberry Pi
  OS de **64 bits** (Bullseye o más reciente). En un sistema de 32 bits, la AppImage lo dice y recomienda la
  versión de 64 bits.
- **Imagen**: el juego pasa solo a OpenGL ES 3.0 cuando falta OpenGL 3.3, como en las Raspberry Pi. Nada que
  ajustar.
- **Compilación**: alrededor de un minuto la primera vez (51 s en una Raspberry Pi Compute Module 5).
- **Filtros**: «Nítido», «Suavizado» y «CRT» van fluidos; **xBR** funciona, pero algo lento en una Pi.
- **Launcher**: la AppImage lo abre como en un PC. Si no puede abrirse, pasa al modo directo (carpeta,
  compilación, juego).
- **Pack HD**: Upscayl no existe para ARM. Crea el pack en un PC y cópialo
  ([texturas HD, según tu máquina](TEXTURES.en.md#2-depending-on-your-machine)).

> 🧪 El juego se probó en un ClockworkPi (Raspberry Pi Compute Module 5, Raspberry Pi OS Bookworm). El launcher
> ARM, el pack HD y otros modelos (Pi 4, Pi 5) todavía no se han probado.

## 9. En el juego: teclado y mando

| Tecla | Efecto |
|---|---|
| **F12** | menú de ajustes, en el idioma de la versión del juego, en tres pestañas: **Sonido** (volumen general, música, voces, efectos), **Pantalla** (pantalla completa, tamaño de la ventana, filtro, 4:3, bordes difuminados en pantallas anchas, sincronización, zonas clicables, pack HD: fondos, personajes y objetos, barra de acciones), **Juego** (saltar diálogos con un clic, velocidad al andar de Bud, subtítulos, guardado automático, **Guardar la partida**, partidas guardadas). Abajo: **Continuar**, **Reportar fallo**, **Salir del juego** |
| En el menú F12 | **Tab** / **Mayús+Tab** o **RePág** / **AvPág**: pestaña; **flechas**: elegir y ajustar; **Intro** o **Espacio**: confirmar; **Esc**: volver a la partida |
| **Esc** | cierra el menú F12 (si no, la tecla del juego original) |
| **F11** o **Alt+Intro** | pantalla completa / ventana |
| **F10** | pack HD sí/no, con un fundido (para comparar con la imagen original); una burbuja lo confirma |
| **F2** | subtítulos visibles / ocultos, en las versiones inglesa, alemana, española y polaca (la francesa siempre los muestra); una burbuja lo confirma. El estado al arrancar se ajusta en F12, pestaña Juego, «Subtítulos (F2)»: *Auto* los muestra cuando el juego no tiene voces (versión española) |
| **Espacio** (mantenido) | muestra las zonas clicables de la sala: salidas en cian, objetos en verde, personajes en rosa, el resto en amarillo (se puede desactivar: launcher o F12); también salta la frase en curso (**Esc**: toda la cinemática) |
| Ratón | como en el juego original: verbos abajo, clic para actuar |

**Mando** (Xbox, PlayStation, Nintendo, Steam Deck, se conecta en cualquier momento). El juego se juega por
completo con el mando:

| Botón (Xbox / Deck) | En el juego | En el menú F12 |
|---|---|---|
| Stick izquierdo | cursor, más o menos rápido según la inclinación | elegir, ajustar |
| Stick derecho | cursor lento, para apuntar | — |
| **A** | clic izquierdo (actuar) | confirmar |
| **B** | clic derecho (verbo siguiente) | volver |
| **Y** (mantenido) | **rueda de verbos**: apunta a un verbo con el stick, suelta Y para elegirlo (B cancela) | — |
| **X** o **LT** (mantenidos) | como Espacio: zonas clicables, frase saltada | X: eliminar una partida |
| **LB** / **RB** | cursor en las casillas del inventario y sus flechas | pestaña anterior / siguiente |
| **Start** (☰) | menú F12 | cerrar el menú |
| **Select** (⧉) | Esc; **mantenido: tarjeta de ayuda de los botones** | — |
| Cruceta arriba | pantalla completa o ventana (F11) | elegir, ajustar |
| Cruceta abajo | subtítulos (F2, versiones EN, DE, ES, PL) | elegir, ajustar |
| Cruceta derecha | pack HD activado o no (F10) | ajustar |

La tarjeta de ayuda también aparece 5 segundos al conectar el primer mando. Los nombres de los botones siguen al
mando: Cruz, Círculo, Cuadrado, Triángulo, L1, R1 en PlayStation; A, B, X, Y, L, R, +, − en Nintendo. La versión
francesa no tiene F2: siempre muestra el texto de las frases, con la voz.

El menú F12 guarda sus cambios al cerrarse. El juego guarda
y carga con su propio menú, como en 1996.

## 10. Una imagen bonita en pantalla grande

El juego siempre dibuja su imagen en 320×200; la tarjeta gráfica la amplía después con un filtro:

<p align="center"><img src="images/filtres-en.jpg" alt="Comparación de los filtros Nítido, Suavizado, xBR, CRT y del pack HD" width="900"></p>

| Filtro | Aspecto | Consejo |
|---|---|---|
| **Nítido** (`nearest`) | píxeles en bruto | fiel, muy «pixel art» |
| **Suavizado** (`smooth`) | píxeles limpios, bordes suavizados | el mejor compromiso para los puristas |
| **xBR** | contornos redibujados, aspecto «dibujado» | muy bonito en pantallas 1440p o 4K |
| **CRT** | pantalla de tubo simulada | nostalgia; no muestra el pack HD |

- **Formato 4:3**: la imagen original se hizo para una pantalla 4:3 (píxeles más altos que anchos).
  Déjalo activado para unas proporciones correctas; desactívalo para tener píxeles cuadrados.
- **Pantalla completa** usa la resolución del escritorio, sin cambiar el modo de vídeo. La imagen se
  centra con bandas negras a los lados.
- **Sincronización vertical** elimina el tearing si lo ves.
- En una pantalla 1080p, 1440p o 4K, prueba **xBR** o **Suavizado**, con el **pack HD** activado.

En la Steam Deck, el filtro por defecto es **Suavizado**; en una Raspberry Pi, **xBR** es algo lento.

## 11. Pack de fondos HD

> 🎨 **Tutorial completo (en inglés): [HD textures](TEXTURES.en.md)**: instalar Upscayl, exportar los
> fondos, ampliarlos con la herramienta que prefieras, retocarlos a mano, solución de problemas.

El pack HD sustituye en pantalla los fondos de las salas (320×200) por imágenes de alta definición
y, si el pack los incluye, a Bud, los personajes, los objetos y el cursor
([sprites HD](TEXTURES.en.md#i-hd-characters-and-objects-sprites)). La barra de acciones (verbos y
fondo) también pasa a HD; los textos siguen siendo los del juego. Las imágenes se crean **en tu PC a
partir de tu copia**: no se descarga ni se distribuye nada.

> ⚠️ **Por ahora: fondos HD sí, sprites HD no.** Los fondos HD se ven bien, pero los personajes y
> objetos HD (sprites) todavía fallan: imágenes cortadas, algunos personajes no aparecen. Se
> recomienda jugar con un pack HD **con «Personajes y objetos» desmarcado** (en el launcher, o en el
> juego con F12).

> 🐍 **Crear un pack todavía necesita Python 3**, además de Upscayl: en Windows,
> [python.org](https://www.python.org/downloads/) (casilla «Add python.exe to PATH» marcada); en Linux, `python3`,
> casi siempre ya presente. Sin Python, los botones **Crear el pack** y **Exportar las imágenes originales** están
> en gris, con una frase que lo explica. **Jugar con un pack ya hecho no necesita Python.** Windows, Linux, Steam
> Deck, Raspberry Pi: cómo hacerlo en cada máquina, en
> [texturas HD, según tu máquina](TEXTURES.en.md#2-depending-on-your-machine).

<p align="center"><img src="images/launcher-es-carte-mods.jpg" alt="Tarjeta Mods y fondos HD" width="900"></p>

### Con Upscayl (lo más fácil)

1. Instala [Upscayl](https://upscayl.org) ([paso a paso](TEXTURES.en.md#1-install-upscayl)). Mientras
   falte, el launcher muestra un recuadro amarillo «Upscayl no está instalado».
2. En el launcher, tarjeta **Mods y fondos HD**, «Crear un pack HD con Upscayl»: elige un modelo,
   deja marcados **Fondos**, **Cinemáticas** y **Barra de acciones** y luego **Crear el pack**. Las
   148 imágenes (122 fondos, 24 imágenes de cinemáticas, la barra de acciones) se amplían ×4 en
   unos minutos. **Personajes y objetos** (experimental, desmarcado por defecto) añade varios miles
   de imágenes y tarda bastante más. Todo va a `mods\hd_upscayl` (o `mods\hd_upscayl_<modelo>`), con
   **un solo modelo para todo el pack**. Desmarca **Mismo modelo para todo** para elegir un modelo
   por parte (pack compuesto, en `mods\hd_perso`). El botón **Detener** (al lado, o en la barra
   inferior) interrumpe la creación; **Reparar** rehace después las imágenes vacías. Para un pack de
   fondos que ya existe: botón **+ sprites HD** en su línea. Las 24 imágenes fijas de las cinemáticas
   (pirámide, mapas, periódicos…) se crean con los fondos. **Cierra los juegos y aplicaciones 3D
   durante la creación**: Upscayl carga mucho la tarjeta gráfica. Si faltan imágenes tras un cuelgue,
   botón **Reparar** en la línea del pack.
3. Comprueba que **Activar los mods**, **Pack HD** y **Fondos** estén marcados (por ahora,
   desmarca **Personajes y objetos**: ver el recuadro de arriba) y juega. Cada casilla se puede
   desactivar por separado, también en el juego con F12.

**Un pack por versión del juego**: las imágenes no son las mismas de una versión a otra (textos
dibujados en los fondos, periódicos, mapas, barra de acciones: de 28 imágenes en inglés a casi 80 en
alemán y polaco). Así que un pack solo sirve para la versión de la que viene: el launcher lo atenúa
con otro juego («otra versión del juego») y crea los packs de las demás versiones en su propia
carpeta (`hd_upscayl_es`…).

Los modelos dan aspectos distintos; puedes crear varios y cambiar con la casilla de cada mod:

| Modelo | Aspecto |
|---|---|
| `digital-art-4x` (por defecto) | colores planos limpios, contornos nítidos: encaja con el estilo de dibujo animado del juego |
| `high-fidelity-4x` | cercano al original, conserva el tramado de píxeles |
| `remacri-4x` | nítido y detallado, pensado más bien para fotos |
| `ultrasharp-4x` | muy nítido, puede acentuar los defectos |
| `ultramix-balanced-4x` | compromiso más suave |
| `upscayl-lite-4x`, `upscayl-standard-4x` | uso general; «lite» es más rápido |

Línea de comandos: `python tools\hd_export.py C:\Juegos\TUCKER mods\hd_upscayl\hd --upscayl [MODELO]`.

**En Linux**, la carpeta de mods es `~/.local/share/DoubleTroubleRecomp/mods/`. Un pack hecho en otra máquina se
copia ahí tal cual (la carpeta entera, por ejemplo `hd_upscayl`), si viene de la misma versión del juego.

### Con la herramienta que prefieras

1. Launcher: **Exportar las imágenes originales** (una ventana resume lo que va a pasar; **Detener**
   interrumpe la exportación). Los fondos (PNG 320×200) van a `mods\_decors_originaux` (el `_` hace
   que el juego ignore esa carpeta), y después los personajes y objetos a sus subcarpetas `SHEETS` y
   `SPRITES` (2-3 minutos). La carpeta se abre al terminar.
2. Amplíalas con lo que quieras: Upscayl, chaiNNer, waifu2x, Topaz, retoque a mano…
3. Launcher: escribe un nombre y luego **Nuevo mod**. Se crea la carpeta `mods\<nombre>\hd\` y se
   abre.
4. Deja allí las imágenes ampliadas **con el mismo nombre y subcarpeta** (`LOC01.png`,
   `SHEETS\BUD_1.png`, `SPRITES\A01_04.png`) y luego **Actualizar**.

Reglas de las imágenes:

- el mismo encuadre que el original: toda la imagen 320×200, parte inferior incluida;
- cualquier tamaño en proporción 16:10: 1280×800 (×4) es una buena elección, 2560×1600 también vale;
- todas las piezas de una sala (`LOC03A`, `LOC03B`…) tienen el mismo tamaño;
- PNG RGB o RGBA (el alfa se ignora), sin entrelazado;
- un pack parcial funciona: un fondo sin PNG se queda en 320×200.

Paso a paso, retoque y solución de problemas: [TEXTURES.en.md](TEXTURES.en.md). Detalles técnicos:
[MODS.en.md](MODS.en.md).

## 12. Mods

Un mod es una carpeta dentro de `mods\`, en la raíz del proyecto:

```
mods\
  mi_mod\
    mod.ini        nombre, autor, descripción (los muestra el launcher)
    hd\            fondos HD (LOC01.png…), sprites HD (SHEETS\, SPRITES\)
    files\         archivos del juego sustituidos (mismo nombre y ruta que en el CD)
```

- Los mods se aplican por orden alfabético; para un mismo archivo, gana el último. Pon delante
  `10_`, `20_` para fijar el orden.
- Una carpeta cuyo nombre empieza por `_` o `.` se ignora.
- En el launcher, cada mod tiene su casilla; **Activar los mods** los desactiva todos. Los cambios
  en los mods se aplican en el siguiente inicio; el pack HD también se puede ajustar en el juego con
  F12, y F10 lo activa o desactiva.

`mod.ini`:

```ini
[mod]
name=Mi mod
author=Yo
description=Lo que hace el mod
```

Formato completo: [MODS.en.md](MODS.en.md).

En Linux, la carpeta de mods es `~/.local/share/DoubleTroubleRecomp/mods/`.

## 13. Partidas guardadas

Las partidas se guardan en la carpeta `saves\` del proyecto (`SAVEGM.01`, `SAVEGM.02`… y
`NOFILES.DTA`). La tarjeta **Partidas guardadas** del launcher las enumera con una miniatura del
lugar y la fecha:

<p align="center"><img src="images/launcher-es-carte-sauvegardes.jpg" alt="Tarjeta Partidas guardadas" width="900"></p>

También permite:

- **eliminar** una partida: se guarda una copia, y las partidas siguientes se renumeran como el juego
  espera;
- hacer una **copia de seguridad** de todas las partidas (`saves\backups\`);
- **restaurar** una copia: las partidas actuales se copian antes;
- **abrir la carpeta**;
- **jugar** una partida: el botón amarillo lanza el juego directamente en esa partida.

**Guardado automático**: el juego también guarda por sí solo al salir de cada lugar, en `SAVEGM.99`,
aparte de tus partidas (nunca las sustituye). Aparece arriba de la tarjeta, enmarcado en amarillo,
con su botón **Jugar**. **Continuar mi partida** lo elige cuando es más reciente que tu última
partida. Una casilla de la tarjeta (o F12, pestaña Juego) lo desactiva. La ranura `SAVEGM.98` la usa el
botón **Volver a jugar** de los informes de errores.

**Partidas del menú F12**: en el juego, F12, pestaña Juego, **Guardar la partida**
crea una partida nueva cada vez, sin límite y sin sobrescribir nada, junto con una imagen
del juego en ese momento. La tarjeta **Partidas del menú F12** del launcher las enumera (las más
recientes primero) con esa imagen, el lugar y la fecha: **Jugar** lanza el juego en ella,
**Eliminar** mueve el archivo a la papelera tras una confirmación. Se guardan en
`%APPDATA%\DoubleTroubleRecomp\parties` (`parties\es`… para las demás versiones del juego), aparte de las partidas del juego original; para cargar una,
el launcher (como el menú F12) pasa por la ranura reservada `SAVEGM.97`.

**Cada versión del juego, sus partidas**: cada versión tiene su carpeta, para que ninguna sobrescriba
las partidas de otra: `saves\` para la francesa, `saves_en\`, `saves_de\`, `saves_es\`,
`saves_pl\` para las demás. El launcher muestra las del juego elegido. Las de las otras versiones
están en la sección plegada **Partidas de otras versiones**: **Jugar** lanza el juego en ella sin
copiarla, **Copiar aquí** la añade a tus partidas con un número nuevo (no se sobrescribe nada). Una
partida de otra versión se carga; el juego solo puede mostrar antes el título del capítulo.

La carga al arrancar (ese botón y **Continuar mi partida**) necesita un motor que conozca la opción
`--charger`: si el juego compilado es más antiguo, el launcher te lo dice; basta con recompilarlo
después de actualizar el proyecto.

Estas acciones están bloqueadas mientras el juego está abierto. Para conservar tus partidas, haz una
copia de la carpeta `saves\`.

En Linux, las partidas guardadas están en `~/.local/share/DoubleTroubleRecomp/saves/` (`saves_en/`… para las
demás versiones), y las del menú F12 en `~/.config/DoubleTroubleRecomp/parties`.

## 14. Compilar desde el código fuente

Para desarrolladores, o para seguir el proyecto día a día. Obtén el código con Git:

```powershell
git clone https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp.git
cd DoubleTroubleRecomp
```

(Réplica: `https://github.com/Linkatplug/DoubleTroubleRecomp.git`.)

**Windows, con zig (sin MSVC ni Python)**:

| Qué | Dónde | Cómo |
|---|---|---|
| zig 0.14.1 | `third_party\zig\zig.exe` | [ziglang.org/download](https://ziglang.org/download/), archivo `zig-x86_64-windows-0.14.1.zip`, descomprimido y renombrado `zig` |
| SDL2 2.32.10 | `third_party\SDL2-2.32.10\` | archivo [`SDL2-devel-2.32.10-VC.zip`](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10), descomprimido en `third_party\` |
| el traductor `dtr-recomp` | `recomp\target\release\dtr-recomp.exe` | [Rust](https://rustup.rs/), luego `cargo build --release` en `recomp\` |

```powershell
.\build_zig.bat C:\Juegos\TUCKER     # traduce y luego compila
.\build_zig.bat nogen [VER]          # recompila sin volver a traducir (VER: fr por defecto, en, de, es, pl)
```

**Windows, con MSVC**: Visual Studio Build Tools 2022 («Desarrollo para el escritorio con C++»), Python 3.12
(casilla PATH marcada) con `python -m pip install capstone`, y SDL2 como arriba. Mismos argumentos:
`.\build.bat C:\Juegos\TUCKER`, `.\build.bat nogen [VER]`. Las dos vías dan las mismas imágenes, píxel a píxel.

**Linux**:

```sh
sh build_zig.sh /ruta/TUCKER     # zig (third_party/zig-linux o PATH), cabeceras SDL2, dtr-recomp
make gen CD=/ruta/TUCKER         # o gcc, make, libsdl2-dev, Python y capstone
```

**Resultado**: `build\tucker.exe` (`build/tucker` en Linux) para la versión francesa, `build_en\`, `build_de\`…
para las demás, y `tucker_headless`, sin pantalla, para las pruebas. Para jugar:

```powershell
.\build\tucker.exe --cd C:\Juegos\TUCKER --son
```

Las opciones principales (`--cd`, `--saves`, `--son`, `--sans-intro`, `--charger N`, `--plein`,
`--resolution AxA`, `--filtre`, `--sans-mods`, `--sans-hd`, `-v`) se describen en
[SETTINGS.en.md](SETTINGS.en.md). Las opciones de pantalla solo valen para la sesión; los ajustes duraderos están
en `settings.ini`.

**El launcher** se compila con Rust: `cargo build --release` en `launcher\`, luego
`launcher\target\release\DoubleTroubleLauncher.exe` (en Linux, `launcher/target/release/DoubleTroubleLauncher`).
Encuentra solo zig, el traductor y SDL2 en el proyecto, y MSVC si está instalado. En Linux, para un launcher que
también funcione en sistemas más antiguos (glibc 2.28), enlázalo con zig:
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=$PWD/../tools/zig_linker.sh cargo build --release`.

## 15. Cómo funciona

```
TUCKER.EXE / INTRO.EXE  (tu copia, formato LE para DOS/4GW)
        │  dtr-recomp (Rust): desensamblado (Capstone), una función C por función x86
        ▼
build/gen_*/*.c  +  runtime/ (procesador, FPU, DOS, VGA, sonido, menú, mods, pack HD)
        │  zig (incluido), o MSVC, gcc
        ▼
build/tucker.exe  ── SDL2 (ventana, teclado, ratón, mando, sonido) + OpenGL u OpenGL ES (filtros, fondos HD)
```

- **Recompilación estática**: cada instrucción x86 se convierte en C que actúa sobre un procesador emulado
  (registros, pila, indicadores). Se conserva el comportamiento original, a la velocidad de un programa nativo.
- **Runtime**: sustituye lo que el juego esperaba de DOS y del PC de 1996: memoria DOS/4GW, archivos,
  temporizador, tarjeta VGA, tarjeta de sonido (controlador AIL emulado).
- **Sustituciones**: algunas funciones del juego están reescritas a mano en C (`runtime/overrides.c`). Por ahí
  pasan el sonido moderno, la imagen, el mando, los mods y el pack HD.
- **Legal**: el repositorio y los archivos publicados no contienen ningún archivo del juego ni código generado a
  partir de sus ejecutables. Todo eso se produce en tu máquina, en `build\` y `mods\`.

Hoja de ruta: [ROADMAP.en.md](ROADMAP.en.md).

## 16. Solución de problemas

| Problema | Solución |
|---|---|
| **«Juego no encontrado»** | La carpeta elegida debe contener `TUCKER.EXE` e `INTRO.EXE`, o una subcarpeta `TUCKER` que los contenga. Un archivo `.zip`, `.rar` o `.7z` hay que descomprimirlo antes. |
| **«Windows protegió su PC»** | El launcher no está firmado: **Más información**, luego **Ejecutar de todas formas**. |
| **Requisitos en rojo (zig, traductor o SDL2)** | El archivo no se descomprimió entero, o un antivirus quitó un archivo. Vuelve a descomprimir todo el zip, fuera de OneDrive. |
| **La compilación falla** | Abre el **Registro**, luego **Copiar**, y adjunta el texto a tu informe (sin launcher: `build\compilation_<versión>.log`; en Linux: `~/.local/share/DoubleTroubleRecomp/compilation.log`). **Generar y compilar** empieza de cero. |
| **La primera compilación es larga** | Es normal: alrededor de un minuto, una sola vez. Las siguientes tardan unos segundos. |
| **Linux: la AppImage no se abre** | Hazla ejecutable ([sección 6](#6-linux-pc)). «Formato de ejecutable incorrecto»: no es el archivo de la máquina (`x86_64` o `aarch64`, ver `uname -m`). |
| **Linux: ninguna ventana para elegir la carpeta** | No están ni zenity ni kdialog: escribe la ruta en la casilla del launcher, o inicia la AppImage en un terminal con `--cd /ruta/TUCKER`. |
| **Linux: el launcher no se abre** | La AppImage pasa entonces al modo directo e inicia el juego. La causa está en `~/.local/share/DoubleTroubleRecomp/launcher.log`. `--sans-launcher` evita intentarlo. |
| **Linux: faltan SDL2 u OpenGL** | Acepta la instalación que propone la AppImage o el launcher, o ejecuta tú mismo el comando que muestra. |
| **Mensajes de la AppImage o del `.bat` en otro idioma** | Siguen el idioma del sistema. `--langue es` (o `fr`, `en`, `de`, `pl`) lo cambia y lo recuerda. |
| **«Ni OpenGL 3.3 ni OpenGL ES 3.0»** | La tarjeta gráfica o su controlador es demasiado antiguo. Actualiza el controlador; en Linux, instala los controladores Mesa de tu distribución. |
| **No hay sonido** | Marca **Sonido** en el launcher (opción `--son`) y revisa los volúmenes (F12). |
| **Pantalla negra o el juego no se abre** | Actualiza el controlador gráfico. Marca **Registro detallado** y vuelve a iniciar: el registro del launcher muestra la causa (en Linux: `jeu.log`). |
| **«jeu terminé, code 0»** | Es una salida normal (has salido del juego). |
| **No hay fondos HD** | Comprueba **Activar los mods**, **Pack HD**, **Fondos** y la casilla del mod; el filtro **CRT** siempre muestra los fondos originales. |
| **«Crear el pack» está en gris** | Hace falta Python 3 ([sección 11](#11-pack-de-fondos-hd)) y Upscayl, y un juego encontrado. |
| **Imagen demasiado pequeña / grande** | Resolución de la ventana en el launcher o F12, o pantalla completa (F11). |
| **Ajustes raros** | Borra `settings.ini` (`%APPDATA%\DoubleTroubleRecomp\`, en Linux `~/.config/DoubleTroubleRecomp/`): el juego vuelve a los valores por defecto. |
| **Versión antigua v0.1.0: Python o MSVC no encontrado** | Pasa a la última versión, que no los necesita. |

Para informar de un problema: en el juego, **F12 → Reportar fallo**. Elige el
tipo de error, añade un comentario si quieres y luego **Guardar informe**. El
juego crea una carpeta con una captura de pantalla, el estado del juego en ese momento y tus ajustes
(no se envía nada). Si se cuelga, escribe un informe por sí solo (casilla **Rapport automatique si le
jeu plante**).

En el launcher, la tarjeta **Informes de errores** (bajo Partidas guardadas) enumera los últimos
informes:

<p align="center"><img src="images/launcher-es-carte-rapports.jpg" alt="Tarjeta Informes de errores" width="720"></p>

- **Volver a jugar** relanza el juego en la partida del informe, en el momento del error;
- **Informar** abre el formulario de errores del proyecto en GitHub, ya rellenado con el informe
  (tipo, comentario, lugar, versión), y muestra su zip en el Explorador: arrastra el zip al
  formulario, revísalo, añade tu versión de Windows y tu tarjeta gráfica y publícalo;
- **Zip** crea un zip para adjuntar a tu mensaje;
- **Abrir** muestra la carpeta;
- **Eliminar** mueve el informe a la papelera.

No se envía nada solo: publicar la incidencia requiere una cuenta de GitHub (gratuita), lo que evita
el spam. Sin el launcher, abre
[una nueva incidencia](https://github.com/Linkatplug/DoubleTroubleRecomp/issues/new?template=bug.yml),
rellena el formulario y arrastra dentro el zip del informe (clic derecho en su carpeta →
*Comprimir*). El contenido de la carpeta se detalla en [SETTINGS.en.md](SETTINGS.en.md#bug-reports).

## 17. Actualizar, desinstalar

**Actualizar (zip o AppImage)**: descarga la nueva versión de la página de
[versiones publicadas](https://github.com/Linkatplug/DoubleTroubleRecomp/releases). La tarjeta
**Actualizaciones** del launcher muestra la versión instalada y un enlace a esa página.
- **Windows**: descomprime el nuevo zip en una carpeta nueva y copia en ella tus carpetas `saves\` (y
  `saves_en\`…) y `mods\`. El juego se recompila en el primer inicio. Los ajustes, en
  `%APPDATA%\DoubleTroubleRecomp`, se conservan.
- **Linux**: sustituye la AppImage. Recompila sola cuando cambia su versión; partidas, mods y ajustes se
  conservan (están en tu carpeta personal).

**Actualizar un proyecto obtenido con `git clone`**: el launcher mira al iniciarse si hay novedades en la rama
`main` del repositorio (tarjeta **Actualizaciones**, casilla **Comprobar al iniciar**). Dice qué ha cambiado: el
launcher, el motor del juego o solo la documentación.

1. **Actualizar** trae las novedades (`git pull`);
2. si cambió el launcher: **Recompilar el launcher** (uno o dos minutos, hace falta Rust), luego **Reiniciar el
   launcher**;
3. si cambió el motor del juego: **Recompilar el juego**.

No debe haberse modificado a mano ningún archivo seguido. Si no, a mano:

```powershell
git pull
cd launcher
cargo build --release
```

Luego, en el launcher: **Configurar → Generar y compilar**.

**Desinstalar**:
- **Windows**: borra la carpeta del proyecto (guarda `saves\` y `mods\` si te importan) y la carpeta
  `%APPDATA%\DoubleTroubleRecomp`. Upscayl y Python, si los instalaste, se desinstalan desde
  *Configuración → Aplicaciones*.
- **Linux**: borra la AppImage, luego `~/.local/share/DoubleTroubleRecomp` (juego compilado, partidas, mods) y
  `~/.config/DoubleTroubleRecomp` (ajustes).
