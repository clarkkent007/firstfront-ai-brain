use leptos::*;
use leptos_meta::*;
use leptos_router::*;
use leptos_use::use_local_storage;

mod api;
mod components;
mod pages;

use components::{Header, Layout, ProviderStatus, Sidebar};
use pages::{
    Automations, Billing, BrainEditor, Calendar, Chat, Dashboard, Providers, Settings, Voice, CRM,
};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let (theme, set_theme) =
        use_local_storage::<String>("theme".to_string(), || "dark".to_string());

    let toggle_theme = move |_| {
        set_theme.update(|t| {
            *t = if t == "dark" {
                "light".to_string()
            } else {
                "dark".to_string()
            };
        });
    };

    view! {
        <Stylesheet id="leptos" href="/pkg/firstfront-frontend.css"/>
        <Meta name="viewport" content="width=device-width, initial-scale=1.0"/>
        <Meta name="theme-color" content="#1a1a2e"/>

        <div class=move || format!("app {}", theme.get())>
            <Router>
                <Routes>
                    <Route path="/" view=Layout>
                        <Route path="" view=Dashboard/>
                        <Route path="brain" view=BrainEditor/>
                        <Route path="chat" view=Chat/>
                        <Route path="voice" view=Voice/>
                        <Route path="crm" view=CRM/>
                        <Route path="automations" view=Automations/>
                        <Route path="billing" view=Billing/>
                        <Route path="calendar" view=Calendar/>
                        <Route path="settings" view=Settings>
                            <Route path="providers" view=Providers/>
                            <Route path="general" view=move || view! { <SettingsGeneral/> }/>
                            <Route path="team" view=move || view! { <SettingsTeam/> }/>
                            <Route path="billing" view=move || view! { <SettingsBilling/> }/>
                        </Route>
                    </Route>
                    <Route path="/login" view=Login/>
                </Routes>
            </Router>
        </div>
    }
}

#[component]
fn Login() -> impl IntoView {
    let (email, set_email) = create_signal(String::new());
    let (password, set_password) = create_signal(String::new());
    let (loading, set_loading) = create_signal(false);
    let (error, set_error) = create_signal(None::<String>);

    let login = create_action(move |_| {
        let email = email.get();
        let password = password.get();
        async move {
            set_loading.set(true);
            set_error.set(None);

            // Call API
            let client = reqwest::Client::new();
            let res = client
                .post("/api/v1/auth/login")
                .json(&serde_json::json!({ "email": email, "password": password }))
                .send()
                .await;

            match res {
                Ok(resp) if resp.status().is_success() => {
                    // Store token and redirect
                    if let Ok(token) = resp.json::<serde_json::Value>().await {
                        if let Some(t) = token.get("access_token").and_then(|v| v.as_str()) {
                            gloo::storage::LocalStorage::set("auth_token", t).ok();
                            leptos_router::use_navigate()("/", Default::default());
                        }
                    }
                }
                Ok(resp) => {
                    if let Ok(err) = resp.json::<serde_json::Value>().await {
                        set_error.set(
                            err.get("detail")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string())
                                .unwrap_or_else(|| "Login failed".to_string()),
                        );
                    }
                }
                Err(e) => {
                    set_error.set(Some(e.to_string()));
                }
            }

            set_loading.set(false);
        }
    });

    view! {
        <div class="login-page">
            <div class="login-card">
                <div class="login-header">
                    <h1>"FirstFront AI Brain"</h1>
                    <p>"Sign in to your workspace"</p>
                </div>

                <form on:submit=move |ev| {
                    ev.prevent_default();
                    login.dispatch(());
                }>
                    <Show when=move || error.get().is_some()>
                        <div class="alert error">{move || error.get().unwrap()}</div>
                    </Show>

                    <div class="form-group">
                        <label for="email">"Email"</label>
                        <input
                            id="email"
                            type="email"
                            value=email
                            on:input=move |ev| set_email.set(event_target_value(&ev))
                            placeholder="you@company.com"
                            required
                        />
                    </div>

                    <div class="form-group">
                        <label for="password">"Password"</label>
                        <input
                            id="password"
                            type="password"
                            value=password
                            on:input=move |ev| set_password.set(event_target_value(&ev))
                            placeholder="••••••••"
                            required
                        />
                    </div>

                    <button type="submit" class="btn btn-primary" disabled=loading>
                        {move || if loading.get() { "Signing in..." } else { "Sign in" }}
                    </button>
                </form>

                <div class="login-footer">
                    <p>"Don't have an account? "<a href="/register">"Create one"</a></p>
                </div>
            </div>
        </div>
    }
}

#[component]
fn SettingsGeneral() -> impl IntoView {
    view! {
        <div class="settings-section">
            <h2>"General Settings"</h2>
            <p>"Configure your workspace basics"</p>
        </div>
    }
}

#[component]
fn SettingsTeam() -> impl IntoView {
    view! {
        <div class="settings-section">
            <h2>"Team Members"</h2>
            <p>"Manage team access and roles"</p>
        </div>
    }
}

#[component]
fn SettingsBilling() -> impl IntoView {
    view! {
        <div class="settings-section">
            <h2>"Billing & Subscription"</h2>
            <p>"Manage your plan and payment methods"</p>
        </div>
    }
}
