//! Document store with WAL and optional snapshot. See docs/STORAGE_DESIGN.md.

use crate::collection::Collection;
use crate::document::Document;
use crate::wal::{Wal, WalRecord};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Document store — collections + optional WAL for durability.
#[derive(Debug)]
pub struct Store {
    collections: BTreeMap<String, Collection>,
    data_path: PathBuf,
    wal: Option<Wal>,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            collections: BTreeMap::new(),
            data_path: PathBuf::new(),
            wal: None,
        }
    }
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    /// Open or create store at path: replay WAL if present, then open WAL for append.
    pub fn open(path: &Path) -> crate::Result<Self> {
        let path = path.to_path_buf();
        std::fs::create_dir_all(&path)?;
        let wal_dir = path.join("wal");
        let records = Wal::replay(&wal_dir)?;
        let mut store = Store {
            collections: BTreeMap::new(),
            data_path: path.clone(),
            wal: None,
        };
        for record in records {
            store.apply_record(record);
        }
        store.wal = Some(Wal::open(&wal_dir)?);
        Ok(store)
    }

    /// Load store from path by replaying WAL only (no open WAL handle). For snapshot/restore tooling.
    pub fn load_from_wal(path: &Path) -> crate::Result<Self> {
        let wal_dir = path.join("wal");
        let records = Wal::replay(&wal_dir)?;
        let mut store = Store {
            collections: BTreeMap::new(),
            data_path: path.to_path_buf(),
            wal: None,
        };
        for record in records {
            store.apply_record(record);
        }
        Ok(store)
    }

    /// Apply a WAL record (replay only).
    fn apply_record(&mut self, record: WalRecord) {
        match record {
            WalRecord::Put { col, id, doc } => {
                self.collection_with_primary_key(&col, "id")
                    .insert(Document::new(doc));
            }
            WalRecord::Del { col, id } => {
                if let Some(c) = self.collections.get_mut(&col) {
                    c.remove(&id);
                }
            }
        }
    }

    /// Insert document and append to WAL. Returns previous document if overwrote.
    pub fn insert_document(&mut self, collection: &str, doc: Document) -> crate::Result<Option<Document>> {
        let id = doc
            .as_value()
            .get("id")
            .and_then(|v| v.as_str())
            .map(String::from)
            .unwrap_or_default();
        if let Some(w) = &mut self.wal {
            w.append(&WalRecord::Put {
                col: collection.to_string(),
                id: id.clone(),
                doc: doc.as_value().clone(),
            })?;
        }
        Ok(self.collection(collection).insert(doc))
    }

    /// Remove document and append to WAL.
    pub fn remove_document(&mut self, collection: &str, id: &str) -> crate::Result<Option<Document>> {
        if let Some(w) = &mut self.wal {
            w.append(&WalRecord::Del {
                col: collection.to_string(),
                id: id.to_string(),
            })?;
        }
        Ok(self.collection(collection).remove(id))
    }

    pub fn collection(&mut self, name: &str) -> &mut Collection {
        self.collection_with_primary_key(name, "id")
    }

    /// Get or create a collection with a specific primary key field (e.g. for restore).
    pub fn collection_with_primary_key(&mut self, name: &str, primary_key: &str) -> &mut Collection {
        self.collections
            .entry(name.to_string())
            .or_insert_with(|| Collection::new(name, primary_key))
    }

    pub fn get_collection(&self, name: &str) -> Option<&Collection> {
        self.collections.get(name)
    }

    pub fn collection_names(&self) -> impl Iterator<Item = &String> {
        self.collections.keys()
    }
}
