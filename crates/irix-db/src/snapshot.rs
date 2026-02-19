//! Snapshot and restore: deterministic dump/load of the store.
//! See docs/STORAGE_DESIGN.md.

use crate::collection::Collection;
use crate::store::Store;
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const META_FILENAME: &str = "meta.json";

#[derive(Debug, Serialize, Deserialize)]
struct Meta {
    collections: Vec<CollectionMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CollectionMeta {
    name: String,
    primary_key: String,
}

/// Save store to snapshot directory (meta.json + one <name>.json per collection).
/// Deterministic: collection names and document order by primary key.
pub fn save(store: &Store, snapshot_dir: &Path) -> Result<()> {
    fs::create_dir_all(snapshot_dir)?;
    let names: Vec<String> = store.collection_names().cloned().collect();
    let mut collections_meta = Vec::with_capacity(names.len());
    for name in &names {
        let col = store.get_collection(name).ok_or_else(|| Error::Other("missing collection".into()))?;
        collections_meta.push(CollectionMeta {
            name: name.clone(),
            primary_key: col.primary_key_field.clone(),
        });
        let docs = col.list(usize::MAX, 0);
        let arr: Vec<serde_json::Value> = docs.into_iter().map(|(_, d)| d.as_value().clone()).collect();
        let path = snapshot_dir.join(format!("{}.json", name));
        let contents = serde_json::to_string_pretty(&arr).map_err(|e| Error::Other(e.to_string()))?;
        fs::write(path, contents)?;
    }
    let meta = Meta {
        collections: collections_meta,
    };
    let meta_path = snapshot_dir.join(META_FILENAME);
    let meta_contents = serde_json::to_string_pretty(&meta).map_err(|e| Error::Other(e.to_string()))?;
    fs::write(meta_path, meta_contents)?;
    Ok(())
}

/// Load store from snapshot directory. Returns a new Store (no WAL; caller opens WAL separately if needed).
pub fn load(snapshot_dir: &Path) -> Result<Store> {
    let meta_path = snapshot_dir.join(META_FILENAME);
    if !meta_path.exists() {
        return Err(Error::Other("meta.json not found".into()));
    }
    let meta_contents = fs::read_to_string(meta_path)?;
    let meta: Meta = serde_json::from_str(&meta_contents).map_err(|e| Error::Other(e.to_string()))?;
    let mut store = Store::new();
    for cm in meta.collections {
        let path = snapshot_dir.join(format!("{}.json", cm.name));
        if !path.exists() {
            continue;
        }
        let contents = fs::read_to_string(&path)?;
        let arr: Vec<serde_json::Value> = serde_json::from_str(&contents).map_err(|e| Error::Other(e.to_string()))?;
        let col = store.collection_with_primary_key(&cm.name, &cm.primary_key);
        for value in arr {
            let doc = crate::document::Document::new(value);
            col.insert(doc);
        }
    }
    Ok(store)
}
