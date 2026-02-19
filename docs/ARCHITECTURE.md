# IrixDB — System Architecture

## 1. High-level picture

IrixDB is a **single-process, file-backed document server**. One binary (`irix`) runs in two modes:

- **`irix dev`** — development: uses a local data directory (e.g. `./.irix/data`), HTTP + WebSocket on a dev port.
- **`irix start`** — production: same process, configurable data path and bind address; typically run next to your app (same host/container).

There is **no central cloud database**. The database is the directory on disk you point it at. Deploy that directory (or its snapshots) with your app for production.

```
┌─────────────────────────────────────────────────────────────────┐
│                        IrixDB Process                            │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────────────┐  │
│  │   CLI    │  │  HTTP    │  │ WebSocket│  │  Storage Engine  │  │
│  │ (clap)   │  │  (axum)  │  │ (realtime)│  │  (doc + WAL)    │  │
│  └────┬─────┘  └────┬─────┘  └────┬─────┘  └────────┬─────────┘  │
│       │             │              │                  │            │
│       └─────────────┴──────────────┴──────────────────┘            │
│                              │                                    │
│                    ┌─────────▼─────────┐                          │
│                    │  Auth + RBAC      │                          │
│                    │  (JWT, policies)  │                          │
│                    └─────────┬─────────┘                          │
│                              │                                    │
│                    ┌─────────▼─────────┐                          │
│                    │  Document Store   │                          │
│                    │  (collections,    │                          │
│                    │   indexes, WAL)   │                          │
│                    └─────────┬─────────┘                          │
└──────────────────────────────┼───────────────────────────────────┘
                               │
                    ┌──────────▼──────────┐
                    │   File system       │
                    │   (data dir, WAL,   │
                    │    snapshots)       │
                    └────────────────────┘
```

---

## 2. Document model

### 2.1 Core concepts

- **Document** — A JSON-like value: nested objects, arrays, strings, numbers, booleans, null. Stored and returned as JSON. One document has one **primary key** (e.g. `id`) used for identity and indexing.
- **Collection** — A named container of documents (like a table, but schema-flexible). Each collection has:
  - A name (e.g. `users`, `orders`).
  - A configurable primary key field (default `id`).
  - Optional schema (JSON Schema) for validation.
  - Optional secondary indexes (v1: optional; can be added later).
- **No SQL, no joins in v1** — All access is by collection + document id or by query (filter + pagination). References (e.g. `user_id` in a document) are data only; the engine does not enforce or resolve them in v1.

### 2.2 Document identity and indexing

- Every document is identified by a **primary key** (e.g. `id`). The engine indexes this for point lookups and uniqueness within the collection.
- **Secondary indexes** are optional in v1; when present, they allow efficient filter/range queries on chosen fields.
- **Schema validation** is optional: if a JSON Schema is attached to a collection, documents are validated on insert/update.

### 2.3 What “document-oriented” means here

- You store and retrieve **whole documents** (JSON).
- No normalisation: related data can live in one document (e.g. embedded addresses) or be split across collections with references (e.g. `user_id`). The engine does not join; the app resolves references if needed.
- This keeps v1 simple and matches many app backends (APIs, mobile, dashboards) that work in terms of “resources” and JSON.

---

## 3. Local-first and deploy

### 3.1 Local-first development

- Developer runs `irix dev` on their machine.
- Data lives in a **local directory** (e.g. `./.irix/data`). No account, no cloud.
- Same HTTP/WebSocket API as production; the app (or frontend) talks to `http://localhost:<port>`.
- Snapshots (e.g. `irix snapshot`) back up or export that directory’s state.

### 3.2 Production deploy

- **Same binary**, different command: `irix start`.
- **Same data model and API**; only config (data path, port, auth secrets) changes.
- The “database” is the **data directory** IrixDB is configured to use. You deploy that directory (or restore from a snapshot) next to your app:
  - Single VM: run `irix start` and your app on the same machine; app calls `http://localhost:<port>` or a reverse proxy.
  - Container: one container (or sidecar) runs `irix start` with a volume for the data dir; app container uses that service.
- No vendor lock-in: data is files; you can snapshot, backup, and move them.

### 3.3 No distributed system in v1

- One IrixDB process per data directory.
- No replication, no consensus, no multi-region. Optional replication can be a later extension.

---

## 4. Data flow end-to-end

### 4.1 Read path

1. Client sends HTTP request (e.g. `GET /collections/users/documents/<id>` or `POST /collections/users/query` with filter + pagination).
2. API layer parses the request and checks **auth**: JWT validated, RBAC policies applied (e.g. “can read collection `users`”).
3. Storage layer: **primary key lookup** for single-doc; for query, **filter + pagination** (using primary index and optional secondary indexes).
4. Documents are read from the **document store** (backed by the on-disk layout: segments and/or WAL-replayed state).
5. Response is JSON (single document or list + pagination metadata).

### 4.2 Write path

1. Client sends `POST/PUT/PATCH/DELETE` with body (for writes) and auth.
2. API layer checks **auth and RBAC** (e.g. “can insert into `orders`”).
3. Optional **schema validation** runs for the target collection.
4. **WAL append**: the mutation (insert/update/delete) is appended to the write-ahead log so it is durable and recoverable.
5. **In-memory / on-disk structure** is updated (document store and indexes).
6. **Realtime**: subscribed clients (WebSocket) get notified of the change (collection + document id, and optionally payload).
7. HTTP response returned (e.g. 201 with document).

### 4.3 Realtime

- Clients open a **WebSocket** to a well-known path (e.g. `/realtime`), with JWT for auth.
- They **subscribe** to one or more collections (and optionally filters).
- When a document in a subscribed collection is inserted/updated/deleted, the server **pushes** a message to those clients.
- No polling; minimal payload (e.g. collection, id, operation type; full doc optional).

### 4.4 Snapshot and restore

- **Snapshot**: Deterministic dump of the document store (and optionally WAL state) into a portable format (e.g. a directory or archive). Used for backup or migration.
- **Restore**: Load a snapshot into a (usually empty) data directory so that `irix start` or `irix dev` runs against that state. WAL replay can be used to bring the store to a consistent point.

---

## 5. Summary

| Aspect            | Choice                                                                 |
|-------------------|------------------------------------------------------------------------|
| Process model     | Single binary, one process per data directory                         |
| Data model        | Document-oriented (JSON), collections, optional schema, PK + optional indexes |
| Persistence       | File-based; WAL + document store; deterministic layout where possible |
| API               | HTTP CRUD + query (filter, pagination); JSON in/out                    |
| Auth              | Email/password, JWT, RBAC enforced in the backend                      |
| Realtime          | WebSocket subscriptions; push on document change                       |
| Local-first       | `irix dev` uses local dir; same binary and API                         |
| Deploy            | `irix start` with same binary; data dir deployed/restored with app    |
| Non-goals (v1)    | SQL, joins, distributed consensus, multi-region, GraphQL, K8s-specific |

This gives you a clear, predictable system: one process, one data dir, documents in collections, file-backed, with a simple request/response and push path and a clear place for future extensions (e.g. secondary indexes, optional replication).
