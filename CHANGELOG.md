# Changelog

## Sin publicar

### Añadido: tema MaterialOoze

- Nueva opción en Ajustes, Apariencia, con superficies tonales, grupos conectados, deslizadores partidos, esquinas en gota y fuente Outfit.
- Es el tema por defecto en instalaciones nuevas.
- El acento sigue la paleta de matugen (`colors.json`). Detalle en `docs/GUI.md`.

## 0.1.0 - 2026-12-07

### Cambiado: riel y estantería

- El panel lateral se divide en un riel de navegación fijo y una estantería de colecciones plegable.

### Añadido: flake y compilación fuera del repositorio

- `flake.nix` con `packages`, `devShells`, `overlays.default` y `homeManagerModules.default`; `package.nix` ignora `target/` al copiar las fuentes.
- El build de `install.sh` y de `shell.nix` usa `CARGO_TARGET_DIR` (por defecto `~/.cache/oozewalls/target`) en vez de `target/` dentro del proyecto.
- Primera versión publicada: `0.1.0` en ambos crates, `Cargo.lock` y `package.nix`.

### Cambiado: panel lateral y logo

- La barra lateral vuelve a ser un panel de 232 px con texto, contadores y accesos rápidos a cada colección, con botón para contraerla al riel de 72 px. La preferencia se guarda en `sidebar_wide`.
- Nuevo logo: montaña, sol y ola inferior sobre el color de acento; `logo_mark` lo dibuja con la paleta activa y `oozewalls.svg` pasa a ser un SVG vectorial.

### Cambiado: olas por capas y nuevo Sticky Blob

- `wave-left`, `wave-right`, `wave-up` y `wave-down` ahora son cinco capas escalonadas que cruzan la pantalla una tras otra: cuatro bandas de color de oscura a clara y, encima, el fondo nuevo. Cada banda tiene su propio borde ondulado, la pantalla queda de un solo color un instante y luego entra el fondo nuevo.
- `blob` se rediseña como una mancha de pintura brillante con dos capas de color, gotas sueltas unidas con puentes viscosos, reflejo en los bordes y fondo oscurecido. Sigue el tiempo Blob In (0 – 50 %), Full Cover (50 – 60 %) y Blob Out (60 – 100 %), con el cambio de fondo a mitad de la cobertura total.
- `transition::accent_palette` devuelve cinco colores (se añaden uno pálido y un color compañero con el matiz girado). `rings`, `bars-*`, `diagonal-*` y `slime` siguen usando solo los tres primeros.
- `transition::timing` sustituye a `ease` en `frame_into` y en el motor live: las olas y el blob usan tiempo lineal porque reparten su propia suavidad entre capas y tramos.
- Mismas fórmulas en CPU (`frame_waves`, `frame_blob`) y GPU (`ID_RISE`, `ID_BLOB`). Detalle en `docs/TRANSICIONES.md`.
- `fx.rs`: `uCols` pasa a 5 colores y `uSats` a 14 vectores; la tabla de contorno del blob ocupa 2 × 720 valores. Se eliminan `wave_offsets` y `blob_sats`.

### Corregido: UI y carpetas por defecto

- Tarjetas de fondos: el corazón y la barra inferior ya no desaparecen al pasar el cursor sobre el corazón.

- Sliders con riel y relleno visibles (`styled_slider` en `oozewalls-gui.rs`); antes el riel tenía el color de la tarjeta y solo se veía el punto.
- Lista de carpetas de Ajustes alineada a la izquierda; el texto se centraba según su largo.
- Barra de la galería: cada etiqueta queda junto a su control, y en anchos reducidos se apila en dos filas sin pegarse al buscador.
- `default_dirs` usa `XDG_PICTURES_DIR`/`XDG_VIDEOS_DIR` (con respaldo `~/Pictures` y `~/Videos`) y se limita a `<Imágenes>/Wallpapers` y `<Videos>/LiveWalls`. Si ninguna existe, se proponen ambas. Un `config.json` existente conserva sus carpetas.

