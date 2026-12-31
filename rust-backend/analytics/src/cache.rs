use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use uuid::Uuid;

const DEFAULT_MAX_ENTRIES: usize = 10_000;

/// Bounded, tenant-aware in-memory TTL cache.
/// All multi-tenant callers MUST use `get_scoped` / `set_scoped` / `invalidate_tenant`
/// or pass keys prefixed with `tenant:{tenant_id}:`.
#[derive(Clone)]
pub struct CacheService {
    cache: Arc<Mutex<HashMap<String, (String, Instant, Duration)>>>,
    max_entries: usize,
}

impl Default for CacheService {
    fn default() -> Self {
        Self::new()
    }
}

impl CacheService {
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_MAX_ENTRIES)
    }

    pub fn with_capacity(max_entries: usize) -> Self {
        Self {
            cache: Arc::new(Mutex::new(HashMap::new())),
            max_entries: max_entries.max(1),
        }
    }

    pub fn scoped_key(tenant_id: Uuid, key: &str) -> String {
        format!("tenant:{}:{}", tenant_id, key)
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        let mut cache = self.cache.lock().await;
        if let Some((value, timestamp, ttl)) = cache.get(key) {
            if timestamp.elapsed() < *ttl {
                return Some(value.clone());
            }
        }
        cache.remove(key);
        None
    }

    pub async fn get_scoped(&self, tenant_id: Uuid, key: &str) -> Option<String> {
        self.get(&Self::scoped_key(tenant_id, key)).await
    }

    pub async fn set(&self, key: &str, value: &str, ttl_seconds: u64) {
        let ttl = Duration::from_secs(ttl_seconds.max(1));
        let mut cache = self.cache.lock().await;

        // Only sweep expired entries when approaching capacity (avoids O(N) scan on every write)
        if cache.len() >= self.max_entries {
            cache.retain(|_, (_, timestamp, entry_ttl)| timestamp.elapsed() < *entry_ttl);
        }
        // Hard capacity cap to prevent OOM under cardinality attacks
        if cache.len() >= self.max_entries {
            if let Some(oldest_key) = cache
                .iter()
                .min_by_key(|(_, (_, ts, _))| *ts)
                .map(|(k, _)| k.clone())
            {
                cache.remove(&oldest_key);
            }
        }

        cache.insert(key.to_string(), (value.to_string(), Instant::now(), ttl));
    }

    pub async fn set_scoped(&self, tenant_id: Uuid, key: &str, value: &str, ttl_seconds: u64) {
        self.set(&Self::scoped_key(tenant_id, key), value, ttl_seconds)
            .await;
    }

    /// Invalidates keys matching an exact prefix (prevents substring cross-tenant eviction).
    pub async fn invalidate(&self, prefix: &str) {
        let mut cache = self.cache.lock().await;
        cache.retain(|key, _| !key.starts_with(prefix));
    }

    pub async fn invalidate_tenant(&self, tenant_id: Uuid, prefix: &str) {
        let scoped_prefix = Self::scoped_key(tenant_id, prefix);
        self.invalidate(&scoped_prefix).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_tenant_isolation_and_capacity_bound() {
        let cache = CacheService::with_capacity(2);
        let t_a = Uuid::new_v4();
        let t_b = Uuid::new_v4();

        cache.set_scoped(t_a, "k1", "val_a", 60).await;
        cache.set_scoped(t_b, "k1", "val_b", 60).await;

        assert_eq!(cache.get_scoped(t_a, "k1").await.as_deref(), Some("val_a"));
        assert_eq!(cache.get_scoped(t_b, "k1").await.as_deref(), Some("val_b"));

        // Invalidating Tenant A must never evict Tenant B
        cache.invalidate_tenant(t_a, "k").await;
        assert_eq!(cache.get_scoped(t_a, "k1").await, None);
        assert_eq!(cache.get_scoped(t_b, "k1").await.as_deref(), Some("val_b"));

        // Capacity cap holds
        cache.set_scoped(t_a, "k2", "2", 60).await;
        cache.set_scoped(t_a, "k3", "3", 60).await;
        assert!(cache.cache.lock().await.len() <= 2);
    }
}
