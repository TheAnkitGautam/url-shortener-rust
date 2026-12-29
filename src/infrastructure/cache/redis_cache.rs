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
