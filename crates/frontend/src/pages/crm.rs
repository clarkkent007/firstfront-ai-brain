use crate::components::{
    badge::*, button::*, card::*, data_table::*, input::*, modal::*, select::*,
};
use leptos::*;
use leptos_router::*;

#[component]
pub fn CRM() -> impl IntoView {
    let (active_tab, set_active_tab) = create_signal("contacts".to_string());
    let (contacts, set_contacts) = create_signal(vec![
        Contact {
            id: "1",
            name: "Sarah Chen",
            email: "sarah@acmecorp.com",
            company: "Acme Corp",
            title: "VP Engineering",
            status: "qualified",
            value: 50000,
            last_activity: "2 hours ago",
        },
        Contact {
            id: "2",
            name: "Marcus Johnson",
            email: "marcus@techstart.io",
            company: "TechStart",
            title: "CTO",
            status: "proposal",
            value: 75000,
            last_activity: "1 day ago",
        },
        Contact {
            id: "3",
            name: "Emily Rodriguez",
            email: "emily@growthlabs.com",
            company: "GrowthLabs",
            title: "Founder",
            status: "lead",
            value: 25000,
            last_activity: "3 days ago",
        },
        Contact {
            id: "4",
            name: "David Park",
            email: "david@scaleup.xyz",
            company: "ScaleUp",
            title: "Head of Sales",
            status: "negotiation",
            value: 120000,
            last_activity: "5 hours ago",
        },
        Contact {
            id: "5",
            name: "Lisa Wang",
            email: "lisa@dataflow.ai",
            company: "DataFlow",
            title: "CEO",
            status: "qualified",
            value: 90000,
            last_activity: "1 week ago",
        },
    ]);

    let (deals, set_deals) = create_signal(vec![
        Deal {
            id: "1",
            name: "Acme Corp - Enterprise",
            contact: "Sarah Chen",
            stage: "negotiation",
            value: 50000,
            probability: 75,
            close_date: "2026-12-20",
        },
        Deal {
            id: "2",
            name: "TechStart - Pro Plan",
            contact: "Marcus Johnson",
            stage: "proposal",
            value: 75000,
            probability: 50,
            close_date: "2026-12-25",
        },
        Deal {
            id: "3",
            name: "GrowthLabs - Starter",
            contact: "Emily Rodriguez",
            stage: "qualified",
            value: 25000,
            probability: 25,
            close_date: "2026-12-30",
        },
        Deal {
            id: "4",
            name: "ScaleUp - Enterprise",
            contact: "David Park",
            stage: "negotiation",
            value: 120000,
            probability: 80,
            close_date: "2026-12-15",
        },
        Deal {
            id: "5",
            name: "DataFlow - Team",
            contact: "Lisa Wang",
            stage: "qualified",
            value: 90000,
            probability: 60,
            close_date: "2026-01-05",
        },
    ]);

    let (activities, set_activities) = create_signal(vec![
        Activity {
            id: "1",
            type_: "email",
            subject: "Sent proposal",
            contact: "Marcus Johnson",
            time: "2 hours ago",
        },
        Activity {
            id: "2",
            type_: "call",
            subject: "Discovery call",
            contact: "Emily Rodriguez",
            time: "4 hours ago",
        },
        Activity {
            id: "3",
            type_: "meeting",
            subject: "Demo scheduled",
            contact: "David Park",
            time: "1 day ago",
        },
        Activity {
            id: "4",
            type_: "email",
            subject: "Follow up",
            contact: "Sarah Chen",
            time: "2 days ago",
        },
        Activity {
            id: "5",
            type_: "note",
            subject: "Added to nurture",
            contact: "Lisa Wang",
            time: "3 days ago",
        },
    ]);

    view! {
        <div class="page crm">
            <div class="page-header">
                <div>
                    <h1>"CRM"</h1>
                    <p class="page-subtitle">"Manage contacts, deals, and pipeline"</p>
                </div>
                <div class="page-actions">
                    <A href="/crm/contacts/new" class="btn btn-primary">
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 5v14M5 12h14"/>
                        </svg>
                        "Add Contact"
                    </A>
                    <A href="/crm/deals/new" class="btn btn-secondary">
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 5v14M5 12h14"/>
                        </svg>
                        "New Deal"
                    </A>
                </div>
            </div>

            <div class="tabs" role="tablist">
                <button role="tab" class=move || format!("{}", if active_tab.get() == "contacts" { "active" } else { "" }) on:click=move |_| set_active_tab.set("contacts".to_string())>"Contacts"</button>
                <button role="tab" class=move || format!("{}", if active_tab.get() == "deals" { "active" } else { "" }) on:click=move |_| set_active_tab.set("deals".to_string())>"Deals"</button>
                <button role="tab" class=move || format!("{}", if active_tab.get() == "activities" { "active" } else { "" }) on:click=move |_| set_active_tab.set("activities".to_string())>"Activities"</button>
                <button role="tab" class=move || format!("{}", if active_tab.get() == "pipeline" { "active" } else { "" }) on:click=move |_| set_active_tab.set("pipeline".to_string())>"Pipeline"</button>
            </div>

            <Show when=move || active_tab.get() == "contacts" fallback=|| ()>
                <DataTable
                    columns=vec![
                        Column { key: "name", header: "Name", width: Some("200px") },
                        Column { key: "email", header: "Email", width: Some("200px") },
                        Column { key: "company", header: "Company", width: Some("150px") },
                        Column { key: "title", header: "Title", width: Some("150px") },
                        Column { key: "status", header: "Status", width: Some("120px") },
                        Column { key: "value", header: "Deal Value", width: Some("120px") },
                        Column { key: "last_activity", header: "Last Activity", width: Some("120px") },
                    ]
                    rows=contacts.get().into_iter().map(|c| {
                        vec![
                            Cell::Text(c.name),
                            Cell::Text(c.email),
                            Cell::Text(c.company),
                            Cell::Text(c.title),
                            Cell::Badge(c.status, match c.status {
                                "qualified" => "success",
                                "proposal" => "warning",
                                "negotiation" => "info",
                                _ => "default",
                            }),
                            Cell::Text(format!("${}", c.value)),
                            Cell::Text(c.last_activity),
                        ]
                    }).collect()
                    on_row_click=|_| {}
                />
            </Show>

            <Show when=move || active_tab.get() == "deals" fallback=|| ()>
                <DataTable
                    columns=vec![
                        Column { key: "name", header: "Deal Name", width: Some("250px") },
                        Column { key: "contact", header: "Contact", width: Some("150px") },
                        Column { key: "stage", header: "Stage", width: Some("150px") },
                        Column { key: "value", header: "Value", width: Some("120px") },
                        Column { key: "probability", header: "Probability", width: Some("120px") },
                        Column { key: "close_date", header: "Close Date", width: Some("120px") },
                    ]
                    rows=deals.get().into_iter().map(|d| {
                        vec![
                            Cell::Text(d.name),
                            Cell::Text(d.contact),
                            Cell::Badge(d.stage, match d.stage {
                                "qualified" => "success",
                                "proposal" => "warning",
                                "negotiation" => "info",
                                _ => "default",
                            }),
                            Cell::Text(format!("${}", d.value)),
                            Cell::Text(format!("{}%", d.probability)),
                            Cell::Text(d.close_date),
                        ]
                    }).collect()
                    on_row_click=|_| {}
                />
            </Show>

            <Show when=move || active_tab.get() == "activities" fallback=|| ()>
                <DataTable
                    columns=vec![
                        Column { key: "type", header: "Type", width: Some("100px") },
                        Column { key: "subject", header: "Subject", width: Some("250px") },
                        Column { key: "contact", header: "Contact", width: Some("150px") },
                        Column { key: "time", header: "Time", width: Some("120px") },
                    ]
                    rows=activities.get().into_iter().map(|a| {
                        vec![
                            Cell::Badge(a.type_, match a.type_.as_str() {
                                "email" => "info",
                                "call" => "success",
                                "meeting" => "warning",
                                _ => "default",
                            }),
                            Cell::Text(a.subject),
                            Cell::Text(a.contact),
                            Cell::Text(a.time),
                        ]
                    }).collect()
                    on_row_click=|_| {}
                />
            </Show>

            <Show when=move || active_tab.get() == "pipeline" fallback=|| ()>
                <div class="pipeline-view">
                    <PipelineColumn stage="prospecting" title="Prospecting" count=12 color="#6b7280">
                        <PipelineCard name="New inbound lead" company="Unknown" value=0/>
                    </PipelineColumn>
                    <PipelineColumn stage="qualified" title="Qualified" count=8 color="#3b82f6">
                        <PipelineCard name="GrowthLabs - Starter" company="GrowthLabs" value=25000/>
                        <PipelineCard name="DataFlow - Team" company="DataFlow" value=90000/>
                    </PipelineColumn>
                    <PipelineColumn stage="proposal" title="Proposal" count=5 color="#f59e0b">
                        <PipelineCard name="TechStart - Pro Plan" company="TechStart" value=75000/>
                    </PipelineColumn>
                    <PipelineColumn stage="negotiation" title="Negotiation" count=3 color="#8b5cf6">
                        <PipelineCard name="Acme Corp - Enterprise" company="Acme Corp" value=50000/>
                        <PipelineCard name="ScaleUp - Enterprise" company="ScaleUp" value=120000/>
                    </PipelineColumn>
                    <PipelineColumn stage="closed-won" title="Closed Won" count=12 color="#10b981">
                        <PipelineCard name="Various" company="Multiple" value=340000/>
                    </PipelineColumn>
                </div>
            </Show>
        </div>
    }
}

