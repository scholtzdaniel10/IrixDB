//! Document type — JSON-like value with primary key.

use serde::{Deserialize, Serialize};

/// A document is a JSON-like value stored in a collection.
/// The primary key field (e.g. `id`) is used for identity and indexing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document(pub serde_json::Value);

impl Document {
    pub fn new(value: serde_json::Value) -> Self {
        Document(value)
    }

    pub fn as_value(&self) -> &serde_json::Value {
        &self.0
    }
}
