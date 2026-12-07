# SECCION: FLAKE OOZEWALLS
# IPC: packages devShells overlays homeManagerModules
{
  description = "OozeWalls: gestor de wallpapers static y live";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAll (pkgs:
        let p = pkgs.callPackage ./package.nix { };
        in {
          inherit (p) oozewalls oozewalls-live;
          default = p.oozewalls;
        });

      devShells = forAll (pkgs: { default = import ./shell.nix { inherit pkgs; }; });

      overlays.default = final: _prev: {
        inherit (final.callPackage ./package.nix { }) oozewalls oozewalls-live;
      };

      homeManagerModules.default = ./hm-module.nix;
    };
}
