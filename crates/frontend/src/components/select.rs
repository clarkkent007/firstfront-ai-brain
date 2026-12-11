use leptos::*;

#[component]
pub fn Select(
    #[prop(optional)] value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] disabled: Option<bool>,
    #[prop(optional)] placeholder: Option<String>,
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let disabled = disabled.unwrap_or(false);
    let class = format!("select {}", class.unwrap_or_default());
    
    view! {
        <select
            class=class
            value=value
            disabled=disabled
            on:change=move |ev| {
                if let Some(cb) = on_change { cb.run(event_target_value(&ev)); }
            }
        >
            {if let Some(ph) = placeholder {
                view! { <option value="" disabled selected hidden>{ph}</option> }
            } else {
                view! { }
            }}
            {children()}
        </select>
    }
}

#[component]
pub fn SelectOption(
    value: String,
    #[prop(optional)] disabled: Option<bool>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let disabled = disabled.unwrap_or(false);
    view! {
        <option value=value disabled=disabled>
            {children()}
        </option>
    }
}