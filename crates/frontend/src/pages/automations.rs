use crate::components::{badge::*, button::*, card::*, input::*, modal::*, select::*};
use leptos::*;
use leptos_router::*;

#[component]
pub fn Automations() -> impl IntoView {
    let (workflows, set_workflows) = create_signal(vec![
        Workflow {
            id: "1",
            name: "Welcome Sequence",
            description: "Email series for new leads",
            status: "active",
            runs: 1247,
            last_run: "5 min ago",
            trigger: "New contact created",
        },
        Workflow {
            id: "2",
            name: "Deal Stage Notifications",
            description: "Slack alerts on deal changes",
            status: "active",
            runs: 342,
            last_run: "1 hour ago",
            trigger: "Deal stage updated",
        },
        Workflow {
            id: "3",
            name: "Weekly Brain Review",
            description: "Reminder to process inbox",
            status: "active",
            runs: 52,
            last_run: "3 days ago",
            trigger: "Schedule (Fridays 10am)",
        },
        Workflow {
            id: "4",
            name: "Invoice Follow-up",
            description: "Auto-remind unpaid invoices",
            status: "paused",
            runs: 89,
            last_run: "2 weeks ago",
            trigger: "Invoice overdue 7 days",
        },
        Workflow {
            id: "5",
            name: "Lead Enrichment",
            description: "Auto-enrich new leads from Clearbit",
            status: "active",
            runs: 567,
            last_run: "10 min ago",
            trigger: "New contact created",
        },
    ]);

    let (show_builder, set_show_builder) = create_signal(false);

    view! {
        <div class="page automations">
            <div class="page-header">
                <div>
                    <h1>"Automations"</h1>
                    <p class="page-subtitle">"Build workflows that run on triggers - powered by Windmill"</p>
                </div>
                <div class="page-actions">
                    <button class="btn btn-primary" on:click=move |_| set_show_builder.set(true)>
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 5v14M5 12h14"/>
                        </svg>
                        "Create Workflow"
                    </button>
                </div>
            </div>

            <div class="workflows-grid">
                {workflows.get().into_iter().map(|w| {
                    view! { <WorkflowCard workflow=w/> }
                }).collect::<Vec<_>>()}
            </div>
        </div>
    }
}

#[derive(Clone)]
struct Workflow {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    status: &'static str,
    runs: i32,
    last_run: &'static str,
    trigger: &'static str,
}

#[component]
fn WorkflowCard(workflow: Workflow) -> impl IntoView {
    let status_color = match workflow.status {
        "active" => "success",
        "paused" => "warning",
        "draft" => "default",
        _ => "default",
    };

    view! {
        <div class="workflow-card">
            <div class="workflow-header">
                <div>
                    <h3>{workflow.name}</h3>
                    <p class="workflow-desc">{workflow.description}</p>
                </div>
                <Badge variant=status_color>{workflow.status}</Badge>
            </div>

            <div class="workflow-meta">
                <div class="meta-item">
                    <span class="meta-label">"Runs"</span>
                    <span class="meta-value">{workflow.runs}</span>
                </div>
                <div class="meta-item">
                    <span class="meta-label">"Last Run"</span>
                    <span class="meta-value">{workflow.last_run}</span>
                </div>
                <div class="meta-item">
                    <span class="meta-label">"Trigger"</span>
                    <span class="meta-value">{workflow.trigger}</span>
                </div>
            </div>

            <div class="workflow-actions">
                <button class="btn btn-ghost btn-sm">"View Runs"</button>
                <button class="btn btn-ghost btn-sm">"Edit"</button>
                <button class="btn btn-ghost btn-sm" class:danger=workflow.status == "active">"Pause"</button>
            </div>
        </div>
    }
}
