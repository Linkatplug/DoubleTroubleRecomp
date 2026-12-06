<p align="center"><img src="images/title-guide.png" alt="Guía completa: instalar, compilar, jugar en 4K"></p>

# Guía completa: instalar, compilar y jugar

🇫🇷 [Français](GUIDE.md) · 🇺🇸 [English](GUIDE.en.md) · 🇩🇪 [Deutsch](GUIDE.de.md) · 🇪🇸 **Español** · 🇵🇱 [Polski](GUIDE.pl.md)

Esta guía parte de un PC con Windows sin nada instalado y te lleva hasta el juego en pantalla
completa, con filtros, pack HD y mods. Calcula una media hora, sobre todo por las descargas.

> ℹ️ Los documentos técnicos (ajustes, mods, texturas HD, hoja de ruta) solo existen en francés e
> inglés: los enlaces de abajo llevan a la versión inglesa.

## ⚡ En resumen

| Paso | Qué | Detalles |
|:---:|---|---|
| **1** | Instalar Build Tools 2022 (C++), Python 3.12 (casilla PATH) y Rust | [sección 2](#2-instalar-las-herramientas) |
| **2** | Obtener el proyecto: `git clone` o ZIP | [sección 3](#3-obtener-el-proyecto) |
| **3** | Compilar y abrir el launcher: `cargo build --release` | [sección 5](#5-con-el-launcher-recomendado) |
| **4** | En el launcher: elegir el juego y luego **Generar y compilar** | [sección 5](#primera-configuración) |
| **5** | ¡**JUGAR**! Después, si quieres, crear el pack HD | [secciones 8 y 9](#8-una-imagen-bonita-en-pantalla-grande) |

- [1. Lo que necesitas](#1-lo-que-necesitas)
- [2. Instalar las herramientas](#2-instalar-las-herramientas)
- [3. Obtener el proyecto](#3-obtener-el-proyecto)
- [4. Preparar el juego original](#4-preparar-el-juego-original)
- [5. Con el launcher (recomendado)](#5-con-el-launcher-recomendado)
- [6. Sin el launcher (línea de comandos)](#6-sin-el-launcher-línea-de-comandos)
- [7. En el juego](#7-en-el-juego)
- [8. Una imagen bonita en pantalla grande](#8-una-imagen-bonita-en-pantalla-grande)
- [9. Pack de fondos HD](#9-pack-de-fondos-hd)
- [10. Mods](#10-mods)
- [11. Partidas guardadas](#11-partidas-guardadas)
- [12. Cómo funciona](#12-cómo-funciona)
- [13. Solución de problemas](#13-solución-de-problemas)
- [14. Actualizar, desinstalar](#14-actualizar-desinstalar)

---

## 1. Lo que necesitas

| | |
|---|---|
| **El juego original** | *Bud Tucker in Double Trouble* (Merit Studios, 1996): el CD, su imagen `.iso` o una copia de sus archivos, **versión francesa** (ver [§ 4](#4-preparar-el-juego-original)). El proyecto **no** incluye ningún archivo del juego. |
| **Sistema** | Windows 10 u 11, 64 bits. |
| **Gráficos** | Compatible con OpenGL 3.3: cualquier tarjeta o chip gráfico de los últimos diez años. |
| **Disco** | Unos 8 GB para las herramientas (sobre todo Visual Studio Build Tools), 700 MB para el proyecto compilado con el launcher y unos 350 MB por cada pack HD. |

El juego no se emula: su código se traduce a C y se compila en tu PC, por eso necesitas un
compilador. La traducción se hace **a partir de tu propia copia**: nada del juego pasa por Internet.

## 2. Instalar las herramientas

Instálalas en este orden. Haz doble clic en cada instalador y deja las opciones por defecto, salvo
que se indique lo contrario.

| Herramienta | Para qué | Dónde |
|---|---|---|
| **Visual Studio Build Tools 2022** | El compilador C de Microsoft (MSVC). Rust también lo usa. | [visualstudio.microsoft.com/downloads](https://visualstudio.microsoft.com/downloads/), sección «Tools for Visual Studio» |
| **Python 3.12** | Ejecuta el traductor x86 → C (`tools/recomp.py`). | [python.org/downloads](https://www.python.org/downloads/) |
| **Rust** | Compila el launcher. | [rustup.rs](https://rustup.rs/) (`rustup-init.exe`) |
| **Git** *(opcional)* | Para obtener el proyecto y actualizarlo. | [git-scm.com](https://git-scm.com/download/win) |
| **Upscayl** *(opcional)* | Para crear el pack HD (fondos, personajes y objetos) en un clic. No viene con el proyecto: instálalo si quieres el pack HD ([detalles](TEXTURES.en.md#1-install-upscayl)). | [upscayl.org](https://upscayl.org) |

Ten cuidado con:

- **Build Tools**: en el instalador, marca la carga de trabajo **«Desarrollo para el escritorio con
  C++»** («Desktop development with C++»). Incluye MSVC v143 y el SDK de Windows. No hace falta nada
  más.
- **Python**: en la primera pantalla, marca **«Add python.exe to PATH»**. Sin eso, ni el launcher ni
  `build.bat` encuentran Python. El módulo `capstone` se puede instalar después con un clic desde el
  launcher (o con `python -m pip install capstone`).
- **Rust**: `rustup-init.exe` propone la instalación por defecto (tecla **1**, Intro). Comprueba que
  las Build Tools estén presentes: instálalas antes.
- **SDL2** (la biblioteca de ventana, teclado y sonido) no necesita instalación manual: el launcher
  la descarga en el proyecto.

Después de instalar, **cierra y vuelve a abrir** tus ventanas de PowerShell para que vean los nuevos
programas.

## 3. Obtener el proyecto

Con Git, en PowerShell, donde quieras:

```powershell
git clone https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp.git
cd DoubleTroubleRecomp
```

Sin Git: en la página del repositorio, usa el botón **Download** (o *Code → ZIP*) y descomprime el
archivo. Evita las carpetas sincronizadas (OneDrive): allí la compilación es lenta.

## 4. Preparar el juego original

> 💿 **Versión compatible por ahora: el CD francés, como imagen ISO**, la de [esta página de Abandonware France](https://www.abandonware-france.org/ltf_abandon/ltf_jeu.php?id=662&fic=liens) (sección «Version ISO», allí se explica todo). Cómo comprobarlo: `TUCKER\TUCKER.EXE` ocupa **284 677 bytes**. Las versiones inglesa, alemana, española y polaca las reconoce el launcher y se compilan, pero aún están en pruebas (la española no tiene voces: sus frases se quedan en pantalla el tiempo de leerlas) ([detalles](TECHNIQUE.en.md#7-game-versions)). Las versiones inglesa (EE. UU.), alemana, española y polaca están en [esta página de MyAbandonware](https://www.myabandonware.com/game/bud-tucker-in-double-trouble-bov#downloads). **Un archivo comprimido (`.zip`, `.rar`, `.7z`) no funciona tal cual: descomprímelo primero** (clic derecho → *Extraer todo*, o 7-Zip). Solo una imagen `.iso` se usa directamente.

El proyecto necesita la carpeta que contiene **`TUCKER.EXE`** e **`INTRO.EXE`**, junto con los
demás archivos del CD (imágenes, sonidos, vídeos). Tres opciones:

1. **Una copia en el disco (recomendado)**: copia la carpeta `TUCKER` del CD, por ejemplo en
   `C:\Juegos\TUCKER`. No necesitarás el CD para jugar.
2. **El CD en el lector**: elige la unidad, por ejemplo `D:\`. El launcher encuentra solo la
   subcarpeta `TUCKER`. El CD debe quedarse en el lector mientras juegas.
3. **Una imagen `.iso`**: el launcher la monta automáticamente en cada inicio (Windows lo hace sin
   software adicional). Un archivo `.zip`, `.rar` o `.7z` no se abre así: descomprímelo primero y
   luego elige la imagen `.iso` o la carpeta `TUCKER` que contiene.

*Avanzado*: si también tienes la carpeta `C:\TUCKER` creada por la instalación DOS original, puedes
indicarla en el launcher («Avanzado: carpeta de instalación»). Es opcional: si no, el juego lo lee
todo del CD o de su copia.

## 5. Con el launcher (recomendado)

### Compilar y abrir el launcher

Una sola vez, en PowerShell, desde la carpeta del proyecto:

```powershell
cd launcher
cargo build --release
.\target\release\DoubleTroubleLauncher.exe
```

La primera compilación descarga las bibliotecas de Rust y tarda unos minutos. Después, ejecuta
directamente `launcher\target\release\DoubleTroubleLauncher.exe` (puedes crear un acceso directo en
el escritorio).

El launcher habla 5 idiomas: francés, inglés, alemán, español y polaco. Se elige arriba a la derecha,
en el menú **Language** (con bandera). La música del launcher sigue al idioma: cada idioma tiene su
versión de la canción principal.

### Primera configuración

En el primer inicio se abre la configuración, en tres pasos. A la izquierda, los pasos; a la derecha,
el juego, que todavía no se puede lanzar:

<p align="center"><img src="images/launcher-es-1-premier-lancement.jpg" alt="Primer inicio: el juego todavía no se ha encontrado" width="900"></p>

1. **Juego original**: **Carpeta…** (copia o lector de CD) o **Imagen ISO…**. El punto verde «Juego
   encontrado» confirma que `TUCKER.EXE` e `INTRO.EXE` están ahí.
2. **Requisitos**: se comprueban Python, capstone, MSVC y SDL2.
   - falta capstone: **Instalar (pip)**;
   - falta SDL2: **Descargar** (archivo oficial SDL 2.32.10, descomprimido en `third_party\`);
   - Python o MSVC no encontrado: vuelve al [paso 2](#2-instalar-las-herramientas) y luego **Comprobar**.
3. **Compilación**:
   - **Versión del juego**: el idioma de tu CD, detectado solo a partir de `TUCKER.EXE` e
     `INTRO.EXE` (francesa, inglesa, alemana, española o polaca). Cada versión se compila en su
     propia carpeta: `build\` para la francesa, `build_en\`, `build_de\`… para las demás, y
     **JUGAR** lanza la del juego elegido. Un `TUCKER.EXE` desconocido se señala en rojo.
   - **Generar y compilar**: el launcher traduce `TUCKER.EXE` e `INTRO.EXE` a C (unas 1500
     funciones) y luego compila. Tarda de uno a cinco minutos; el **Registro** muestra el progreso.
     Al final: «Juego compilado».

**Solo recompilar** sirve para las actualizaciones del proyecto que solo tocan el runtime: no vuelve
a generar el C.

Todo está en verde una vez hechos los tres pasos:

<p align="center"><img src="images/launcher-es-2-configuration.jpg" alt="Configuración terminada: juego encontrado, requisitos presentes, juego compilado" width="900"></p>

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
en un lado aparece en el otro (archivo `%APPDATA%\DoubleTroubleRecomp\settings.ini`).

Otras tarjetas de la página principal:

- **Vista previa**: una vista previa de un fondo con el filtro elegido, calculada como en el juego.
  Con un pack HD activo, la vista previa muestra el fondo HD (distintivo «HD»). Los fondos cambian
  cada 7 segundos.
  - **Zoom ×4**: marcado, un detalle al tamaño de una ventana de 1280 píxeles de ancho; desmarcado,
    la imagen entera.
  - **Comparar**: el original (píxeles en bruto) a la izquierda, la imagen del juego (filtro o HD) a
    la derecha. Arrastra la línea amarilla, o haz clic en la imagen para colocarla.

<p align="center"><img src="images/launcher-es-carte-apercu.jpg" alt="Vista previa de los filtros" width="900"></p>

- **Partidas guardadas**: ver la [sección 11](#11-partidas-guardadas).
- **Mods y fondos HD**: ver las [secciones 9](#9-pack-de-fondos-hd) y [10](#10-mods).

El launcher guarda sus propias opciones (idioma, carpeta del juego, opciones, tamaño de la ventana)
en `%APPDATA%\DoubleTroubleRecomp\launcher.ini`.

## 6. Sin el launcher (línea de comandos)

Para los amantes del terminal. Mismos requisitos; instala SDL2 a mano: archivo
[`SDL2-devel-2.32.10-VC.zip`](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10),
descomprimido de forma que exista `third_party\SDL2-2.32.10\include\SDL.h`.

```powershell
python -m pip install capstone
.\build.bat C:\Juegos\TUCKER
```

`build.bat` encuentra solo las Build Tools 2022 instaladas en la ubicación por defecto. Variantes:

| Comando | Efecto |
|---|---|
| `build.bat CARPETA` | genera el C a partir de `CARPETA\TUCKER.EXE` e `INTRO.EXE` y luego compila |
| `build.bat` | lo mismo, usando la variable `TUCKER_CD`, si no `..\extracted\iso\TUCKER` |
| `build.bat nogen` | recompila sin volver a generar el C |

Resultado: `build\tucker.exe`. Para jugar:

```powershell
.\build\tucker.exe --cd C:\Juegos\TUCKER --hd C:\Juegos\TUCKER --root C:\Juegos --son
```

Opciones principales (los nombres de las opciones están en francés; lista completa en [SETTINGS.en.md](SETTINGS.en.md)):

| Opción | Efecto |
|---|---|
| `--cd CARPETA` | archivos del CD (o de su copia) |
| `--hd CARPETA` | carpeta de instalación DOS `TUCKER` (si no, se reutiliza la carpeta del CD) |
| `--root CARPETA` | raíz de la unidad «C:» que ve el juego (la carpeta padre de `--hd`) |
| `--saves CARPETA` | carpeta de partidas guardadas (por defecto: `saves`) |
| `--son` | activa el sonido |
| `--sans-intro` / `--intro` | salta la intro / reproduce solo la intro |
| `--charger N` | arranca directamente en la partida `SAVEGM.N`, sin la intro (motor reciente, ver sección 11) |
| `--plein`, `--fenetre` | pantalla completa, ventana |
| `--resolution AxA` | ventana de A × A píxeles (por ejemplo `--resolution 1920x1080`); `--echelle N`: antiguo ajuste ×N |
| `--filtre nearest\|smooth\|xbr\|crt` | filtro de imagen |
| `--sans-mods`, `--sans-hd` | sin mods, sin pack HD |
| `-v` | registro detallado |

Las opciones de pantalla solo valen para la sesión; los ajustes permanentes están en `settings.ini`.

## 7. En el juego

| Tecla | Efecto |
|---|---|
| **F12** | menú de ajustes, en tres pestañas: **Sonido** (volumen general, música, voces, efectos), **Imagen** (pantalla completa, tamaño de la ventana, filtro, 4:3, bordes difuminados en pantallas anchas, sincronización, zonas clicables, pack HD: fondos, personajes y objetos, barra de acciones), **Juego** (saltar diálogos con un clic, velocidad de Bud al andar, subtítulos, guardado automático, **Guardar la partida**, partidas guardadas). Abajo: **Reanudar**, **Informar de un error**, **Salir del juego** |
| En el menú F12 | **Tab** / **Mayús+Tab** o **RePág** / **AvPág**: pestaña; **flechas**: elegir y ajustar; **Intro** o **Espacio**: confirmar; **Esc**: volver a la partida |
| **Esc** | cierra el menú F12 (si no, la tecla del juego original) |
| **F11** o **Alt+Intro** | pantalla completa / ventana |
| **F10** | pack HD sí/no, con un fundido (para comparar con la imagen original); una burbuja lo confirma |
| **F2** | subtítulos visibles / ocultos, en las versiones inglesa, alemana, española y polaca (la francesa siempre los muestra); una burbuja lo confirma. El estado al arrancar se ajusta en F12, pestaña Juego, «Subtítulos (F2)»: *Auto* los muestra cuando el juego no tiene voces (versión española) |
| **Espacio** (mantenido) | muestra las zonas clicables de la sala: salidas en cian, objetos en verde, personajes en rosa, el resto en amarillo (se puede desactivar: launcher o F12) |
| Ratón | como en el juego original: verbos abajo, clic para actuar |

El menú F12 guarda sus cambios al cerrarse (el menú en sí está en francés por ahora). El juego guarda
y carga con su propio menú, como en 1996.

## 8. Una imagen bonita en pantalla grande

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

## 9. Pack de fondos HD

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

## 10. Mods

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

## 11. Partidas guardadas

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
partida. Una casilla de la tarjeta (o F12, pestaña Jeu) lo desactiva. La ranura `SAVEGM.98` la usa el
botón **Volver a jugar** de los informes de errores.

**Partidas del menú F12**: en el juego, F12, pestaña Jeu, **Sauvegarder la partie** (guardar la
partida) crea una partida nueva cada vez, sin límite y sin sobrescribir nada, junto con una imagen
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

## 12. Cómo funciona

```
TUCKER.EXE / INTRO.EXE  (tu copia, formato LE para DOS/4GW)
        │  tools/recomp.py: desensamblado (Capstone), una función C por cada función x86
        ▼
build/gen_*/*.c  +  runtime/ (CPU, FPU, DOS, VGA, sonido, menú, mods, pack HD)
        │  MSVC
        ▼
build/tucker.exe  ── SDL2 (ventana, teclado, ratón, sonido) + OpenGL (filtros, fondos HD)
```

- **Recompilación estática**: cada instrucción x86 se convierte en C que actúa sobre una CPU emulada
  (registros, pila, flags). Se conserva el comportamiento original, a la velocidad de un programa
  nativo.
- **Runtime**: sustituye lo que el juego esperaba de DOS y de un PC de 1996: memoria DOS/4GW,
  archivos, temporizador, tarjeta VGA, tarjeta de sonido (controlador AIL emulado).
- **Overrides**: algunas funciones del juego están reescritas a mano en C (`runtime/overrides.c`). El
  sonido moderno, la pantalla, los mods y el pack HD pasan por ahí.
- **Aviso legal**: el repositorio no contiene ningún archivo del juego ni código generado a partir de
  sus ejecutables. Todo eso se produce en tu PC, en `build\` y `mods\`, excluidos del repositorio.

Hoja de ruta (en inglés): [ROADMAP.en.md](ROADMAP.en.md).

## 13. Solución de problemas

| Problema | Solución |
|---|---|
| **«Juego no encontrado»** | La carpeta elegida debe contener `TUCKER.EXE` e `INTRO.EXE`, o una subcarpeta `TUCKER` que los contenga. |
| **Python «no está en el PATH»**, o `python` abre Microsoft Store | Reinstala Python desde python.org con «Add python.exe to PATH» marcado. O desactiva los alias en *Configuración → Aplicaciones → Configuración avanzada de aplicaciones → Alias de ejecución de aplicaciones* (python.exe, python3.exe). Vuelve a abrir el launcher. |
| **MSVC no encontrado** | Instala las Build Tools 2022 con «Desarrollo para el escritorio con C++». Si lo añades después, vuelve a abrir el Visual Studio Installer → **Modificar**. |
| **`cargo build`: `link.exe` no encontrado** | La misma causa: faltan las Build Tools. |
| **`cargo` no encontrado** | Rust no está instalado, o el terminal se abrió antes de instalarlo: vuelve a abrirlo. |
| **Falla la descarga de SDL2** | Descarga `SDL2-devel-2.32.10-VC.zip` a mano y descomprímelo en `third_party\` (debe existir `third_party\SDL2-2.32.10\include\SDL.h`) y luego **Comprobar**. |
| **Falla la compilación** | Abre el **Registro**, luego **Copiar**, y adjunta el texto a tu informe. **Generar y compilar** empieza de cero. |
| **Sin sonido** | Marca **Sonido** en el launcher (opción `--son`) y comprueba los volúmenes (F12). |
| **Pantalla negra o el juego no se abre** | Actualiza el controlador gráfico (se necesita OpenGL 3.3). Marca **Registro detallado** y vuelve a lanzar: el registro del launcher muestra la causa. |
| **«juego terminado, código 0»** | Es una salida normal (has salido del juego). |
| **Sin fondos HD** | Comprueba **Activar los mods**, **Pack HD**, **Fondos** y la casilla del mod; el filtro **CRT** muestra siempre los fondos originales. |
| **Imagen demasiado pequeña / grande** | Resolución de la ventana en el launcher o en F12, o pantalla completa (F11). |
| **Ajustes raros** | Elimina `%APPDATA%\DoubleTroubleRecomp\settings.ini`: el juego vuelve a los valores por defecto. |

Para informar de un problema: en el juego, **F12 → Signaler un bug** (informar de un error). Elige el
tipo de error, añade un comentario si quieres y luego **Écrire le rapport** (escribir el informe). El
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

## 14. Actualizar, desinstalar

**Actualizar**: al arrancar, el launcher mira si hay novedades en la rama `main` del repositorio
(tarjeta **Actualizaciones**, casilla **Comprobar al iniciar**). Dice qué ha cambiado, el launcher,
el motor del juego o solo la documentación: uno puede cambiar sin el otro.

1. **Actualizar** descarga las novedades (`git pull`);
2. si el launcher ha cambiado: **Recompilar el launcher** (uno o dos minutos) y luego **Reiniciar el
   launcher**;
3. si el motor del juego ha cambiado: **Recompilar el juego**.

El proyecto tiene que haberse obtenido con `git clone` (sección 3), sin archivos modificados a mano.
Si no, a mano:

```powershell
git pull
cd launcher
cargo build --release
```

Luego, en el launcher: **Configurar → Generar y compilar**.

**Desinstalar**: elimina la carpeta del proyecto (conserva `saves\` y `mods\` si te importan) y la
carpeta `%APPDATA%\DoubleTroubleRecomp`. Las herramientas (Build Tools, Python, Rust, Upscayl) se
desinstalan desde *Configuración → Aplicaciones*.
