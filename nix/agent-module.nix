{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.services.lantel-agent;
in
{
  options.services.lantel-agent = {
    enable = lib.mkEnableOption "Lantel host agent";

    package = lib.mkOption {
      type = lib.types.package;
      default = pkgs.callPackage ./release-agent.nix { };
      description = "The lantel-agent package to run.";
    };

    listenAddress = lib.mkOption {
      type = lib.types.str;
      default = "0.0.0.0";
      description = "Address the agent binds to.";
    };

    port = lib.mkOption {
      type = lib.types.port;
      default = 8485;
      description = "Port of the agent's read-only API.";
    };

    interface = lib.mkOption {
      type = lib.types.str;
      default = "easytier0";
      description = "Preferred network interface for throughput; falls back to the busiest one.";
    };

    intervalSeconds = lib.mkOption {
      type = lib.types.int;
      default = 5;
      description = "How often the agent refreshes its snapshot.";
    };

    openFirewall = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Open the agent port on the configured mesh interfaces.";
    };

    firewallInterfaces = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ "easytier0" ];
      description = "Interfaces on which the agent port is opened.";
    };
  };

  config = lib.mkIf cfg.enable {
    systemd.services.lantel-agent = {
      description = "Lantel host agent";
      wantedBy = [ "multi-user.target" ];
      wants = [ "network-online.target" ];
      after = [ "network-online.target" ];

      serviceConfig = {
        ExecStart = "${cfg.package}/bin/lantel-agent --listen ${cfg.listenAddress}:${toString cfg.port} --interface ${cfg.interface} --interval ${toString cfg.intervalSeconds}";
        DynamicUser = true;
        Restart = "always";
        RestartSec = 5;

        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateDevices = true;
        NoNewPrivileges = true;
        RestrictAddressFamilies = [
          "AF_INET"
          "AF_INET6"
          "AF_NETLINK"
          "AF_UNIX"
        ];
      };
    };

    networking.firewall.interfaces = lib.mkIf cfg.openFirewall (
      lib.genAttrs cfg.firewallInterfaces (_: {
        allowedTCPPorts = [ cfg.port ];
      })
    );
  };
}
