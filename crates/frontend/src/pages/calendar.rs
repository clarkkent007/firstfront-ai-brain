use crate::components::{button::*, card::*, input::*, modal::*};
use leptos::*;
use leptos_router::*;

#[component]
pub fn Calendar() -> impl IntoView {
    let (current_date, set_current_date) = create_signal(chrono::Local::now().date_naive());
    let (view_mode, set_view_mode) = create_signal("week".to_string());
    let (events, set_events) = create_signal(vec![
        CalendarEvent {
            id: "1",
            title: "Demo with Acme Corp",
            start: "2026-12-11T10:00:00".to_string(),
            end: "2026-12-11T11:00:00".to_string(),
            color: "#3b82f6",
            calendar: "Work",
        },
        CalendarEvent {
            id: "2",
            title: "Weekly Team Sync",
            start: "2026-12-11T09:00:00".to_string(),
            end: "2026-12-11T09:30:00".to_string(),
            color: "#10b981",
            calendar: "Work",
        },
        CalendarEvent {
            id: "3",
            title: "Lunch with Sarah",
            start: "2026-12-11T12:30:00".to_string(),
            end: "2026-12-11T13:30:00".to_string(),
            color: "#f59e0b",
            calendar: "Personal",
        },
        CalendarEvent {
            id: "4",
            title: "Proposal Review",
            start: "2026-12-11T14:00:00".to_string(),
            end: "2026-12-11T15:00:00".to_string(),
            color: "#8b5cf6",
            calendar: "Work",
        },
        CalendarEvent {
            id: "5",
            title: "Gym",
            start: "2026-12-11T18:00:00".to_string(),
            end: "2026-12-11T19:00:00".to_string(),
            color: "#ec4899",
            calendar: "Personal",
        },
    ]);

    let (show_event_modal, set_show_event_modal) = create_signal(false);
    let (editing_event, set_editing_event) = create_signal(None::<CalendarEvent>);

    view! {
        <div class="page calendar">
            <div class="page-header">
                <div class="calendar-nav">
                    <button class="btn btn-ghost" on:click=move |_| set_current_date.update(|d| *d = d.pred_opt().unwrap())>
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M15 18l-6-6 6-6"/>
                        </svg>
                    </button>
                    <h1>{move || current_date.get().format("%B %Y").to_string()}</h1>
                    <button class="btn btn-ghost" on:click=move |_| set_current_date.update(|d| *d = d.succ_opt().unwrap())>
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M9 18l6-6-6-6"/>
                        </svg>
                    </button>
                </div>
                <div class="page-actions">
                    <div class="view-toggle" role="radiogroup">
                        <button role="radio" class=move || format!("{}", if view_mode.get() == "day" { "active" } else { "" }) on:click=move |_| set_view_mode.set("day".to_string())>"Day"</button>
                        <button role="radio" class=move || format!("{}", if view_mode.get() == "week" { "active" } else { "" }) on:click=move |_| set_view_mode.set("week".to_string())>"Week"</button>
                        <button role="radio" class=move || format!("{}", if view_mode.get() == "month" { "active" } else { "" }) on:click=move |_| set_view_mode.set("month".to_string())>"Month"</button>
                    </div>
                    <button class="btn btn-primary" on:click=move |_| {
                        set_editing_event.set(None);
                        set_show_event_modal.set(true);
                    }>
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 5v14M5 12h14"/>
                        </svg>
                        "New Event"
                    </button>
                </div>
            </div>

            <div class="calendar-view">
                <Show when=move || view_mode.get() == "week" fallback=|| view! { <div class="coming-soon">"Month view coming soon"</div> }>
                    <WeekView date=current_date events=events on_event_click=move |e| {
                        set_editing_event.set(Some(e));
                        set_show_event_modal.set(true);
                    }/>
                </Show>
            </div>
        </div>
    }
}

#[derive(Clone)]
struct CalendarEvent {
    id: &'static str,
    title: &'static str,
    start: String,
    end: String,
    color: &'static str,
    calendar: &'static str,
}

