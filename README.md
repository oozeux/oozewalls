<div align="center">

# OozeWalls

### Fondos estáticos y en video para Wayland, con CLI y app gráfica

<img src="https://img.shields.io/badge/Rust-b7410e?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
<img src="https://img.shields.io/badge/Wayland-f0a500?style=for-the-badge&logo=wayland&logoColor=white" alt="Wayland">
<img src="https://img.shields.io/badge/NixOS-5277c3?style=for-the-badge&logo=nixos&logoColor=white" alt="NixOS">
<img src="https://img.shields.io/badge/Arch_Linux-1793d1?style=for-the-badge&logo=archlinux&logoColor=white" alt="Arch Linux">
<img src="https://img.shields.io/badge/Licencia-GPL--3.0-2bb3c8?style=for-the-badge" alt="GPL-3.0-or-later">

[Qué es](#qué-es-oozewalls) · [Instalación](#instalación) · [Uso](#uso) · [Cómo funciona](#cómo-funciona) · [Problemas](#problemas-frecuentes) · [Documentación](#documentación)

</div>

---

## Qué es OozeWalls

OozeWalls es un gestor de wallpapers para compositores Wayland. Cambia imágenes y videos por monitor, con transiciones por GPU, desde la terminal o desde una app gráfica. Usa un motor live propio y no deja un demonio residente.

## Características

| | |
| --- | --- |
| **Fondos** | Estáticos y en video, por monitor o en todos a la vez (`*`). |
| **Motor live** | `libmpv`, EGL y `wlr-layer-shell`, con `mpvpaper` como respaldo. |
| **Transiciones** | 23 disponibles, también entre videos. |
| **Biblioteca** | Carpetas con miniaturas y favoritos. |
| **Interfaz** | En español o inglés. |
| **Colores** | Paleta automática con `matugen`. |
| **SlideView** | Panorámica que se desplaza al cambiar de workspace. |
| **Reproducción** | Pausa, volumen, mute, escalado (`fit`, `fill`, `stretch`) y `hwdec`. |

SlideView sigue los workspaces de Hyprland y niri. En otros compositores se usa `oozewalls workspace <n>`.

## Requisitos

| Tipo | Paquetes |
| --- | --- |
| Compositor | Wayland con `wlr-layer-shell` (Hyprland, Sway, niri, etc.). |
| Obligatorios | Rust (edición 2021), `libmpv`, `libEGL`, `libGL` y `libwayland-egl`. |
| Opcionales | `matugen` (paleta), `awww`/`swww` (estáticos), `mpvpaper` (respaldo). |

---

## Instalación

| Si quieres… | Usa |
| --- | --- |
| Probarlo con Nix sin clonar | [Flake](#nix-flake) |
| Instalarlo en Arch | [Arch Linux](#arch-linux) |
| Compilarlo en NixOS | [NixOS](#nixos) |

### Nix flake

```sh
nix run github:oozeux/oozewalls
```

Para instalarlo en tu perfil:

```sh
nix profile install github:oozeux/oozewalls
```

El flake expone `packages.default` (`oozewalls`), `packages.oozewalls-live`, `devShells.default`, `overlays.default` y `homeManagerModules.default`. La compilación ocurre en el store de Nix y no deja `target/` en el repositorio.

### Arch Linux

No hace falta Nix.

```sh
sudo pacman -S --needed git rust pkgconf mpv wayland libxkbcommon mesa libglvnd \
  fontconfig freetype2 libx11 libxcursor libxrandr libxi \
  xdg-desktop-portal xdg-desktop-portal-gtk
git clone https://github.com/oozeux/oozewalls
cd oozewalls
./install.sh
```

El instalador compila, copia los binarios a `~/.local/bin` sin envoltorios y registra la app en el launcher.

> [!NOTE]
> Si ya usas `rustup`, quita `rust` del comando para evitar el conflicto de paquetes y ejecuta `rustup default stable`. Un `cargo` de rustup sin toolchain parece instalado, pero no compila.

### NixOS

```sh
git clone https://github.com/oozeux/oozewalls
cd oozewalls
./install.sh
```

El instalador detecta `/nix/store`, entra en `nix-shell shell.nix` si hace falta e instala envoltorios (`oozewalls`, `oozewalls-gui`, `oozewalls-live`) que fijan `LD_LIBRARY_PATH`.

También hay `package.nix` y `hm-module.nix` para Home Manager. Con `programs.oozewalls.autostart = true` el fondo se reaplica al iniciar sesión.

Para compilar a mano, entra con `nix-shell` o `nix develop` y usa `cargo build`. El resultado va a `$CARGO_TARGET_DIR` (por defecto `~/.cache/oozewalls/target`).

### Con OozeDots

El código viaja como `OozeWalls.zip` en la raíz de los dotfiles. `install-oozedots.sh` y `update-oozedots.sh` lo extraen en `~/.local/share/oozewalls/src` y ejecutan `install.sh` desde ahí.

---

## Uso

Abre la app gráfica con `oozewalls-gui` o usa la terminal:

```sh
oozewalls apply ~/Videos/wall.mp4 --output "*"
```

| Acción | Comando |
| --- | --- |
| Cambiar o detener | `oozewalls next`, `prev`, `stop` |
| Controlar el video | `oozewalls pause`, `resume`, `toggle` |
| Restaurar el fondo | `oozewalls restore` |
| Ver estado | `oozewalls status --json` |
| Listar fondos | `oozewalls list --json` |
| Explorar una carpeta | `oozewalls browse --path ~/Videos/Wallpapers --json` |
| Agregar una carpeta | `oozewalls dirs-add ~/Pictures/Wallpapers` |

### Transiciones

```sh
oozewalls transitions
oozewalls set transition wave-left
oozewalls set transition_ms 1800
```

### SlideView

```sh
oozewalls scaling slide --output "*"
oozewalls set slide_zoom 140
oozewalls workspace 3
```

`oozewalls --help` muestra todos los comandos. La configuración se guarda en `~/.config/oozewalls/config.json`.

---

## Cómo funciona

| Tipo de fondo | Quién pinta | Detalle |
| --- | --- | --- |
| Video | `oozewalls-live` | Un proceso por salida (o uno para `*`), reutilizado por IPC al cambiar de video. |
| Imagen | Capa propia (`__bg`) o `awww` | Proceso residente con superficie fija, sin parpadeo. |

* **Transiciones:** se ejecutan dentro del proceso que pinta. En live, la GPU mezcla el frame anterior con el video nuevo.
* **IPC:** socket JSON estilo mpv en `$XDG_RUNTIME_DIR/oozewalls/` (`mpv_<salida>.sock`).
* **Respaldo:** si `oozewalls-live` falla o no está, se usa `mpvpaper`.

## Problemas frecuentes

**La GUI no abre o la imagen no aparece tras actualizar o limpiar el sistema (NixOS).** Casi siempre los enlaces de `~/.local/share/oozewalls/lib` apuntan a paquetes que Nix ya borró. Regenéralos sin compilar:

```sh
./install.sh --libs
```

El comando verifica las librerías con `ldd`, crea raíces de GC en `~/.local/share/oozewalls/lib/roots` y termina con error si alguna queda sin resolver.

---

## Desarrollo

| Crate | Binarios | Rol |
| --- | --- | --- |
| `crates/oozewalls` | `oozewalls`, `oozewalls-gui` | CLI, GUI (egui), capa estática, IPC y procesos. |
| `crates/oozewalls-live` | `oozewalls-live` | Motor live y transiciones por GPU. |

`oozewalls-live` depende de `oozewalls`, nunca al revés. Ambos binarios deben instalarse juntos.

## Documentación

| Archivo | Contenido |
| --- | --- |
| [Arquitectura](docs/ARCH.md) | Arquitectura general. |
| [Estructura](docs/ESTRUCTURA.md) | Módulos, flujo de `apply` y contrato entre binarios. |
| [Interfaz](docs/GUI.md) | Colecciones, galería y portadas. |
| [Motor live](docs/LIVE-ENGINE.md) | El motor y su máquina de fases. |
| [Transiciones](docs/TRANSICIONES.md) | Catálogo y funcionamiento. |
| [SlideView](docs/SLIDEVIEW.md) | Modo SlideView. |
| [Cambios](CHANGELOG.md) | Cambios por versión. |

## Licencia

GPL-3.0-or-later.
