use crate::components::icon;
use leptos::prelude::*;

const BRANCHES: [(&str, &str, i32); 3] = [
    ("Materi", "Ekosistem laut", 28),
    ("Tugas", "Laporan praktikum", 100),
    ("Nilai", "92 / 100", 172),
];

// Each activity turns its own page, keeping the spine fixed.
fn book(selected: RwSignal<usize>) -> impl IntoView {
    let leaves = [
        "M60 90Q38 74 10 75V25Q40 25 60 42Z",
        "M60 86Q42 67 17 66V16Q44 19 60 42Z",
        "M60 83Q46 61 26 58V9Q47 16 60 42Z",
    ];
    view! {
        <svg class="relay-book" viewBox="0 0 120 110" aria-hidden="true" fill="none"
            stroke="currentColor" stroke-width="1.9" stroke-linejoin="round" stroke-linecap="round">
            <path d="M4 37V82Q36 80 60 96Q84 80 116 82V37" stroke-width="2.6"/>
            <path d="M60 90Q38 74 10 75V25Q40 25 60 42Q80 25 110 25V75Q82 74 60 90ZM60 42V90"/>
            {[-1,1].into_iter().map(|dir|view!{
                <g transform=format!("translate(60 0) scale({dir} 1)")>
                    <path d="M0 86Q18 67 43 66V16Q16 19 0 42"/>
                    <path d="M0 83Q14 61 34 58V9Q13 16 0 42"/>
                    <path d="M0 79Q7 56 23 50V5Q8 16 0 42"/>
                </g>
            }).collect_view()}
            {leaves.into_iter().enumerate().map(|(i,d)|view!{
                <path class="relay-leaf" class:turning=move ||selected.get()==i d=d/>
            }).collect_view()}
        </svg>
    }
}

// A wave at sea, a pencil stroke and a medal echo the examples on the right.
fn subject_mark(index: usize) -> impl IntoView {
    let (outline, detail) = match index {
        0 => (
            "M6 7H28L38 17V40H6ZM28 7V17H38",
            "M11 25Q14 21 19 25T28 25Q30 23 33 24M11 31Q14 27 19 31T28 31Q30 29 33 30",
        ),
        1 => (
            "M8 33L11 24L30 5Q32 3 34 5L38 9Q40 11 38 13L19 32L10 35Q7 36 8 33ZM26 9L34 17M11 24L19 32",
            "M5 41C14 36 17 43 25 39S31 42 40 38",
        ),
        _ => (
            "M36 17A14 14 0 1 1 8 17A14 14 0 1 1 36 17ZM12 27L6 40L14 38L18 44L23 31M32 27L38 40L30 38L26 44L21 31",
            "M16 17L20 21L28 13",
        ),
    };
    view! {
        <svg viewBox="0 0 44 48" aria-hidden="true" fill="none"
            stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round">
            <path d=outline/>
            <path class="relay-detail" d=detail pathLength="100"/>
        </svg>
    }
}

#[component]
pub(super) fn ClassRelay() -> impl IntoView {
    let selected = RwSignal::new(0usize);
    let paused = RwSignal::new(false);
    let toggle_label = move || {
        if paused.get() {
            "Lanjutkan urutan aktivitas"
        } else {
            "Jeda urutan aktivitas"
        }
    };
    view! {
        <div class="hero-art">
            <sea-class-relay class="class-relay" role="group" aria-label="Contoh aktivitas Biologi XI-A"
                class:paused=move ||paused.get() data-channel=move ||selected.get().to_string()>
                <div class="relay-source">
                    {book(selected)}
                    <strong>"Biologi XI-A"</strong>
                    <button type="button" class="relay-toggle" aria-label=toggle_label title=toggle_label
                        on:click=move |_|paused.update(|value| *value=!*value)>
                        {move ||icon(if paused.get() {"play"} else {"pause"}, 16)}
                        // The visible progress stroke is also the clock. Changing branches
                        // starts a fresh stroke, with no independent interval to drift.
                        {(0..BRANCHES.len()).map(|i|view!{
                            <span aria-hidden="true" class:counting=move ||selected.get()==i>
                                <i on:animationiteration=move |_|{
                                    if selected.get_untracked()==i && !paused.get_untracked() {
                                        selected.set((i+1)%BRANCHES.len());
                                    }
                                }></i>
                            </span>
                        }).collect_view()}
                    </button>
                </div>
                <svg class="relay-lines" aria-hidden="true" viewBox="0 0 110 200"
                    fill="none" preserveAspectRatio="none">
                    {BRANCHES.iter().enumerate().map(|(i,&(_,_,end))|{
                        let curve = |offset| format!("M0 100 C52 {} 58 {} 110 {end}",100+offset,end+offset);
                        view! {
                            <g class:connected=move ||selected.get()==i>
                                <path class="relay-wire" d=curve(0)/>
                                {[-18,-12,-6,6,12,18].into_iter().map(|offset|view!{
                                    <path class="relay-strand" d=curve(offset) pathLength="100"/>
                                }).collect_view()}
                                <path class="relay-pulse" d=curve(0) pathLength="100"/>
                                <path class="relay-point" d=curve(0) pathLength="100"/>
                            </g>
                        }
                    }).collect_view()}
                </svg>
                {BRANCHES.into_iter().enumerate().map(|(i,(name,example,_))|view!{
                    <button type="button" class="relay-choice" aria-pressed=move ||(selected.get()==i).to_string()
                        on:click=move |_|selected.set(i)>
                        <span class="relay-icon">{subject_mark(i)}</span>
                        <span class="relay-copy"><strong>{name}</strong><small>{example}</small></span>
                    </button>
                }).collect_view()}
            </sea-class-relay>
        </div>
    }
}
