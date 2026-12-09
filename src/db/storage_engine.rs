use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::db::{
    schema::{Row, Table},
    storage_error::StorageError,
};

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, Eq)]
pub struct StorageEngine {
    pub tables: HashMap<String, Table>,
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

#[derive(Debug, PartialEq, Eq)]
pub struct FileSystem {
    pub storage_engine: StorageEngine,
    file_path: String,
}

impl FileSystem {
    pub fn new(file_path: &str) -> Self {
        let mut storage_engine = StorageEngine::new();
        if Path::new(file_path).exists() {
            storage_engine = FileSystem::load_from_files(file_path).unwrap_or(StorageEngine::new());
        }

        FileSystem {
            storage_engine,
            file_path: file_path.to_string(),
        }
    }

    pub fn insert_row(&mut self, table_name: &str, row: Row) {
        self.storage_engine.insert_row(table_name, row);
        self.save_to_file().unwrap()
    }

    pub fn create_table(&mut self, name: &str, columns: Vec<String>) {
        self.storage_engine.create_table(name, columns);
        self.save_to_file().unwrap()
    }

    pub fn load_from_files(file_path: &str) -> Result<StorageEngine, StorageError> {
        let file = File::open(file_path)?;
        let buffer = Vec::new();
        let storage_engine = StorageEngine::deserialize(&buffer)?;
        Ok(storage_engine)
    }

    fn save_to_file(&self) -> Result<(), StorageError> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&self.file_path)?;

        let mut buffer = Vec::new();
        self.storage_engine.serialize(&mut buffer)?;
        file.write_all(&buffer)?;

        Ok(())
    }
}