#[derive(Clone)]
struct Contact {
    id: &'static str,
    name: &'static str,
    email: &'static str,
    company: &'static str,
    title: &'static str,
    status: &'static str,
    value: i32,
    last_activity: &'static str,
}

#[derive(Clone)]
struct Deal {
    id: &'static str,
    name: &'static str,
    contact: &'static str,
    stage: &'static str,
    value: i32,
    probability: i32,
    close_date: &'static str,
}

#[derive(Clone)]
struct Activity {
    id: &'static str,
    type_: &'static str,
    subject: &'static str,
    contact: &'static str,
    time: &'static str,
}

#[component]
fn PipelineColumn(
    stage: &'static str,
    title: &'static str,
    count: i32,
    color: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="pipeline-column" style=format!("--column-color: {}", color)>
            <div class="pipeline-header">
                <div class="pipeline-title">
                    <span class="pipeline-dot" style=format!("background: {}", color)></span>
                    <span>{title}</span>
                </div>
                <span class="pipeline-count">{count}</span>
            </div>
            <div class="pipeline-cards">
                {children()}
            </div>
            <button class="pipeline-add">
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M12 5v14M5 12h14"/>
                </svg>
                "Add Deal"
            </button>
        </div>
    }
}

#[component]
fn PipelineCard(name: &'static str, company: &'static str, value: i32) -> impl IntoView {
    view! {
        <div class="pipeline-card">
            <div class="card-name">{name}</div>
            <div class="card-company">{company}</div>
            <div class="card-value">{if value > 0 { format!("${}", value) } else { "—" }}</div>
        </div>
    }
}
