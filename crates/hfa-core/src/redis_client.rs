use anyhow::Result;
use deadpool_redis::{Config as PoolConfig, Pool, Runtime};
use redis::AsyncCommands;
use tracing::info;

/// Redis client wrapper with connection pooling
pub struct RedisClient {
    pool: Pool,
}

impl RedisClient {
    /// Create a new Redis client with connection pooling
    pub fn new(redis_url: &str, pool_size: usize) -> Result<Self> {
        let cfg = PoolConfig::from_url(redis_url);
        let pool = cfg
            .builder()?
            .max_size(pool_size)
            .runtime(Runtime::Tokio1)
            .build()?;

        info!("Redis connection pool created with size {}", pool_size);
        
        Ok(Self { pool })
    }

    /// Get a connection from the pool
    async fn get_conn(&self) -> Result<deadpool_redis::Connection> {
        Ok(self.pool.get().await?)
    }

    /// Set a key-value pair with optional expiration (seconds)
    pub async fn set(&self, key: &str, value: &str, ttl: Option<usize>) -> Result<()> {
        let mut conn = self.get_conn().await?;
        
        if let Some(ttl_secs) = ttl {
            conn.set_ex::<_, _, ()>(key, value, ttl_secs as u64).await?;
        } else {
            conn.set::<_, _, ()>(key, value).await?;
        }
        
        Ok(())
    }

    /// Get a value by key
    pub async fn get(&self, key: &str) -> Result<Option<String>> {
        let mut conn = self.get_conn().await?;
        let value: Option<String> = conn.get(key).await?;
        Ok(value)
    }

    /// Increment a counter atomically
    pub async fn incr(&self, key: &str, delta: i64) -> Result<i64> {
        let mut conn = self.get_conn().await?;
        let new_value: i64 = conn.incr(key, delta).await?;
        Ok(new_value)
    }

    /// Get all keys matching a pattern
    pub async fn keys(&self, pattern: &str) -> Result<Vec<String>> {
        let mut conn = self.get_conn().await?;
        let keys: Vec<String> = conn.keys(pattern).await?;
        Ok(keys)
    }

    /// Delete one or more keys
    pub async fn del(&self, keys: &[&str]) -> Result<()> {
        let mut conn = self.get_conn().await?;
        conn.del::<_, ()>(keys).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires Redis to be running
    async fn test_redis_operations() {
        let client = RedisClient::new("redis://localhost:6379", 5).unwrap();
        
        // Set and get
        client.set("test_key", "test_value", None).await.unwrap();
        let value = client.get("test_key").await.unwrap();
        assert_eq!(value, Some("test_value".to_string()));
        
        // Delete
        client.del(&["test_key"]).await.unwrap();
        let value = client.get("test_key").await.unwrap();
        assert_eq!(value, None);
    }
}
