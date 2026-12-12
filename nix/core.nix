{
  lib,
  pkg-config,
  rustPlatform,
  sqlite,
}:

rustPlatform.buildRustPackage {
  pname = "lantel-core";
  version = "0.2.0";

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
    "lantel-core"
  ];
  cargoTestFlags = [
    "-p"
    "lantel-core"
  ];

  nativeBuildInputs = [ pkg-config ];
  buildInputs = [ sqlite ];

  meta = with lib; {
    description = "Lantel hub: device-centric telemetry over an EasyTier mesh";
    license = licenses.mit;
    mainProgram = "lantel-core";
    platforms = platforms.linux;
  };
}
