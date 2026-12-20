# MikroTik Syslog Hub

All-in-one **MikroTik RouterOS** syslog monitoring, config-change auditing, and alert relay platform built **100% in Rust** using **Laravel Rust** (`laravel/rust` with Inertia + React + TypeScript + Tailwind CSS v4) and a high-throughput Rust UDP/TCP syslog ingestor.

## Architecture

```text
MikroTik Routers (UDP/TCP 5514)
        │
        ▼
┌───────────────────────────────┐
│  Rust Ingestor (ingestor/)    │  ← polls /api/internal/config every 15s
│  • RFC3164 / RouterOS parser  │
│  • Secret masking (***)       │
│  • ObjectStore (add/set/rem)  │
│  • Impact + Affects analysis  │
└──────┬────────────┬───────┬───┘
       │            │       │
       ▼            ▼       ▼
 Laravel Rust     WAHA     Zabbix Trapper
  (PostgreSQL   (WhatsApp)  (TCP 10051)
   / SQLite)
```

## Features

- **Rust Syslog Ingestor (`ingestor/`)**:
  - UDP & TCP listener (`0.0.0.0:5514`)
  - Tracks login sessions (`winbox`/`ssh`/`api`) to enrich config changes with source IP & protocol
  - Remembers entry state (`ObjectStore`) across `add`/`set`/`remove` and resets per router on reboot
  - Automatically masks secrets (`password`, `private-key`, `preshared-key`, `token`, `community`, script `source`, etc.)
  - Computes `*Impact:*`, `*Affects:*`, old → new diffs, and triple-backtick monospace RouterOS commands
  - Deduplicated WhatsApp delivery via WAHA + optional Zabbix Trapper (`ZBXD\x01`) and ASA Gateway HTTP webhook (`POST /zabbix`) forwarding
- **Laravel Rust Web Hub (`src/` + `resources/js/`)**:
  - **Dashboard**: 24h KPI cards, filterable event feed, config-change inspector modal with WhatsApp preview
  - **Routers**: Manage router IP → display name & Zabbix host mapping (unknown IPs auto-discovered)
  - **Settings**: Configure WAHA URL/API key/groups, Zabbix Trapper, ASA Gateway webhook (URL, Bearer token, event kinds filter, health test), and dual timezone formatting live from the browser

## Quick Start (Docker Compose)

```bash
cp .env.example .env
# Generate a random APP_KEY and INGEST_TOKEN in .env
docker compose up -d --build
```

- **Web Dashboard & Settings**: `http://localhost:8080`
- **Syslog Receiver**: UDP/TCP port `5514`

Configure RouterOS:

```routeros
/system logging action add name=syslog-hub target=remote remote=<HOST_IP> remote-port=5514
/system logging add action=syslog-hub topics=info,warning,error,critical
```

## Local Development & Testing

```bash
npm install
npm run build
cargo test --workspace
```

## ASA Gateway Webhook Integration

Enable **ASA Gateway Integration** in **Settings** to forward normalized alerts to a compatible ASA Gateway (`POST {gateway_url}/zabbix` with `Authorization: Bearer {gateway_token}`). Configure which event kinds are forwarded (default: `critical,login_fail`) and use **Test Gateway Health** (`GET {gateway_url}/health`) to verify connectivity.
