use crate::config::PostalConfig;
use async_trait::async_trait;
use firstfront_core::{
    CoreError, EmailAddress, EmailAttachment, EmailEvent, EmailEventType, EmailMessage,
    EmailProvider, EmailResult, EmailStatus, EmailTemplate, ProviderResult, TenantContext,
};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use std::sync::Arc;

pub struct PostalProvider {
    config: PostalConfig,
    mailer: AsyncSmtpTransport<Tokio1Executor>,
}

impl PostalProvider {
    pub async fn new(config: &PostalConfig) -> ProviderResult<Self> {
        let creds = Credentials::new(config.api_key.clone(), config.api_key.clone());

        let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay(
            &config
                .base_url
                .replace("http://", "")
                .replace("https://", ""),
        )
        .map_err(|e| CoreError::Email(format!("Failed to create SMTP transport: {}", e)))?
        .credentials(creds)
        .build();

        Ok(Self {
            config: config.clone(),
            mailer,
        })
    }

    fn build_message(&self, email: &EmailMessage) -> ProviderResult<Message> {
        let mut builder = Message::builder().from(
            email
                .from
                .as_ref()
                .map(|f| f.parse().unwrap())
                .unwrap_or_else(|| {
                    format!(
                        "{} <{}>",
                        self.config
                            .default_from_name
                            .as_deref()
                            .unwrap_or("FirstFront"),
                        self.config.default_from
                    )
                    .parse()
                    .unwrap()
                }),
        );

        for to in &email.to {
            builder = builder.to(to
                .parse()
                .map_err(|e| CoreError::Email(format!("Invalid to address: {}", e)))?);
        }

        if let Some(cc) = &email.cc {
            for addr in cc {
                builder = builder.cc(addr
                    .parse()
                    .map_err(|e| CoreError::Email(format!("Invalid cc address: {}", e)))?);
            }
        }

        if let Some(bcc) = &email.bcc {
            for addr in bcc {
                builder =
                    builder
                        .bcc(addr.parse().map_err(|e| {
                            CoreError::Email(format!("Invalid bcc address: {}", e))
                        })?);
            }
        }

        if let Some(reply_to) = &email.reply_to {
            builder = builder.reply_to(
                reply_to
                    .parse()
                    .map_err(|e| CoreError::Email(format!("Invalid reply-to: {}", e)))?,
            );
        }

        builder = builder.subject(&email.subject);

        if let Some(headers) = &email.headers {
            for (key, value) in headers {
                builder = builder.header(key.clone(), value.clone());
            }
        }

        if let Some(text_body) = &email.text_body {
            if let Some(html_body) = &email.html_body {
                builder = builder.multipart(
                    lettre::message::MultiPart::alternative()
                        .singlepart(lettre::message::SinglePart::plain(text_body.clone()))
                        .singlepart(lettre::message::SinglePart::html(html_body.clone())),
                );
            } else {
                builder = builder.body(text_body.clone());
            }
        } else if let Some(html_body) = &email.html_body {
            builder = builder.body(html_body.clone());
        } else {
            return Err(CoreError::Email("Email must have text or html body".into()));
        }

        if let Some(attachments) = &email.attachments {
            for att in attachments {
                builder = builder.attachment(
                    lettre::message::Attachment::new(att.filename.clone()).body(
                        att.data.clone(),
                        att.content_type
                            .parse()
                            .unwrap_or(mime::APPLICATION_OCTET_STREAM),
                    ),
                );
            }
        }

        builder
            .build()
            .map_err(|e| CoreError::Email(format!("Failed to build message: {}", e)))
    }
}

#[async_trait]
impl EmailProvider for PostalProvider {
    async fn send(
        &self,
        email: EmailMessage,
        _tenant: &TenantContext,
    ) -> ProviderResult<EmailResult> {
        let message = self.build_message(&email)?;

        let result = self
            .mailer
            .send(message)
            .await
            .map_err(|e| CoreError::Email(format!("Failed to send email: {}", e)))?;

        Ok(EmailResult {
            id: result.message_id().to_string(),
            status: EmailStatus::Sent,
            message_id: Some(result.message_id().to_string()),
            error: None,
        })
    }

    async fn send_batch(
        &self,
        emails: Vec<EmailMessage>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<EmailResult>> {
        let mut results = Vec::new();
        for email in emails {
            let result = self.send(email, tenant).await?;
            results.push(result);
        }
        Ok(results)
    }

    async fn get_templates(&self, _tenant: &TenantContext) -> ProviderResult<Vec<EmailTemplate>> {
        // Postal doesn't have built-in template management via SMTP
        // Would need to use Postal's API for this
        Ok(vec![])
    }

    async fn create_template(
        &self,
        _template: EmailTemplate,
        _tenant: &TenantContext,
    ) -> ProviderResult<EmailTemplate> {
        Err(CoreError::Email(
            "Template management not supported via SMTP".into(),
        ))
    }

    async fn track_event(&self, _event: EmailEvent, _tenant: &TenantContext) -> ProviderResult<()> {
        // Event tracking would require webhook integration
        Ok(())
    }

    fn provider_name(&self) -> &'static str {
        "postal"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PostalConfig;

    #[tokio::test]
    #[ignore]
    async fn test_postal_send() {
        let config = PostalConfig {
            base_url: "localhost:2525".to_string(),
            api_key: "test".to_string(),
            default_from: "test@localhost".to_string(),
            default_from_name: Some("Test".to_string()),
        };

        let provider = PostalProvider::new(&config).await.unwrap();

        let email = EmailMessage {
            to: vec![EmailAddress {
                email: "test@example.com".to_string(),
                name: None,
            }],
            cc: None,
            bcc: None,
            from: None,
            reply_to: None,
            subject: "Test".to_string(),
            text_body: Some("Test body".to_string()),
            html_body: None,
            template_id: None,
            template_data: None,
            attachments: None,
            headers: None,
            tags: None,
            metadata: None,
        };

        // This would fail without a real server
        // let result = provider.send(email, &TenantContext::new("test".to_string(), "Test".to_string(), "pro".to_string())).await;
    }
}
