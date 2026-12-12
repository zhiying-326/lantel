# Architecture

Lantel keeps the panel contract stable while the data plane evolves:

```
phase 1    EasyTier CLI ─┐
           Gatus API   ─┼─► lantel-core ─► /api/* ─► lantel-panel
           Netdata API ─┘

phase 2    EasyTier CLI ─┐
           lantel-agent ─┼─► lantel-core ─► /api/* ─► lantel-panel
           Gatus API   ─┘        │
                                └─ SQLite (time series)

phase 3    EasyTier CLI ─┐
           lantel-agent ─┼─► lantel-core ─► /api/* ─► lantel-panel
           native checks ┘        │
                                 └─ SQLite (samples, checks, events)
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

A configured device that is absent from the peer table is shown offline.
"Last seen" currently lives in process memory.

### Gatus

`GET /api/v1/endpoints/statuses` supplies the latest result per endpoint.
Uptime comes from `GET /api/v1/endpoints/{key}/uptimes/24h` and is cached for
60 seconds.

Endpoint-to-device mapping is by name prefix:

```
samsung-ssh      → device samsung, label SSH
wujie14-netdata  → device wujie14, label Netdata
internet         → global check, label 公网连通
```

Label translation:

| suffix | label |
| --- | --- |
| `ping` | 连通性 |
| `ssh` | SSH |
| `easytier` | EasyTier |
| `netdata` | Netdata |
| `internet` | 公网连通 |

Check state is `success` + latest `conditionResults`. Failed conditions are
kept on the check for the tooltip.

### Netdata

For every configured device with `netdata_url`, the hub polls Netdata's v1 API:

| Chart | Derivation |
| --- | --- |
| `system.cpu` | sum of all dimensions (`guest_nice` … `iowait`) → % |
| `system.ram` | `used` dimension → MiB; total from `/api/v1/info` `ram_total` |
| `net.easytier0` | `received` / `sent` (kbit/s → bytes/s); falls back to `system.net` |
| `system.uptime` | seconds |
| `sensors.temperature_*` | `_input` chart discovered once, preferring `coretemp` / `k10temp` / `cpu` / `thermal` |

History for the detail page is fetched on demand:

```
/api/v1/data?chart=<chart>&after=-<seconds>&points=<n>&format=json
```

The panel offers 15 minutes, 1 hour and 6 hours. CPU and memory use a dynamic
y-axis so low utilization is still visible; memory keeps the used/total ratio
in the card.

## Device model

The `/api/devices` shape is described in the README. A few conventions:

- `kind`: `server` | `laptop` | `phone` | `unknown`.
- `status`: `online` when the peer or agent is reachable; `degraded` when a
  check fails or loss is above 5%; `offline` otherwise.
- `link.local`: the hub's own host; it has no path latency.
- `agent.available`: false for inventory devices without `netdata_url` and for
  auto-discovered peers. Those devices show link quality only.

## HTTP server

`lantel-core` is a single axum service:

- `/api/*` handlers read an in-memory `RwLock<Cache>` and, for detail history,
  query Netdata on demand.
- All other paths are served by `lantel-panel` (embedded assets).
  `LANTEL_PANEL_DIR` overrides the assets from disk for development.
- `Cache` holds peers, checks, Netdata snapshots, latency history and last-seen
  timestamps. It is intentionally small; phase 2 moves persistent data to
  SQLite.

Collectors are spawned once at startup and loop independently. A failing data
source sets an error flag but does not crash the hub; the UI shows a notice and
keeps the last good data.

## Security

- The panel has no authentication. It is meant for a trusted EasyTier mesh.
- The module opens the port only on `easytier0` by default.
- `lantel-core` runs as a dynamic system user with `ProtectSystem=strict`,
  `ProtectHome`, `PrivateTmp`, `PrivateDevices` and a restricted address-family
  set. It only needs outbound HTTP to Gatus/Netdata and the local EasyTier RPC.
- Config files contain no secrets; EasyTier credentials stay in its own
  environment file.

## Phase 2 agent protocol (planned)

The hub will pull, not receive pushes, so an offline agent does not lose data
elsewhere and the hub restarts do not require agent connections:

```
GET http://<mesh-ip>:<agent-port>/v1/snapshot
{
  "cpu_percent": 7.8,
  "mem_used_mib": 512,
  "mem_total_mib": 3780,
  "disk": [{ "mount": "/", "used_gib": 120, "total_gib": 256 }],
  "net": [{ "interface": "easytier0", "rx_bps": 1234, "tx_bps": 567 }],
  "temperature_c": 35.0,
  "uptime_secs": 4200
}
```

The hub samples every 10–30 seconds and stores samples in SQLite. Raw samples
are kept for 7–14 days, hourly rollups for 90 days. The panel API keeps the
current shape, so `lantel-panel` does not change.

## Phase 3 checks (planned)

Checks move into `lantel-core`:

- ICMP, TCP and HTTP(S) with timeout and expected status.
- Retry policy and a three-state machine (up / degraded / down).
- Uptime windows (24h, 7d, 30d) computed from stored samples.
- Events and notifications (ntfy / email / webhook).

Gatus can then be removed, or kept as an optional deep-dive UI.
