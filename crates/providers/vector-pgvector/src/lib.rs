use async_trait::async_trait;
use firstfront_core::chrono::Utc;
use firstfront_core::config::PgVectorConfig;
use firstfront_core::uuid::Uuid;
use firstfront_core::{
    CoreError, FilterCondition, FilterOperator, MetadataFilter, ProviderResult, SearchResult,
    TenantContext, VectorRecord, VectorStore,
};
use pgvector::Vector as PgVector;
use sqlx::{PgPool, Postgres, Row};
use std::sync::Arc;

pub struct PgVectorProvider {
    pool: PgPool,
    config: PgVectorConfig,
}

impl PgVectorProvider {
    pub async fn new(config: &PgVectorConfig) -> ProviderResult<Self> {
        let pool = PgPool::connect(&config.connection_string)
            .await
            .map_err(|e| CoreError::Database(e))?;

        // Ensure pgvector extension and table exist
        Self::ensure_schema(&pool, config.dimensions).await?;

        Ok(Self {
            pool,
            config: config.clone(),
        })
    }

    async fn ensure_schema(pool: &PgPool, dimensions: usize) -> ProviderResult<()> {
        sqlx::query("CREATE EXTENSION IF NOT EXISTS vector")
            .execute(pool)
            .await
            .map_err(|e| CoreError::Database(e))?;

        sqlx::query(&format!(
            "CREATE TABLE IF NOT EXISTS tenant_vectors (
                id TEXT PRIMARY KEY,
                tenant_id TEXT NOT NULL,
                vector vector({}),
                metadata JSONB NOT NULL DEFAULT '{{}}',
                document TEXT,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
            )",
            dimensions
        ))
        .execute(pool)
        .await
        .map_err(|e| CoreError::Database(e))?;

        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_tenant_vectors_tenant_id ON tenant_vectors(tenant_id)",
        )
        .execute(pool)
        .await
        .map_err(|e| CoreError::Database(e))?;

        sqlx::query(&format!(
            "CREATE INDEX IF NOT EXISTS idx_tenant_vectors_vector ON tenant_vectors USING ivfflat (vector vector_cosine_ops) WITH (lists = 100)"
        ))
            .execute(pool).await
            .map_err(|e| CoreError::Database(e))?;

        Ok(())
    }

    fn build_where_clause(
        filter: &Option<MetadataFilter>,
        tenant_id: &str,
    ) -> (String, Vec<serde_json::Value>) {
        let mut conditions = vec!["tenant_id = $1".to_string()];
        let mut params = vec![serde_json::json!(tenant_id)];
        let mut param_index = 2;

        if let Some(filter) = filter {
            for condition in &filter.must {
                let (clause, value) = Self::build_condition(condition, param_index);
                conditions.push(clause);
                params.push(value);
                param_index += 1;
            }
            for condition in &filter.must_not {
                let (clause, value) = Self::build_condition(condition, param_index);
                conditions.push(format!("NOT ({})", clause));
                params.push(value);
                param_index += 1;
            }
        }

        (conditions.join(" AND "), params)
    }

    fn build_condition(
        condition: &FilterCondition,
        param_index: usize,
    ) -> (String, serde_json::Value) {
        let operator = match condition.operator {
            FilterOperator::Equals => "=",
            FilterOperator::NotEquals => "!=",
            FilterOperator::GreaterThan => ">",
            FilterOperator::GreaterThanOrEqual => ">=",
            FilterOperator::LessThan => "<",
            FilterOperator::LessThanOrEqual => "<=",
            FilterOperator::In => "IN",
            FilterOperator::NotIn => "NOT IN",
            FilterOperator::Contains => "@>",
            FilterOperator::NotContains => "NOT @>",
            FilterOperator::Exists => "IS NOT NULL",
            FilterOperator::NotExists => "IS NULL",
        };

        let key = &condition.key;
        let clause = if matches!(
            condition.operator,
            FilterOperator::Exists | FilterOperator::NotExists
        ) {
            format!("metadata ->> '{}' {}", key, operator)
        } else {
            format!("metadata ->> '{}' {} ${}", key, operator, param_index)
        };

        (clause, condition.value.clone())
    }
}

