use leptos::*;

#[component]
pub fn Card(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("card {}", class.unwrap_or_default())>
            {children()}
        </div>
    }
}

#[component]
pub fn CardHeader(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("card-header {}", class.unwrap_or_default())>
            {children()}
        </div>
    }
}

#[component]
pub fn CardBody(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("card-body {}", class.unwrap_or_default())>
            {children()}
        </div>
    }
}

#[component]
pub fn CardFooter(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("card-footer {}", class.unwrap_or_default())>
            {children()}
        </div>
    }
}