### Cambiado: rediseño de la GUI

- Nueva estructura: Colecciones (carpetas con portada) → Galería de la colección con cabecera de imagen y categorías arriba. Detalle en `docs/GUI.md`.
- La barra lateral de 236 px pasa a un riel de iconos de 72 px con tooltips; Ajustes y Estado dejan de ocupar espacio de navegación.
- Las subcarpetas de una colección son categorías (chips) y «Todos» incluye su contenido recursivo.
- Tarjetas de fondos sin marco, con la imagen como protagonista; el corazón aparece al pasar el cursor.
- Nueva paleta `Neón`, por defecto en instalaciones nuevas. Orden por defecto: recientes.
- `scan::cover_for` y `thumbs::load_cover` generan las portadas.

### Corregido: instalación en Arch/CachyOS

- `install.sh` comprueba con `cargo --version` antes de compilar y explica cómo arreglarlo. Antes, un `cargo` de rustup sin toolchain pasaba por instalado y la compilación fallaba sin pista.

### Documentación

- `docs/ARCH.md` ya no presenta `mpvpaper` como el proceso que pinta: describe `oozewalls-live`, la capa propia `__bg` y `awww`, con `mpvpaper` solo como fallback. Se detallan las opciones de `static_backend`, los comandos y claves de `set` vigentes, el contenido de `status --json` y la detección de compositor.
- `docs/ESTRUCTURA.md`: añade el flujo de `apply` de imagen y corrige los nombres de sockets y pidfiles (`mpv_<salida>.sock`, `bg_<salida>.bgsock`).
- `docs/LIVE-ENGINE.md`: el comando de diagnóstico usa `oozewalls-live __live` y se corrige la ruta de `render.rs`.
- `docs/TRANSICIONES.md`: rutas completas de código y referencia a `fx.rs`.

### Cambiado: instalación en NixOS

- `install.sh` se reabre solo dentro de `nix-shell shell.nix` si detecta Nix y no está en ese shell (marca `OOZEWALLS_SHELL` en `shell.nix`). Un `nix-shell -p cargo ...` genérico ya no sirve: faltan mpv, GL y wayland.

### Cambiado: carpetas por defecto

- `default_dirs` incluye `~/Videos/LiveWalls` (la carpeta live por defecto de OozeShell) si existe. Un `config.json` existente conserva sus carpetas.

### Cambiado: instalador NixOS

- `install.sh` fija las librerías resueltas con raíces de GC y verifica cada binario con `ldd` al terminar; si falta alguna, sale con error en vez de dejar envoltorios rotos.
- `find_lib` busca primero en el `LD_LIBRARY_PATH` de `nix-shell` (las rutas exactas de `shell.nix`) y solo si no halla la librería recorre `/nix/store`.
- Nuevo `install.sh --libs`: regenera enlaces y envoltorios sin recompilar.

### Cambiado: transición y duración por defecto

- `transition` pasa de `fade` a `slime` y `transition_ms` de 600 a 1800 (`transition::DEFAULT_KIND` y `DEFAULT_MS`). Entre 1800 y 2300 ms las formas se mueven con fluidez, sin sentirse bruscas ni lentas.
- Solo afecta a configuraciones nuevas o sin esos campos; un `config.json` existente conserva sus valores.

### Cambiado: Slime Flow

- `slime` ahora es una masa viscosa de tres capas que sube desde abajo, cubre toda la pantalla y baja de nuevo hasta revelar el fondo siguiente. El borde superior se deforma con elevaciones y depresiones irregulares que se desplazan durante la animación. La imagen de fondo cambia mientras la pantalla está cubierta.
- Mismas fórmulas en CPU (`transition::frame_slime`) y GPU (`ID_SLIME` en `oozewalls-live`). Detalle en `docs/TRANSICIONES.md`.

### Eliminado: Goteo (`drip`)

