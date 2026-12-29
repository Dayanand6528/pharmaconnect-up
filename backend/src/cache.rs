use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::RwLock;
use uuid::Uuid;

/// Tenant-aware in-memory cache with strict tenant-key namespacing
/// and explicit invalidation on publish, suspend, stock update, or consent withdrawal.
/// Never caches private documents or authenticated responses.
#[derive(Clone)]
pub struct TenantCache {
    ttl: Duration,
    inner: Arc<RwLock<HashMap<String, CacheEntry>>>,
}

struct CacheEntry {
    pharmacy_id: Uuid,
    payload_json: String,
    expires_at: Instant,
}

impl TenantCache {
    pub fn new(ttl_seconds: u64) -> Self {
        Self {
            ttl: Duration::from_secs(ttl_seconds.max(1)),
            inner: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn key_for_host(normalized_host: &str) -> String {
        format!("tenant:host:{}", normalized_host)
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        let map = self.inner.read().await;
        match map.get(key) {
            Some(entry) if entry.expires_at > Instant::now() => Some(entry.payload_json.clone()),
            _ => None,
        }
    }

    pub async fn set(&self, key: String, pharmacy_id: Uuid, payload_json: String) {
        let mut map = self.inner.write().await;
        // Opportunistic bounded size guard to prevent unbounded memory growth
        if map.len() > 2000 {
            let now = Instant::now();
            map.retain(|_, v| v.expires_at > now);
        }
        map.insert(
            key,
            CacheEntry {
                pharmacy_id,
                payload_json,
                expires_at: Instant::now() + self.ttl,
            },
        );
    }

    /// Removes ALL cached entries belonging to a specific tenant.
    pub async fn invalidate_pharmacy(&self, pharmacy_id: Uuid) {
        let mut map = self.inner.write().await;
        map.retain(|_, v| v.pharmacy_id != pharmacy_id);
    }

    pub async fn invalidate_key(&self, key: &str) {
        let mut map = self.inner.write().await;
        map.remove(key);
    }

    pub async fn len(&self) -> usize {
        self.inner.read().await.len()
    }
}

/// Simple fixed-window per-client IP rate limiter (stateless-friendly default for single node).
#[derive(Clone)]
pub struct RateLimiter {
    limit_per_minute: u64,
    buckets: Arc<RwLock<HashMap<String, (u64, Instant)>>>,
}

impl RateLimiter {
    pub fn new(limit_per_minute: u64) -> Self {
        Self {
            limit_per_minute: limit_per_minute.max(10),
            buckets: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn check(&self, key: &str) -> bool {
        let now = Instant::now();
        let mut map = self.buckets.write().await;
        if map.len() > 10_000 {
            map.retain(|_, (_, exp)| *exp > now);
        }
        match map.get_mut(key) {
            Some((count, expires_at)) if *expires_at > now => {
                if *count >= self.limit_per_minute {
                    false
                } else {
                    *count += 1;
                    true
                }
            }
            _ => {
                map.insert(key.to_string(), (1, now + Duration::from_secs(60)));
                true
            }
        }
    }
}
