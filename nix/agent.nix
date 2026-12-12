{ lib, rustPlatform }:

rustPlatform.buildRustPackage {
  pname = "lantel-agent";
  version = "0.1.0";

  src = lib.cleanSourceWith {
    src = ../.;
    filter =
      path: _type:
      let
        base = baseNameOf (toString path);
      in
      !(builtins.elem base [
        "target"
        "result"
        ".git"
      ]);
  };

  cargoLock.lockFile = ../Cargo.lock;
  cargoBuildFlags = [
    "-p"
    "lantel-agent"
  ];
  cargoTestFlags = [
    "-p"
    "lantel-agent"
  ];

  meta = with lib; {
    description = "Lantel host agent: host metrics over the mesh";
    license = licenses.mit;
    mainProgram = "lantel-agent";
    platforms = platforms.linux ++ platforms.darwin;
  };
}
