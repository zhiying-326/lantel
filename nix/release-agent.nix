{
  fetchurl,
  lib,
  pkgs,
  stdenv,
}:

let
  release = import ./release.nix;
  asset = release.assets.${stdenv.hostPlatform.system}.agent or null;
in
if asset == null then
  pkgs.callPackage ./agent.nix { }
else
  stdenv.mkDerivation {
    pname = "lantel-agent";
    inherit (release) version;

    src = fetchurl {
      inherit (asset) url hash;
    };

    unpackPhase = "tar -xzf $src";
    installPhase = "install -Dm755 lantel-agent $out/bin/lantel-agent";

    meta = with lib; {
      description = "Lantel host agent: host metrics over the mesh";
      license = licenses.mit;
      mainProgram = "lantel-agent";
      platforms = platforms.linux;
    };
  }
