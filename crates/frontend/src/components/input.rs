use leptos::*;

#[component]
pub fn Input(
    #[prop(optional)] input_type: Option<String>,
    #[prop(optional)] placeholder: Option<String>,
    #[prop(optional)] value: String,
    #[prop(optional)] on_input: Option<Callback<String>>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] disabled: Option<bool>,
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] id: Option<String>,
    #[prop(optional)] name: Option<String>,
) -> impl IntoView {
    let input_type = input_type.unwrap_or_else(|| "text".to_string());
    let disabled = disabled.unwrap_or(false);
    let class = format!("input {}", class.unwrap_or_default());
    
    view! {
        <input
            type=input_type
            class=class
            placeholder=placeholder.unwrap_or_default()
            value=value
            disabled=disabled
            id=id.unwrap_or_default()
            name=name.unwrap_or_default()
            on:input=move |ev| {
                if let Some(cb) = on_input { cb.run(event_target_value(&ev)); }
            }
            on:change=move |ev| {
                if let Some(cb) = on_change { cb.run(event_target_value(&ev)); }
            }
        />
    }
}

#[component]
pub fn Textarea(
    #[prop(optional)] placeholder: Option<String>,
    #[prop(optional)] value: String,
    #[prop(optional)] on_input: Option<Callback<String>>,
    #[prop(optional)] rows: Option<u32>,
    #[prop(optional)] disabled: Option<bool>,
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] id: Option<String>,
    #[prop(optional)] name: Option<String>,
) -> impl IntoView {
    let disabled = disabled.unwrap_or(false);
    let rows = rows.unwrap_or(4);
    let class = format!("textarea {}", class.unwrap_or_default());
    
    view! {
        <textarea
            class=class
            placeholder=placeholder.unwrap_or_default()
            value=value
            disabled=disabled
            rows=rows
            id=id.unwrap_or_default()
            name=name.unwrap_or_default()
            on:input=move |ev| {
                if let Some(cb) = on_input { cb.run(event_target_value(&ev)); }
            }
        />
    }
}

#[component]
pub fn Select(
    #[prop(optional)] value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] disabled: Option<bool>,
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let disabled = disabled.unwrap_or(false);
    let class = format!("select {}", class.unwrap_or_default());
    
    view! {
        <select
            class=class
            value=value
            disabled=disabled
            on:change=move |ev| {
                if let Some(cb) = on_change { cb.run(event_target_value(&ev)); }
            }
        >
            {children()}
        </select>
    }
}

#[component]
pub fn Option(
    #[prop(optional)] value: String,
    #[prop(optional)] disabled: Option<bool>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let disabled = disabled.unwrap_or(false);
    
    view! {
        <option value=value disabled=disabled>
            {children()}
        </option>
    }
}

#[component]
pub fn Label(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] for_id: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let class = format!("label {}", class.unwrap_or_default());
    
    view! {
        <label class=class for=for_id.unwrap_or_default()>
            {children()}
        </label>
    }
}

#[component]
pub fn FormGroup(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let class = format!("form-group {}", class.unwrap_or_default());
    
    view! {
        <div class=class>
            {children()}
        </div>
    }
}

#[component]
pub fn FormRow(
    #[prop(optional)] class: Option<String>,
    #[prop(optional)] children: Children,
) -> impl IntoView {
    let class = format!("form-row {}", class.unwrap_or_default());
    
    view! {
        <div class=class>
            {children()}
        </div>
    }
}