use crate::components::{badge::*, button::*, card::*, modal::*};
use leptos::*;
use leptos_router::*;

#[component]
pub fn Billing() -> impl IntoView {
    let (current_plan, set_current_plan) = create_signal("Pro".to_string());
    let (usage, set_usage) = create_signal(Usage {
        ai_tokens: 245000,
        ai_tokens_limit: 1000000,
        voice_minutes: 127,
        voice_minutes_limit: 500,
        emails_sent: 12450,
        emails_limit: 50000,
        sms_sent: 234,
        sms_limit: 1000,
        storage_gb: 2.4,
        storage_limit_gb: 100,
    });

    view! {
        <div class="page billing">
            <div class="page-header">
                <h1>"Billing & Usage"</h1>
                <p class="page-subtitle">"Manage your subscription and monitor usage"</p>
            </div>

            <div class="billing-layout">
                <div class="billing-main">
                    <CurrentPlanCard plan=current_plan on_change=set_current_plan/>
                    <UsageOverview usage=usage/>
                    <BillingHistory/>
                    <PaymentMethods/>
                </div>

                <aside class="billing-sidebar">
                    <div class="card">
                        <h3>"Quick Actions"</h3>
                        <div class="quick-actions">
                            <button class="btn btn-secondary btn-block">
                                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                    <path d="M12 5v14M5 12h14"/>
                                </svg>
                                "Upgrade Plan"
                            </button>
                            <button class="btn btn-ghost btn-block">
                                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                    <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                                </svg>
                                "Download Invoices"
                            </button>
                            <button class="btn btn-ghost btn-block">
                                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                    <rect x="1" y="4" width="22" height="16" rx="2" ry="2"/>
                                    <line x1="1" y1="10" x2="23" y2="10"/>
                                </svg>
                                "Update Payment Method"
                            </button>
                            <button class="btn btn-ghost btn-block danger">
                                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                    <circle cx="12" cy="12" r="10"/>
                                    <path d="M12 16v-4M12 8h.01"/>
                                </svg>
                                "Cancel Subscription"
                            </button>
                        </div>
                    </div>
                </aside>
            </div>
        </div>
    }
}

#[derive(Clone)]
struct Usage {
    ai_tokens: u64,
    ai_tokens_limit: u64,
    voice_minutes: u32,
    voice_minutes_limit: u32,
    emails_sent: u64,
    emails_limit: u64,
    sms_sent: u32,
    sms_limit: u32,
    storage_gb: f32,
    storage_limit_gb: u32,
}

#[component]
fn CurrentPlanCard(plan: ReadSignal<String>, on_change: WriteSignal<String>) -> impl IntoView {
    view! {
        <div class="card current-plan">
            <div class="plan-header">
                <div>
                    <h3>"Current Plan"</h3>
                    <p class="plan-name">{plan}</p>
                </div>
                <Badge variant="success">"Active"</Badge>
            </div>

            <div class="plan-features">
                <div class="feature"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg><span>"1M AI tokens/month"</span></div>
                <div class="feature"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg><span>"500 voice minutes/month"</span></div>
                <div class="feature"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg><span>"50K emails/month"</span></div>
                <div class="feature"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg><span>"1K SMS/month"</span></div>
                <div class="feature"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg><span>"100 GB storage"</span></div>
                <div class="feature"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg><span>"Custom domain & SSO"</span></div>
                <div class="feature"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg><span>"Priority support"</span></div>
                <div class="feature"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg><span>"Audit logs"</span></div>
            </div>

            <div class="plan-price">
                <span class="price">"$399"</span>
                <span class="period">"/month"</span>
                <button class="btn btn-primary">"Manage Plan"</button>
            </div>
        </div>
    }
}

