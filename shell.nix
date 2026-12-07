{ pkgs ? import <nixpkgs> { } }:
pkgs.mkShell {
  OOZEWALLS_SHELL = "1";
  shellHook = ''
    export CARGO_TARGET_DIR="''${CARGO_TARGET_DIR:-''${XDG_CACHE_HOME:-$HOME/.cache}/oozewalls/target}"
  '';
  nativeBuildInputs = [ pkgs.pkg-config pkgs.cargo pkgs.rustc ];
  buildInputs = with pkgs; [
    mpv-unwrapped
    libGL
    wayland
    libxkbcommon
    libX11
    libXcursor
    libXrandr
    libXi
    fontconfig
    freetype
  ];
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
    mpv-unwrapped libGL wayland libxkbcommon libX11 libXcursor libXrandr libXi fontconfig freetype
  ]);
}
