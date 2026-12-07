# SlideView

Modo de visualización de imágenes estáticas. La misma imagen actúa como un lienzo más grande que la pantalla y se desplaza al cambiar de workspace. No cambia de archivo ni funciona como slideshow.

Se elige como escala: `oozewalls scaling slide --output N`, `oozewalls apply <img> --scaling slide` o el chip **SlideView** en la GUI. Convive con `fit`, `fill` y `stretch`.

## Cómo funciona

1. `apply` con escala `slide` fuerza la capa propia (`__bg`); nunca pasa por `awww`.
2. El proceso `__bg` construye un **canvas** por salida: la imagen escalada para cubrir la pantalla × el zoom.
3. Cada workspace es una posición del canvas. El workspace 1 muestra un extremo y el último (`slide_workspaces`) el otro.
4. Al cambiar de workspace, el proceso anima el desplazamiento desde la posición actual a la nueva. Solo se copian filas del canvas al buffer `wl_shm`; no se decodifica nada.

## Geometría

| Concepto | Definición |
|---|---|
| Escala base | `max(ancho_pantalla/ancho_img, alto_pantalla/alto_img)` (cubre sin bordes vacíos) |
| Escala final | escala base × `slide_zoom`/100. Sin deformación: misma escala en X e Y |
| Recorrido | `canvas − pantalla` en el eje de movimiento |
| Posición | `(ws − 1) / (slide_workspaces − 1)`; `slide_reverse` la invierte |
| Eje transversal | se centra |

- Dirección `auto`: imagen horizontal (o cuadrada) → desplazamiento lateral; vertical → de arriba abajo. `horizontal` / `vertical` lo fuerzan.
- Con zoom 100 % y la misma proporción que la pantalla no hay recorrido; por eso el zoom por defecto es 130 %. Una panorámica ya tiene recorrido con zoom 100 %.
- Si el workspace supera `slide_workspaces`, se queda en el último extremo.
- Memoria: el canvas guarda solo la franja visible del eje transversal (`canvas_w × alto` o `ancho × canvas_h`) en BGRX. A 4K con zoom 130 % son unos 43 MB por salida. Sin SlideView el proceso sigue en pocos MB.

## Configuración

Claves en `config.json` y en `oozewalls set <clave> <valor>`:

| Clave | Valores | Por defecto |
|---|---|---|
| `slide_zoom` | 100–200 (%) | 130 |
| `slide_direction` | `auto`, `horizontal`, `vertical` | `auto` |
| `slide_ms` | 100–3000 | 500 |
| `slide_easing` | `linear`, `ease-in`, `ease-out`, `ease-in-out`, `ease-out-expo` | `ease-out` |
| `slide_reverse` | on/off | off |
| `slide_workspaces` | 2–32 | 5 |

Ninguna curva sobrepasa el rango 0–1, así que nunca queda un borde descubierto. Los cambios se aplican en vivo (mensaje `CFG`): zoom o dirección reconstruyen el canvas; el resto reposiciona con animación.

## Origen del workspace

| Compositor | Mecanismo |
|---|---|
| Hyprland | hilo dentro de `__bg` que lee `.socket2.sock` (`workspacev2`, `focusedmonv2`, `moveworkspacev2`, `monitoraddedv2`) y consulta `hyprctl monitors -j`. El workspace especial (id < 1) se ignora |
| niri | hijo `niri msg --json event-stream`; ante `WorkspaceActivated`/`WorkspacesChanged` consulta `niri msg --json workspaces` y usa `idx` del workspace activo por salida |
| Umbriel | hijo `umbriel subscribe workspaces`; cada línea es un snapshot completo (`{"event":"workspaces","data":[...]}`). Se toma, por salida, la entrada con `active: true` y su `index` (base 1). Sin consulta adicional; solo emite si el índice cambió |
| Otros | `oozewalls workspace <n> [--output N]` desde un bind o script |

### Detección del compositor

`outputs::detect_compositor` decide qué vigilante se usa, en este orden: `UMBRIEL_SOCKET` definido → `umbriel`; `HYPRLAND_INSTANCE_SIGNATURE` → `hyprland`; `XDG_CURRENT_DESKTOP` que contenga `niri`, `mango`, `umbriel` o `hyprland`; si nada coincide, `wayland` (sin vigilante).

### Umbriel: notas

- `index` es la posición base 1 dentro de la salida; con workspaces dinámicos, un índice mayor que `slide_workspaces` se queda en el último extremo.
- Los eventos llegan como máximo cada 16 ms y siempre terminan con el estado más reciente.
- Si el proceso `__bg` se lanza fuera de la sesión (por ejemplo desde un servicio) y no hereda `UMBRIEL_SOCKET`, la detección cae a `XDG_CURRENT_DESKTOP`.

El vigilante arranca solo cuando se usa SlideView y solo emite cuando cambia el workspace de una salida. En reposo no consume CPU. En compositores sin vigilante, el proceso arranca en workspace 1 si se recrea.

Ejemplo sway: `bindsym $mod+2 workspace 2; exec oozewalls workspace 2`.

## IPC

Socket `$XDG_RUNTIME_DIR/oozewalls/bg_<salida>.bgsock`, una línea por conexión, campos separados por tab:

| Mensaje | Respuesta | Efecto |
|---|---|---|
| `SET\tkind\tms\tscaling\tfile` | `ok` al procesar | existente: cambia imagen/escala |
| `GO\t<salida|*>\t<n>` | `ok` inmediato | mueve a la posición del workspace `n` |
| `CFG` | `ok` inmediato | relee `config.json` |

`GO` se coalesce: si llegan varios durante una animación, la animación se reorienta desde la posición actual sin saltos.

## Bloques de código

| Archivo | Bloque |
|---|---|
| `slide.rs` | LIMITES, PARAMS, EASING, GEOMETRIA, CANVAS, WORKSPACES (parsers y vigilantes de Hyprland, niri y Umbriel), TESTS |
| `outputs.rs` | `detect_compositor` (incluye Umbriel) |
| `layerbg.rs` | SLIDE PADRE (`slide_go`, `slide_reload`), SLIDEVIEW (canvas por superficie, `animate_slide`, `reload_cfg`), listener con `Req`/`Wire` |
| `config.rs` | campos `slide_*` y validación en `load` |
| `cli.rs` | `workspace`, claves `set slide_*`, escala `slide`, `status --json → slide` |
| `engine.rs` | `slide` nunca usa `awww`; en videos se trata como `fill` |
| `oozewalls-gui.rs` | chip SlideView y tarjeta de ajustes |

## Límites

- Solo imágenes. Con un video, `slide` se aplica como `fill`.
- Con `static_backend = mpvpaper` se aplica como `fill`.
- El canvas se reconstruye al cambiar de imagen, zoom, dirección o resolución/escala de la salida.
