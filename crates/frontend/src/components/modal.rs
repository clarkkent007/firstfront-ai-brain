use leptos::*;

#[component]
pub fn Modal(
    #[prop(optional)] show: bool,
    #[prop(optional)] on_close: Callback<()>,
    #[prop(optional)] size: Option<String>,
    #[prop(optional)] title: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let size = size.unwrap_or_else(|| "md".to_string());
    
    view! {
        <Show when=show>
            <div class="modal-overlay" on:click=move |_| on_close.run(())>
                <div class=format!("modal modal-{}", size) on:click=move |ev| ev.stop_propagation()>
                    <Show when=title.is_some()>
                        <div class="modal-header">
                            <h3>{title.unwrap()}</h3>
                            <button class="modal-close" on:click=move |_| on_close.run(())>
                                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                    <path d="M18 6L6 18M6 6l12 12"/>
                                </svg>
                            </button>
                        </div>
                    </Show>
                    <div class="modal-body">
                        {children()}
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn ModalHeader(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let class = format!("modal-header {}", class.unwrap_or_default());
    view! { <div class=class>{children()}</div> }
}

#[component]
pub fn ModalBody(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let class = format!("modal-body {}", class.unwrap_or_default());
    view! { <div class=class>{children()}</div> }
}

#[component]
pub fn ModalFooter(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let class = format!("modal-footer {}", class.unwrap_or_default());
    view! { <div class=class>{children()}</div> }
}