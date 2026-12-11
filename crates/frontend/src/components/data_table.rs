use leptos::*;

#[derive(Clone)]
pub struct Column {
    pub key: &'static str,
    pub header: &'static str,
    pub width: Option<&'static str>,
}

#[derive(Clone)]
pub enum Cell {
    Text(String),
    Badge(String, &'static str), // value, variant
    Custom(Box<dyn Fn() -> leptos::View>),
}

impl Clone for Cell {
    fn clone(&self) -> Self {
        match self {
            Cell::Text(s) => Cell::Text(s.clone()),
            Cell::Badge(v, var) => Cell::Badge(v.clone(), var),
            Cell::Custom(_) => Cell::Custom(Box::new(|| leptos::view! { <span>"Custom"</span> })),
        }
    }
}

#[component]
pub fn DataTable(
    columns: Vec<Column>,
    rows: Vec<Vec<Cell>>,
    #[prop(optional)] on_row_click: Option<Callback<usize>>,
    #[prop(optional)] striped: Option<bool>,
    #[prop(optional)] hoverable: Option<bool>,
) -> impl IntoView {
    let striped = striped.unwrap_or(true);
    let hoverable = hoverable.unwrap_or(true);
    
    view! {
        <div class="data-table-container">
            <table class=format!("data-table {} {}", 
                if striped { "striped" } else { "" },
                if hoverable { "hoverable" } else { "" }
            )>
                <thead>
                    <tr>
                        {columns.iter().map(|col| {
                            view! {
                                <th style=col.width.map(|w| format!("width: {}", w)).unwrap_or_default()>
                                    {col.header}
                                </th>
                            }
                        }).collect::<Vec<_>>()}
                    </tr>
                </thead>
                <tbody>
                    {rows.into_iter().enumerate().map(|(row_idx, row)| {
                        view! {
                            <tr on:click=move |_| {
                                if let Some(cb) = on_row_click { cb.run(row_idx); }
                            }>
                                {row.into_iter().map(|cell| {
                                    view! {
                                        <td>
                                            {match cell {
                                                Cell::Text(text) => leptos::view! { <span>{text}</span> }.into_view(),
                                                Cell::Badge(value, variant) => leptos::view! { <crate::components::badge::Badge variant=variant>{value}</crate::components::badge::Badge> }.into_view(),
                                                Cell::Custom(f) => f(),
                                            }}
                                        </td>
                                    }
                                }).collect::<Vec<_>>()}
                            </tr>
                        }
                    }).collect::<Vec<_>>()}
                </tbody>
            </table>
        </div>
    }
}