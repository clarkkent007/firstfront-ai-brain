use leptos::*;
use leptos_router::use_navigate;

#[component]
pub fn Header(on_menu_click: Callback<()>) -> impl IntoView {
    let navigate = use_navigate();
    let (search_query, set_search_query) = create_signal(String::new());
    let (show_shortcuts, set_show_shortcuts) = create_signal(false);
    
    let handle_shortcut = move |ev: web_sys::KeyboardEvent| {
        if ev.meta_key && ev.key == "k" {
            ev.prevent_default();
            set_show_shortcuts.set(true);
        }
        if ev.key == "Escape" {
            set_show_shortcuts.set(false);
        }
    };

    view! {
        <header class="header">
            <button class="header-menu-btn" on:click=move |_| on_menu_click.run(())>
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M3 12h18M3 6h18M3 18h18"/>
                </svg>
            </button>
            
            <div class="header-search">
                <svg class="search-icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <circle cx="11" cy="11" r="8"/>
                    <path d="M21 21l-4.35-4.35"/>
                </svg>
                <input
                    type="text"
                    placeholder="Search... (⌘K)"
                    value=search_query
                    on:input=move |ev| set_search_query.set(event_target_value(&ev))
                    on:keydown=handle_shortcut
                />
            </div>
            
            <div class="header-actions">
                <button class="icon-btn" title="Notifications">
                    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/>
                        <path d="M13.73 21a2 2 0 0 1-3.46 0"/>
                    </svg>
                    <span class="badge">3</span>
                </button>
                
                <div class="user-dropdown">
                    <button class="user-avatar-btn">
                        <div class="user-avatar">"JD"</div>
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M6 9l6 6 6-6"/>
                        </svg>
                    </button>
                    <div class="dropdown-menu">
                        <div class="dropdown-header">
                            <span class="dropdown-name">"John Doe"</span>
                            <span class="dropdown-email">"john@company.com"</span>
                        </div>
                        <A href="/settings" class="dropdown-item">
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <circle cx="12" cy="12" r="3"/>
                                <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2V3a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/>
                            </svg>
                            "Settings"
                        </A>
                        <A href="/docs" target="_blank" class="dropdown-item">
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                                <polyline points="14 2 14 8 20 8"/>
                                <line x1="16" y1="13" x2="8" y2="13"/>
                                <line x1="16" y1="17" x2="8" y2="17"/>
                                <polyline points="10 9 9 9 8 9"/>
                            </svg>
                            "Documentation"
                        </A>
                        <hr class="dropdown-divider"/>
                        <button class="dropdown-item danger" on:click=move |_| {
                            gloo::storage::LocalStorage::delete("auth_token");
                            navigate("/login", Default::default());
                        }>
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/>
                                <polyline points="16 17 21 12 16 7"/>
                                <line x1="21" y1="12" x2="9" y2="12"/>
                            </svg>
                            "Sign out"
                        </button>
                    </div>
                </div>
            </div>
        </header>
    }
}