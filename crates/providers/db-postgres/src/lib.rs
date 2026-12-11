use crate::config::PostgresConfig;
use async_trait::async_trait;
use firstfront_core::{CoreError, Database, ProviderResult, TenantContext, Transaction};
use sqlx::{PgPool, Postgres, Row, Transaction as SqlxTransaction};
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
            .map_err(|e| CoreError::Database(e))?;

        if let Some(max_conn) = config.max_connections {
            pool.set_max_connections(max_conn);
        }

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
                .map_err(|e| CoreError::Database(e))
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
            .map_err(|e| CoreError::Database(e))?;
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
            .map_err(|e| CoreError::Database(e))?;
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
            .map_err(|e| CoreError::Database(e))?;
        Ok(rows)
    }

    async fn begin_transaction(&self) -> ProviderResult<Box<dyn Transaction>> {
        let pool = self
            .pool
            .as_ref()
            .ok_or(CoreError::Internal("Pool not initialized".into()))?;
        let tx = pool.begin().await.map_err(|e| CoreError::Database(e))?;
        Ok(Box::new(PostgresTransaction { tx: Some(tx) }))
    }

    fn provider_name(&self) -> &'static str {
        "postgres"
    }
}

pub struct PostgresTransaction {
    tx: Option<SqlxTransaction<'static, Postgres>>,
}

#[async_trait]
impl Transaction for PostgresTransaction {
    async fn execute(&mut self, query: &str) -> ProviderResult<u64> {
        let tx = self
            .tx
            .as_mut()
            .ok_or(CoreError::Internal("Transaction not started".into()))?;
        let result = sqlx::query(query)
            .execute(&mut **tx)
            .await
            .map_err(|e| CoreError::Database(e))?;
        Ok(result.rows_affected())
    }

    async fn fetch_one<T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin>(
        &mut self,
        query: &str,
    ) -> ProviderResult<Option<T>> {
        let tx = self
            .tx
            .as_mut()
            .ok_or(CoreError::Internal("Transaction not started".into()))?;
        let row = sqlx::query_as::<_, T>(query)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|e| CoreError::Database(e))?;
        Ok(row)
    }

    async fn fetch_all<T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin>(
        &mut self,
        query: &str,
    ) -> ProviderResult<Vec<T>> {
        let tx = self
            .tx
            .as_mut()
            .ok_or(CoreError::Internal("Transaction not started".into()))?;
        let rows = sqlx::query_as::<_, T>(query)
            .fetch_all(&mut **tx)
            .await
            .map_err(|e| CoreError::Database(e))?;
        Ok(rows)
    }

    async fn commit(mut self: Box<Self>) -> ProviderResult<()> {
        if let Some(tx) = self.tx.take() {
            tx.commit().await.map_err(|e| CoreError::Database(e))?;
        }
        Ok(())
    }

    async fn rollback(mut self: Box<Self>) -> ProviderResult<()> {
        if let Some(tx) = self.tx.take() {
            tx.rollback().await.map_err(|e| CoreError::Database(e))?;
        }
        Ok(())
    }
}

pub mod migrations {
    use sqlx::migrate::Migrator;
    use std::path::Path;

    pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

    pub async fn run_migrations(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
        MIGRATOR.run(pool).await
    }

    pub async fn create_migration(name: &str) -> Result<(), std::io::Error> {
        let migration_dir = Path::new("./migrations");
        if !migration_dir.exists() {
            std::fs::create_dir_all(migration_dir)?;
        }

        let timestamp = chrono::Utc::now().format("%Y%m%d%H%M%S");
        let filename = format!("{}_{}.sql", timestamp, name.replace(' ', "_"));
        let filepath = migration_dir.join(filename);

        std::fs::write(
            filepath,
            format!(
                "-- Migration: {}\n-- Created: {}\n\n",
                name,
                chrono::Utc::now()
            ),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PostgresConfig;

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
