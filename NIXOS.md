# Instalar OozeWalls con flakes en NixOS

## Piezas

| Archivo | Bloque | Función |
|---|---|---|
| `flake.nix` | `inputs.oozewalls` | Declara el repositorio como entrada y lo ata al mismo `nixpkgs` del sistema con `follows`. |
| `flake.nix` | `specialArgs = { inherit inputs; }` | Entrega `inputs` a todos los módulos. Sin esto, `inputs` no existe dentro de `oozewalls.nix`. |
| `flake.nix` | `modules = [ ./oozewalls.nix ]` | Registra el módulo en la configuración del sistema. |
| `oozewalls.nix` | cabecera `{ pkgs, inputs, ... }:` | Declara los argumentos que usa el módulo. Sin ella, `pkgs` e `inputs` quedan sin definir. |
| `oozewalls.nix` | `environment.systemPackages` | Instala `oozewalls`, `oozewalls-gui` y el desktop entry con su icono. |

## Qué expone el flake de OozeWalls

| Salida | Contenido |
|---|---|
| `packages.<system>.default` | `oozewalls` (CLI y GUI) con `oozewalls-live`, `mpvpaper`, `mpv`, `ffmpeg`, `socat` y `matugen` en el `PATH` del wrapper. |
| `packages.<system>.oozewalls-live` | Solo el motor live. No hace falta instalarlo aparte. |
| `overlays.default` | Añade `pkgs.oozewalls` y `pkgs.oozewalls-live`. |
| `homeManagerModules.default` | Módulo `programs.oozewalls`. |
| `devShells.default` | Entorno de desarrollo. |

Sistemas soportados: `x86_64-linux` y `aarch64-linux`.

## Variante con overlay

```nix
{ inputs, pkgs, ... }:
{
  nixpkgs.overlays = [ inputs.oozewalls.overlays.default ];
  environment.systemPackages = [ pkgs.oozewalls ];
}
```

## Aplicar y actualizar

```sh
sudo nixos-rebuild switch --flake .#TU_HOST
nix flake update oozewalls
```

`TU_HOST` debe coincidir con el nombre bajo `nixosConfigurations` o con `networking.hostName`.

## Errores frecuentes

| Mensaje | Causa | Solución |
|---|---|---|
| `undefined variable 'inputs'` | Falta `specialArgs` o la cabecera del módulo. | Añadir ambos como en esta guía. |
| `undefined variable 'pkgs'` | El módulo no declara argumentos. | Empezar con `{ pkgs, inputs, ... }:`. |
| `attribute 'oozewalls' missing` | `inputs.oozewalls` no está declarado. | Añadirlo en `inputs` del flake del sistema. |
| El flake no ve archivos nuevos | Los flakes locales solo leen archivos de git. | `git add oozewalls.nix`. |
| La GUI no abre el selector de archivos | Falta el portal XDG. | Activar `xdg.portal.enable` con `xdg-desktop-portal-gtk`. |

## Home Manager

`homeManagerModules.default` genera `~/.config/oozewalls/config.json` como enlace de solo lectura al store. La aplicación reescribe ese archivo al guardar, así que en el siguiente `switch` Home Manager reporta un conflicto. Para evitarlo, usa solo `oozewalls.nix` del sistema, o define `home-manager.backupFileExtension = "bak"`.

## Pruebas del paquete

`package.nix` ejecuta `cargo test`. El test `gpu_matches_cpu_for_every_kind` se omite solo si no hay EGL disponible. Si la compilación falla en esa fase, es un problema de empaquetado del repositorio, no de tu configuración.
