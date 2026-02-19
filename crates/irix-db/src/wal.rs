//! Write-ahead log: append-only NDJSON, replay on open.
//! See docs/STORAGE_DESIGN.md.

use crate::document::Document;
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

const WAL_FILENAME: &str = "00000000.jsonl";

/// One log record (put or delete).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum WalRecord {
    Put {
        col: String,
        id: String,
        doc: serde_json::Value,
    },
    Del {
        col: String,
        id: String,
    },
}

/// Write-ahead log: append-only file in wal/ directory.
pub struct Wal {
    writer: BufWriter<File>,
}

impl Wal {
    /// Open or create WAL file for appending. Creates wal_dir if missing.
    pub fn open(wal_dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(wal_dir)?;
        let path = wal_dir.join(WAL_FILENAME);
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(Wal {
            writer: BufWriter::new(file),
        })
    }

    /// Append one record and flush (durability).
    pub fn append(&mut self, record: &WalRecord) -> Result<()> {
        let line = serde_json::to_string(record).map_err(|e| Error::Other(e.to_string()))?;
        self.writer.write_all(line.as_bytes())?;
        self.writer.write_all(b"\n")?;
        self.writer.flush()?;
        if let Some(f) = self.writer.get_mut() {
            f.sync_all()?;
        }
        Ok(())
    }

    /// Replay all records from the WAL file (if it exists) in order.
    /// Returns records for the caller to apply; does not open for append.
    pub fn replay(wal_dir: &Path) -> Result<Vec<WalRecord>> {
        let path = wal_dir.join(WAL_FILENAME);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let file = File::open(&path)?;
        let mut records = Vec::new();
        for line in BufReader::new(file).lines() {
            let line = line?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            match serde_json::from_str::<WalRecord>(line) {
                Ok(r) => records.push(r),
                Err(_) => {
                    // Truncated or corrupt last line; stop replay (crash consistency).
                    break;
                }
            }
        }
        Ok(records)
    }
}
