# IrixDB — Crate Selection

Recommended Rust crates for v1, with justification. Prefer boring, well-maintained, widely adopted choices.

---

## 1. HTTP server — **axum**

**Crate:** `axum` (and `tower`, `tower-http` as needed)

**Why:**

- **Tower ecosystem**: Axum is built on Tower (services, layers, middleware). Middleware (auth, logging, CORS) composes cleanly. No need for a separate “framework” abstraction.
- **Extractors**: Typed request parsing (JSON body, path params, query, state) with `FromRequest`. Fits our API style: `State<AppState>`, `Json<Document>`, path/query for collection and id.
- **No async abstraction lock-in**: Uses `tokio` and `std::future`; we’re not tied to a custom runtime.
- **JSON and WebSocket**: First-class `Json` extractor and `ws` WebSocket support. One stack for REST and realtime.
- **Maturity**: Used in production widely; active maintenance; works well with `tower-http` (CORS, compression, trace).

**Alternatives considered:** Actix-web (heavier, different model); warp (less active). Axum is the current default recommendation for new Rust HTTP APIs.

---

## 2. CLI — **clap**

**Crate:** `clap` with `derive` feature

**Why:**

- **Derive API**: `#[derive(Parser)]` and `#[derive(Subcommand)]` keep CLI definition next to the types. Easy to extend with `init`, `dev`, `start`, `snapshot`, `restore` and their options.
- **Standard**: De facto standard for Rust CLIs; good docs, env fallback (`IRIX_CONFIG`), help generation.
- **No overkill**: We don’t need REPL or interactive prompts; subcommands + flags are enough for v1.

---

## 3. Serialization — **serde** + **serde_json**

**Crates:** `serde` (with `derive`), `serde_json`

**Why:**

- **Document model**: Documents are JSON-like; we store and return JSON. `serde_json::Value` is the natural in-memory representation; `serde` for config, API DTOs, and any typed structs.
- **Ecosystem**: Every HTTP and storage crate integrates with serde. One serialization story across the project.
- **No schema yet**: For optional schema validation we can add `jsonschema` or similar later; serde stays the core.

---

## 4. Auth — **jsonwebtoken** + **argon2**

**Crates:** `jsonwebtoken`, `argon2`

**Why:**

- **JWT**: We need signed, stateless tokens for API auth. `jsonwebtoken` handles encoding/decoding and verification (alg, expiry, audience). Simple middleware can extract `Authorization: Bearer <token>` and attach claims to request (or reject).
- **Password hashing**: Email + password implies storing hashes. **argon2** is the modern default (Argon2id); resistant to GPU/ASIC; `argon2` crate is well used and supports configurable params. Avoid plain bcrypt for new systems unless constrained.
- **RBAC**: Implemented in our own layer: after JWT validation we have identity (e.g. user id + roles); policy checks (e.g. “can write collection X”) live in application code, not in a crate. No need for a “policy engine” crate in v1.

---

## 5. Realtime — **axum WebSocket** (+ **tokio-tungstenite** if needed)

**Approach:** Use axum’s built-in WebSocket support (`axum::extract::ws`).

**Why:**

- **Single stack**: Same server, same state; no separate WebSocket server. Subscriptions can read from `AppState` (e.g. broadcast channels per collection).
- **axum::extract::ws**: Wraps `tokio-tungstenite`; we get a stream of text/binary frames. Protocol (subscribe/unsubscribe, push payload) we define ourselves (e.g. JSON messages). No need for a separate “realtime crate” in v1.
- **Scaling later**: If we outgrow in-process broadcast, we can introduce a channel or pub/sub crate; the API (WebSocket endpoint, message shape) stays the same.

---

## 6. Config loading — **toml**

**Crate:** `toml` (already in use)

**Why:**

- **Format**: TOML is readable and sufficient for data dir, bind address, JWT secret, optional auth settings. No need for multiple config formats in v1.
- **Manual merge**: We load one file (e.g. `.irix/config.toml`), deserialize into a `Config` struct, and apply defaults in code. No need for the `config` crate’s layered merging until we have many env-specific overrides.
- **Env override**: Critical values (e.g. `IRIX_CONFIG`, `IRIX_JWT_SECRET`) can be read from the environment in our own code; keeps dependencies minimal.

---

## 7. Runtime and async — **tokio**

**Crate:** `tokio` with required features (e.g. `rt-multi-thread`, `net`, `fs`, `sync`, `signal`)

**Why:**

- **De facto async runtime**: Axum and Tower run on Tokio. One runtime for network, file I/O, and channels.
- **No abstraction**: We don’t introduce a generic “async runtime” trait; we use Tokio directly. Keeps the stack predictable and avoids unnecessary abstraction.

---

## 8. Logging / observability — **tracing**

**Crates:** `tracing`, `tracing-subscriber`

**Why:**

- **Structured**: Spans and events with fields; can be forwarded to OpenTelemetry or log aggregators later without changing call sites.
- **Tower integration**: `tower-http::trace` uses tracing; one logging story for the app and HTTP.
- **Env filter**: `tracing-subscriber::EnvFilter` (e.g. `IRIX_LOG=irix=info,tower_http=debug`) is enough for v1.

---

## 9. Error handling — **anyhow** (binary) + **thiserror** (libraries)

**Crates:** `anyhow` (irix), `thiserror` (irix-db)

**Why:**

- **anyhow**: In the binary, we want easy propagation and user-facing messages; `anyhow::Result` and `anyhow::Error` are appropriate.
- **thiserror**: In irix-db we want typed errors (e.g. `Error::Io`, `Error::Corrupt`) for callers to handle or map; `thiserror` keeps error definitions concise and supports `#[from]` for std/tokio errors.

---

## Summary table

| Concern      | Crate(s)              | Role                                      |
|-------------|------------------------|-------------------------------------------|
| HTTP server | axum, tower, tower-http| REST API, middleware, optional CORS/trace |
| CLI         | clap (derive)          | Subcommands, flags, env                   |
| Serialization | serde, serde_json    | Config, documents, API in/out             |
| Auth        | jsonwebtoken, argon2   | JWT issue/verify, password hashing        |
| Realtime    | axum WebSocket         | WS endpoint, push on document change     |
| Config      | toml                   | Single config file, defaults in code     |
| Runtime     | tokio                  | Async runtime                             |
| Observability | tracing, tracing-subscriber | Logs, spans, env filter              |
| Errors      | anyhow (bin), thiserror (lib) | Propagation vs typed errors          |

We avoid: custom async runtimes, GraphQL, heavy policy engines, and extra “framework” layers. Each crate has a clear, narrow role.
