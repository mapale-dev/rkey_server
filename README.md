# rkery_server

[English](README.md) | [中文](ZH_CN_README.md)

`rkery_server` is a small HTTP service that periodically fetches RKey values from an upstream server (currently: NapCat HTTP API) and exposes the latest values via a simple endpoint.

It is designed to be extensible: upstream implementations live behind a `RkeyProvider` trait so more sources can be added later.

## Features

- Polls upstream every `POLL_INTERVAL_SECS` (default: 5 seconds)
- Stores the latest RKey in memory
- HTTP API to retrieve the latest RKey
- Single-line, colored logs: `[HH:MM:SS.mmm][LEVEL] ...`
- Provider abstraction for future upstream types

## Requirements

- Rust toolchain (stable)
- A reachable upstream server (e.g. NapCat)

## Quick Start

1) Create a `.env` file (recommended) based on `.env.example`.

2) Run:

```bash
cargo run
```

3) Query the latest RKey:

```bash
curl http://127.0.0.1:3000/rkey
```

If no successful poll has happened yet, the service returns HTTP 503:

```json
{"error":"rkey not ready"}
```

## Configuration

Configuration is loaded from environment variables. If a local `.env` exists, it will be loaded automatically.

Common variables:

- `R_KEY_SERVER_TYPE`
  - `napcat` (supported)
- `BIND_HOST` (default: `0.0.0.0`)
- `BIND_PORT` (default: `3000`)
- `POLL_INTERVAL_SECS` (default: `5`)

NapCat variables:

- `NAPCAT_HOST` (default: `localhost`)
- `NAPCAT_PORT` (default: `6234`)
- `NAPCAT_TOKEN` (required)

Logging:

- `RUST_LOG` (default: `info,tower_http=info,axum=info,hyper=warn,reqwest=warn`)
  - Example: `RUST_LOG=info`
  - Example: `RUST_LOG=info,rkery_server=debug`

## HTTP API

- `GET /rkey` (also accepts `POST /rkey`)
- `GET /` (alias for `/rkey`)
- `GET /health` -> `ok`

Response (when ready):

```json
{
  "private_rkey": "&rkey=...",
  "group_rkey": "&rkey=...",
  "expired_time": 1774939458,
  "updated_time": "2026-03-31 13:54:18"
}
```

Notes:

- `expired_time` is computed as the minimum of `(created_at + ttl)` among `private` and `group` entries.
- `updated_time` is the local time when the service updated the cached value.

## Logging Format

Logs are single-line and colored (when the terminal supports ANSI):

```
[15:54:27.246][INFO] http server listening bind_addr="0.0.0.0:3000"
```

If you see `DEBUG` logs while you expect `INFO`, check your `RUST_LOG` value. Module-specific rules (e.g. `rkery_server=debug`) override the global default.

## Project Layout

- `src/main.rs` - bootstrap: config, provider, poller, HTTP server
- `src/config/` - environment configuration
- `src/providers/` - upstream implementations (NapCat, future providers)
- `src/poller.rs` - periodic polling loop
- `src/state.rs` - shared in-memory state
- `src/api/` - HTTP routes
- `src/logging.rs` - custom single-line tracing formatter

## Adding a New Upstream Provider

1) Implement `RkeyProvider` in a new file under `src/providers/`.
2) Add it to `src/providers/mod.rs` and extend `build_provider()`.
3) Extend `RkeyServerType` parsing if you want a dedicated enum variant.

The provider interface is intentionally small:

- `fn name(&self) -> &'static str`
- `async fn fetch_rkey(&self) -> anyhow::Result<Rkey>`

## Troubleshooting

- `503 rkey not ready`
  - Upstream has not responded successfully yet. Check upstream connectivity and credentials.
- `NAPCAT_TOKEN is empty`
  - Set `NAPCAT_TOKEN` in `.env`.
- Unexpected debug logs
  - Ensure `RUST_LOG` does not include `rkery_server=debug`.

## License

GNU GENERAL PUBLIC LICENSE
