use chrono::{DateTime, Utc};
use firstfront_core::{CoreError, Database, ProviderResult, TenantContext};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Row};
use std::sync::Arc;
use uuid::Uuid;
use validator::Validate;
pub struct CrmModule {
    pool: PgPool,
}

impl CrmModule {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, Validate)]
pub struct Contact {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub owner_id: Option<Uuid>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company: Option<String>,
    pub title: Option<String>,
    pub status: String,
    pub source: Option<String>,
    pub tags: serde_json::Value,
    pub custom_fields: serde_json::Value,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateContact {
    #[validate(email)]
    pub email: Option<String>,
    pub phone: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company: Option<String>,
    pub title: Option<String>,
    pub status: Option<String>,
    pub source: Option<String>,
    pub tags: Option<serde_json::Value>,
    pub custom_fields: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateContact {
    pub email: Option<String>,
    pub phone: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company: Option<String>,
    pub title: Option<String>,
    pub status: Option<String>,
    pub source: Option<String>,
    pub tags: Option<serde_json::Value>,
    pub custom_fields: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, Validate)]
pub struct Deal {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub contact_id: Option<Uuid>,
    pub owner_id: Option<Uuid>,
    pub name: String,
    pub value: f64,
    pub currency: String,
    pub stage: String,
    pub probability: i32,
    pub expected_close_date: Option<chrono::NaiveDate>,
    pub actual_close_date: Option<chrono::NaiveDate>,
    pub loss_reason: Option<String>,
    pub loss_notes: Option<String>,
    pub tags: serde_json::Value,
    pub custom_fields: serde_json::Value,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateDeal {
    pub contact_id: Option<Uuid>,
    pub name: String,
    pub value: Option<f64>,
    pub currency: Option<String>,
    pub stage: Option<String>,
    pub probability: Option<i32>,
    pub expected_close_date: Option<chrono::NaiveDate>,
    pub tags: Option<serde_json::Value>,
    pub custom_fields: Option<serde_json::Value>,
}

impl CrmModule {
    pub async fn create_contact(
        &self,
        tenant: &TenantContext,
        input: CreateContact,
    ) -> ProviderResult<Contact> {
        input
            .validate()
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        let tenant_uuid =
            Uuid::parse_str(&tenant.tenant_id).map_err(|e| CoreError::Internal(e.to_string()))?;

        let contact = sqlx::query_as(
            r#"
            INSERT INTO contacts (tenant_id, email, phone, first_name, last_name, company, title, status, source, tags, custom_fields, metadata)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING id, tenant_id, owner_id, email, phone, first_name, last_name, company, title, status, source, tags, custom_fields, metadata, created_at, updated_at
            "#,
        )
        .bind(tenant_uuid)
        .bind(input.email)
        .bind(input.phone)
        .bind(input.first_name)
        .bind(input.last_name)
        .bind(input.company)
        .bind(input.title)
        .bind(input.status.unwrap_or_else(|| "lead".to_string()))
        .bind(input.source)
        .bind(input.tags.unwrap_or_else(|| serde_json::json!([])))
        .bind(input.custom_fields.unwrap_or_else(|| serde_json::json!({})))
        .bind(serde_json::json!({}))
        .fetch_one(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e))?;

        Ok(contact)
    }

    pub async fn get_contact(
        &self,
        tenant: &TenantContext,
        id: Uuid,
    ) -> ProviderResult<Option<Contact>> {
        let tenant_uuid =
            Uuid::parse_str(&tenant.tenant_id).map_err(|e| CoreError::Internal(e.to_string()))?;

        let contact = sqlx::query_as("SELECT * FROM contacts WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_uuid)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| CoreError::Database(e))?;

        Ok(contact)
    }

    pub async fn update_contact(
        &self,
        tenant: &TenantContext,
        id: Uuid,
        input: UpdateContact,
    ) -> ProviderResult<Contact> {
        let tenant_uuid =
            Uuid::parse_str(&tenant.tenant_id).map_err(|e| CoreError::Internal(e.to_string()))?;

        let contact = sqlx::query_as(
            r#"
            UPDATE contacts SET
                email = COALESCE($3, email),
                phone = COALESCE($4, phone),
                first_name = COALESCE($5, first_name),
                last_name = COALESCE($6, last_name),
                company = COALESCE($7, company),
                title = COALESCE($8, title),
                status = COALESCE($9, status),
                source = COALESCE($10, source),
                tags = COALESCE($11, tags),
                custom_fields = COALESCE($12, custom_fields),
                updated_at = NOW()
            WHERE id = $1 AND tenant_id = $2
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(tenant_uuid)
        .bind(input.email)
        .bind(input.phone)
        .bind(input.first_name)
        .bind(input.last_name)
        .bind(input.company)
        .bind(input.title)
        .bind(input.status)
        .bind(input.source)
        .bind(input.tags)
        .bind(input.custom_fields)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e))?;

        Ok(contact)
    }

