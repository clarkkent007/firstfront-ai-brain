use leptos::*;
use leptos_meta::*;
use leptos_router::*;
use firstfront_frontend::app::App;

pub fn main() {
    console_error_panic_hook::set_once();
    
    mount_to_body(|| {
        view! {
            <Meta name="viewport" content="width=device-width, initial-scale=1.0"/>
            <Meta name="theme-color" content="#1a1a2e"/>
            <Title text="FirstFront AI Brain"/>
            <Link rel="preconnect" href="https://fonts.googleapis.com"/>
            <Link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="crossorigin"/>
            <Link href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600&family=Inter:wght@400;500;600;700&display=swap" rel="stylesheet"/>
            <Stylesheet id="leptos" href="/pkg/firstfront-frontend.css"/>
            <App/>
        }
    })
}