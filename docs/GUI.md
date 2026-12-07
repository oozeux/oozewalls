# Interfaz gráfica

`crates/oozewalls/src/bin/oozewalls-gui.rs` (egui). Estructura en tres niveles.

## Navegación

| Zona | Contenido |
|---|---|
| Panel lateral (232 px) | Logo y nombre; Biblioteca (Colecciones, Favoritos, Estado) con contadores; Accesos rápidos con portada y total de cada colección y «Nueva colección»; abajo Aplicar archivo, Ajustes y Contraer panel. |
| Riel (72 px) | Versión contraída del panel lateral: solo iconos con tooltip y botón para expandir. El estado se guarda en `sidebar_wide` de `config.json` (por defecto ancho). |
| Colecciones | Cada carpeta de la biblioteca es una tarjeta con portada, nombre y total de fondos. La última tarjeta, «Nueva colección», agrega una carpeta. Clic derecho: quitar de la biblioteca. |
| Galería | Cabecera con imagen de la propia colección, migas de pan y título. Debajo: categorías, filtros, buscador y rejilla de fondos. |
| Barra inferior | Fondo actual y controles de reproducción, volumen y RAM. |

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

Paleta nueva `Neón` (valor por defecto en instalaciones nuevas). Las configuraciones existentes conservan su paleta; se cambia en Ajustes.
