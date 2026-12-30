// lib/mvcore/src/persistence/json_store.rs

use std::fs;
use std::io::Error;
use std::marker::PhantomData;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum JsonStoreError {
    #[error("Ошибка при загрузке {path}: {source}")]
    Load {
        path: PathBuf,
        #[source]
        source: Error,
    },

    #[error("Ошибка чтения файла {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: Error,
    },

    #[error("Ошибка при сохранения файла {path}: {source}")]
    Save {
        path: PathBuf,
        #[source]
        source: Error,
    },

    #[error("Ошибка записи файла {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: Error,
    },
}

pub struct JsonStore<T> {
    path: PathBuf,
    phantom_data: PhantomData<T>,
}

impl<T> JsonStore<T>
where
    T: Serialize + for<'a> Deserialize<'a>,
{
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            phantom_data: PhantomData,
        }
    }

    pub fn load(&self) -> Result<T, JsonStoreError> {
        let file = fs::read_to_string(&self.path).map_err(|source| JsonStoreError::Load {
            path: self.path.clone(),
            source,
        })?;

        let data = serde_json::from_str(&file).map_err(|source| JsonStoreError::Parse {
            path: self.path.clone(),
            source: source.into(),
        })?;

        Ok(data)
    }

    pub fn save(&self, data: &T) -> Result<(), JsonStoreError> {
        let file = serde_json::to_string_pretty(data).map_err(|source| JsonStoreError::Save {
            path: self.path.clone(),
            source: source.into(),
        })?;

        fs::write(self.path.clone(), file).map_err(|source| JsonStoreError::Write {
            path: self.path.clone(),
            source,
        })?;

        Ok(())
    }
}
