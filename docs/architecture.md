# Architecture

Lantel keeps the panel contract stable while the data plane evolves:

```
current    EasyTier CLI ─┐
           lantel-agent ─┼─► lantel-core ─► /api/* ─► lantel-panel
           native checks ┘        │
                                 └─ SQLite (samples, check results)

legacy     Gatus API ─┐
           Netdata API ─┴─► optional fallbacks, not required by the default stack
```

The frontend only talks to `/api/*`. Replacing a data source never requires a
frontend change.

## Collectors

### EasyTier

`lantel-core` executes:

```bash
easytier-cli -o json peer
```

every `mesh_poll_seconds` (default 5s). Each peer gives:

- `hostname`, `ipv4`, `cidr`
- `lat_ms`, `loss_rate`
- `rx_bytes`, `tx_bytes`
- `tunnel_proto`, `nat_type`, `version`

A peer with an empty `cidr` is a public relay; it is not a device. The local
peer has no latency and is marked `local: true`. Path latency samples are kept
in memory for up to one hour.

Devices come from two sources:

1. `[[devices]]` in the config (the static inventory).
2. Mesh peers that are not in the inventory. They are added automatically with
   a hostname-derived kind (`phone`, `mac`, `server`, `unknown`). This is what
   lets a Mac or phone appear before it has an agent.

A configured device that is absent from the peer table is shown offline
("last seen" currently lives in process memory).

### lantel-agent

The agent samples host metrics every `interval` seconds (default 5) and exposes
the latest snapshot at:

```
GET http://<mesh-ip>:8485/v1/snapshot
GET http://<mesh-ip>:8485/health
```

Snapshot shape (abridged):

```json
{
  "hostname": "node-a",
  "collected_at": 1797053284,
  "uptime_secs": 16849,
  "cpu_percent": 4.5,
  "cores": 16,
  "load": [2.88, 1.79, 2.35],
  "memory_used_bytes": 5669466112,
  "memory_total_bytes": 16004206592,
  "swap_used_bytes": 904511488,
  "swap_total_bytes": 8001679360,
  "temperature_c": 55.0,
  "disks": [{ "mount": "/", "file_system": "btrfs",
              "used_bytes": 72846102528, "total_bytes": 2047316328448 }],
  "networks": [{ "interface": "easytier0", "rx_bps": 49771.3,
                 "tx_bps": 2184.5, "rx_bytes_total": 64865830,
                 "tx_bytes_total": 3136404 }],
  "primary_interface": "easytier0",
  "net_rx_bps": 49771.3,
  "net_tx_bps": 2184.5,
  "os": "NixOS 27.05 (Axolotl)",
  "kernel": "7.3.8"
}
```

- CPU and memory come from `sysinfo`; network rates are deltas of the interface
  counters and are computed in the agent.
- The preferred interface is configurable (`--interface easytier0`); if it is
  missing, the agent falls back to a `easytier*` interface, then the busiest one.
- Temperature prefers `k10temp Tctl` / `coretemp Package`, then CPU/core
  sensors. Hosts without readable sensors report `null`.
- Disks list mount points with non-zero size; the hub uses `/` for the device
  view.
- The agent runs unprivileged and needs no capabilities; it only reads `/proc`,
  `/sys` and filesystem statistics and serves HTTP on the mesh.

The hub polls the agent every `poll_seconds` (default 10). It stores samples in
SQLite and keeps the latest snapshot in memory for `/api/devices`.

### Native checks

`lantel-core` runs checks as independent tasks:

- `tcp`: `TcpStream::connect(target)` with a timeout.
- `http`: `GET target` with a timeout, expected status (`expectedStatus`;
  any 2xx by default), optional `maxLatencyMs`.

Each probe appends a row to `check_results` and updates the in-memory `Check`
view. The UI's 24h uptime is computed from SQLite. Failed probes carry a
human-readable reason (`连接超时`, `HTTP 500`, `延迟 … > …`) that the panel shows
as a tooltip.

ICMP is not implemented yet. Device presence and path latency come from
EasyTier; TCP/HTTP checks cover the services that matter. A privileged ICMP
helper is on the roadmap.

### Legacy Gatus and Netdata

Both collectors remain in the code for compatibility:

- `gatus_url` is used only when no native `[[checks]]` are configured.
- `netdata_url` is used only for devices without `agent_url`.

The default deployment config sets neither. They can be removed in a future
cleanup; keeping them temporarily makes rollback to the phase-1 stack possible.

## Storage

SQLite lives at `/var/lib/lantel/lantel.db` by default (`database_path`):

```sql
CREATE TABLE samples (
  device_id TEXT NOT NULL,
  metric TEXT NOT NULL,    -- cpu, mem_used, mem_total, temp,
                           -- net_rx, net_tx, uptime, disk_used, disk_total
  ts INTEGER NOT NULL,
  value REAL NOT NULL,
  PRIMARY KEY (device_id, metric, ts)
) WITHOUT ROWID;

CREATE TABLE check_results (
  check_id TEXT NOT NULL,
  ts INTEGER NOT NULL,
  success INTEGER NOT NULL,
  latency_ms REAL,
  PRIMARY KEY (check_id, ts)
) WITHOUT ROWID;
```

- WAL mode, `synchronous=NORMAL`, 5s busy timeout.
- Raw retention is `retention_days` (default 30), cleaned hourly.
- Series queries downsample with `GROUP BY ts / bucket` so a 6h range returns
  roughly 240 points, not 3600.
- One transaction per agent snapshot writes all metrics for that timestamp.

## Device model

The `/api/devices` shape is described in the README. Conventions:

- `kind`: `server` | `laptop` | `phone` | `unknown`.
- `status`: `online` when the EasyTier peer or agent is reachable; `degraded`
  when a check fails or loss is above 5%; `offline` otherwise.
- `link.local`: the hub's own host; it has no path latency.
- `agent.available`: false for inventory devices without `agent_url` and for
  auto-discovered peers. Those devices show link quality only.
- `agent.disk_mount` / `agent.disk_used_mib` / `agent.disk_total_mib` come from
  the agent's root filesystem.

## HTTP server

`lantel-core` is a single axum service:

- `/api/*` handlers read an in-memory `RwLock<Cache>`; detail history queries
  SQLite; mesh traffic sums stored `net_rx`/`net_tx` series across devices.
- All other paths are served by the embedded `lantel-panel` assets.
  `LANTEL_PANEL_DIR` overrides the assets from disk for development.
- `Cache` holds peers, native checks, latest host snapshots, latency history and
  last-seen timestamps.
- A failing source sets an error flag but does not crash the hub; the UI shows a
  notice and keeps the last good data.

## Security

- The panel and agent have no authentication. They are meant for a trusted
  EasyTier mesh.
- The modules open the ports only on `easytier0` by default.
- Both services run as a dynamic system user with `ProtectSystem=strict`,
  `ProtectHome`, `PrivateTmp`, `PrivateDevices` and a restricted address-family
  set.
- The core needs outbound HTTP to the agents and the local EasyTier RPC; the
  agent only needs inbound HTTP and reads local kernel interfaces.
- Config files contain no secrets; EasyTier credentials stay in its own
  environment file.

## Next steps

- ICMP checks via a privileged helper or unprivileged ping sockets.
- Check state transitions, retries and notifications (ntfy / email / webhook).
- macOS agent packaging and launchd service.
- Disk utilization history and a dedicated disk card.
- Optional hourly rollups for longer retention.
