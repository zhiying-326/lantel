{
  description = "Lantel — LAN telemetry, at a glance.";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (pkgs: {
        default = self.packages.${pkgs.system}.lantel-core;

        # Prebuilt binaries from GitHub Releases when available; fall back to
        # a local Rust build during development (no release asset yet).
        lantel-core = pkgs.callPackage ./nix/release-core.nix { };
        lantel-agent = pkgs.callPackage ./nix/release-agent.nix { };
        lantel-core-src = pkgs.callPackage ./nix/core.nix { };
        lantel-agent-src = pkgs.callPackage ./nix/agent.nix { };

        lantel-panel = pkgs.callPackage ./nix/panel.nix { };
      });

      nixosModules.default = import ./nix/module.nix;
      nixosModules.lantel = import ./nix/module.nix;
      nixosModules.agent = import ./nix/agent-module.nix;

      formatter = forAllSystems (pkgs: pkgs.nixfmt);

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            rust-analyzer
            nixd
            nixfmt
          ];
        };
      });
    };
}
