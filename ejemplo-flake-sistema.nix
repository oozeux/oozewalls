# SECCION: FLAKE DEL SISTEMA
# IPC: inputs.oozewalls specialArgs nixosConfigurations
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    oozewalls = {
      url = "github:oozeux/oozewalls";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, ... }@inputs: {
    nixosConfigurations.TU_HOST = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      specialArgs = { inherit inputs; };
      modules = [
        ./configuration.nix
        ./oozewalls.nix
      ];
    };
  };
}
