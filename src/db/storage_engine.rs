use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::db::schema::{Row, Table};

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, Eq)]
pub struct StorageEngine {
    tables: HashMap<String, Table>,
}

impl StorageEngine {
    pub fn new() -> Self {
        StorageEngine {
            tables: HashMap::new(),
        }
    }

    pub fn create_table(&mut self, name: &str, columns: Vec<String>) {
        self.tables.insert(
            name.to_string(),
            Table {
                columns,
                rows: HashMap::new(),
            },
        );
    }

    pub fn insert_row(&mut self, table_name: &str, row: Row) {
        if let Some(table) = self.tables.get_mut(table_name) {
            let row_id = table.rows.len();
            table.rows.insert(row_id, row);
        }
    }

    pub fn serialize(&self, buffer: &mut Vec<u8>) -> Result<(), bincode::error::EncodeError> {
        *buffer = bincode::serde::encode_to_vec(self, bincode::config::standard())?;
        Ok(())
    }

    pub fn deserialize(bytes: &[u8]) -> Result<Self, bincode::error::DecodeError> {
        let (engine, _bytes_read) =
            bincode::serde::decode_from_slice(bytes, bincode::config::standard())?;
        Ok(engine)
    }
}
