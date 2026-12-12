#![allow(unused_imports, dead_code)]
use async_trait::async_trait;
use firstfront_core::config::GammuConfig;
use firstfront_core::{
    CoreError, IncomingSMS, ProviderResult, SMSMessage, SMSProvider, SMSResult, SMSStatus,
    SMSStatus as SMSStatusEnum, SMSStatusResponse, TenantContext,
};
use std::process::Command;
use std::sync::Arc;

pub struct GammuProvider {
    config: GammuConfig,
}

impl GammuProvider {
    pub async fn new(config: &GammuConfig) -> ProviderResult<Self> {
        // Verify gammu is installed and device exists
        let output = Command::new("gammu")
            .arg("--version")
            .output()
            .map_err(|e| CoreError::SMS(format!("Gammu not installed: {}", e)))?;

        if !output.status.success() {
            return Err(CoreError::SMS("Gammu command failed".into()));
        }

        tracing::info!("Gammu version: {}", String::from_utf8_lossy(&output.stdout));

        Ok(Self {
            config: config.clone(),
        })
    }

    fn send_sms_gammu(&self, to: &str, text: &str) -> ProviderResult<String> {
        let output = Command::new("gammu")
            .arg("--device")
            .arg(&self.config.device_path)
            .arg("--sendsms")
            .arg("TEXT")
            .arg(to)
            .arg("-text")
            .arg(text)
            .output()
            .map_err(|e| CoreError::SMS(format!("Failed to execute gammu: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(CoreError::SMS(format!("Gammu send failed: {}", stderr)));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        // Parse message ID from output
        let message_id = stdout
            .lines()
            .find(|l| l.contains("Message ID"))
            .and_then(|l| l.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| firstfront_core::uuid::Uuid::new_v4().to_string());

        Ok(message_id)
    }
}

#[async_trait]
impl SMSProvider for GammuProvider {
    async fn send(
        &self,
        message: SMSMessage,
        _tenant: &TenantContext,
    ) -> ProviderResult<SMSResult> {
        let message_id = self.send_sms_gammu(&message.to, &message.body)?;

        Ok(SMSResult {
            id: message_id,
            status: SMSStatus::Sent,
            error: None,
            segments: (message.body.len() as f32 / 160.0).ceil() as u32,
            cost: None,
            currency: None,
        })
    }

    async fn send_batch(
        &self,
        messages: Vec<SMSMessage>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<SMSResult>> {
        let mut results = Vec::new();
        for message in messages {
            let result = self.send(message, tenant).await?;
            results.push(result);
        }
        Ok(results)
    }

    async fn get_status(
        &self,
        message_id: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<SMSStatusResponse> {
        // Gammu doesn't provide status checking easily
        // Would need to parse gammu --getallsms for delivery reports
        Ok(SMSStatusResponse {
            message_id: message_id.to_string(),
            status: SMSStatus::Sent,
            delivered_at: None,
            error_code: None,
            error_message: None,
        })
    }

    async fn receive(&self, _tenant: &TenantContext) -> ProviderResult<Vec<IncomingSMS>> {
        let output = Command::new("gammu")
            .arg("--device")
            .arg(&self.config.device_path)
            .arg("--getallsms")
            .output()
            .map_err(|e| CoreError::SMS(format!("Failed to execute gammu: {}", e)))?;

        if !output.status.success() {
            return Ok(vec![]);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut messages = Vec::new();

        // Parse gammu output (simplified)
        for block in stdout.split("SMS") {
            if block.trim().is_empty() {
                continue;
            }

            let lines: Vec<&str> = block.lines().collect();
            let mut from = "";
            let mut text = "";
            let mut timestamp = firstfront_core::chrono::Utc::now();

            for line in lines {
                if line.contains("Number:") {
                    from = line.split(':').nth(1).unwrap_or("").trim();
                } else if line.contains("Text:") {
                    text = line.split(':').nth(1).unwrap_or("").trim();
                } else if line.contains("DateTime:") {
                    let dt_str = line.split(':').skip(1).collect::<Vec<_>>().join(":");
                    if let Ok(dt) = firstfront_core::chrono::DateTime::parse_from_str(
                        dt_str.trim(),
                        "%Y-%m-%d %H:%M:%S %z",
                    ) {
                        timestamp = dt.with_timezone(&firstfront_core::chrono::Utc);
                    }
                }
            }

            if !from.is_empty() && !text.is_empty() {
                messages.push(IncomingSMS {
                    id: firstfront_core::uuid::Uuid::new_v4().to_string(),
                    from: from.to_string(),
                    to: self.config.phone_number.clone(),
                    body: text.to_string(),
                    media_urls: None,
                    received_at: timestamp,
                });
            }
        }

        Ok(messages)
    }

    fn provider_name(&self) -> &'static str {
        "gammu"
    }
}

use firstfront_core::uuid::Uuid;

#[cfg(test)]
mod tests {
    use super::*;
    use firstfront_core::config::GammuConfig;

    #[tokio::test]
    #[ignore]
    async fn test_gammu_send() {
        let config = GammuConfig {
            device_path: "/dev/ttyUSB0".to_string(),
            phone_number: "+15551234567".to_string(),
            smsc_number: None,
        };

        let _provider = GammuProvider::new(&config).await.unwrap();

        let _message = SMSMessage {
            to: "+15559876543".to_string(),
            from: None,
            body: "Test message".to_string(),
            media_urls: None,
            metadata: None,
        };

        // This would fail without a real modem
        // let result = _provider.send(_message, &TenantContext::new("test".to_string(), "Test".to_string(), "pro".to_string())).await;
    }
}
