use leptos::*;

#[component]
pub fn Tabs(
    #[prop(optional)] default_value: Option<String>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let (active, set_active) = create_signal(default_value.unwrap_or_default());
    
    view! {
        <div class="tabs" role="tablist">
            {children()}
        </div>
    }
}

#[component]
pub fn Tab(
    value: String,
    #[prop(optional)] disabled: Option<bool>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let disabled = disabled.unwrap_or(false);
    // In real implementation, would use context to communicate with parent Tabs
    view! {
        <button 
            role="tab"
            class=format!("tab {}", if disabled { "disabled" } else { "" })
            disabled=disabled
        >
            {children()}
        </button>
    }
}

#[component]
pub fn TabPanel(
    value: String,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    // In real implementation, would use context to show/hide based on active tab
    view! {
        <div role="tabpanel" class="tab-panel">
            {children()}
        </div>
    }
}