    pub async fn delete_contact(&self, tenant: &TenantContext, id: Uuid) -> ProviderResult<()> {
        let tenant_uuid =
            Uuid::parse_str(&tenant.tenant_id).map_err(|e| CoreError::Internal(e.to_string()))?;

        sqlx::query("DELETE FROM contacts WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_uuid)
            .execute(&self.pool)
            .await
            .map_err(|e| CoreError::Database(e))?;

        Ok(())
    }

    pub async fn list_contacts(
        &self,
        tenant: &TenantContext,
        limit: i64,
        offset: i64,
    ) -> ProviderResult<Vec<Contact>> {
        let tenant_uuid =
            Uuid::parse_str(&tenant.tenant_id).map_err(|e| CoreError::Internal(e.to_string()))?;

        let contacts = sqlx::query_as(
            "SELECT * FROM contacts WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(tenant_uuid)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e))?;

        Ok(contacts)
    }

    pub async fn create_deal(
        &self,
        tenant: &TenantContext,
        input: CreateDeal,
    ) -> ProviderResult<Deal> {
        let tenant_uuid =
            Uuid::parse_str(&tenant.tenant_id).map_err(|e| CoreError::Internal(e.to_string()))?;

        let deal = sqlx::query_as(
            r#"
            INSERT INTO deals (tenant_id, contact_id, name, value, currency, stage, probability, expected_close_date, tags, custom_fields, metadata)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING *
            "#,
        )
        .bind(tenant_uuid)
        .bind(input.contact_id)
        .bind(input.name)
        .bind(input.value.unwrap_or_default())
        .bind(input.currency.unwrap_or_else(|| "USD".to_string()))
        .bind(input.stage.unwrap_or_else(|| "prospecting".to_string()))
        .bind(input.probability.unwrap_or(10))
        .bind(input.expected_close_date)
        .bind(input.tags.unwrap_or_else(|| serde_json::json!([])))
        .bind(input.custom_fields.unwrap_or_else(|| serde_json::json!({})))
        .bind(serde_json::json!({}))
        .fetch_one(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e))?;

        Ok(deal)
    }

    pub async fn get_deal(&self, tenant: &TenantContext, id: Uuid) -> ProviderResult<Option<Deal>> {
        let tenant_uuid =
            Uuid::parse_str(&tenant.tenant_id).map_err(|e| CoreError::Internal(e.to_string()))?;

        let deal = sqlx::query_as("SELECT * FROM deals WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_uuid)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| CoreError::Database(e))?;

        Ok(deal)
    }

    pub async fn update_deal_stage(
        &self,
        tenant: &TenantContext,
        id: Uuid,
        stage: String,
        probability: i32,
    ) -> ProviderResult<Deal> {
        let tenant_uuid =
            Uuid::parse_str(&tenant.tenant_id).map_err(|e| CoreError::Internal(e.to_string()))?;

        let deal = sqlx::query_as(
            "UPDATE deals SET stage = $3, probability = $4, updated_at = NOW() WHERE id = $1 AND tenant_id = $2 RETURNING *",
        )
        .bind(id)
        .bind(tenant_uuid)
        .bind(stage)
        .bind(probability)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e))?;

        Ok(deal)
    }

    pub async fn list_deals(
        &self,
        tenant: &TenantContext,
        stage: Option<String>,
        limit: i64,
        offset: i64,
    ) -> ProviderResult<Vec<Deal>> {
        let tenant_uuid =
            Uuid::parse_str(&tenant.tenant_id).map_err(|e| CoreError::Internal(e.to_string()))?;

        if let Some(stage) = stage {
            let deals = sqlx::query_as(
                "SELECT * FROM deals WHERE tenant_id = $1 AND stage = $2 ORDER BY created_at DESC LIMIT $3 OFFSET $4",
            )
            .bind(tenant_uuid)
            .bind(stage)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| CoreError::Database(e))?;

            Ok(deals)
        } else {
            let deals = sqlx::query_as(
                "SELECT * FROM deals WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
            )
            .bind(tenant_uuid)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| CoreError::Database(e))?;

            Ok(deals)
        }
    }
}