- Se quita la transición `drip` del catálogo, de la GUI, del motor live y de la CLI. Quedan 23 transiciones más `none` y `random`. Un `config.json` con `transition = drip` vuelve al valor por defecto (`slime`) al cargarse.

### Añadido: modo SlideView

- Nuevo modo de visualización `slide` para imágenes estáticas (`oozewalls scaling slide`, `apply --scaling slide`, chip SlideView en la GUI). La imagen se usa como lienzo mayor que la pantalla y se desplaza al cambiar de workspace con una animación fluida. El archivo no cambia ni se recarga; no es un slideshow.
- Comportamiento según orientación (`slide_direction = auto`): imagen horizontal o cuadrada → desplazamiento lateral, de izquierda a derecha; imagen vertical → desplazamiento de arriba abajo. Se puede forzar `horizontal` o `vertical`.
- La imagen se escala siempre para cubrir la pantalla (sin bordes vacíos ni deformación) y se centra en el eje transversal. Las curvas de easing no sobrepasan el rango, así que no se descubren bordes.
- Nuevas opciones: `slide_zoom` (100–200 %, 130), `slide_direction` (`auto`), `slide_ms` (100–3000, 500), `slide_easing` (`linear`, `ease-in`, `ease-out`, `ease-in-out`, `ease-out-expo`; `ease-out`), `slide_reverse` (off) y `slide_workspaces` (2–32, 5; define cuántos workspaces recorren la imagen). Disponibles en `config.json`, `oozewalls set` y en Ajustes → SlideView. Se aplican en vivo.
- Detección de workspace integrada: Hyprland (`.socket2.sock` + `hyprctl monitors -j`) y niri (`event-stream`), por salida. Se inicia solo si se usa SlideView. Otros compositores: `oozewalls workspace <n> [--output N]`.
- Videos y `static_backend = mpvpaper` tratan `slide` como `fill`. `awww` no se usa con `slide`.
- Documentación en `docs/SLIDEVIEW.md`; `docs/ESTRUCTURA.md`, `docs/ARCH.md` y `README.md` actualizados.

### IPC

- Socket de la capa (`bg_<salida>.bgsock`): nuevos mensajes `GO\t<salida|*>\t<n>` (mover a la posición del workspace; reorienta una animación en curso) y `CFG` (releer configuración). `SET` no cambia.
- Nuevo comando CLI `oozewalls workspace <n> [--output N]`. `oozewalls scaling` y `apply --scaling` aceptan `slide`. `oozewalls set` acepta las claves `slide_*`. `status --json` incluye el objeto `slide`.

### Arquitectura interna

- Nuevo módulo `crates/oozewalls/src/slide.rs`, sin proceso ni demonio nuevos: el vigilante es un hilo dentro del `__bg` existente.
- `layerbg.rs`: canvas por superficie, `animate_slide` a ~60 fps, listener con `Req`/`Wire`, y las transiciones existentes funcionan desde y hacia imágenes slide.
- Memoria: el canvas guarda solo la franja visible (≈43 MB por salida a 4K con zoom 130 %). Se libera al salir de `slide`.
- Config: seis campos `slide_*` con valores por defecto (los `config.json` anteriores siguen válidos); `config::SCALINGS` centraliza las escalas.

### Corregido

- Al lanzar una capa estática, el padre borraba el `bgsock` del proceso recién creado, por lo que la vía rápida de `SET` hacia un proceso vivo no funcionaba y cada cambio de fondo lanzaba un proceso nuevo. Ahora se conserva el socket del proceso nuevo y los cambios reutilizan el proceso. Es lo que permite a SlideView actuar sin reiniciar nada.
- `install.sh` (NixOS): `libGL.so.1` y `libEGL.so.1` solo se omiten si existen en `/run/opengl-driver/lib` (antes se omitían siempre que existía el directorio, aunque contuviera solo las librerías del fabricante) y se añade `libwayland-egl.so.1` a las librerías de la GUI. Corrige `NoGlutinConfigs` al abrir `oozewalls-gui` sin `nix-shell`.
