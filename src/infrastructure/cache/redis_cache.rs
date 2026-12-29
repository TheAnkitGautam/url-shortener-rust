use fred::prelude::*;
use serde::{de::DeserializeOwned, Serialize};
use std::time::Duration;

use crate::common::errors::{AppError, AppResult};

#[derive(Clone)]
pub struct RedisCache {
    client: RedisClient,
}

impl RedisCache {
    pub async fn new(redis_url: &str) -> AppResult<Self> {
        let config =
            RedisConfig::from_url(redis_url).map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        let client = RedisClient::new(config, None, None, None);
        client.connect();
        client
            .wait_for_connect()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        Ok(Self { client })
    }

    pub async fn reserve_click(
        &self,
        key: &str,
        baseline: i64,
        max: Option<i32>,
    ) -> AppResult<i64> {
        let script = "local c = redis.call('GET', KEYS[1]); if not c and tonumber(ARGV[1]) < 0 then return -1 end; c = tonumber(c or ARGV[1]); local m = tonumber(ARGV[2]); if m >= 0 and c >= m then return 0 end; redis.call('SET', KEYS[1], c + 1); return 1";
        let result: i64 = self
            .client
            .eval(
                script,
                key,
                vec![baseline, max.map(i64::from).unwrap_or(-1)],
            )
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        Ok(result)
    }
    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> AppResult<Option<T>> {
        let val: Option<String> = self
            .client
            .get(key)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        match val {
            Some(s) => {
                let t =
                    serde_json::from_str(&s).map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
                Ok(Some(t))
            }
            None => Ok(None),
        }
    }

    pub async fn set<T: Serialize>(&self, key: &str, value: &T, ttl: Duration) -> AppResult<()> {
        let json =
            serde_json::to_string(value).map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        let _: () = self
            .client
            .set(
                key,
                json,
                Some(Expiration::EX(ttl.as_secs() as i64)),
                None,
                false,
            )
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        Ok(())
    }

    pub async fn delete(&self, key: &str) -> AppResult<()> {
        let _: () = self
            .client
            .del(key)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        Ok(())
    }

    pub async fn increment(&self, key: &str) -> AppResult<i64> {
        let val: i64 = self
            .client
            .incr(key)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        Ok(val)
    }

    pub async fn expire(&self, key: &str, ttl: Duration) -> AppResult<()> {
        let _: () = self
            .client
            .expire(key, ttl.as_secs() as i64)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        Ok(())
    }

    pub async fn ttl_seconds(&self, key: &str) -> AppResult<Option<i64>> {
        let val: i64 = self
            .client
            .ttl(key)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        if val > 0 {
            Ok(Some(val))
        } else {
            Ok(None)
        }
    }

    pub async fn set_nx(&self, key: &str, value: &str, ttl: Duration) -> AppResult<bool> {
        let result: bool = self
            .client
            .set(
                key,
                value,
                Some(Expiration::EX(ttl.as_secs() as i64)),
                Some(SetOptions::NX),
                false,
            )
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        Ok(result)
    }
}
#[cfg(test)]
mod tests {
    use super::RedisCache;
    #[tokio::test]
    #[ignore = "requires TEST_REDIS_URL"]
    async fn reserve_click_enforces_limit() {
        let url =
            std::env::var("TEST_REDIS_URL").expect("TEST_REDIS_URL must point to a test Redis");
        let cache = RedisCache::new(&url).await.unwrap();
        let key = format!("test:reserve:{}", uuid::Uuid::new_v4());
        assert_eq!(cache.reserve_click(&key, -1, Some(2)).await.unwrap(), -1);
        assert_eq!(cache.reserve_click(&key, 1, Some(2)).await.unwrap(), 1);
        assert_eq!(cache.reserve_click(&key, -1, Some(2)).await.unwrap(), 0);
        assert_eq!(cache.reserve_click(&key, -1, Some(3)).await.unwrap(), 1);
        assert_eq!(cache.reserve_click(&key, -1, None).await.unwrap(), 1);
        assert_eq!(cache.reserve_click(&key, -1, Some(4)).await.unwrap(), 0);
        cache.delete(&key).await.unwrap();
        let key2 = format!("test:reserve:{}", uuid::Uuid::new_v4());
        let (a, b) = tokio::join!(
            cache.reserve_click(&key2, 0, Some(1)),
            cache.reserve_click(&key2, 0, Some(1))
        );
        assert_eq!(a.unwrap() + b.unwrap(), 1);
        cache.delete(&key2).await.unwrap();
    }
}
