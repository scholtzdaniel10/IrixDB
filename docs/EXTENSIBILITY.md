# IrixDB — Future Extensibility

Extension points and where to add features later without overengineering v1.

---

## 1. Keep v1 small and solid

- **No premature abstraction**: One WAL file, one process, in-memory collections + file persistence. No pluggable storage engines or multi-node in v1.
- **Clear boundaries**: `irix-db` = storage and data model; `irix` = CLI, HTTP, auth, realtime. New features go in one of these or a new crate only when justified.
- **Boring choices**: JSON on disk, Tower/Axum, Tokio. Avoid custom protocols or formats until we hit real limits.

---

## 2. Extension points

### 2.1 Auth and RBAC

- **Where**: `irix` crate; middleware or per-route extractors that validate JWT and attach claims. Policy checks (e.g. “can write collection X”) in application code or a small `irix-auth` crate.
- **Extension**: Add `irix-auth` if we want reusable policy evaluation (e.g. expression-based rules). v1: simple role checks in the server after JWT validation.

### 2.2 Filtering (where conditions)

- **Where**: List endpoint today returns all docs in key order with limit/offset. Add a `filter` query param or JSON body (e.g. `{"field": "status", "op": "eq", "value": "active"}`). Evaluation in the server over the in-memory collection (or over a secondary index when present).
- **Extension**: Simple operators first (eq, ne, gt, gte, lt, lte, in). No SQL; no joins. A small expression evaluator or hand-written match is enough.

### 2.3 Secondary indexes

- **Where**: `irix-db`: `Collection` gains optional indexes (e.g. field name → sorted map or hash map). Maintained on insert/update/delete; used by list/filter to avoid full scan.
- **Extension**: Index metadata in collection config (or in snapshot meta); WAL stays the same (put/del by id). Rebuild indexes on replay from documents.

### 2.4 Optional schema validation

- **Where**: Before `insert_document` in the server (or inside `Store::insert_document` if we want engine-level enforcement). Use a JSON Schema crate to validate the document against a collection schema.
- **Extension**: Store schema in collection metadata or in a separate `schemas/` file; validate in the API layer so the engine stays schema-agnostic.

### 2.5 Realtime (WebSocket) details

- **Where**: Axum WebSocket endpoint in `irix`; on document put/del, broadcast to subscribers (e.g. by collection). State: set of subscribed connections and their filters.
- **Extension**: No new crate needed for v1; add a broadcast channel or a simple pub-sub over in-memory channels. Later: external message bus only if we go multi-process.

### 2.6 WAL rotation and compaction

- **Where**: `irix-db/wal.rs`. When the log file exceeds a size (or after snapshot), start a new segment (e.g. `00000001.jsonl`). Optionally compact by writing a snapshot and truncating or archiving old segments.
- **Extension**: Config: `wal.max_segment_size`, `wal.compact_after_snapshot`. Keep single-writer assumption.

### 2.7 Relational features (later, if ever)

- **Not in v1**: No SQL, no joins, no foreign keys.
- **Where they could go**: A separate query layer (e.g. “views” that join collections in application code or a simple query DSL) or a separate service that reads from IrixDB and exposes relational APIs. The document store remains the source of truth; no relational engine inside the core.
- **If we add “lookups”**: Optional reference resolution in the API (e.g. expand `user_id` to a nested `user` object when requested) is an API-layer feature, not a storage engine change.

---

## 3. What to avoid

- **Distributed consensus**: No Raft/Paxos in v1; single node only.
- **Multi-region / replication**: Out of scope for v1; design the WAL and snapshot so that a future replication layer could consume the log.
- **GraphQL / SQL**: Not in v1; add only if there is a clear product need and a bounded scope.
- **Kubernetes-specific code**: Run as a single binary; no CRDs or operator in the core repo.
- **Heavy policy engines**: RBAC can be simple checks (role + collection + operation); avoid a generic policy language until needed.

---

## 4. Summary

| Area            | v1 scope              | Extension point                          |
|-----------------|-----------------------|------------------------------------------|
| Auth            | JWT + simple RBAC      | Middleware; optional `irix-auth` crate  |
| Filtering       | Limit/offset only      | Query params + in-memory or index scan   |
| Indexes         | Primary key only       | Secondary indexes in `Collection`       |
| Schema          | None                   | JSON Schema in API layer                |
| Realtime        | WebSocket stub         | Broadcast on put/del in server           |
| WAL             | Single file, sync      | Rotation, compaction in `irix-db`      |
| Relational      | None                   | External layer or optional “lookups”    |

Keeping v1 small and solid makes it easier to add these later without breaking the core.
