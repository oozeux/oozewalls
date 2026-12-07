
# SECCION: OOZEWALLS INSTALL
# IPC: build install launcher libs
set -eu
MODE="${1:-full}"
ROOT="$(cd "$(dirname "$0")" && pwd)"
BUILD_DIR="${CARGO_TARGET_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/oozewalls/target}"
export CARGO_TARGET_DIR="$BUILD_DIR"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"

IS_NIX=false
if [ -d /nix/store ]; then
  IS_NIX=true
fi

if $IS_NIX && [ -z "${OOZEWALLS_SHELL:-}" ] && [ -f "$ROOT/shell.nix" ] && command -v nix-shell >/dev/null 2>&1; then
  echo "OOZEWALLS reejecutando dentro de nix-shell"
  exec nix-shell "$ROOT/shell.nix" --run "bash '$ROOT/install.sh' '$MODE'"
fi

# SECCION: LIBS NIXOS
BASE_LIBS="libwayland-client.so.0 libwayland-cursor.so.0 libwayland-egl.so.1 libxkbcommon.so.0 libX11.so.6 libXcursor.so.1 libXrandr.so.2 libXi.so.6 libGL.so.1 libEGL.so.1 libfontconfig.so.1 libfreetype.so.6"
LIVE_LIBS="libwayland-client.so.0 libwayland-egl.so.1 libGL.so.1 libEGL.so.1 libmpv.so.2"
LIB_ROOT="$HOME/.local/share/oozewalls/lib"
EXCLUDE_STORE="fhsenv|steam|system-path|lib32|lib64|appimage|sandbox|-bin/"

find_lib() {
  old_ifs="$IFS"
  IFS=:
  for d in ${LD_LIBRARY_PATH:-}; do
    if [ -e "$d/$1" ] && echo "$d" | grep -Eq "${2:-.}"; then
      IFS="$old_ifs"
      echo "$d/$1"
      return 0
    fi
  done
  IFS="$old_ifs"
  find /nix/store -maxdepth 4 -name "$1" 2>/dev/null | grep -Ev "$EXCLUDE_STORE" | grep -E "${2:-.}" | head -1 || true
}

pin_store() {
  command -v nix-store >/dev/null 2>&1 || return 0
  mkdir -p "$LIB_ROOT/roots"
  for p in "$1" "$(readlink -f "$1")"; do
    store="$(echo "$p" | cut -d/ -f1-4)"
    nix-store --realise "$store" --add-root "$LIB_ROOT/roots/$(basename "$store")" --indirect >/dev/null 2>&1 || true
  done
}

check_bin() {
  command -v ldd >/dev/null 2>&1 || return 0
  extra="$2"
  if [ -d /run/opengl-driver/lib ]; then
    extra="/run/opengl-driver/lib:$extra"
  fi
  miss="$(LD_LIBRARY_PATH="$extra" ldd "$BIN_DIR/$1-bin" 2>&1 | grep "not found" || true)"
  if [ -n "$miss" ]; then
    echo "OOZEWALLS error: $1 no encuentra librerias"
    echo "$miss"
    return 1
  fi
  return 0
}

link_libs() {
  dir="$1"
  rm -rf "$dir"
  mkdir -p "$dir"
  for lib in $2; do
    case "$lib" in
      libGL.so.1|libEGL.so.1)
        if [ -e "/run/opengl-driver/lib/$lib" ]; then
          continue
        fi
        ;;
    esac
    hit=""
    if [ "$lib" = "libmpv.so.2" ]; then
      hit="$(find_lib "$lib" "mpv-unwrapped")"
    fi
    if [ -z "$hit" ]; then
      hit="$(find_lib "$lib")"
    fi
    if [ -n "$hit" ]; then
      ln -sf "$hit" "$dir/$lib"
      pin_store "$hit"
    else
      echo "OOZEWALLS aviso: no se encontro $lib"
    fi
  done
  echo "$dir"
}

