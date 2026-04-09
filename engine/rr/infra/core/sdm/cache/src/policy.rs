//! Cache policies (TTL/LRU/etc).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CachePolicy {
    Lru,
    Ttl,
    LruTtl,
}
