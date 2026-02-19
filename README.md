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

# Initialize (creates .irix/ with config.toml and auto-generated JWT secret)
cargo run -- init

# Development (local data, default port 4123)
cargo run -- dev

# Sign up a user
curl -X POST http://localhost:4123/auth/signup \
  -H "Content-Type: application/json" \
  -d '{"email":"user@example.com","password":"password123"}'

# Promote user to admin (for first admin, run before starting server or use direct DB access)
cargo run -- user promote user@example.com

# Production (configurable via config file or env)
cargo run -- start
```

## Project structure

- **`crates/irix`** — Binary: CLI, config, HTTP server, auth, realtime.
- **`crates/irix-db`** — Document store engine: collections, WAL, persistence.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for system design, [docs/PROJECT_STRUCTURE.md](docs/PROJECT_STRUCTURE.md) for repo layout, [docs/CRATE_SELECTION.md](docs/CRATE_SELECTION.md) for crate choices, [docs/STORAGE_DESIGN.md](docs/STORAGE_DESIGN.md) for persistence, [docs/EXTENSIBILITY.md](docs/EXTENSIBILITY.md) for extension points, and **[docs/ROADMAP.md](docs/ROADMAP.md) for what’s next**.

## API (v1)

| Method | Path | Description |
|--------|------|-------------|
| GET | `/health` | Liveness (no auth) |
| POST | `/auth/signup` | Register: `{ "email", "password" }` → `{ "token" }` |
| POST | `/auth/signin` | Login: `{ "email", "password" }` → `{ "token" }` |
| GET | `/collections/:name/documents` | List (JWT; query: `limit`, `offset`) |
| POST | `/collections/:name/documents` | Insert (JWT; body: JSON) |
| GET | `/collections/:name/documents/:id` | Get one (JWT) |
| PUT | `/collections/:name/documents/:id` | Upsert (JWT) |
| DELETE | `/collections/:name/documents/:id` | Delete (JWT) |

**Auth:** All collection routes require `Authorization: Bearer <token>`. RBAC: collection `_users` is admin-only. New users get role `user`; promote to admin with `irix user promote <email>`.

## Configuration

- Config file: `.irix/config.toml` (or path set by `--config` / `IRIX_CONFIG`).
- Data directory: `data.dir` in config (default `.irix/data`).
- Server bind: `server.bind` (default `127.0.0.1:4123`).
- **JWT secret:** `auth.jwt_secret` in config or env `IRIX_JWT_SECRET` (required for signup/signin; use a long random string).

## License

MIT OR Apache-2.0.
