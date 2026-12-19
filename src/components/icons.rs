use leptos::prelude::*;

/// 24-unit stroke icons used by both the public website and the classroom.
pub fn icon(name: &str, size: u16) -> impl IntoView + use<> {
    let path=match name {
        "share"=>"M10 11l5-4m-5 6 5 4M10 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0M20 5a3 3 0 1 1-6 0 3 3 0 1 1 6 0M20 19a3 3 0 1 1-6 0 3 3 0 1 1 6 0",
        "menu"=>"M4 6h16M4 12h16M4 18h16",
        "moon"=>"M20.7 13.3A9 9 0 0 1 10.7 3.3a8.9 8.9 0 1 0 10 10z",
        "sun"=>"M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.4 1.4m11.2 11.2L19 19M5 19l1.4-1.4M17.6 6.4 19 5M16.5 12a4.5 4.5 0 1 1-9 0 4.5 4.5 0 1 1 9 0",
        "search"=>"M19 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0M17 16l4.5 5",
        "plus"=>"M5 12h14M12 5v14",
        "minus"=>"M5 12h14",
        "apps"=>"M5 5h.01M12 5h.01M19 5h.01M5 12h.01M12 12h.01M19 12h.01M5 19h.01M12 19h.01M19 19h.01",
        "bell"=>"M4 18h16l-2-3v-4a6 6 0 0 0-12 0v4zM12 5V3M10.5 21h3",
        "home"=>"M3 10 12 2l9 8M5 9v11h14V9",
        "calendar"=>"M5 5h14v15H5zM5 10h14M9 3v4M15 3v4",
        "clock"=>"M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 7v5l3 2",
        "book"=>"M12 6C9 4 6 4 2 4v14c4 0 7 0 10 2 3-2 6-2 10-2V4c-4 0-7 0-10 2v14M6 9l3 1m6 0 3-1",
        "play"=>"M6 4v16l13-8z",
        "pause"=>"M8 5v14m8-14v14",
        "medal"=>"M19 9A7 7 0 1 1 5 9a7 7 0 1 1 14 0M7 14l-4 6 4-1 2 3 3-6 3 6 2-3 4 1-4-6",
        "page"=>"M7 2h7l6 6v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h1M14 2v6h6M8 11h8M8 15h8M8 18h4",
        "task"=>"M8 5H5v16h14V5h-3M9 3h6v4H9zM9 14l2 2 4-4",
        "archive"=>"M3 4h18v4H3zM5 8v12h14V8M10 12h4",
        "settings"=>"M4 7h10m5 0h1M4 17h1m5 0h10M14 5v4M8 15v4",
        "check"=>"M5 12l5 5L20 6",
        "user"=>"M16 7a4 4 0 1 1-8 0 4 4 0 1 1 8 0M5 21v-1a5 5 0 0 1 5-5h4a5 5 0 0 1 5 5v1",
        "folder"=>"M3 6a2 2 0 0 1 2-2h5l3 3h6a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
        "sheet"=>"M3 4h18v16H3zM3 10h18M3 15h18M9 4v16m6-16v16",
        "file"=>"M6 2h8l5 5v15H6zM14 2v6h5",
        "slides"=>"M3 4h18v13H3zM12 17v4M8 21h8",
        "video"=>"M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M10 8l6 4-6 4z",
        "link"=>"m9 15 6-6M7 11l-2 2a4.5 4.5 0 0 0 6.4 6.4l3.6-3.6M17 13l2-2a4.5 4.5 0 0 0-6.4-6.4L9 8.2",
        "close"=>"m6 6 12 12M6 18 18 6",
        "down"=>"m6 9 6 6 6-6",
        "up"=>"m6 15 6-6 6 6",
        "right"=>"m9 6 6 6-6 6",
        "left"=>"m15 6-6 6 6 6",
        "more"=>"M12 5h.01M12 12h.01M12 19h.01",
        "grip"=>"M8 6h.01M15 6h.01M8 12h.01M15 12h.01M8 18h.01M15 18h.01",
        "upload"=>"M12 16V3m-6 6 6-6 6 6M3 16v4a1 1 0 0 0 1 1h16a1 1 0 0 0 1-1v-4",
        "download"=>"M12 3v13m-6-6 6 6 6-6M3 20h18",
        "eye"=>"M1.5 12Q12 -4 22.5 12 12 28 1.5 12M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0",
        "copy"=>"M9 8h11v13H9zM15 5V3H4v12h2",
        "zoom"=>"M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0M15 15l6 6M7 10h6M10 7v6",
        "bold"=>"M7 4h6a4 4 0 0 1 0 8H7zM7 12h7a4 4 0 0 1 0 8H7z",
        "italic"=>"M10 4h9M6 20h9M15 4 9 20",
        "list"=>"M3 6h1m4 0h13M3 12h1m4 0h13M3 18h1m4 0h13",
        "edit"=>"m4 16 12-12a2 2 0 0 1 3 0l1 1a2 2 0 0 1 0 3L8 20l-5 1zM14 6l4 4",
        "trash"=>"M3 6h18M6 6l1 15h10l1-15M9 6V3h6v3M10 10v7M14 10v7",
        "send"=>"m3 3 19 9-19 9 3-9zM6 12h15",
        "logout"=>"M10 4H4v16h6M10 12h11m-5-5 5 5-5 5",
        "comment"=>"M3 4h18v13H9l-6 4zM8 10h8M12 7v6",
        "pin"=>"m15 3 6 6-2 1-4 4v4l-9-9h4l4-4zM10 14l-7 7",
        "expand"=>"M4 10V4h6M20 10V4h-6M4 14v6h6M20 14v6h-6",
        "mail"=>"M3 5h18v14H3zM3 6l9 7 9-7",
        "alert"=>"M12 3 2 21h20zM12 9v5M12 17h.01",
        "lock"=>"M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 14v3",
        "refresh"=>"M20 11a8 8 0 1 0-2 6M20 4v7h-7",
        _=>"M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M9 9a3 3 0 1 1 4 3c-1 .4-1 1-1 2M12 17h.01",
    };
    let stroke = if matches!(name, "more" | "grip" | "apps") {
        "3"
    } else {
        "1.8"
    };
    view! {<svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width=stroke stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"><path d=path/></svg>}
}

pub fn file_icon(ext: &str, size: u16) -> impl IntoView + use<> {
    let (name, tone) = match ext {
        "pdf" => ("file", "red"),
        "mp4" | "webm" | "mp3" => ("video", "green"),
        "ppt" | "pptx" => ("slides", "amber"),
        "xlsx" | "xls" | "csv" => ("sheet", "green"),
        "link" => ("link", "teal"),
        _ => ("file", "blue"),
    };
    view! {<span class=format!("file-icon {tone}")>{icon(name,size)}</span>}
}

pub fn brand(dashboard: bool) -> impl IntoView {
    view! {
        <a class="brand" href=if dashboard {"/dashboard"}else{"/"}>
            <img width="52" height="47" alt="Sea Learning" src="/icon.png?v=2"/>
        </a>
    }
}
