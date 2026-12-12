# Lantel

**LAN telemetry, at a glance.**

Lantel is a device-centric telemetry panel for an EasyTier mesh. Every device
that joins the mesh appears on one page with its link quality, host metrics and
checks — in Chinese, with switchable Catppuccin and Dracula themes.

> Status: **phase 3**. `lantel-core`, `lantel-agent`, the embedded panel,
> SQLite time series and TCP/HTTP checks are implemented. Gatus and Netdata have
> been removed.

## Components

- **`lantel-core`** — Rust hub (axum). Discovers EasyTier peers, polls the host
  agents, runs TCP/HTTP checks, stores samples and check results in SQLite, and
  serves the panel API. One per mesh.
- **`lantel-agent`** — small per-host daemon. Reads CPU, memory, disk, network,
  temperature and uptime locally and exposes a read-only JSON snapshot on the
  mesh. It keeps no history. One per Linux host (macOS planned).
- **`lantel-panel`** — dependency-free HTML/CSS/JS frontend with hand-drawn SVG
  charts. It has separate overview, devices, link and checks pages, a
  collapsible sidebar and five switchable themes. It is embedded into
  `lantel-core`, so deployment is one binary.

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
              │  ├─ TCP/HTTP checks          │
              │  ├─ polls lantel-agent       │
              │  └─ SQLite samples/checks    │
              └───────┬───────────┬──────────┘
                      │           │
              easytier0 mesh     localhost / mesh
                      │           │
                EasyTier peers   lantel-agent :8485
                                 (one per host)
