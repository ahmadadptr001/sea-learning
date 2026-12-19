use leptos::prelude::*;

#[component]
pub fn CardFeatures(
    #[prop(into)] icon: AnyView,
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(into)] bg_color: String,
) -> impl IntoView {
    view! {

        <div class="rounded-lg p-4 border border-gray-200" style:background-color=bg_color>
            // icon
            {icon}
            // title
            <h3 class="text-xl">{title}</h3>
            // desc
            <p class="text-sm text-gray-600 mt-2">{description}</p>
        </div>

    }
}
