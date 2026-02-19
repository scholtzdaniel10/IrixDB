# IrixDB — Project Structure

Repository layout and crate responsibilities. Matches common OSS Rust workspace conventions.

## Workspace layout

```
IrixDB/
├── Cargo.toml                 # Workspace root; members: irix, irix-db
├── .gitignore
├── README.md
├── docs/
│   ├── ARCHITECTURE.md        # System design, document model, data flow
│   └── PROJECT_STRUCTURE.md  # This file
└── crates/
    ├── irix/                  # Application binary: CLI, server, config, auth
    └── irix-db/              # Document store engine: collections, WAL, persistence
```

## Crate responsibilities

### `crates/irix` (binary)

- **Purpose**: Single executable `irix`; wires CLI, config, HTTP server, auth, and realtime.
- **Consumes**: `irix-db` for all document storage.
- **Key modules**:
  - `main.rs` — Entrypoint; parse CLI, load config, dispatch subcommands.
  - `cli.rs` — Subcommands: `init`, `dev`, `start`, `snapshot`, `restore`; argument parsing (clap).
  - `config.rs` — Load config (e.g. TOML); data dir, bind address, auth settings.
  - `server/` — HTTP API (CRUD, query), WebSocket realtime; holds `AppState` (config + store).
- **No** SQL, no storage engine implementation; that lives in `irix-db`.

### `crates/irix-db` (library)

- **Purpose**: Document store engine; usable as a library for tests or embedding.
- **Exports**: `Document`, `Collection`, `Store`, `Result`/`Error`; later WAL, snapshot, restore.
- **Key modules**:
  - `document.rs` — Document type (JSON-like value + primary key handling).
  - `collection.rs` — Collection: name, primary key field, in-memory document map (and later indexes).
  - `store.rs` — Store: collection registry, `open(path)` for persistence.
  - `wal.rs` — (Planned) Write-ahead log; append-only, replay on open.
  - `snapshot.rs` — (Planned) Snapshot and restore; deterministic on-disk format.
- **No** HTTP, no CLI, no auth; only storage and data model.

## Folder conventions

| Path              | Role                                                                 |
|-------------------|----------------------------------------------------------------------|
| `/`               | Workspace root; one `Cargo.toml`, one `README`, no application code. |
| `/docs`           | Design and contributor docs; not rendered by doc.rs.                 |
| `/crates/irix`    | Application crate; binary only in v1.                                |
| `/crates/irix-db` | Library crate; no binary.                                            |

## Naming and OSS

- **Repository**: `irixdb` or `IrixDB` (project name).
- **Binary**: `irix` (short, memorable).
- **Crates**: `irix` (app), `irix-db` (engine); lib name `irix_db` for Rust identifier.
- **Config/env**: `IRIX_CONFIG`, `IRIX_*` for env vars.
- **Data dir**: `.irix/` by default (local dev); overridable in config.

## Adding a new crate

- Add to workspace `Cargo.toml`: `members = [ ..., "crates/new-crate" ]`.
- Prefer a new crate when:
  - The code is a clear subsystem (e.g. auth, realtime) and you want to keep `irix` thin, or
  - The code is reusable (e.g. a separate `irix-auth` for JWT/RBAC).
- Keep v1 small: two crates (irix + irix-db) are enough until you need a third.

## Build and run

From repo root:

```bash
cargo build
cargo run -- init
cargo run -- dev
cargo run -- start
cargo run -- snapshot backup
cargo run -- restore backup
```

Tests:

```bash
cargo test
```
