# Lantel

**LAN telemetry, at a glance.**

Lantel is a device-centric telemetry panel for an EasyTier mesh. Every device
that joins the mesh appears on one page with its link quality, host metrics and
checks — in Chinese, in a quiet dark interface.

> Status: **phase 1**. `lantel-core` and `lantel-panel` are usable today;
> Gatus and Netdata are the data sources. `lantel-agent` and native checks are
> the next milestones.

## Components

- **`lantel-core`** — Rust hub (axum). Discovers EasyTier peers, aggregates
  Gatus checks and Netdata metrics, and serves the panel API.
- **`lantel-panel`** — dependency-free HTML/CSS/JS frontend with hand-drawn SVG
  charts. It is embedded into `lantel-core`, so deployment is one binary.
- **`lantel-agent`** — planned host agent for CPU / memory / disk / network /
  temperature / uptime (phase 2). The crate is scaffolded but not implemented.

## Architecture

```
                    browser (any mesh device)
                              │
                              ▼
              ┌──────────────────────────────┐
              │  lantel-core  :8484          │
              │  ├─ embedded lantel-panel    │
              │  ├─ /api/*                   │
              │  ├─ EasyTier peer discovery  │
              │  ├─ Gatus checks             │
              │  └─ Netdata host metrics     │
              └───────┬───────────┬──────────┘
                      │           │
              easytier0 mesh     localhost / mesh
                      │           │
                EasyTier peers   Gatus :8080 · Netdata :19999
```

The browser only talks to `lantel-core`. Gatus and Netdata stay on the server
side, which avoids CORS and keeps the firewall to one port.

## Quick start (NixOS)

Add the flake input:

```nix
inputs.lantel = {
  url = "github:zhiying-326/lantel";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Import the module and describe your devices:

```nix
modules = [
  inputs.lantel.nixosModules.default
  {
    services.lantel = {
      enable = true;
      port = 8484;
      gatusUrl = "http://127.0.0.1:8080";

      devices = [
        {
          id = "node-a";
          name = "node-a";
          kind = "server";
          role = "常开节点 · NixOS";
          meshIp = "10.0.0.2";
          netdataUrl = "http://127.0.0.1:19999";
        }
        {
          id = "node-b";
          name = "node-b";
          kind = "laptop";
          role = "主力机 · NixOS";
          meshIp = "10.0.0.1";
          netdataUrl = "http://10.0.0.1:19999";
        }
      ];
    };
  }
];
```

Then open `http://<mesh-ip-of-hub>:8484`.

The module opens the port on `easytier0` by default. Set
`services.lantel.firewallInterfaces = [ ... ]` or `openFirewall = false` if your
setup differs. `easytierCli` defaults to `pkgs.easytier`; set it if your
`easytier-cli` lives elsewhere.

Devices that are **not** in this list still show up automatically when they
join the mesh: they get the link-quality view without an agent. This is how a
Mac or phone can appear before an agent exists for it.

## Run from source

```bash
nix develop
cargo run -p lantel-core -- --config /tmp/lantel.toml
```

For frontend iteration, serve the panel from disk so CSS/JS changes are picked
up on refresh:

```bash
LANTEL_PANEL_DIR=crates/lantel-panel/web \
  cargo run -p lantel-core -- --config /tmp/lantel.toml
```

Example `/tmp/lantel.toml`:

```toml
listen = "127.0.0.1:8484"
poll_seconds = 10
mesh_poll_seconds = 5
gatus_url = "http://127.0.0.1:8080"
easytier_cli = "/run/current-system/sw/bin/easytier-cli"

[[devices]]
id = "node-a"
name = "node-a"
kind = "server"
role = "常开节点 · NixOS"
mesh_ip = "10.0.0.2"
netdata_url = "http://127.0.0.1:19999"
```

## API

All endpoints are same-origin JSON.

| Endpoint | Description |
| --- | --- |
| `GET /api/overview` | Device/check counts, 24h availability, mesh latency, relay latency, source health |
| `GET /api/devices` | Device list with online status, EasyTier link, latest host metrics |
| `GET /api/devices/{id}?range=15m\|1h\|6h` | Device detail plus CPU/memory/temperature/network/latency series |
| `GET /api/checks` | Gatus checks with latest result, latency and 24h uptime |
| `GET /api/mesh/traffic` | Aggregated `net.easytier0` throughput, last 15 minutes |
| `GET /api/mesh/latency` | Path-latency history sampled from EasyTier |
| `GET /api/health` | Version and process uptime |

## Phase 1 notes and limits

- Gatus provides check results and 24h uptime; Netdata provides host metrics
  and history. The panel replaces their UIs, not their data.
- Path-latency history is kept in memory (up to one hour) and resets when the
  hub restarts.
- There is no authentication. The security boundary is the encrypted EasyTier
  mesh plus the firewall; do not expose the panel port on other interfaces.
- Gatus endpoint names are mapped to devices by prefix (`<device-id>-<kind>`).
  `internet` is rendered as the public-internet check.

## Roadmap

- **Phase 2 — `lantel-agent` + SQLite.** Per-host sampling (10–30s) for CPU,
  memory, disk, network, temperature and uptime; hub pulls over the mesh;
  raw samples for 7–14 days and hourly rollups for 90 days. Linux first, macOS
  after. This replaces Netdata as the metrics backend. Panel API stays the same.
- **Phase 3 — native checks + alerts.** ICMP / TCP / HTTP checks with retries,
  a state machine, uptime history and notifications (ntfy / email / webhook).
  This retires the Gatus dependency.

## License

MIT.