link_dir() {
  hit="$(find_lib libmpv.so mpv)"
  if [ -z "$hit" ]; then
    hit="$(find_lib libmpv.so.2 mpv)"
  fi
  if [ -n "$hit" ]; then
    d="$BUILD_DIR/libmpv-link"
    mkdir -p "$d"
    ln -sf "$hit" "$d/libmpv.so"
    echo "$d"
  fi
}

write_wrapper() {
  name="$1"
  libdir="$2"
  cat > "$BIN_DIR/$name" <<WRAP
#!/bin/sh
EXTRA="$libdir"
if [ -d /run/opengl-driver/lib ]; then
  EXTRA="/run/opengl-driver/lib:\$EXTRA"
fi
LD_LIBRARY_PATH="\$EXTRA\${LD_LIBRARY_PATH:+:\$LD_LIBRARY_PATH}" exec "$BIN_DIR/$name-bin" "\$@"
WRAP
  chmod 755 "$BIN_DIR/$name"
}

# SECCION: VERIFICAR CARGO
check_cargo() {
  if cargo --version >/dev/null 2>&1; then
    return 0
  fi
  echo "OOZEWALLS error: cargo no esta disponible o no tiene toolchain"
  echo "  Arch: sudo pacman -S rust   (si usas rustup: rustup default stable)"
  return 1
}

# SECCION: COMPILACION
mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"

if [ "$MODE" != "--libs" ]; then
  if $IS_NIX; then
    LINK="$(link_dir)"
    if [ -n "$LINK" ]; then
      export LIBRARY_PATH="$LINK:${LIBRARY_PATH:-}"
    fi
  fi

  check_cargo || exit 1
  echo "OOZEWALLS compilando release"
  cargo build --release --workspace --manifest-path "$ROOT/Cargo.toml"

  if $IS_NIX; then
    install -m 755 "$BUILD_DIR/release/oozewalls" "$BIN_DIR/oozewalls-bin"
    install -m 755 "$BUILD_DIR/release/oozewalls-gui" "$BIN_DIR/oozewalls-gui-bin"
    install -m 755 "$BUILD_DIR/release/oozewalls-live" "$BIN_DIR/oozewalls-live-bin"
  else
    for name in oozewalls oozewalls-gui oozewalls-live; do
      rm -f "$BIN_DIR/$name" "$BIN_DIR/$name-bin"
      install -m 755 "$BUILD_DIR/release/$name" "$BIN_DIR/$name"
    done
  fi
fi

# SECCION: LIBS NIXOS ENLACES
if $IS_NIX; then
  echo "OOZEWALLS resolviendo librerias"
  BASE="$(link_libs "$LIB_ROOT/base" "$BASE_LIBS" | tail -1)"
  LIVE="$(link_libs "$LIB_ROOT/live" "$LIVE_LIBS" | tail -1)"

  write_wrapper oozewalls "$BASE"
  write_wrapper oozewalls-gui "$BASE"
  write_wrapper oozewalls-live "$LIVE"

  echo "OOZEWALLS verificando binarios"
  FAIL=0
  check_bin oozewalls "$BASE" || FAIL=1
  check_bin oozewalls-gui "$BASE" || FAIL=1
  check_bin oozewalls-live "$LIVE" || FAIL=1
  if [ "$FAIL" = "1" ]; then
    echo "OOZEWALLS faltan librerias: ejecuta el instalador dentro de nix-shell"
    exit 1
  fi
fi

# SECCION: LANZADOR
install -m 644 "$ROOT/oozewalls.svg" "$ICON_DIR/oozewalls.svg"
sed "s|^Exec=.*|Exec=$BIN_DIR/oozewalls-gui|; s|^Icon=.*|Icon=$ICON_DIR/oozewalls.svg|" \
  "$ROOT/oozewalls-gui.desktop" > "$APP_DIR/oozewalls-gui.desktop"
update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true

echo "OOZEWALLS listo busca OozeWalls en el launcher"
