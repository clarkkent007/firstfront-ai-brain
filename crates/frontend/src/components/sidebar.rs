use leptos::*;
use leptos_router::*;
use leptos_router::use_location;

#[component]
pub fn Sidebar(
    open: ReadSignal<bool>,
    on_close: Callback<()>,
) -> impl IntoView {
    let location = use_location();
    
    let nav_items = vec![
        ("/", "Dashboard", "layout-dashboard"),
        ("/brain", "Business Brain", "brain"),
        ("/chat", "AI Chat", "message-square"),
        ("/voice", "Voice", "mic"),
        ("/crm", "CRM", "users"),
        ("/automations", "Automations", "git-branch"),
        ("/billing", "Billing", "credit-card"),
        ("/calendar", "Calendar", "calendar"),
        ("/settings", "Settings", "settings"),
    ];

    view! {
        <aside class=move || format!("sidebar {}", if open.get() { "open" } else { "" })>
            <div class="sidebar-header">
                <a href="/" class="logo">
                    <svg width="32" height="32" viewBox="0 0 32 32" fill="none">
                        <rect width="32" height="32" rx="8" fill="currentColor"/>
                        <path d="M8 12h16M8 16h12M8 20h8" stroke="white" stroke-width="2" stroke-linecap="round"/>
                    </svg>
                    <span>"FirstFront"</span>
                </a>
                <button class="sidebar-close" on:click=move |_| on_close.run(())>
                    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <path d="M18 6L6 18M6 6l12 12"/>
                    </svg>
                </button>
            </div>
            
            <nav class="sidebar-nav">
                <ul>
                    {nav_items.into_iter().map(|(path, label, icon)| {
                        let is_active = move || location.pathname.get() == path;
                        view! {
                            <li>
                                <A href=path exact=path=="/" class=move || format!("{}", if is_active() { "active" } else { "" }) on:click=move |_| on_close.run(())>
                                    <svg class="icon" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                        <use href=format!("#icon-{}", icon)></use>
                                    </svg>
                                    <span>{label}</span>
                                </A>
                            </li>
                        }
                    }).collect::<Vec<_>>()}
                </ul>
            </nav>
            
            <div class="sidebar-footer">
                <div class="user-menu">
                    <div class="user-avatar">"JD"</div>
                    <div class="user-info">
                        <span class="user-name">"John Doe"</span>
                        <span class="user-role">"Admin"</span>
                    </div>
                </div>
            </div>
        </aside>
    }
}