#[component]
fn WeekView(
    date: ReadSignal<chrono::NaiveDate>,
    events: ReadSignal<Vec<CalendarEvent>>,
    on_event_click: Callback<CalendarEvent>,
) -> impl IntoView {
    let week_start = move || {
        let d = date.get();
        let weekday = d.weekday().num_days_from_monday() as i64;
        d - chrono::Duration::days(weekday)
    };

    let days: Vec<chrono::NaiveDate> = (0..7)
        .map(|i| week_start() + chrono::Duration::days(i))
        .collect();

    view! {
        <div class="week-view">
            <div class="week-header">
                {days.iter().map(|d| {
                    let is_today = *d == chrono::Local::now().date_naive();
                    view! {
                        <div class=format!("day-header {}", if is_today { "today" } else { "" })>
                            <span class="day-name">{d.format("%a").to_string()}</span>
                            <span class="day-number">{d.day()}</span>
                        </div>
                    }
                }).collect::<Vec<_>>()}
            </div>

            <div class="week-grid">
                <div class="time-column">
                    { (0..24).map(|h| view! {
                        <div class="time-slot" style="height: 60px;">
                            <span class="time-label">{format!("{:02}:00", h)}</span>
                        </div>
                    }).collect::<Vec<_>>() }
                </div>

                {days.iter().enumerate().map(|(day_idx, d)| {
                    let day_events = move || events.get().into_iter()
                        .filter(|e| {
                            let start = chrono::DateTime::parse_from_rfc3339(&e.start).ok().map(|dt| dt.date_naive());
                            start == Some(*d)
                        })
                        .collect::<Vec<_>>();

                    view! {
                        <div class="day-column" style=format!("--day-index: {}", day_idx)>
                            {move || day_events().into_iter().map(|event| {
                                let start_time = chrono::DateTime::parse_from_rfc3339(&event.start).ok().map(|dt| dt.time()).unwrap_or_default();
                                let end_time = chrono::DateTime::parse_from_rfc3339(&event.end).ok().map(|dt| dt.time()).unwrap_or_default();
                                let top = start_time.hour() as f64 * 60.0 + start_time.minute() as f64;
                                let height = (end_time.hour() as i64 - start_time.hour() as i64) * 60 + (end_time.minute() as i64 - start_time.minute() as i64);

                                view! {
                                    <div
                                        class="event-block"
                                        style=format!("top: {}px; height: {}px; background: {};", top, height.max(30) as f64, event.color)
                                        on:click=move |_| on_event_click.run(event.clone())
                                    >
                                        <span class="event-time">{start_time.format("%H:%M").to_string()}</span>
                                        <span class="event-title">{event.title}</span>
                                    </div>
                                }
                            }).collect::<Vec<_>>()}
                        </div>
                    }
                }).collect::<Vec<_>>()}
            </div>
        </div>
    }
}

#[component]
fn EventModal(
    show: ReadSignal<bool>,
    on_close: Callback<()>,
    event: Option<CalendarEvent>,
    on_save: Callback<CalendarEvent>,
) -> impl IntoView {
    let (title, set_title) =
        create_signal(event.as_ref().map(|e| e.title).unwrap_or("").to_string());
    let (start, set_start) = create_signal(
        event
            .as_ref()
            .map(|e| e.start.split('T').nth(1).unwrap_or("09:00"))
            .unwrap_or("09:00")
            .to_string(),
    );
    let (end, set_end) = create_signal(
        event
            .as_ref()
            .map(|e| e.end.split('T').nth(1).unwrap_or("10:00"))
            .unwrap_or("10:00")
            .to_string(),
    );
    let (color, set_color) = create_signal(
        event
            .as_ref()
            .map(|e| e.color)
            .unwrap_or("#3b82f6")
            .to_string(),
    );
    let (calendar, set_calendar) = create_signal(
        event
            .as_ref()
            .map(|e| e.calendar)
            .unwrap_or("Work")
            .to_string(),
    );
    let (description, set_description) = create_signal(String::new());

    view! {
        <Show when=show>
            <div class="modal-overlay" on:click=move |_| on_close.run(())>
                <div class="modal modal-lg" on:click=move |ev| ev.stop_propagation()>
                    <div class="modal-header">
                        <h3>{if event.is_some() { "Edit Event" } else { "New Event" }}</h3>
                        <button class="modal-close" on:click=move |_| on_close.run(())>
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <path d="M18 6L6 18M6 6l12 12"/>
                            </svg>
                        </button>
                    </div>
                    <div class="modal-body">
                        <div class="form-group">
                            <label>"Title"</label>
                            <input type="text" value=title on:input=move |ev| set_title.set(event_target_value(&ev)) placeholder="Event title"/>
                        </div>
                        <div class="form-row">
                            <div class="form-group">
                                <label>"Start"</label>
                                <input type="time" value=start on:input=move |ev| set_start.set(event_target_value(&ev))/>
                            </div>
                            <div class="form-group">
                                <label>"End"</label>
                                <input type="time" value=end on:input=move |ev| set_end.set(event_target_value(&ev))/>
                            </div>
                        </div>
                        <div class="form-row">
                            <div class="form-group">
                                <label>"Calendar"</label>
                                <select value=calendar on:change=move |ev| set_calendar.set(event_target_value(&ev))>
                                    <option value="Work">"Work"</option>
                                    <option value="Personal">"Personal"</option>
                                </select>
                            </div>
                            <div class="form-group">
                                <label>"Color"</label>
                                <input type="color" value=color on:input=move |ev| set_color.set(event_target_value(&ev))/>
                            </div>
                        </div>
                        <div class="form-group">
                            <label>"Description"</label>
                            <textarea value=description on:input=move |ev| set_description.set(event_target_value(&ev)) rows="4" placeholder="Event details..."/>
                        </div>
                    </div>
                    <div class="modal-footer">
                        <button class="btn btn-secondary" on:click=move |_| on_close.run(())>"Cancel"</button>
                        <button class="btn btn-primary" on:click=move |_| {
                            let new_event = CalendarEvent {
                                id: "new",
                                title: &*leptos::use_context::<leptos::Signal<String>>().unwrap_or_default().get(),
                                start: format!("2026-12-11T{}:00", start.get()),
                                end: format!("2026-12-11T{}:00", end.get()),
                                color: &*color.get(),
                                calendar: &*calendar.get(),
                            };
                            on_save.run(new_event);
                            on_close.run(());
                        }>"Save"</button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
