# SECCION: OOZEWALLS
# IPC: environment.systemPackages
{ pkgs, inputs, ... }:
{
  environment.systemPackages = [
    inputs.oozewalls.packages.${pkgs.stdenv.hostPlatform.system}.default
  ];
}
