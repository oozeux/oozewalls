# Interfaz gráfica

`crates/oozewalls/src/bin/oozewalls-gui.rs` (egui). Estructura en tres niveles.

## Navegación

La barra lateral se sustituyó por una navegación superior en dos franjas. La galería, la cabecera de colección y la barra inferior no cambian.

| Zona | Contenido |
|---|---|
| Barra superior (68 px) | Marca a la izquierda, cápsula de secciones al centro y acciones a la derecha. |
| Estante (60 px) | Franja horizontal de colecciones bajo la barra. Se muestra u oculta con el botón de carpeta; el estado se guarda en `sidebar_wide` de `config.json`. |
| Colecciones | Cada carpeta de la biblioteca es una tarjeta con portada, nombre y total de fondos. La última tarjeta, «Nueva colección», agrega una carpeta. Clic derecho: quitar de la biblioteca. |
| Galería | Cabecera con imagen de la propia colección, migas de pan y título. Debajo: categorías, filtros, buscador y rejilla de fondos. |
| Barra inferior | Fondo actual y controles de reproducción, volumen y RAM. |

### Método `top_nav`

Reemplaza a `sidebar`. Se llama en `update` después de `now_bar` y antes de `detail`, de modo que el panel de detalle queda bajo la barra. Está dividido en bloques marcados en el código:

| Bloque | Qué hace |
|---|---|
| `BARRA` | Panel superior `nav` con el fondo de la ventana, sin línea separadora. Los márgenes de 26 px coinciden con los del panel central, así la marca, la cápsula y la cabecera de la galería quedan alineadas. |
| `MARCA` | Dibuja `logo_mark`. El texto «OozeWalls» solo aparece con ventanas de 760 px o más. |
| `ACCIONES` | Tres botones de icono con `nav_icon_btn`: Aplicar archivo, mostrar/ocultar estante y Ajustes, este último separado por una línea vertical. Ajustes se resalta cuando `tab == 1`. |
| `CAPSULA` | Calcula el ancho de Biblioteca, Favoritos y Estado con etiqueta. Si la cápsula centrada choca con la marca o las acciones, pasa a solo iconos (44 px cada uno, con tooltip y un punto para los favoritos). |
| `INDICADOR` | Fondo resaltado que se desliza bajo la sección activa. Posición y ancho se animan en 0,22 s, relativos a la cápsula para que redimensionar la ventana no lo haga temblar. En Ajustes se desvanece; la última sección se recuerda en la memoria temporal de egui (`nav-indicator`). |
| `SEGMENTOS` | Interacción y dibujo de cada sección. Favoritos lleva el contador en una píldora y usa el corazón relleno cuando está activo. |
| `ESTANTE` | Panel `shelf` con un `ScrollArea` horizontal sin barra visible. La rueda vertical se convierte en desplazamiento horizontal mientras el puntero está encima. Cada colección es un `shelf_chip`; al final va `shelf_add` («+», o «Nueva colección» con texto si la biblioteca está vacía). |
| `RESPUESTAS` | Aplica lo pulsado después de pintar: abrir inicio, favoritos, estado, ajustes, archivo, carpeta nueva, colección o alternar el estante y guardar con `commit`. |

### Helpers nuevos

| Función | Uso |
|---|---|
| `nav_icon_btn` | Botón cuadrado de 36 px con icono; tres estados: reposo (tenue), hover (tarjeta) y activo (acento suave). |
| `shelf_chip` | Píldora de colección: miniatura 16:9 de 64×36, nombre (máx. 18 caracteres) y total. Activa con fondo de acento suave y borde de acento. |
| `shelf_add` | Píldora con borde para agregar colección, con o sin texto. |

`rail_btn` y `folder_row` se eliminaron junto con el riel y la estantería lateral.

## Galería

- «Todos» muestra todo el contenido de la colección, subcarpetas incluidas (profundidad máxima de `scan`).
- Cada subcarpeta directa es una categoría: filtra sin cambiar de pantalla.
- `Live` e `Imágenes` filtran por tipo; volver a pulsar el chip lo desactiva.
- Orden por defecto: recientes. El control de tamaño ajusta las columnas.
- Favoritos usa la misma galería, con la cabecera tomada del primer favorito.

## Portadas

- `scan::cover_for` elige la primera imagen por nombre (si no hay, el primer video) buscando hasta 3 niveles.
- `thumbs::load_cover` genera una miniatura 960×540 en caché (`~/.cache/oozewalls/thumbs`); los videos reutilizan su miniatura normal.
- Un hilo en segundo plano carga portadas y totales (`Msg::Cover`); «Recargar» las regenera.

## Apariencia

`MaterialOoze` es el valor por defecto en instalaciones nuevas. Las configuraciones existentes conservan su paleta; se cambia en Ajustes.

### MaterialOoze

Tema seleccionable en Ajustes (`ui_palette: "materialooze"`), basado en el estilo homónimo de OozeShell. A diferencia de las demás paletas cambia también las formas y la tipografía.

| Aspecto | Comportamiento |
|---|---|
| Color | `mo_palette` deriva todos los tonos de un solo acento sobre una base fija. No usa bordes. |
| Acento | `colors.primary.dark` de `colors.json` (`colors_file`, por defecto `~/.cache/oozeshell/colors.json`). Sin archivo válido se usa lavanda. |
| Recarga | `sync_accent` revisa la fecha del archivo en cada repintado; con la ventana activa hay uno como mínimo cada `POLL`. |
| Formas | `shape`, `joined` y `drop_corner` eligen los radios; `split_track` dibuja el deslizador de volumen. |
| Fuente | Outfit incrustada desde `crates/oozewalls/assets` (licencia `OFL-Outfit.txt`). |

Al modificar la interfaz, las diferencias de este tema van detrás de `mo()` para no alterar las paletas clásicas. `set_mo_accent` conserva en memoria cada paleta generada (una pequeña por cambio de acento), porque `pal()` entrega referencias `'static`.