```

The browser only talks to `lantel-core`. Agents serve a read-only endpoint on
the mesh, so the firewall only needs two ports: 8484 for the panel and 8485 for
the agents.

## Panel

- **Pages** — 概览, 设备, 链路 and 检查 are separate views reached from the
  sidebar; selecting a device opens its detail page.
- **Sidebar** — collapses to an icon rail. The selected page lives in the URL
  hash; the collapsed/expanded state is saved in browser storage.
- **Themes** — Catppuccin Mocha (default), Macchiato, Frappé, Latte and Dracula.
  Use the palette button in the sidebar or top bar; the choice is saved in
  `localStorage`. Light theme (Latte) is fully supported.

## Quick start (NixOS)

Add the flake input:

```nix
inputs.lantel = {
  url = "github:zhiying-326/lantel";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Run the agent on every host that should report metrics:

```nix
modules = [
  inputs.lantel.nixosModules.agent
  {
    services.lantel-agent = {
      enable = true;
      port = 8485;
      interface = "easytier0";
    };
  }
];
```

Run the hub on one always-on host:

```nix
modules = [
  inputs.lantel.nixosModules.default
  {
    services.lantel = {
      enable = true;
      port = 8484;

      devices = [
        {
          id = "node-a";
          name = "node-a";
          kind = "server";
          role = "常开节点 · NixOS";
          meshIp = "10.0.0.2";
          agentUrl = "http://127.0.0.1:8485";
        }
        {
          id = "node-b";
          name = "node-b";
          kind = "laptop";
          role = "主力机 · NixOS";
          meshIp = "10.0.0.1";
          agentUrl = "http://10.0.0.1:8485";
        }
      ];

      checks = [
        {
          id = "node-a-ssh";
          name = "SSH";
          group = "services";
          deviceId = "node-a";
          type = "tcp";
          target = "10.0.0.2:22";
        }
        {
          id = "internet";
          name = "公网连通";
          group = "internet";
          type = "http";
          target = "https://www.baidu.com";
          intervalSeconds = 60;
          timeoutMs = 8000;
          expectedStatus = 200;
          maxLatencyMs = 5000;
        }
      ];
    };
  }
];
```

Then open `http://<mesh-ip-of-hub>:8484`.

Both modules open their ports on `easytier0` by default. Set
`firewallInterfaces = [ ... ]` or `openFirewall = false` if your setup differs.
`easytierCli` defaults to `pkgs.easytier`.

Devices that are **not** in this list still show up automatically when they
join the mesh: they get the link-quality view without an agent. This is how a
Mac or phone can appear before an agent exists for it.

## Checks

Checks support `tcp` and `http`:

| Option | Meaning |
| --- | --- |
| `type` | `tcp` (host:port) or `http` (URL) |
| `target` | `10.0.0.2:22` or `https://example.com` |
| `intervalSeconds` | probe interval, default 30 |
| `timeoutMs` | probe timeout, default 3000 |
| `expectedStatus` | exact HTTP status; default any 2xx |
| `maxLatencyMs` | fail above this latency |

Results are stored in SQLite and the 24h uptime is computed from them. Device
presence/latency still comes from EasyTier; use TCP checks for services and
HTTP checks for web endpoints. ICMP is not implemented yet (a TCP check or the
EasyTier peer table covers reachability for now).

## Prebuilt releases

Every `v*` tag triggers `.github/workflows/release.yml`:

1. Build static `x86_64-unknown-linux-musl` binaries for `lantel-core` and
   `lantel-agent`.
2. Publish them (plus `SHA256SUMS`) as a GitHub Release.
3. Commit the asset URLs and hashes into `nix/release.nix` on `main`.

The flake's `lantel-core` / `lantel-agent` packages fetch those assets and
verify the hashes, so NixOS hosts never compile Rust. The source packages remain
available as `lantel-core-src` / `lantel-agent-src`.

Cut a release:

```bash
git tag v0.3.0
git push origin v0.3.0
```

Consumers update with `nix flake update lantel`. Before the first release (or on
a platform without an asset), the packages fall back to building from source.

## Run from source

```bash
nix develop
cargo run -p lantel-agent -- --listen 127.0.0.1:8485 --interface easytier0
cargo run -p lantel-core -- --config /tmp/lantel.toml
```

Use `nix build .#lantel-core-src` / `.#lantel-agent-src` to build the source
packages explicitly.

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
database_path = "/tmp/lantel.db"
retention_days = 30
easytier_cli = "/run/current-system/sw/bin/easytier-cli"

[[devices]]
id = "node-a"
name = "node-a"
kind = "server"
role = "常开节点 · NixOS"
mesh_ip = "10.0.0.2"
agent_url = "http://127.0.0.1:8485"

[[checks]]
id = "node-a-ssh"
name = "SSH"
group = "services"
device_id = "node-a"
type = "tcp"
target = "10.0.0.2:22"
interval_seconds = 30
timeout_ms = 3000
```

## API

All endpoints are same-origin JSON.

| Endpoint | Description |
| --- | --- |
| `GET /api/overview` | Device/check counts, 24h availability, mesh latency, relay latency, source health |
| `GET /api/devices` | Device list with online status, EasyTier link, latest agent metrics |
| `GET /api/devices/{id}?range=15m\|1h\|6h` | Device detail plus CPU/memory/temperature/network/latency series from SQLite |
| `GET /api/checks` | Checks with latest result, latency and 24h uptime |
| `GET /api/mesh/traffic` | Aggregated `easytier0` throughput, last 15 minutes |
| `GET /api/mesh/latency` | Path-latency history sampled from EasyTier |
| `GET /api/health` | Version and process uptime |

## Storage

`lantel-core` writes to `/var/lib/lantel/lantel.db` by default:

- `samples(device_id, metric, ts, value)` — CPU, memory, temperature, network,
  disk and uptime samples, polled every 10 seconds.
- `check_results(check_id, ts, success, latency_ms)` — one row per probe.

Raw data is kept for 30 days (`retentionDays`). Series queries downsample with
a time bucket so the panel always receives a bounded number of points. The
database runs in WAL mode.

## Limits

- There is no authentication. The security boundary is the encrypted EasyTier
  mesh plus the firewall; do not expose the ports on other interfaces.
- Path-latency history is kept in memory (up to one hour) and resets when the
  hub restarts.
- Check uptime starts when the hub first runs; a fresh database reports 100%
  after the first probe.
- The agent currently targets Linux. The `sysinfo`-based collector is portable
  to macOS, but packaging and launchd support are still on the roadmap.
- Phones cannot run an agent; they appear as EasyTier peers with link quality.

## Roadmap

- ICMP checks (or a privileged helper) for direct reachability probes.
- Notifications: ntfy / email / webhook on check transitions.
- macOS agent packaging and launchd service.
- Disk utilization history and a dedicated disk card in the panel.
- Release binaries and a GitHub Actions matrix.

## License

MIT.
