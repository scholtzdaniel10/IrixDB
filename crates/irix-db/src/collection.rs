//! Collection — named container of documents.

use crate::document::Document;
use std::collections::BTreeMap;

/// A collection holds documents keyed by primary key (e.g. `id`).
#[derive(Debug, Clone, Default)]
pub struct Collection {
    pub name: String,
    pub primary_key_field: String,
    documents: BTreeMap<String, Document>,
}

impl Collection {
    pub fn new(name: impl Into<String>, primary_key_field: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            primary_key_field: primary_key_field.into(),
            documents: BTreeMap::new(),
        }
    }

    pub fn insert(&mut self, doc: Document) -> Option<Document> {
        let key = self.extract_key(&doc).unwrap_or_default();
        self.documents.insert(key, doc).map(|d| d)
    }

    pub fn get(&self, id: &str) -> Option<&Document> {
        self.documents.get(id)
    }

    pub fn remove(&mut self, id: &str) -> Option<Document> {
        self.documents.remove(id)
    }

    /// List documents with pagination (deterministic order by primary key).
    /// Returns (id, document) for offset..offset+limit.
    pub fn list(&self, limit: usize, offset: usize) -> Vec<(String, Document)> {
        self.documents
            .iter()
            .skip(offset)
            .take(limit)
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.documents.len()
    }

    fn extract_key(&self, doc: &Document) -> Option<String> {
        doc.as_value()
            .get(&self.primary_key_field)
            .and_then(|v| v.as_str())
            .map(String::from)
    }
}
