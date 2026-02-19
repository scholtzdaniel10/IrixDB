# IrixDB — Data Storage Design

File-based persistence, WAL, snapshot/restore, and crash consistency for the document store.

---

## 1. On-disk layout

All paths are relative to the **data directory** (e.g. `.irix/data`).

```
<data_dir>/
├── wal/
│   └── 00000000.jsonl     # Write-ahead log (append-only, one file for v1)
├── collections/
│   └── <name>/
│       └── data.json      # Optional: current doc set (after snapshot or compaction)
└── snapshots/
    └── <timestamp>/
        ├── meta.json      # List of collection names + primary_key_field
        └── <collection_name>.json   # Array of documents (deterministic order)
```

- **wal/** — Write-ahead log. v1: single file `00000000.jsonl` (newline-delimited JSON, one record per line). Can be rotated later (e.g. by size or on snapshot).
- **collections/** — One subdir per collection. Optional `data.json` holds the current document set for that collection (used after restore or compaction). If absent, state is rebuilt by replaying WAL.
- **snapshots/** — Each snapshot is a directory named by timestamp (e.g. `20250219120000`). Portable: copy the directory to backup or another node; restore by loading into an empty store.

---

## 2. Document storage format

- **In memory**: `Document(serde_json::Value)`; collection = `BTreeMap<String, Document>` keyed by primary key.
- **On disk (WAL)**: One JSON object per line (NDJSON). Each line is a **mutation record**:
  - `{"op":"put","col":<name>,"id":<id>,"doc":<document>}` — insert/upsert
  - `{"op":"del","col":<name>,"id":<id>}` — delete
  Keys in emitted JSON are ordered (e.g. `col`, `doc`, `id`, `op`) for deterministic replay.
- **Snapshot**: Each collection is written as a single JSON array of documents, sorted by primary key, with keys in each document sorted (e.g. via a canonical JSON serializer). Enables deterministic diffs and restore order.

No binary format in v1; JSON keeps debugging and tooling simple.

---

## 3. WAL (write-ahead log)

**Role:** Durability and recoverability. Every mutation is appended to the WAL before the in-memory state is updated.

**Format:** One file in `wal/`, e.g. `00000000.jsonl`. Each line is a single JSON object (no pretty-print, no newlines inside).

**Lifecycle:**
- **Open:** Create `wal/` and the log file if missing. If the log file exists, **replay** each line: apply put/del to the in-memory store in order. Then open the file in append mode for new writes.
- **Write path:** For each put/delete, (1) serialize the record to one line, (2) append to the WAL file and sync (e.g. `fsync` or flush), (3) update in-memory state.
- **Rotation (later):** When the log grows too large or after a snapshot, we can start a new segment and optionally archive or delete the old one. v1 uses one file only.

**Sync policy:** After each append, flush the file (e.g. `file.sync_all()` or platform equivalent). This trades throughput for durability; we can relax to periodic sync later with a clear note in config.

---

## 4. Snapshot and restore

**Snapshot:**
- Create `snapshots/<timestamp>/`.
- Write `meta.json`: `{"collections":[{"name":"users","primary_key":"id"},...]}`.
- For each collection, write `<name>.json`: a JSON array of documents, sorted by primary key, each document with sorted keys. Use the same canonical ordering so snapshots are deterministic.
- Does **not** truncate or delete the WAL; WAL remains the source of truth for the running process. Snapshot is a point-in-time copy for backup and restore.

**Restore:**
- Target is typically an **empty** data directory (or we overwrite). Load `meta.json`, then for each collection load `<name>.json` and rebuild the in-memory collection. Optionally write a new WAL segment that reflects the restored state (so the WAL is consistent with state) or start with an empty WAL; if we start with empty WAL, the store is exactly the snapshot state.
- v1: restore creates a fresh WAL; the restored state is the snapshot. No need to replay an old WAL into the restored dir unless we document “restore + replay” as an advanced flow.

**Determinism:** Sorted keys in JSON (and sorted collection names in meta, sorted document array per collection) give a stable layout so that the same logical state always produces the same snapshot files (and same checksums for the same content).

---

## 5. Safety and crash consistency

- **No partial writes:** Each WAL line is a single write (append one line then sync). We do not write a partial line; if we crash mid-write, the last line may be truncated and we must handle that on replay (e.g. skip the last line if it is not valid JSON).
- **Replay order:** Replay WAL in strict order. Put overwrites by id; delete removes. After replay, in-memory state matches the prefix of the WAL that was fully written and synced.
- **Snapshot consistency:** Snapshot is a logical copy of the in-memory state at a point in time. We do not snapshot while applying a mutation; we snapshot the current state (e.g. under a read lock or a brief lock). No need for a separate “snapshot WAL” in v1.
- **Single process:** One writer; no concurrent WAL appenders. Concurrency is at the API layer (e.g. one write at a time or queue writes); the storage layer assumes single-threaded or externally serialized writes when appending to the WAL.

---

## 6. Summary

| Aspect | Choice |
|--------|--------|
| Layout | `wal/`, `collections/<name>/`, `snapshots/<ts>/` |
| WAL format | NDJSON, one mutation per line (put/del) |
| Snapshot format | `meta.json` + one `<collection>.json` per collection; sorted keys and order |
| Sync | Flush after each WAL append (v1) |
| Replay | On open, replay full WAL then open for append |
| Restore | Load snapshot into empty store; new WAL |

This keeps v1 simple, debuggable (all JSON), and deterministic, with a clear path to log rotation and compaction later.
