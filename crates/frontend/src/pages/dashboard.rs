use crate::components::{badge::*, button::*, card::*};
use leptos::*;
use leptos_router::*;

#[component]
pub fn Dashboard() -> impl IntoView {
    let stats = vec![
        ("Total Contacts", "2,847", "+12%", "users", true),
        ("Active Deals", "23", "+3", "dollar-sign", true),
        ("Pipeline Value", "$487K", "+8%", "trending-up", true),
        ("AI Conversations", "1,234", "+45", "message-square", true),
    ];

    let recent_activity = vec![
        (
            "Just now",
            "New contact added",
            "Sarah Chen from Acme Corp",
            "user-plus",
        ),
        (
            "5 min ago",
            "Deal updated",
            "Enterprise Plan - $50K moved to Negotiation",
            "arrow-right",
        ),
        (
            "12 min ago",
            "Voice brief processed",
            "Q4 planning notes added to brain",
            "mic",
        ),
        (
            "1 hour ago",
            "Automation triggered",
            "Welcome sequence sent to 3 new leads",
            "git-branch",
        ),
        (
            "3 hours ago",
            "Email sent",
            "Proposal sent to TechStart Inc",
            "send",
        ),
    ];

    view! {
        <div class="page dashboard">
            <div class="page-header">
                <div>
                    <h1>"Dashboard"</h1>
                    <p class="page-subtitle">"Overview of your business metrics"</p>
                </div>
                <div class="page-actions">
                    <A href="/crm/contacts/new" class="btn btn-primary">
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 5v14M5 12h14"/>
                        </svg>
                        "Add Contact"
                    </A>
                </div>
            </div>

            <div class="stats-grid">
                {stats.into_iter().map(|(label, value, change, icon, positive)| {
                    view! {
                        <StatCard label=label value=value change=change icon=icon positive=positive/>
                    }
                }).collect::<Vec<_>>()}
            </div>

            <div class="dashboard-grid">
                <div class="card">
                    <div class="card-header">
                        <h3>"Recent Activity"</h3>
                        <A href="/activity" class="text-link">"View all"</A>
                    </div>
                    <div class="activity-list">
                        {recent_activity.into_iter().map(|(time, action, details, icon)| {
                            view! {
                                <ActivityItem time=time action=action details=details icon=icon/>
                            }
                        }).collect::<Vec<_>>()}
                    </div>
                </div>

                <div class="card">
                    <div class="card-header">
                        <h3>"Quick Actions"</h3>
                    </div>
                    <div class="quick-actions">
                        <A href="/chat" class="action-btn">
                            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/>
                            </svg>
                            <span>"AI Chat"</span>
                            <small>"Ask anything about your business"</small>
                        </A>
                        <A href="/voice" class="action-btn">
                            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z"/>
                                <path d="M19 10v2a7 7 0 0 1-14 0v-2"/>
                                <line x1="12" y1="19" x2="12" y2="22"/>
                            </svg>
                            <span>"Voice Note"</span>
                            <small>"Record a brief (⌘+Shift+V)"</small>
                        </A>
                        <A href="/brain" class="action-btn">
                            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 3 3h4a3 3 0 0 0 3-3V5a3 3 0 0 0-3-3h-4z"/>
                                <path d="M9 11h6M9 15h4"/>
                            </svg>
                            <span>"Edit Brain"</span>
                            <small>"Update context & SOPs"</small>
                        </A>
                        <A href="/automations/new" class="action-btn">
                            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M12 2v4M12 18v4M4.93 4.93l2.83 2.83M16.24 16.24l2.83 2.83M2 12h4M18 12h4M4.93 19.07l2.83-2.83M16.24 7.76l2.83-2.83"/>
                            </svg>
                            <span>"Create Automation"</span>
                            <small>"Build a workflow"</small>
                        </A>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn StatCard(
    label: &'static str,
    value: &'static str,
    change: &'static str,
    icon: &'static str,
    positive: bool,
) -> impl IntoView {
    view! {
        <div class="stat-card">
            <div class="stat-icon">
                <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <use href=format!("#icon-{}", icon)></use>
                </svg>
            </div>
            <div class="stat-content">
                <span class="stat-label">{label}</span>
                <span class="stat-value">{value}</span>
            </div>
            <span class=format!("stat-change {}", if positive { "positive" } else { "negative" })>
                {change}
            </span>
        </div>
    }
}

#[component]
fn ActivityItem(
    time: &'static str,
    action: &'static str,
    details: &'static str,
    icon: &'static str,
) -> impl IntoView {
    view! {
        <div class="activity-item">
            <div class="activity-icon">
                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <use href=format!("#icon-{}", icon)></use>
                </svg>
            </div>
            <div class="activity-content">
                <div class="activity-row">
                    <span class="activity-action">{action}</span>
                    <span class="activity-time">{time}</span>
                </div>
                <span class="activity-details">{details}</span>
            </div>
        </div>
    }
}
