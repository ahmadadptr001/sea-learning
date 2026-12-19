use leptos::prelude::*;

#[component]
pub fn Card(#[prop(into)] title: String, #[prop(into)] description: String) -> impl IntoView {
    view! {
        <div class="card">
            <h3 class="card-title">{title}</h3>
            <h4 class="card-description">{description}</h4>
        </div>
    }
}
