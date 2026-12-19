use super::*;
use crate::{api, model::*};
use leptos::{ev, prelude::*, task::spawn_local};

/// Keep the form open until the comment is accepted by the editor.
pub type SaveNote = Callback<(Note, Callback<()>)>;

pub struct Reader {
    pub status: AnyView,
    pub download: bool,
    pub notes: RwSignal<Vec<Note>>,
    pub annotate: Option<SaveNote>,
    pub remove: Option<Callback<Note>>,
    pub readers: bool,
    pub popup: bool,
}

pub fn reader(ui: Ui, file: &Attachment, options: Reader) -> AnyView {
    let zoom = RwSignal::new(false);
    let scale = RwSignal::new(100usize);
    let count = RwSignal::new(0usize);
    let sheets = RwSignal::new(Vec::<String>::new());
    let page = RwSignal::new(0usize);
    let content = RwSignal::new(None::<Result<Document, String>>);
    let selected = RwSignal::new(String::new());
    let offset = RwSignal::new(None::<usize>);
    let ext = file.ext();
    let office = file.office();
    let visual = office || ext == "pdf";
    let slides = matches!(ext.as_str(), "ppt" | "pptx");
    let wide = slides || matches!(ext.as_str(), "xls" | "xlsx");
    let source = file.source_code();
    let archive = ext == "zip";
    let text = source || archive || matches!(ext.as_str(), "txt" | "csv");
    Effect::new(move |_| {
        if !zoom.get() {
            return;
        }
        let key = window_event_listener(ev::keydown, move |ev| {
            if ev.key() == "Escape"
                && !ev.default_prevented()
                && document()
                    .query_selector("dialog[open],.quote-bubble,.compact-sheet:popover-open")
                    .ok()
                    .flatten()
                    .is_none()
            {
                zoom.set(false);
            }
        });
        on_cleanup(move || key.remove());
    });
    if text {
        let key = file.key.clone();
        Effect::new(move |_| {
            let key = key.clone();
            spawn_local(async move {
                let doc = api::document_text(&key).await;
                if let Ok(d) = &doc {
                    page.try_set(d.start);
                    count.try_set(d.pages.len());
                }
                content.try_set(Some(doc));
            });
        });
    }
    let select = move || {
        if selected.is_disposed() {
            return;
        }
        if let Ok(Some(range)) = window().get_selection() {
            let quote = String::from(range.to_string()).trim().to_string();
            if quote.chars().count() > 500 {
                ui.toast("Pilih maksimal 500 karakter.");
                selected.set(String::new());
            } else {
                selected.set(quote);
            }
        }
    };
    let notes = options.notes;
    let key = file.key.clone();
    let comment_key = key.clone();
    let annotate = options.annotate;
    let remove = options.remove;
    let accepted = Callback::new(move |()| {
        use leptos::wasm_bindgen::JsCast;
        if selected.is_disposed() {
            return;
        }
        selected.set(String::new());
        offset.set(None);
        if let Ok(Some(selection)) = window().get_selection() {
            let _ = selection.remove_all_ranges();
        }
        if let Some(d) = dialog("annotate") {
            if let Ok(Some(form)) = d.query_selector("form") {
                form.unchecked_into::<web_sys::HtmlFormElement>().reset();
            }
            d.close();
        }
    });
    let annotator=annotate.map(|save|view!{
        <Modal id="annotate" title="Komentar pada dokumen">
            <form on:submit=move |ev:ev::SubmitEvent|{
                let f=Fields::submit(&ev);
                if ui.busy.get_untracked(){return;}
                let body=f.text("body").trim().to_string();
                if body.is_empty(){ui.error("Tulis komentar terlebih dahulu.");return;}
                let note=Note{file:comment_key.clone(),page:page.get_untracked(),quote:selected.get_untracked(),offset:offset.get_untracked(),
                    comment:Comment{id:0,author:ui.data.with_untracked(|w|w.me.id),at:chrono::Utc::now().timestamp(),body}};
                save.run((note,accepted));
            }>
                <blockquote>{move ||selected.get()}</blockquote>
                <fieldset disabled=move ||ui.busy.get()>
                    <label class="field"><span>"Komentar"</span><textarea name="body" required maxlength="1200"></textarea></label>
                    {actions("Tambahkan",false)}
                </fieldset>
            </form>
        </Modal>
    });
    let src = file.href();

    let allow_download = options.download;
    let navigate = move |value: usize| {
        let next = value.clamp(1, count.get_untracked().max(1)) - 1;
        selected.set(String::new());
        offset.set(None);
        page.set(next);
    };
    let media=match ext.as_str() {
        "mp4"|"webm"=>view!{<video controls=true controlslist=if allow_download {""}else{"nodownload"} preload="metadata" src=src.clone() aria-label=file.name.clone()></video>}.into_any(),
        "mp3"=>view!{<audio controls=true src=src.clone() aria-label=file.name.clone()></audio>}.into_any(),
        "png"|"webp"|"jpeg"|"jpg"=>view!{<img class="media-preview" src=src.clone() alt=file.name.clone()/>}.into_any(),
        "link" if !file.url.is_empty()=>attachment(file),
        _ if visual=>{
            let quotes_key=key.clone();
            let quotes=move ||notes.with(|list|{
                let index=page.get();
                let quotes=list.iter().filter(|n|n.file==quotes_key&&n.page==index).map(|n|(&n.quote,n.offset)).collect::<Vec<_>>();
                serde_json::to_string(&quotes).unwrap_or_default()
            });
            let comments=move ||{
                let current=page.get();
                let w=ui.data.get_untracked();
                let cards=notes.with(|list|list.iter().filter(|n|n.file==key&&n.page==current).map(|n|view!{
                    <article class="page-note"><blockquote>{n.quote.clone()}</blockquote>{note_box(ui,n,&w,remove)}</article>
                }).collect_view());
                view!{<div class="page-notes">{cards}</div>}
            };
            view!{
                <sea-document data-src=format!("/api/pratinjau/{}",file.key)
                    data-page=move ||page.get() data-zoom=move ||scale.get() data-quotes=quotes
                    data-office=office.then_some("true") data-wide=wide.then_some("true")
                    data-slides=slides.then_some("true") data-annotate=annotate.map(|_|"true")
                    tabindex="0" role="region" aria-label=file.name.clone()
                    aria-keyshortcuts="ArrowLeft ArrowRight Home End"
                    on:keydown=move |ev|{
                        if ev.ctrl_key()||ev.meta_key()||ev.alt_key()||ev.shift_key()||count.get_untracked()==0{return;}
                        let next=match ev.key().as_str(){
                            "ArrowLeft"=>page.get_untracked(),
                            "ArrowRight"=>page.get_untracked()+2,
                            "Home"=>1,
                            "End"=>count.get_untracked(),
                            _=>return,
                        };
                        ev.prevent_default();
                        navigate(next);
                    }
                    on:change=move |ev|{
                        let target=event_target::<web_sys::Element>(&ev);
                        let number=|key|target.get_attribute(key).and_then(|s|s.parse::<usize>().ok()).unwrap_or_default();
                        count.set(number("data-pages"));
                        page.set(number("data-start"));
                        let names=target.get_attribute("data-sheets").and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
                        sheets.set(names);
                    }
                    on:input=move |ev|{
                        let target=event_target::<web_sys::Element>(&ev);
                        let start=target.get_attribute("data-offset").and_then(|s|s.parse::<usize>().ok());
                        offset.set(start);
                        if start.is_some(){select();}else{selected.set(String::new());}
                    }>
                </sea-document>
                {comments}
            }.into_any()
        }
        _ if text=>{
            let body=move ||{
                let Some(doc)=content.get() else {return view!{<div class="paper loading-text" role="status">"Memuat dokumen…"</div>}.into_any()};
                let doc=match doc {Ok(doc)=>doc,Err(e)=>return view!{<p class="red">{e}</p>}.into_any()};
                let Some(text)=doc.pages.get(page.get()) else {return unavailable(allow_download)};
                let current=notes.get().into_iter().filter(|note|note.file==key && note.page==page.get()).collect::<Vec<_>>();
                let w=ui.data.get_untracked();
                if archive {
                    return view!{
                        <article class="archive-list">
                            <h2>"Isi arsip ZIP"</h2>
                            <ul>{text.lines().map(|entry|view!{<li>{icon("file",18)}<bdi>{entry.to_owned()}</bdi></li>}).collect_view()}</ul>
                        </article>
                    }.into_any();
                }
                let parts=if source {
                    view!{
                        <pre dir="ltr"><code>{text.clone()}</code></pre>
                        {current.iter().map(|n|view!{<blockquote>{n.quote.clone()}</blockquote>{note_box(ui,n,&w,remove)}}).collect_view()}
                    }.into_any()
                }else{render_page(ui,text,&current,&w,remove)};
                view!{
                    <article class="paper" class:code-paper=source tabindex="0"
                        on:mouseup=move |_|{if annotate.is_some(){select();}}
                        on:keyup=move |_|{if annotate.is_some(){select();}}
                        on:touchend=move |_|{if annotate.is_some(){set_timeout(select,std::time::Duration::from_millis(150));}}>
                        {parts}
                    </article>
                }.into_any()
            };
            view!{{body}}.into_any()
        }
        _ if allow_download=>view!{
            <div class="empty file-summary">
                <span>{file_icon(&ext,36)}</span>
                <h2>{file.name.clone()}</h2>
                <p>{file.label()}</p>
                <a class="btn outline" href=file.download() download=file.name.clone() rel="external">{icon("download",19)}"Unduh berkas asli"</a>
            </div>
        }.into_any(),
        _=>unavailable(false)
    };
    let unit = move || {
        if slides {
            "Slide"
        } else if sheets.with(|n| !n.is_empty()) {
            "Lembar"
        } else {
            "Halaman"
        }
    };
    let expand_label = move || {
        if zoom.get() {
            "Tutup layar penuh"
        } else {
            "Perbesar"
        }
    };
    view!{
        <section class="reader" class:zoom=move ||zoom.get() aria-label="Pratinjau">
            <div class="reader-top">
                {file_icon(&ext,21)}
                <strong class="cut" title=file.name.clone()>{file.name.clone()}</strong>
                {options.status}
                <div class="reader-actions">
                    <button type="button" class="ib" hidden=options.popup title=expand_label aria-label=expand_label aria-pressed=move ||zoom.get().to_string()
                        on:click=move |_|zoom.update(|v|*v = !*v)>
                        {move ||icon(if zoom.get(){"close"}else{"expand"},21)}
                    </button>
                    {allow_download.then(||download(file))}
                    {options.readers.then(||icon_button("eye","Lihat pembaca",move ||open("readers")))}
                    {options.popup.then(||icon_button("close","Tutup pratinjau",move ||{
                        if let Some(panel)=dialog("attachment-preview"){panel.close()}
                    }))}
                </div>
            </div>
            <div class="canvas" class:media = !(text||visual) class:documents=visual>
                {media}
                {annotate.is_some().then(||view!{
                    <button class="btn primary add-note" hidden=move ||selected.get().is_empty()
                        on:mousedown=move |e|e.prevent_default() on:click=move |_|open("annotate")>{icon("comment",18)}"Komentari pilihan"</button>
                })}
            </div>
            {wide.then(||view!{
                <div class="sheet-tabs" hidden=move ||sheets.with(Vec::is_empty) role="group" aria-label="Lembar kerja">
                    {move ||sheets.get().into_iter().enumerate().map(|(index,name)|view!{
                        <button type="button" aria-pressed=move ||(index==page.get()).to_string() on:click=move |_|navigate(index+1)>{name}</button>
                    }).collect_view()}
                </div>
            })}
            <div class="pager" class:document-pager=visual hidden=move ||count.get()==0>
                <div class="page-controls">
                    <button type="button" class="ib" aria-label="Halaman sebelumnya" disabled=move ||page.get()==0
                        on:click=move |_|navigate(page.get_untracked())>{icon("left",19)}</button>
                    <label class="jump">
                        {unit}
                        <input type="number" aria-label="Nomor halaman" min="1" max=move ||count.get()
                            prop:value=move ||(page.get()+1).to_string()
                            on:change=move |ev|{
                                let input=event_target::<web_sys::HtmlInputElement>(&ev);
                                navigate(input.value().parse().unwrap_or(page.get_untracked()+1));
                                input.set_value(&(page.get_untracked()+1).to_string());
                            }
                            on:keydown=move |ev|{if ev.key()=="Enter" {let _=event_target::<web_sys::HtmlInputElement>(&ev).blur();}}/>
                        "dari "{move ||count.get()}
                    </label>
                    <button type="button" class="ib" aria-label="Halaman berikutnya" disabled=move ||{page.get()+1>=count.get()}
                        on:click=move |_|navigate(page.get_untracked()+2)>{icon("right",19)}</button>
                </div>
                {visual.then(||view!{
                    <div class="magnification" role="group" aria-label="Ukuran halaman">
                        <button type="button" class="ib" title="Perkecil" aria-label="Perkecil" disabled=move ||{scale.get()<=50}
                            on:click=move |_|scale.update(|s|*s=(*s-25).max(50))>{icon("minus",18)}</button>
                        <button type="button" title="Sesuaikan lebar" aria-label=move ||format!("{}% · Sesuaikan lebar",scale.get()) on:click=move |_|scale.set(100)>
                            {move ||format!("{}%",scale.get())}
                        </button>
                        <button type="button" class="ib" title="Perbesar halaman" aria-label="Perbesar halaman" disabled=move ||{scale.get()>=500}
                            on:click=move |_|scale.update(|s|*s=(*s+25).min(500))>{icon("plus",18)}</button>
                    </div>
                })}
            </div>
            {annotator}
        </section>
    }.into_any()
}