#[component]
fn UsageOverview(usage: ReadSignal<Usage>) -> impl IntoView {
    let usage_bars = vec![
        (
            "AI Tokens",
            usage.get().ai_tokens as f64 / usage.get().ai_tokens_limit as f64,
            format!(
                "{} / {}",
                format_number(usage.get().ai_tokens),
                format_number(usage.get().ai_tokens_limit)
            ),
        ),
        (
            "Voice Minutes",
            usage.get().voice_minutes as f64 / usage.get().voice_minutes_limit as f64,
            format!(
                "{} / {} min",
                usage.get().voice_minutes,
                usage.get().voice_minutes_limit
            ),
        ),
        (
            "Emails",
            usage.get().emails_sent as f64 / usage.get().emails_limit as f64,
            format!(
                "{} / {}",
                format_number(usage.get().emails_sent),
                format_number(usage.get().emails_limit)
            ),
        ),
        (
            "SMS",
            usage.get().sms_sent as f64 / usage.get().sms_limit as f64,
            format!("{} / {}", usage.get().sms_sent, usage.get().sms_limit),
        ),
        (
            "Storage",
            usage.get().storage_gb / usage.get().storage_limit_gb as f64,
            format!(
                "{:.1} / {} GB",
                usage.get().storage_gb,
                usage.get().storage_limit_gb
            ),
        ),
    ];

    view! {
        <div class="card usage-overview">
            <h3>"Current Month Usage"</h3>
            <div class="usage-bars">
                {usage_bars.into_iter().map(|(label, pct, detail)| {
                    view! {
                        <div class="usage-bar">
                            <div class="usage-label">
                                <span>{label}</span>
                                <span>{detail}</span>
                            </div>
                            <div class="usage-progress">
                                <div class="usage-fill" style=format!("width: {}%", (pct * 100.0).min(100.0))></div>
                            </div>
                        </div>
                    }
                }).collect::<Vec<_>>()}
            </div>
        </div>
    }
}

fn format_number(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

#[component]
fn BillingHistory() -> impl IntoView {
    let invoices = vec![
        ("INV-2026-001", "Dec 1, 2026", "$399.00", "Paid"),
        ("INV-2026-002", "Nov 1, 2026", "$399.00", "Paid"),
        ("INV-2026-003", "Oct 1, 2026", "$399.00", "Paid"),
        ("INV-2026-004", "Sep 1, 2026", "$99.00", "Paid"),
    ];

    view! {
        <div class="card">
            <div class="card-header">
                <h3>"Invoice History"</h3>
                <A href="/billing/invoices" class="text-link">"View all"</A>
            </div>
            <table class="data-table">
                <thead>
                    <tr>
                        <th>"Invoice"</th>
                        <th>"Date"</th>
                        <th>"Amount"</th>
                        <th>"Status"</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    {invoices.into_iter().map(|(num, date, amount, status)| {
                        view! {
                            <tr>
                                <td><code>{num}</code></td>
                                <td>{date}</td>
                                <td>{amount}</td>
                                <td><Badge variant=if status == "Paid" { "success" } else { "warning" }>{status}</Badge></td>
                                <td><button class="btn btn-ghost btn-sm">"Download"</button></td>
                            </tr>
                        }
                    }).collect::<Vec<_>>()}
                </tbody>
            </table>
        </div>
    }
}

#[component]
fn PaymentMethods() -> impl IntoView {
    view! {
        <div class="card">
            <div class="card-header">
                <h3>"Payment Methods"</h3>
            </div>
            <div class="payment-methods">
                <div class="payment-method primary">
                    <div class="payment-icon">
                        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <rect x="1" y="4" width="22" height="16" rx="2" ry="2"/>
                            <line x1="1" y1="10" x2="23" y2="10"/>
                        </svg>
                    </div>
                    <div class="payment-info">
                        <span class="payment-type">"Visa ending in 4242"</span>
                        <span class="payment-detail">"Expires 12/28 • Default"</span>
                    </div>
                    <Badge variant="success">"Primary"</Badge>
                </div>
                <div class="payment-method">
                    <div class="payment-icon">
                        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M21 12V7H5a2 2 0 0 1 0-4h14v4"/>
                            <path d="M3 5v14a2 2 0 0 0 2 2h16v-5"/>
                            <path d="M18 12a2 2 0 0 0 0 4h4"/>
                        </svg>
                    </div>
                    <div class="payment-info">
                        <span class="payment-type">"Bank Account"</span>
                        <span class="payment-detail">"•••• 8892 • Backup"</span>
                    </div>
                </div>
            </div>
            <button class="btn btn-secondary btn-sm">
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M12 5v14M5 12h14"/>
                </svg>
                "Add Payment Method"
            </button>
        </div>
    }
}
