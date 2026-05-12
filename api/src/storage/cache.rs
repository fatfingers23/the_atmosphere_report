use fjall::compaction::filter::{
    CompactionFilter, CompactionFilterResult, Context, Factory, ItemAccessor, Verdict,
};
use jacquard::deps::chrono::{self, DateTime, Utc};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{path::Path, sync::Arc};

use crate::storage::error::{StorageError, StorageResult};

const CACHE_KEYSPACE: &str = "cache";

pub struct Cache {
    pub(crate) database: fjall::Database,

    pub(crate) cache_keyspace: fjall::Keyspace,
}

pub type CacheRef = Arc<Cache>;

/// Open (or create) the fjall database at `path` and return a shared handle.
///
/// Registers a TTL compaction filter on the `cache` keyspace so expired
/// entries are reclaimed during background compactions.
pub fn open(path: &Path) -> StorageResult<CacheRef> {
    let database = fjall::Database::builder(path)
        .with_compaction_filter_factories(Arc::new(|name| {
            (name == CACHE_KEYSPACE).then(|| Arc::new(CacheFilterFactory) as Arc<dyn Factory>)
        }))
        .open()?;
    let cache_keyspace =
        database.keyspace(CACHE_KEYSPACE, fjall::KeyspaceCreateOptions::default)?;
    Ok(Arc::new(Cache {
        database,
        cache_keyspace,
    }))
}

impl Cache {
    /// Insert `value` under `key`, expiring `ttl` from now.
    pub fn insert<K: AsRef<[u8]>, T: Serialize>(
        &self,
        key: K,
        value: &T,
        ttl: chrono::Duration,
    ) -> StorageResult<()> {
        let data = postcard::to_allocvec(value)?;
        let entry = CacheEntry {
            expires_at: Utc::now() + ttl,
            data,
        };
        let bytes = postcard::to_allocvec(&entry)?;
        self.cache_keyspace.insert(key.as_ref(), bytes)?;
        Ok(())
    }

    /// Fetch and decode `key`. Returns `Ok(None)` if missing or expired;
    /// expired entries are removed eagerly on read so callers don't see
    /// stale values between compactions.
    pub fn get<K: AsRef<[u8]>, T: DeserializeOwned>(&self, key: K) -> StorageResult<Option<T>> {
        let Some(raw) = self.cache_keyspace.get(key.as_ref())? else {
            return Ok(None);
        };
        let entry: CacheEntry = postcard::from_bytes(&raw).map_err(|_| StorageError::Corrupt {
            key: String::from_utf8_lossy(key.as_ref()).into_owned(),
            reason: "cache wrapper postcard decode failed",
        })?;
        if Utc::now() >= entry.expires_at {
            self.cache_keyspace.remove(key.as_ref())?;
            return Ok(None);
        }
        let value = postcard::from_bytes::<T>(&entry.data)?;
        Ok(Some(value))
    }

    pub fn remove<K: AsRef<[u8]>>(&self, key: K) -> StorageResult<()> {
        self.cache_keyspace.remove(key.as_ref())?;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct CacheEntry {
    expires_at: DateTime<Utc>,
    data: Vec<u8>,
}

struct CacheFilter;

impl CompactionFilter for CacheFilter {
    fn filter_item(&mut self, item: ItemAccessor<'_>, _ctx: &Context) -> CompactionFilterResult {
        let bytes = item.value()?;

        let Ok(entry) = postcard::from_bytes::<CacheEntry>(&bytes) else {
            return Ok(Verdict::Keep);
        };

        if Utc::now() >= entry.expires_at {
            Ok(Verdict::Remove)
        } else {
            Ok(Verdict::Keep)
        }
    }
}

struct CacheFilterFactory;

impl Factory for CacheFilterFactory {
    fn name(&self) -> &str {
        "cache-ttl"
    }

    fn make_filter(&self, _ctx: &Context) -> Box<dyn CompactionFilter> {
        Box::new(CacheFilter)
    }
}

#[cfg(test)]
mod tests {

    use jacquard_api::sh_tangled;

    use super::*;
    use std::{thread::sleep, time::Duration};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    struct ATest {
        test: String,
    }

    #[test]
    fn ttl_eviction_on_read() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cache = open(dir.path()).expect("open");

        cache
            .insert(
                "greeting",
                &"hello".to_string(),
                chrono::Duration::milliseconds(50),
            )
            .expect("insert");

        let immediate: Option<String> = cache.get("greeting").expect("get");
        assert_eq!(immediate.as_deref(), Some("hello"));

        sleep(Duration::from_millis(120));

        let expired: Option<String> = cache.get("greeting").expect("get after expiry");
        assert!(expired.is_none(), "expected entry to be evicted after TTL");

        assert!(
            cache
                .cache_keyspace
                .get("greeting")
                .expect("raw get")
                .is_none(),
            "read-path eviction should have removed the underlying key",
        );

        let test = ATest {
            test: "hello".to_string(),
        };

        // let serialized = serde_json::to_string(&test).expect("serialize");
        cache
            .insert("test", &test, chrono::Duration::milliseconds(50))
            .expect("insert");

        let retrieved: Option<ATest> = cache.get("test").expect("get");
        println!("{retrieved:?}");
        assert!(retrieved.is_some(), "expected entry to be retrieved");

        let tangled_repo = sh_tangled::repo::Repo {
            created_at: jacquard_common::types::string::Datetime::now(),
            description: None,
            knot: "Test".into(),
            labels: None,
            name: "Test".into(),
            source: None,
            spindle: None,
            topics: None,
            website: None,
            extra_data: None,
        };
        let serialized = serde_json::to_string(&tangled_repo).expect("serialize");
        cache
            .insert(
                "tangled_repo",
                &serialized,
                chrono::Duration::milliseconds(50),
            )
            .expect("insert");

        let retrieved: Option<String> = cache.get("tangled_repo").expect("get");
        let idk = retrieved.unwrap();
        let deserialized: Option<sh_tangled::repo::Repo> = serde_json::from_str(&idk).ok();
        println!("{deserialized:?}");
        // assert!(retrieved.is_some(), "expected entry to be retrieved");
    }
}
