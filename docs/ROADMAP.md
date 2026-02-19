# IrixDB — What’s next

Bootstrap is done. Below is a practical order for the rest of v1 and a few polish items.

---

## v1 remaining (in order)

### 1. Auth (JWT + email/password + RBAC) — done

**Status:** Implemented.

- **Users:** Stored in collection `_users` (email = id, `password_hash`, `roles`).
- **Sign up:** `POST /auth/signup` — email + password → argon2 hash, store, return JWT.
- **Sign in:** `POST /auth/signin` — verify password, return JWT.
- **Protected routes:** All `/collections/*` require `Authorization: Bearer <token>`.
- **RBAC:** Collection `_users` is admin-only; others allowed for any authenticated user. Set `IRIX_JWT_SECRET` or `auth.jwt_secret` in config.

---

### 2. Realtime (WebSocket)

**Status:** Axum `ws` feature enabled; no endpoint or broadcast.

**Next steps:**

- Add route `GET /realtime` (or `/ws`) that upgrades to WebSocket.
- Protocol: client sends JSON messages, e.g. `{"sub": "collection_name"}` to subscribe, `{"unsub": "collection_name"}` to unsubscribe.
- Server keeps a set (or map) of connected clients and their subscribed collections (e.g. `Arc<RwLock<HashMap<CollectionName, Vec<Sender>>>>` or a broadcast channel per collection).
- On every `insert_document` / `remove_document` in the server, after WAL + store update, broadcast a message to subscribers of that collection (e.g. `{"collection": "x", "op": "put", "id": "y"}` or `"del"`).
- Optional: require JWT in the WebSocket handshake (query param or first message).

**Doc:** [docs/EXTENSIBILITY.md](EXTENSIBILITY.md) § 2.5.

---

### 3. Filtering (where conditions)

**Status:** List returns all docs in key order with limit/offset only.

**Next steps:**

- Add a **filter** to the list endpoint: query param (e.g. `?filter=status:eq:active`) or JSON body (e.g. `{"field": "status", "op": "eq", "value": "active"}`).
- Support a small set of ops: `eq`, `ne`, `gt`, `gte`, `lt`, `lte`, `in`.
- In the server: iterate (or use primary key range if applicable) and include only documents matching the filter; then apply limit/offset. No secondary indexes required for v1.

**Doc:** [docs/EXTENSIBILITY.md](EXTENSIBILITY.md) § 2.2.

---

## Polish (when convenient)

| Item | Notes |
|------|--------|
| **Tests** | Unit tests in `irix-db` for WAL replay, snapshot save/load, store insert/remove. One or two API integration tests (e.g. POST doc, GET doc) in `irix`. |
| **CI** | GitHub Actions: `cargo build`, `cargo test`, optionally `cargo clippy`. |
| **Repo URL** | After the repo exists, set `repository = "https://github.com/your-username/irixdb"` in root and crate `Cargo.toml`s. |
| **Optional schema** | If you want collection-level validation, add a JSON Schema check before `insert_document`; store schema in config or in a `schemas/` file. |

---

## After v1

- Secondary indexes (for faster filtered list).
- WAL rotation / compaction.
- Optional `irix-auth` crate if RBAC grows.

See [docs/EXTENSIBILITY.md](EXTENSIBILITY.md) for the full list and non-goals.
