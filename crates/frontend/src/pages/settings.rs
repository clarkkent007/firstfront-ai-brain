use crate::components::{button::*, card::*, input::*, select::*, tabs::*, toast::*};
use leptos::*;
use leptos_router::*;

#[component]
pub fn Settings() -> impl IntoView {
    view! {
        <div class="page settings">
            <div class="page-header">
                <h1>"Settings"</h1>
                <p class="page-subtitle">"Configure your workspace and providers"</p>
            </div>

            <div class="settings-layout">
                <aside class="settings-sidebar">
                    <nav>
                        <ul>
                            <li><A href="providers">"Providers"</A></li>
                            <li><A href="general">"General"</A></li>
                            <li><A href="team">"Team"</A></li>
                            <li><A href="billing">"Billing"</A></li>
                            <li><A href="api">"API Keys"</A></li>
                            <li><A href="webhooks">"Webhooks"</A></li>
                        </ul>
                    </nav>
                </aside>

                <div class="settings-content">
                    <Outlet/>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn Providers() -> impl IntoView {
    let providers = vec![
        ProviderConfig {
            category: "LLM",
            providers: vec![
                (
                    "Ollama (Local)",
                    "ollama",
                    true,
                    "Free, self-hosted LLMs via Ollama",
                    vec![
                        ("base_url", "http://localhost:11434"),
                        ("model", "llama3.1:70b"),
                    ],
                ),
                (
                    "OpenAI",
                    "openai",
                    false,
                    "GPT-4, GPT-3.5 via API",
                    vec![("api_key", "sk-..."), ("model", "gpt-4o")],
                ),
                (
                    "Anthropic",
                    "anthropic",
                    false,
                    "Claude 3.5 Sonnet via API",
                    vec![("api_key", "sk-ant-..."), ("model", "claude-3-5-sonnet")],
                ),
                (
                    "vLLM",
                    "vllm",
                    false,
                    "Self-hosted OpenAI-compatible API",
                    vec![
                        ("base_url", "http://localhost:8000"),
                        ("model", "llama3.1:70b"),
                    ],
                ),
            ],
        },
        ProviderConfig {
            category: "Vector Database",
            providers: vec![
                (
                    "pgvector (PostgreSQL)",
                    "pgvector",
                    true,
                    "Built-in vector search in PostgreSQL",
                    vec![
                        ("connection_string", "postgres://..."),
                        ("dimensions", "384"),
                    ],
                ),
                (
                    "Pinecone",
                    "pinecone",
                    false,
                    "Managed vector database",
                    vec![("api_key", "..."), ("environment", "us-east-1")],
                ),
                (
                    "Weaviate",
                    "weaviate",
                    false,
                    "Open-source vector database",
                    vec![("url", "http://localhost:8080"), ("api_key", "optional")],
                ),
                (
                    "Qdrant",
                    "qdrant",
                    false,
                    "Rust-based vector database",
                    vec![("url", "http://localhost:6333"), ("api_key", "optional")],
                ),
            ],
        },
        ProviderConfig {
            category: "Voice (STT)",
            providers: vec![
                (
                    "faster-whisper (Local)",
                    "faster-whisper",
                    true,
                    "Offline speech-to-text via CTranslate2",
                    vec![
                        ("model_size", "base"),
                        ("device", "cpu"),
                        ("compute_type", "int8"),
                    ],
                ),
                (
                    "OpenAI Whisper API",
                    "openai-whisper",
                    false,
                    "Cloud speech-to-text",
                    vec![("api_key", "sk-..."), ("model", "whisper-1")],
                ),
                (
                    "Deepgram",
                    "deepgram",
                    false,
                    "Real-time speech recognition",
                    vec![("api_key", "..."), ("model", "nova-2")],
                ),
            ],
        },
        ProviderConfig {
            category: "Email",
            providers: vec![
                (
                    "Postal (Self-hosted)",
                    "postal",
                    true,
                    "Open-source email server",
                    vec![("base_url", "http://localhost:5000"), ("api_key", "...")],
                ),
                (
                    "Resend",
                    "resend",
                    false,
                    "Developer-friendly email API",
                    vec![("api_key", "re_...")],
                ),
                (
                    "SendGrid",
                    "sendgrid",
                    false,
                    "Email delivery platform",
                    vec![("api_key", "SG...")],
                ),
                (
                    "AWS SES",
                    "ses",
                    false,
                    "Amazon Simple Email Service",
                    vec![("region", "us-east-1"), ("access_key", "...")],
                ),
            ],
        },
        ProviderConfig {
            category: "SMS",
            providers: vec![
                (
                    "Gammu (Android Modem)",
                    "gammu",
                    true,
                    "SMS via Android phone + USB",
                    vec![("device_path", "/dev/ttyUSB0"), ("phone_number", "+1...")],
                ),
                (
                    "Twilio",
                    "twilio",
                    false,
                    "Programmable SMS API",
                    vec![("account_sid", "AC..."), ("auth_token", "...")],
                ),
                (
                    "Plivo",
                    "plivo",
                    false,
                    "Cloud communications platform",
                    vec![("auth_id", "..."), ("auth_token", "...")],
                ),
                (
                    "Telnyx",
                    "telnyx",
                    false,
                    "Wireless & messaging API",
                    vec![("api_key", "..."), ("messaging_profile_id", "...")],
                ),
            ],
        },
        ProviderConfig {
            category: "Storage",
            providers: vec![
                (
                    "MinIO (Self-hosted)",
                    "minio",
                    true,
                    "S3-compatible object storage",
                    vec![
                        ("endpoint", "localhost:9000"),
                        ("access_key", "..."),
                        ("bucket", "firstfront"),
                    ],
                ),
                (
                    "AWS S3",
                    "s3",
                    false,
                    "Amazon Simple Storage Service",
                    vec![
                        ("region", "us-east-1"),
                        ("access_key", "..."),
                        ("bucket", "firstfront"),
                    ],
                ),
                (
                    "Cloudflare R2",
                    "r2",
                    false,
                    "Zero-egress object storage",
                    vec![
                        ("account_id", "..."),
                        ("access_key", "..."),
                        ("bucket", "firstfront"),
                    ],
                ),
            ],
        },
        ProviderConfig {
            category: "Calendar",
            providers: vec![
                (
                    "CalDAV (Radicale)",
                    "caldav",
                    true,
                    "Self-hosted CalDAV server",
                    vec![("url", "http://localhost:5232"), ("username", "admin")],
                ),
                (
                    "Cal.com",
                    "calcom",
                    false,
                    "Open scheduling infrastructure",
                    vec![("api_key", "cal_...")],
                ),
                (
                    "Nylas",
                    "nylas",
                    false,
                    "Universal calendar API",
                    vec![("api_key", "..."), ("grant_id", "...")],
                ),
            ],
        },
        ProviderConfig {
            category: "Automation",
            providers: vec![
                (
                    "Windmill (Self-hosted)",
                    "windmill",
                    true,
                    "Open-source workflow engine",
                    vec![
                        ("base_url", "http://localhost:8000"),
                        ("workspace", "firstfront"),
                        ("token", "..."),
                    ],
                ),
                (
                    "n8n",
                    "n8n",
                    false,
                    "Workflow automation platform",
                    vec![("base_url", "http://localhost:5678"), ("api_key", "...")],
                ),
                (
                    "Temporal",
                    "temporal",
                    false,
                    "Durable execution platform",
                    vec![("namespace", "default"), ("server_url", "localhost:7233")],
                ),
            ],
        },
        ProviderConfig {
            category: "Billing",
            providers: vec![
                (
                    "Stripe",
                    "stripe",
                    false,
                    "Payment processing platform",
                    vec![("secret_key", "sk_..."), ("webhook_secret", "whsec_...")],
                ),
                (
                    "Kill Bill",
                    "killbill",
                    false,
                    "Open-source billing platform",
                    vec![("url", "http://localhost:8080"), ("api_key", "...")],
                ),
                (
                    "Lago",
                    "lago",
                    false,
                    "Open-source metering & billing",
                    vec![("api_key", "..."), ("base_url", "https://api.getlago.com")],
                ),
            ],
        },
        ProviderConfig {
            category: "Git",
            providers: vec![
                (
                    "Gitea (Self-hosted)",
                    "gitea",
                    true,
                    "Lightweight Git service",
                    vec![("base_url", "http://localhost:3000"), ("token", "...")],
                ),
                (
                    "GitHub",
                    "github",
                    false,
                    "GitHub API",
                    vec![("token", "ghp_..."), ("owner", "...")],
                ),
                (
                    "GitLab",
                    "gitlab",
                    false,
                    "GitLab API",
                    vec![("base_url", "https://gitlab.com"), ("token", "glpat_...")],
                ),
            ],
        },
        ProviderConfig {
            category: "Auth",
            providers: vec![
                (
                    "Authentik (Self-hosted)",
                    "authentik",
                    true,
                    "Open-source identity provider",
                    vec![
                        ("base_url", "http://localhost:9000"),
                        ("client_id", "..."),
                        ("client_secret", "..."),
                    ],
                ),
                (
                    "Clerk",
                    "clerk",
                    false,
                    "Authentication & user management",
                    vec![("publishable_key", "pk_..."), ("secret_key", "sk_...")],
                ),
                (
                    "Supabase Auth",
                    "supabase",
                    false,
                    "Auth built on PostgreSQL",
                    vec![("url", "https://...supabase.co"), ("anon_key", "...")],
                ),
            ],
        },
    ];

    view! {
        <div class="page settings providers-page">
            <div class="page-header">
                <h1>"Providers"</h1>
                <p class="page-subtitle">"Configure integrations - each category has free (self-hosted) and paid options"</p>
            </div>

            <div class="providers-grid">
                {providers.into_iter().map(|config| {
                    view! {
                        <ProviderCategory config=config/>
                    }
                }).collect::<Vec<_>>()}
            </div>
        </div>
    }
}

struct ProviderConfig {
    category: &'static str,
    providers: Vec<(
        &'static str,
        &'static str,
        bool,
        &'static str,
        Vec<(&'static str, &'static str)>,
    )>,
}

#[component]
fn ProviderCategory(config: ProviderConfig) -> impl IntoView {
    let (expanded, set_expanded) = create_signal(true);

    view! {
        <div class="provider-category">
            <div class="category-header" on:click=move |_| set_expanded.set(!expanded.get())>
                <h3>{config.category}</h3>
                <span class="provider-count">{config.providers.len()}" options"</span>
                <svg class=move || format!("chevron {}", if expanded.get() { "rotated" } else { "" }) width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M6 9l6 6 6-6"/>
                </svg>
            </div>

            <Show when=expanded fallback=|| ()>
                <div class="providers-list">
                    {config.providers.into_iter().map(|(name, id, is_free, desc, fields)| {
                        view! {
                            <ProviderCard name=name id=id is_free=is_free desc=desc fields=fields/>
                        }
                    }).collect::<Vec<_>>()}
                </div>
            </Show>
        </div>
    }
}

#[component]
fn ProviderCard(
    name: &'static str,
    id: &'static str,
    is_free: bool,
    desc: &'static str,
    fields: Vec<(&'static str, &'static str)>,
) -> impl IntoView {
    let (expanded, set_expanded) = create_signal(false);
    let (config, set_config) = create_signal(std::collections::HashMap::new());

    let save = create_action(move |_| {
        let config = config.get();
        async move {
            // Call API to save provider config
            gloo::console::log!(
                "Saving provider config:",
                serde_json::to_string(&config).unwrap()
            );
        }
    });

    view! {
        <div class="provider-card">
            <div class="provider-header" on:click=move |_| set_expanded.set(!expanded.get())>
                <div class="provider-info">
                    <span class="provider-name">{name}</span>
                    {is_free.then(|| view! { <span class="badge free">"Free"</span> })}
                </div>
                <span class="provider-desc">{desc}</span>
                <svg class=move || format!("chevron {}", if expanded.get() { "rotated" } else { "" }) width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M6 9l6 6 6-6"/>
                </svg>
            </div>

            <Show when=expanded fallback=|| ()>
                <div class="provider-config">
                    {fields.into_iter().map(|(key, placeholder)| {
                        let key_clone = key.to_string();
                        view! {
                            <div class="config-field">
                                <label>{key}</label>
                                <input
                                    type="password"
                                    placeholder=placeholder
                                    on:input=move |ev| {
                                        let mut c = config.get();
                                        c.insert(key_clone.clone(), event_target_value(&ev));
                                        set_config.set(c);
                                    }
                                />
                            </div>
                        }
                    }).collect::<Vec<_>>()}
                    <div class="config-actions">
                        <button class="btn btn-secondary" on:click=move |_| set_expanded.set(false)>"Cancel"</button>
                        <button class="btn btn-primary" on:click=move |_| save.dispatch(())>"Save Configuration"</button>
                    </div>
                </div>
            </Show>
        </div>
    }
}
