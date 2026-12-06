# home-dock

A small, declarative portal and live health/data dashboard for self-hosted services across multiple machines.

- **One YAML file**: declare service groups, links, health probes, JSON metric extractors (RFC 6901 JSON Pointer), and whitelisted HTTP actions without modifying code.
- **Network-aware links**: links follow the hostname and protocol the visitor used (LAN IP, `.local` mDNS, or Tailscale MagicDNS).
- **Live health & data inspection**: polls configured endpoints in the background, surfaces key metrics on each card, and displays raw JSON responses and actions on the detail page.
- **MCP server catalog (`/mcp`)**: exposes a stateless Streamable HTTP MCP endpoint so AI agents and tools can query which servers run which applications, along with host addresses, ports, HTTP/HTTPS/MCP URLs, and live health status.
- **Single binary / container**: embeds the compiled Svelte 5 frontend into a Rust + axum server with no Node.js runtime in production.

## Quick start

```sh
npm --prefix client ci
npm --prefix client run build
cargo build --locked --release
```

Create a `dock.yaml`:

```yaml
title: Home Dock
poll_seconds: 15
timeout_ms: 2500
default_host: home-node
servers:
  - id: home-node
    name: home-node
    note: Primary home server
    addresses:
      - home-node
      - 192.0.2.10
groups:
  - id: main
    title: Main
    services:
      - id: example
        name: Example API
        note: Service description
        icon: server
        mcp: /mcp
        link:
          port: 8080
        health:
          url: http://127.0.0.1:8080/api/health
        metrics:
          - name: status
            url: http://127.0.0.1:8080/api/status
            fields:
              - label: Free RAM
                pointer: /system/ram_free
                format: bytes_gb
        actions:
          - id: reload
            label: Reload
            method: POST
            url: http://127.0.0.1:8080/api/reload
```

Validate and run:

```sh
target/release/home-dock --check dock.yaml
DOCK_CONFIG=./dock.yaml PORT=3000 target/release/home-dock
```

To place `home-dock` behind a reverse proxy (such as nginx) without exposing an extra TCP port, set `UNIX_SOCKET=/run/home-dock/dock.sock` instead of `PORT`.

## API

| Route | Description |
|---|---|
| `GET /healthz` | Plain-text liveness (`ok`) |
| `GET /api/health` | JSON health and version |
| `GET /api/dock` | Cached groups, health statuses, extracted metrics, and summary |
| `POST /api/refresh` | Trigger an immediate probe cycle and return the updated dock |
| `GET /api/services/{id}/data` | Raw captured JSON/text payloads for one service |
| `POST /api/services/{id}/actions/{action_id}` | Execute a whitelisted action from `dock.yaml` and re-probe |
| `POST /mcp` | Streamable HTTP MCP server (`dock_servers`, `dock_service`) |

## Verification

```sh
npm --prefix client run format:check
npm --prefix client run check
npm --prefix client test
npm --prefix client run build
npm --prefix client run lint:design
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --lib --bins --test port --test cdp
cargo test --test page   # real browser layout checks via CDP (set CHROME_CDP_URL to reuse an existing browser)
```

## License

[MIT](LICENSE)
