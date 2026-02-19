//! IrixDB document store engine.
//!
//! Collections, documents, WAL, and file-based persistence.

mod error;
pub mod document;
pub mod collection;
pub mod store;
pub mod wal;
pub mod snapshot;

pub use document::Document;
pub use collection::Collection;
pub use store::Store;
pub use wal::{Wal, WalRecord};
pub use snapshot::{save as snapshot_save, load as snapshot_load};
pub use error::{Error, Result};
