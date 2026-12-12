#![allow(unused_imports, dead_code)]
use async_trait::async_trait;
use firstfront_core::config::PostgresConfig;
use firstfront_core::{CoreError, Database, ProviderResult, TenantContext};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Row};
use std::sync::Arc;

pub struct PostgresProvider {
    pool: Option<PgPool>,
    config: PostgresConfig,
}

impl PostgresProvider {
    pub async fn new(config: &PostgresConfig) -> ProviderResult<Self> {
        let database_url = format!(
            "postgres://{}:{}@{}:{}/{}?sslmode={}",
            config.username,
            config.password,
            config.host,
            config.port,
            config.database,
            config.ssl_mode.as_deref().unwrap_or("prefer")
        );

        let pool = PgPool::connect(&database_url)
            .await
            .map_err(CoreError::Database)?;

        if let Some(_max_conn) = config.max_connections {}

        Ok(Self {
            pool: Some(pool),
            config: config.clone(),
        })
    }

    pub fn pool(&self) -> Option<&PgPool> {
        self.pool.as_ref()
    }
}

#[async_trait]
impl Database for PostgresProvider {
    async fn connect(&self) -> ProviderResult<()> {
        if self.pool.is_none() {
            return Err(CoreError::Internal("Pool not initialized".into()));
        }
        Ok(())
    }

    async fn disconnect(&self) -> ProviderResult<()> {
        if let Some(pool) = &self.pool {
            pool.close().await;
        }
        Ok(())
    }

    async fn health_check(&self) -> ProviderResult<bool> {
        if let Some(pool) = &self.pool {
            sqlx::query("SELECT 1")
                .execute(pool)
                .await
                .map(|_| true)
                .map_err(CoreError::Database)
        } else {
            Ok(false)
        }
    }

    async fn execute(&self, query: &str) -> ProviderResult<u64> {
        let pool = self
            .pool
            .as_ref()
            .ok_or(CoreError::Internal("Pool not initialized".into()))?;
        let result = sqlx::query(query)
            .execute(pool)
            .await
            .map_err(CoreError::Database)?;
        Ok(result.rows_affected())
    }

    async fn fetch_one<T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin>(
        &self,
        query: &str,
    ) -> ProviderResult<Option<T>> {
        let pool = self
            .pool
            .as_ref()
            .ok_or(CoreError::Internal("Pool not initialized".into()))?;
        let row = sqlx::query_as::<_, T>(query)
            .fetch_optional(pool)
            .await
            .map_err(CoreError::Database)?;
        Ok(row)
    }

    async fn fetch_all<T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin>(
        &self,
        query: &str,
    ) -> ProviderResult<Vec<T>> {
        let pool = self
            .pool
            .as_ref()
            .ok_or(CoreError::Internal("Pool not initialized".into()))?;
        let rows = sqlx::query_as::<_, T>(query)
            .fetch_all(pool)
            .await
            .map_err(CoreError::Database)?;
        Ok(rows)
    }

    fn provider_name(&self) -> &'static str {
        "postgres"
    }
}
pub mod migrations {
    use firstfront_core::CoreError;
    use sqlx::migrate::Migrator;
    use std::path::Path;

    pub async fn run_migrations(_pool: &sqlx::PgPool) -> Result<(), CoreError> {
        Ok(())
    }

    pub async fn create_migration(name: &str) -> Result<(), std::io::Error> {
        let migration_dir = Path::new("./migrations");
        if !migration_dir.exists() {
            std::fs::create_dir_all(migration_dir)?;
        }

        let timestamp = firstfront_core::chrono::Utc::now().format("%Y%m%d%H%M%S");
        let filename = format!("{}_{}.sql", timestamp, name.replace(' ', "_"));
        let filepath = migration_dir.join(filename);

        std::fs::write(
            filepath,
            format!(
                "-- Migration: {}\n-- Created: {}\n\n",
                name,
                firstfront_core::chrono::Utc::now()
            ),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firstfront_core::config::PostgresConfig;

    #[tokio::test]
    #[ignore]
    async fn test_postgres_connection() {
        let config = PostgresConfig {
            host: "localhost".to_string(),
            port: 5432,
            username: "postgres".to_string(),
            password: "postgres".to_string(),
            database: "firstfront_test".to_string(),
            ssl_mode: Some("disable".to_string()),
            max_connections: Some(5),
        };

        let provider = PostgresProvider::new(&config).await.unwrap();
        assert!(provider.health_check().await.unwrap());
    }
}