#[async_trait]
impl VectorStore for PgVectorProvider {
    async fn upsert(
        &self,
        vectors: Vec<VectorRecord>,
        tenant: &TenantContext,
    ) -> ProviderResult<()> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| CoreError::Database(e))?;

        for record in vectors {
            let vector = PgVector::from(record.vector.clone());
            let metadata =
                serde_json::to_value(&record.metadata).map_err(|e| CoreError::Serialization(e))?;

            sqlx::query(
                "INSERT INTO tenant_vectors (id, tenant_id, vector, metadata, document, created_at)
                 VALUES ($1, $2, $3, $4, $5, $6)
                 ON CONFLICT (id) DO UPDATE SET
                    vector = EXCLUDED.vector,
                    metadata = EXCLUDED.metadata,
                    document = EXCLUDED.document",
            )
            .bind(&record.id)
            .bind(&tenant.tenant_id)
            .bind(vector)
            .bind(metadata)
            .bind(&record.document)
            .bind(record.created_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| CoreError::Database(e))?;
        }

        tx.commit().await.map_err(|e| CoreError::Database(e))?;
        Ok(())
    }

    async fn search(
        &self,
        query_vector: Vec<f32>,
        top_k: usize,
        filter: Option<MetadataFilter>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<SearchResult>> {
        let vector = PgVector::from(query_vector);
        let (where_clause, params) = Self::build_where_clause(&filter, &tenant.tenant_id);

        let mut query = format!(
            "SELECT id, vector, metadata, document, 1 - (vector <=> $1) as score
             FROM tenant_vectors
             WHERE {}
             ORDER BY vector <=> $1
             LIMIT $2",
            where_clause
        );

        let mut q = sqlx::query(&query).bind(vector).bind(top_k as i64);
        for param in params {
            q = q.bind(param);
        }

        let rows = q
            .fetch_all(&self.pool)
            .await
            .map_err(|e| CoreError::Database(e))?;

        let mut results = Vec::new();
        for row in rows {
            let metadata: serde_json::Value = row
                .try_get("metadata")
                .map_err(|e| CoreError::Database(e))?;
            let metadata_map: std::collections::HashMap<String, serde_json::Value> =
                serde_json::from_value(metadata).unwrap_or_default();

            results.push(SearchResult {
                id: row.try_get("id").map_err(|e| CoreError::Database(e))?,
                score: row.try_get("score").map_err(|e| CoreError::Database(e))?,
                metadata: metadata_map,
                document: row.try_get("document").ok(),
            });
        }

        Ok(results)
    }

    async fn delete(&self, ids: Vec<String>, tenant: &TenantContext) -> ProviderResult<()> {
        if ids.is_empty() {
            return Ok(());
        }

        let placeholders: Vec<String> = (1..=ids.len()).map(|i| format!("${}", i)).collect();
        let query = format!(
            "DELETE FROM tenant_vectors WHERE tenant_id = $1 AND id IN ({})",
            placeholders.join(", ")
        );

        let mut q = sqlx::query(&query).bind(&tenant.tenant_id);
        for id in ids {
            q = q.bind(id);
        }

        q.execute(&self.pool)
            .await
            .map_err(|e| CoreError::Database(e))?;

        Ok(())
    }

    async fn get(&self, id: &str, tenant: &TenantContext) -> ProviderResult<Option<VectorRecord>> {
        let row = sqlx::query(
            "SELECT id, vector, metadata, document, created_at FROM tenant_vectors WHERE tenant_id = $1 AND id = $2"
        )
        .bind(&tenant.tenant_id)
        .bind(id)
        .fetch_optional(&self.pool).await
        .map_err(|e| CoreError::Database(e))?;

        if let Some(row) = row {
            let vector: PgVector = row.try_get("vector").map_err(|e| CoreError::Database(e))?;
            let metadata: serde_json::Value = row
                .try_get("metadata")
                .map_err(|e| CoreError::Database(e))?;
            let metadata_map: std::collections::HashMap<String, serde_json::Value> =
                serde_json::from_value(metadata).unwrap_or_default();

            Ok(Some(VectorRecord {
                id: row.try_get("id").map_err(|e| CoreError::Database(e))?,
                vector: vector.to_vec(),
                metadata: metadata_map,
                document: row.try_get("document").ok(),
                created_at: row
                    .try_get("created_at")
                    .map_err(|e| CoreError::Database(e))?,
            }))
        } else {
            Ok(None)
        }
    }

    async fn count(&self, tenant: &TenantContext) -> ProviderResult<u64> {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM tenant_vectors WHERE tenant_id = $1")
                .bind(&tenant.tenant_id)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| CoreError::Database(e))?;

        Ok(count as u64)
    }

    fn provider_name(&self) -> &'static str {
        "pgvector"
    }

    fn dimensions(&self) -> usize {
        self.config.dimensions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firstfront_core::config::PgVectorConfig;

    #[tokio::test]
    #[ignore]
    async fn test_pgvector_upsert_search() {
        let config = PgVectorConfig {
            connection_string: "postgres://postgres:postgres@localhost:5432/firstfront_test"
                .to_string(),
            dimensions: 384,
            index_type: None,
        };

        let provider = PgVectorProvider::new(&config).await.unwrap();
        let tenant = TenantContext::new("test".to_string(), "Test".to_string(), "pro".to_string());

        let vectors = vec![VectorRecord {
            id: "test-1".to_string(),
            vector: vec![0.1; 384],
            metadata: std::collections::HashMap::new(),
            document: Some("Test document".to_string()),
            created_at: Utc::now(),
        }];

        provider.upsert(vectors, &tenant).await.unwrap();

        let results = provider
            .search(vec![0.1; 384], 5, None, &tenant)
            .await
            .unwrap();
        assert!(!results.is_empty());
        assert_eq!(results[0].id, "test-1");
    }
}
