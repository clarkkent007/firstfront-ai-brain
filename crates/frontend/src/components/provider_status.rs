use leptos::*;
use leptos_router::use_navigate;

#[component]
pub fn ProviderStatus() -> impl IntoView {
    let (show, set_show) = create_signal(false);
    let (providers, set_providers) = create_signal(vec![
        ("LLM", "Ollama", true, "llama3.1:70b"),
        ("Vector", "pgvector", true, "384 dims"),
        ("Voice", "faster-whisper", true, "base model"),
        ("Email", "Postal", true, "self-hosted"),
        ("SMS", "Gammu", false, "no modem"),
        ("Storage", "MinIO", true, "10GB used"),
        ("Git", "Gitea", true, "v1.21"),
        ("Automation", "Windmill", true, "running"),
    ]);
    
    view! {
        <div class=move || format!("provider-status {}", if show.get() { "open" } else { "" })>
            <button class="provider-status-trigger" on:click=move |_| set_show.set(!show.get())>
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <rect x="2" y="3" width="20" height="14" rx="2" ry="2"/>
                    <path d="M8 21h8M12 17v4"/>
                </svg>
                <span class="status-indicator" class:healthy=move || providers.get().iter().all(|(_, _, healthy, _)| *healthy)></span>
            </button>
            
            <Show when=show>
                <div class="provider-status-panel">
                    <div class="panel-header">
                        <h3>"Provider Status"</h3>
                        <button class="close-btn" on:click=move |_| set_show.set(false)>
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M18 6L6 18M6 6l12 12"/>
                            </svg>
                        </button>
                    </div>
                    
                    <div class="provider-list">
                        {providers.get().into_iter().map(|(name, provider, healthy, details)| {
                            view! {
                                <div class="provider-item">
                                    <div class="provider-info">
                                        <span class="provider-name">{name}</span>
                                        <span class="provider-type">{provider}</span>
                                        <span class="provider-details">{details}</span>
                                    </div>
                                    <div class=format!("provider-health {}", if healthy { "healthy" } else { "unhealthy" })>
                                        <span class="health-dot"></span>
                                        {if healthy { "Connected" } else { "Disconnected" }}
                                    </div>
                                </div>
                            }
                        }).collect::<Vec<_>>()}
                    </div>
                    
                    <div class="panel-footer">
                        <A href="/settings/providers" class="btn btn-secondary">"Configure Providers"</A>
                    </div>
                </div>
            </Show>
        </div>
    }
}