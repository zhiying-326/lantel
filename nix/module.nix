{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.services.lantel;

  tomlString =
    value:
    let
      escaped = lib.replaceStrings [ "\\" "\"" "\n" ] [ "\\\\" "\\\"" "\\n" ] (toString value);
    in
    "\"${escaped}\"";

  deviceLines =
    device:
    [
      ""
      "[[devices]]"
      "id = ${tomlString device.id}"
      "name = ${tomlString device.name}"
      "kind = ${tomlString device.kind}"
      "role = ${tomlString device.role}"
    ]
    ++ lib.optional (device.meshIp != null) "mesh_ip = ${tomlString device.meshIp}"
    ++ lib.optional (device.netdataUrl != null) "netdata_url = ${tomlString device.netdataUrl}";

  configLines = [
    "listen = ${tomlString "${cfg.listenAddress}:${toString cfg.port}"}"
    "poll_seconds = ${toString cfg.pollSeconds}"
    "mesh_poll_seconds = ${toString cfg.meshPollSeconds}"
    "easytier_cli = ${tomlString cfg.easytierCli}"
  ]
  ++ lib.optional (cfg.gatusUrl != null) "gatus_url = ${tomlString cfg.gatusUrl}"
  ++ lib.concatMap deviceLines cfg.devices;

  configFile = pkgs.writeText "lantel.toml" (lib.concatStringsSep "\n" configLines + "\n");
in
{
  options.services.lantel = {
    enable = lib.mkEnableOption "Lantel telemetry panel";

    package = lib.mkOption {
      type = lib.types.package;
      default = pkgs.callPackage ./core.nix { };
      description = "The lantel-core package to run.";
    };

    listenAddress = lib.mkOption {
      type = lib.types.str;
      default = "0.0.0.0";
      description = "Address lantel-core binds to.";
    };

    port = lib.mkOption {
      type = lib.types.port;
      default = 8484;
      description = "Port of the Lantel panel.";
    };

    pollSeconds = lib.mkOption {
      type = lib.types.int;
      default = 10;
      description = "How often Gatus and Netdata are polled, in seconds.";
    };

    meshPollSeconds = lib.mkOption {
      type = lib.types.int;
      default = 5;
      description = "How often the EasyTier peer table is polled, in seconds.";
    };

    gatusUrl = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = "Base URL of the Gatus instance, e.g. http://127.0.0.1:8080. Leave null to disable checks.";
    };

    easytierCli = lib.mkOption {
      type = lib.types.str;
      default = "${pkgs.easytier}/bin/easytier-cli";
      description = "Path to easytier-cli used for peer discovery.";
    };

    openFirewall = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Open the panel port on the configured mesh interfaces.";
    };

    firewallInterfaces = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ "easytier0" ];
      description = "Interfaces on which the panel port is opened.";
    };

    devices = lib.mkOption {
      type = lib.types.listOf (
        lib.types.submodule {
          options = {
            id = lib.mkOption { type = lib.types.str; };
            name = lib.mkOption { type = lib.types.str; };
            kind = lib.mkOption {
              type = lib.types.enum [
                "server"
                "laptop"
                "phone"
                "unknown"
              ];
              default = "unknown";
            };
            role = lib.mkOption {
              type = lib.types.str;
              default = "Mesh 设备";
            };
            meshIp = lib.mkOption {
              type = lib.types.nullOr lib.types.str;
              default = null;
            };
            netdataUrl = lib.mkOption {
              type = lib.types.nullOr lib.types.str;
              default = null;
            };
          };
        }
      );
      default = [ ];
      description = ''
        Static device inventory (id / display name / kind / role / mesh IP /
        Netdata URL). Peers discovered through EasyTier are added automatically
        even when they are not listed here.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    systemd.services.lantel = {
      description = "Lantel — LAN telemetry, at a glance";
      wantedBy = [ "multi-user.target" ];
      wants = [ "network-online.target" ];
      after = [ "network-online.target" ];

      serviceConfig = {
        ExecStart = "${cfg.package}/bin/lantel-core --config ${configFile}";
        DynamicUser = true;
        StateDirectory = "lantel";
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
