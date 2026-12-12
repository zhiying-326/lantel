{
  fetchurl,
  lib,
  pkgs,
  stdenv,
}:

let
  release = import ./release.nix;
  asset = release.assets.${stdenv.hostPlatform.system}.core or null;
in
if asset == null then
  pkgs.callPackage ./core.nix { }
else
  stdenv.mkDerivation {
    pname = "lantel-core";
    inherit (release) version;

    src = fetchurl {
      inherit (asset) url hash;
    };

    unpackPhase = "tar -xzf $src";
    installPhase = "install -Dm755 lantel-core $out/bin/lantel-core";

    meta = with lib; {
      description = "Lantel hub: device-centric telemetry over an EasyTier mesh";
      license = licenses.mit;
      mainProgram = "lantel-core";
      platforms = platforms.linux;
    };
  }
