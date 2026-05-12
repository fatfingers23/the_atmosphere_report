use std::{path::Path, sync::Arc};

use crate::storage::error::StorageResult;

pub struct Cache {
    pub(crate) database: fjall::Database,

    pub(crate) cache_keyspace: fjall::Keyspace,
}

pub type CacheRef = Arc<Cache>;

/// Open (or create) the fjall database at `path` and return a shared handle.
pub fn open(path: &Path) -> StorageResult<CacheRef> {
    let database = fjall::Database::builder(path).open()?;
    let cache_keyspace = database.keyspace("cache", fjall::KeyspaceCreateOptions::default)?;
    Ok(Arc::new(Cache {
        database,
        cache_keyspace,
    }))
}
