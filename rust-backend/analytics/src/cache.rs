#[derive(Clone)]
pub struct CacheService {
    cache: std::sync::Arc<
        tokio::sync::Mutex<std::collections::HashMap<String, (String, std::time::Instant, std::time::Duration)>>,
    >,
}

impl CacheService {
    pub fn new() -> Self {
        Self {
            cache: std::sync::Arc::new(tokio::sync::Mutex::new(std::collections::HashMap::new())),
        }
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        let cache = self.cache.lock().await;
        let (value, timestamp, ttl) = cache.get(key)?;
        if timestamp.elapsed() < *ttl {
            Some(value.clone())
        } else {
            None
        }
    }

    pub async fn set(&self, key: &str, value: &str, ttl_seconds: u64) {
        let ttl = std::time::Duration::from_secs(ttl_seconds);
        let mut cache = self.cache.lock().await;
        cache.insert(key.to_string(), (value.to_string(), std::time::Instant::now(), ttl));
        // Each entry is checked against its OWN stored ttl, not the ttl of
        // whichever set() call happens to trigger this sweep.
        cache.retain(|_, (_, timestamp, entry_ttl)| timestamp.elapsed() < *entry_ttl);
    }

    pub async fn invalidate(&self, pattern: &str) {
        let mut cache = self.cache.lock().await;
        cache.retain(|key, _| !key.contains(pattern));
    }
}