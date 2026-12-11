use leptos::*;

#[component]
pub fn Button(
    #[prop(optional)] variant: Option<String>,
    #[prop(optional)] size: Option<String>,
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] disabled: Option<bool>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let variant = variant.unwrap_or_else(|| "primary".to_string());
    let size = size.unwrap_or_else(|| "md".to_string());
    let disabled = disabled.unwrap_or(false);

    let class = format!(
        "btn btn-{} btn-{} {}",
        variant,
        size,
        class.unwrap_or_default()
    );

    view! {
        <button
            class=class
            disabled=disabled
            on:click=move |_| if let Some(cb) = on_click { cb.run(()) }
        >
            {children()}
        </button>
    }
}

#[component]
pub fn ButtonLink(
    #[prop(optional)] variant: Option<String>,
    #[prop(optional)] size: Option<String>,
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] href: String,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let variant = variant.unwrap_or_else(|| "primary".to_string());
    let size = size.unwrap_or_else(|| "md".to_string());

    let class = format!(
        "btn btn-{} btn-{} {}",
        variant,
        size,
        class.unwrap_or_default()
    );

    view! {
        <a class=class href=href>
            {children()}
        </a>
    }
}
