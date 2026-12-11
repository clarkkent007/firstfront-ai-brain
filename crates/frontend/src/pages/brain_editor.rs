use crate::components::{button::*, card::*, input::*, modal::*, toast::*};
use leptos::*;
use leptos_router::*;

#[component]
pub fn BrainEditor() -> impl IntoView {
    let (active_layer, set_active_layer) = create_signal("core".to_string());
    let (files, set_files) = create_signal(Vec::<BrainFile>::new());
    let (selected_file, set_selected_file) = create_signal(None::<BrainFile>);
    let (content, set_content) = create_signal(String::new());
    let (saving, set_saving) = create_signal(false);
    let (search, set_search) = create_signal(String::new());
    let (show_new_file, set_show_new_file) = create_signal(false);
    let (new_file_name, set_new_file_name) = create_signal(String::new());
    let (new_file_layer, set_new_file_layer) = create_signal("core".to_string());

    let layers = vec![
        ("core", "Core", "Mission, values, strategy, ICP, offers"),
        (
            "operational",
            "Operational",
            "SOPs, tool stack, workflows, KPIs",
        ),
        ("sales", "Sales", "Pipeline, scripts, objections, sequences"),
        (
            "communication",
            "Communication",
            "Voice/tone, channel SOPs, templates",
        ),
        ("skills", "Skills", "Prompt templates, agent configs"),
        ("inbox", "Inbox", "Voice briefs, raw inputs"),
    ];

    let load_files = create_action(move |layer: &String| {
        let layer = layer.clone();
        async move {
            // In real app, call API
            let mock_files = vec![
                BrainFile {
                    path: format!("{}/mission.md", layer),
                    name: "mission.md".to_string(),
                    size: 1024,
                    modified: "2026-12-10".to_string(),
                },
                BrainFile {
                    path: format!("{}/values.md", layer),
                    name: "values.md".to_string(),
                    size: 512,
                    modified: "2026-12-09".to_string(),
                },
                BrainFile {
                    path: format!("{}/ideal-client.md", layer),
                    name: "ideal-client.md".to_string(),
                    size: 2048,
                    modified: "2026-12-08".to_string(),
                },
            ];
            set_files.set(mock_files);
        }
    });

    let save_file = create_action(move |_| {
        async move {
            set_saving.set(true);
            // Call API to save
            gloo::timers::future::TimeoutFuture::new(500).await;
            set_saving.set(false);
            // Show toast
        }
    });

    let create_file = create_action(move |_| {
        async move {
            let path = format!("{}/{}", new_file_layer.get(), new_file_name.get());
            // Call API to create
            load_files.dispatch(new_file_layer.get());
            set_show_new_file.set(false);
            set_new_file_name.set(String::new());
        }
    });

    // Load initial layer
    leptos::on_cleanup(|| {
        load_files.dispatch(active_layer.get());
    });

    view! {
        <div class="page brain-editor">
            <div class="page-header">
                <div>
                    <h1>"Business Brain"</h1>
                    <p class="page-subtitle">"Edit your business context - AI reads this before every task"</p>
                </div>
                <div class="page-actions">
                    <button class="btn btn-secondary" on:click=move |_| set_show_new_file.set(true)>
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 5v14M5 12h14"/>
                        </svg>
                        "New File"
                    </button>
                    <button class="btn btn-primary" on:click=move |_| save_file.dispatch(()) disabled=saving>
                        {move || if saving.get() { "Saving..." } else { "Save Changes" }}
                    </button>
                </div>
            </div>

            <div class="brain-editor-layout">
                <aside class="brain-sidebar">
                    <div class="layer-tabs">
                        {layers.into_iter().map(|(id, label, desc)| {
                            let is_active = move || active_layer.get() == id;
                            view! {
                                <button
                                    class=move || format!("layer-tab {}", if is_active() { "active" } else { "" })
                                    on:click=move |_| {
                                        set_active_layer.set(id.to_string());
                                        load_files.dispatch(id.to_string());
                                    }
                                >
                                    <div class="tab-info">
                                        <span class="tab-label">{label}</span>
                                        <span class="tab-desc">{desc}</span>
                                    </div>
                                </button>
                            }
                        }).collect::<Vec<_>>()}
                    </div>

                    <div class="file-search">
                        <input
                            type="text"
                            placeholder="Search files..."
                            value=search
                            on:input=move |ev| set_search.set(event_target_value(&ev))
                        />
                    </div>

                    <div class="file-tree">
                        <FileTree
                            files=files
                            selected=selected_file
                            on_select=set_selected_file
                            search=search
                        />
                    </div>

                    <div class="sidebar-actions">
                        <button class="btn btn-ghost" on:click=move |_| set_show_new_file.set(true)>
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M12 5v14M5 12h14"/>
                            </svg>
                            "New File"
                        </button>
                    </div>
                </aside>

                <div class="brain-editor-main">
                    <Show when=move || selected_file.get().is_some() fallback=|| view! {
                        <div class="editor-empty">
                            <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                                <polyline points="14 2 14 8 20 8"/>
                                <line x1="16" y1="13" x2="8" y2="13"/>
                                <line x1="16" y1="17" x2="8" y2="17"/>
                                <polyline points="10 9 9 9 8 9"/>
                            </svg>
                            <h3>"No file selected"</h3>
                            <p>"Select a file from the sidebar to edit"</p>
                        </div>
                    }>
                        <div class="editor-header">
                            <input
                                type="text"
                                class="editor-filename"
                                value=move || selected_file.get().as_ref().map(|f| f.name.clone()).unwrap_or_default()
                                readonly
                            />
                            <span class="editor-status">"Markdown"</span>
                        </div>

                        <textarea
                            class="editor-textarea"
                            value=content
                            on:input=move |ev| set_content.set(event_target_value(&ev))
                            placeholder="Start writing markdown..."
                            spellcheck="true"
                        />

                        <div class="editor-footer">
                            <span class="editor-info">
                                {move || format!("{} characters, {} lines", content.get().len(), content.get().lines().count())}
                            </span>
                            <div class="editor-actions">
                                <button class="btn btn-ghost" title="Preview">
                                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                        <path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/>
                                        <circle cx="12" cy="12" r="3"/>
                                    </svg>
                                </button>
                                <button class="btn btn-primary" on:click=move |_| save_file.dispatch(()) disabled=saving>
                                    {move || if saving.get() { "Saving..." } else { "Save" }}
                                </button>
                            </div>
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}

#[derive(Clone, Debug, PartialEq)]
struct BrainFile {
    path: String,
    name: String,
    size: u64,
    modified: String,
}

#[component]
fn FileTree(
    files: ReadSignal<Vec<BrainFile>>,
    selected: ReadSignal<Option<BrainFile>>,
    on_select: WriteSignal<Option<BrainFile>>,
    search: ReadSignal<String>,
) -> impl IntoView {
    let filtered_files = move || {
        let search = search.get().to_lowercase();
        files
            .get()
            .into_iter()
            .filter(|f| search.is_empty() || f.name.to_lowercase().contains(&search))
            .collect::<Vec<_>>()
    };

    view! {
        <ul class="file-tree">
            {move || filtered_files().into_iter().map(|file| {
                let is_selected = move || selected.get().as_ref().map(|s| s.path == file.path).unwrap_or(false);
                view! {
                    <li>
                        <button
                            class=move || format!("file-item {}", if is_selected() { "selected" } else { "" })
                            on:click=move |_| on_select.set(Some(file.clone()))
                        >
                            <svg class="file-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                                <polyline points="14 2 14 8 20 8"/>
                            </svg>
                            <span class="file-name">{file.name}</span>
                            <span class="file-meta">{format!("{} • {}", file.size, file.modified)}</span>
                        </button>
                    </li>
                }
            }).collect::<Vec<_>>()}
        </ul>
    }
}

#[component]
fn NewFileModal(
    show: ReadSignal<bool>,
    on_close: Callback<()>,
    name: ReadSignal<String>,
    set_name: WriteSignal<String>,
    layer: ReadSignal<String>,
    set_layer: WriteSignal<String>,
    on_create: Callback<()>,
) -> impl IntoView {
    view! {
        <Show when=show>
            <div class="modal-overlay" on:click=move |_| on_close.run(())>
                <div class="modal" on:click=move |ev| ev.stop_propagation()>
                    <div class="modal-header">
                        <h3>"Create New File"</h3>
                        <button class="modal-close" on:click=move |_| on_close.run(())>
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M18 6L6 18M6 6l12 12"/>
                            </svg>
                        </button>
                    </div>
                    <div class="modal-body">
                        <div class="form-group">
                            <label>"File Name"</label>
                            <input
                                type="text"
                                value=name
                                on:input=move |ev| set_name.set(event_target_value(&ev))
                                placeholder="e.g., pricing.md"
                            />
                        </div>
                        <div class="form-group">
                            <label>"Layer"</label>
                            <select value=layer on:change=move |ev| set_layer.set(event_target_value(&ev))>
                                <option value="core">"Core"</option>
                                <option value="operational">"Operational"</option>
                                <option value="sales">"Sales"</option>
                                <option value="communication">"Communication"</option>
                                <option value="skills">"Skills"</option>
                                <option value="inbox">"Inbox"</option>
                            </select>
                        </div>
                    </div>
                    <div class="modal-footer">
                        <button class="btn btn-secondary" on:click=move |_| on_close.run(())>"Cancel"</button>
                        <button class="btn btn-primary" on:click=move |_| { on_create.run(()); on_close.run(()) }>"Create"</button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
