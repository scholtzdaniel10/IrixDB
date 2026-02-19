# IrixDB

**Local-first, self-hosted document database** — one binary, file-backed, no central cloud.

- **Document-oriented**: JSON documents in collections; optional schema; primary key + optional indexes.
- **Local-first**: Run `irix dev` on your machine; data lives in a directory (e.g. `./.irix/data`).
- **Deploy with your app**: Same binary as `irix start`; ship the data directory next to your app. No vendor lock-in.

Inspired by Supabase’s DX; difference is **no cloud database** — the database runs locally in dev and alongside your app in production.

## Features (v1)

| Area       | Scope                                              |
|-----------|-----------------------------------------------------|
| Runtime   | Single binary `irix`; `dev` and `start` modes       |
| Storage   | File-based; document collections; WAL; snapshot/restore |
| Data model| Documents (JSON); collections; optional schema; PK indexing |
| API       | HTTP CRUD; filtering; pagination; JSON in/out       |
| Auth      | Email + password; JWT; RBAC                         |
| Realtime  | WebSocket subscriptions; push on document change    |
| CLI       | `init`, `dev`, `start`, `snapshot`, `restore`       |

**Non-goals (v1):** SQL, joins, distributed consensus, multi-region, GraphQL, Kubernetes-specific tooling.

## Quick start

```bash
# Build
cargo build

# Create data dir and default config
cargo run -- init

# Development (local data, default port 4123)
cargo run -- dev

# Production (configurable via config file or env)
cargo run -- start
```

## Project structure

- **`crates/irix`** — Binary: CLI, config, HTTP server, auth, realtime.
- **`crates/irix-db`** — Document store engine: collections, WAL, persistence.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for system design, [docs/PROJECT_STRUCTURE.md](docs/PROJECT_STRUCTURE.md) for repo layout, [docs/CRATE_SELECTION.md](docs/CRATE_SELECTION.md) for crate choices, [docs/STORAGE_DESIGN.md](docs/STORAGE_DESIGN.md) for persistence, and [docs/EXTENSIBILITY.md](docs/EXTENSIBILITY.md) for extension points.

## API (v1 skeleton)

| Method | Path | Description |
|--------|------|-------------|
| GET | `/health` | Liveness |
| GET | `/collections/:name/documents` | List documents (query: `limit`, `offset`) |
| POST | `/collections/:name/documents` | Insert document (body: JSON; `id` optional, generated if missing) |
| GET | `/collections/:name/documents/:id` | Get one document |
| PUT | `/collections/:name/documents/:id` | Upsert document |
| DELETE | `/collections/:name/documents/:id` | Delete document |

Auth and filtering (where conditions) are not yet wired; see [docs/CRATE_SELECTION.md](docs/CRATE_SELECTION.md) for planned auth crates.

## Configuration

- Config file: `.irix/config.toml` (or path set by `--config` / `IRIX_CONFIG`).
- Data directory: `data.dir` in config (default `.irix/data`).
- Server bind: `server.bind` (default `127.0.0.1:4123`).

## License

MIT OR Apache-2.0.