fn unavailable(download: bool) -> AnyView {
    empty(
        "Pratinjau tidak tersedia",
        if download {
            "Unduh berkas untuk membuka versi asli."
        } else {
            "Hubungi guru untuk membuka berkas ini."
        },
    )
    .into_any()
}

fn render_page(
    ui: Ui,
    text: &str,
    notes: &[Note],
    w: &Workspace,
    remove: Option<Callback<Note>>,
) -> AnyView {
    let mut parts = Vec::<AnyView>::new();
    let mut header = false;
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        if index == 0 && line.starts_with("BAB ") && line.len() <= 12 {
            header = true;
            parts.push(view! {<small class="chapter">{line.to_string()}</small>}.into_any());
            continue;
        }
        let mut fragments = Vec::new();
        let mut rest = line;
        while let Some((i, n)) = notes
            .iter()
            .filter(|n| !n.quote.is_empty())
            .filter_map(|n| rest.find(&n.quote).map(|i| (i, n)))
            .min_by_key(|(i, _)| *i)
        {
            fragments.push(rest[..i].to_string().into_any());
            fragments.push(view! {<mark>{n.quote.clone()}</mark>}.into_any());
            rest = &rest[i + n.quote.len()..];
        }
        fragments.push(rest.to_string().into_any());
        if (index == 0 || (index == 1 && header)) && line.chars().count() <= 76 {
            parts.push(view! {<h2>{fragments}</h2>}.into_any());
        } else if index == 1 && line.contains(" · ") && !header {
            parts.push(view! {<div class="byline">{fragments}</div>}.into_any());
        } else {
            parts.push(view! {<p>{fragments}</p>}.into_any());
        }
        for note in notes.iter().filter(|n| line.contains(&n.quote)) {
            parts.push(note_box(ui, note, w, remove));
        }
    }
    // Selections can span paragraphs or change when an office reader reflows a page.
    for note in notes
        .iter()
        .filter(|n| !text.lines().any(|l| l.contains(&n.quote)))
    {
        parts.push(view! {<blockquote>{note.quote.clone()}</blockquote>}.into_any());
        parts.push(note_box(ui, note, w, remove));
    }
    parts.into_any()
}

pub fn note_box(ui: Ui, n: &Note, w: &Workspace, remove: Option<Callback<Note>>) -> AnyView {
    let author = w.person(n.comment.author);
    let action=remove.filter(|_|n.comment.author==w.me.id).map(|remove|{
        let note=n.clone();
        view!{
            <button type="button" class="ib red delete-comment" title="Hapus komentar pada dokumen" aria-label="Hapus komentar pada dokumen"
                disabled=move ||ui.busy.get() on:click=move |_|{
                    let note=note.clone();
                    ui.confirm("Hapus komentar pada dokumen?", "Komentar dan sorotan pada kutipan ini akan dihapus.","Hapus",true,
                        move ||remove.run(note.clone()));
                }>{icon("trash",18)}</button>
        }
    });
    view!{
        <div class="note-box" data-paper=format!("note-{}",n.comment.id)>
            {profile_photo(&author,28)}
            <div class="grow"><strong>{profile_name(&author)}</strong><small>{format!(" · {}",w.label_time(n.comment.at))}</small><p>{n.comment.body.clone()}</p></div>
            {action}
        </div>
    }.into_any()
}
