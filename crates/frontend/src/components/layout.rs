use leptos::*;
use leptos_router::*;
use crate::components::{Sidebar, Header, ProviderStatus};

#[component]
pub fn Layout() -> impl IntoView {
    let (sidebar_open, set_sidebar_open) = create_signal(false);
    
    view! {
        <div class="layout">
            <Sidebar open=sidebar_open on_close=move || set_sidebar_open.set(false) />
            
            <div class="main-wrapper">
                <Header on_menu_click=move || set_sidebar_open.set(true) />
                
                <main class="main-content">
                    <Outlet/>
                </main>
            </div>
            
            <ProviderStatus/>
            
            <div class="mobile-overlay" class:open=sidebar_open on:click=move || set_sidebar_open.set(false)></div>
        </div>
    }
}