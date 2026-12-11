use leptos::*;

#[component]
pub fn Badge(
    #[prop(optional)] variant: Option<String>,
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let variant = variant.unwrap_or_else(|| "default".to_string());
    let class = format!("badge badge-{} {}", variant, class.unwrap_or_default());
    
    view! {
        <span class=class>
            {children()}
        </span>
    }
}