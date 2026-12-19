use crate::{components::*, model::*};
use leptos::{ev, prelude::*};

enum Feed<'a> {
    Announcement(&'a Post),
    Assignment(&'a Task),
    Lesson(&'a Material),
}
impl Feed<'_> {
    fn key(&self) -> (bool, Timestamp) {
        match self {
            Feed::Announcement(p) => (p.pinned, p.content.at),
            Feed::Assignment(t) => (false, t.publish_at),
            Feed::Lesson(m) => (false, m.publish_at),
        }
    }
}

pub fn stream(ui: Ui, w: &Workspace, c: &Class) -> AnyView {
    let id = c.id;
    let mut feed: Vec<_> = c
        .posts
        .iter()
        .map(Feed::Announcement)
        .chain(c.grades().map(Feed::Assignment))
        .chain(c.materials.iter().filter(|m| m.live()).map(Feed::Lesson))
        .collect();
    feed.sort_by_key(|p| std::cmp::Reverse(p.key()));
    let mut next = c
        .grades()
        .filter(|t| t.due >= w.now && (w.me.teacher() || !t.work(w.me.id).handed_in()))
        .collect::<Vec<_>>();
    next.sort_by_key(|t| t.due);
    let limit = RwSignal::new(8usize);
    let len = feed.len();
    let expanded = RwSignal::new(false);
    let editing = RwSignal::new(0i64);
    let text = RwSignal::new(String::new());
    let files = RwSignal::new(Vec::<Attachment>::new());
    let cancel = move || {
        expanded.set(false);
        editing.set(0);
        files.set(vec![]);
        text.set(String::new());
    };
    let submit = move |e: ev::SubmitEvent| {
        e.prevent_default();
        if ui.uploading() {
            return;
        }
        ui.edit(
            id,
            Edit::Post {
                id: editing.get_untracked(),
                body: text.get_untracked(),
                files: files.get_untracked(),
            },
        );
    };
    let post_form=c.can_post(&w.me).then(||view!{
        <form id="announcement" class="announcement" class:expanded=move ||expanded.get() on:submit=submit data-dropzone="post-input"
            data-pending=move ||(expanded.get()&&(!text.with(|t|t.is_empty())||!files.with(Vec::is_empty))).to_string()>
            <div class="row">
                {avatar(&w.me,40)}
                <button class="announce-prompt" type="button" hidden=move ||expanded.get() on:click=move |_|{
                    expanded.set(true);
                    request_animation_frame(move ||{
                        use leptos::wasm_bindgen::JsCast;
                        if let Some(el)=document().get_element_by_id("post-body"){let _=el.unchecked_into::<web_sys::HtmlTextAreaElement>().focus();}
                    });
                }>"Umumkan sesuatu ke kelas Anda"</button>
                <textarea id="post-body" aria-label="Pengumuman" placeholder="Umumkan sesuatu ke kelas Anda" maxlength="10000" hidden=move ||!expanded.get()
                    prop:value=move ||text.get() on:input=move |ev|text.set(event_target_value(&ev))></textarea>
                <div class="row">
                    {icon_button("upload","Lampirkan",move ||choose_file("post-input"))}
                    {icon_button("link","Tautan",move ||open("post-link"))}
                </div>
            </div>
            {upload_input("post-input",id,true,move |f|{expanded.set(true);files.update(|old|old.extend(f));})}
            <div hidden=move ||!expanded.get()>
                {editable_files(files,move |i|files.update(|f|{f.remove(i);}))}
                <div class="actions end">
                    <button type="button" class="btn text" on:click=move |_|cancel()>"Batal"</button>
                    <button class="btn primary" disabled=move ||ui.busy.get() || (text.get().trim().is_empty() && files.get().is_empty())>
                        {move ||if editing.get()==0 {"Posting"}else{"Simpan"}}
                    </button>
                </div>
            </div>
        </form>
        {link_dialog("post-link",move |f|{expanded.set(true);files.update(|old|old.push(f));})}
    });
    let posts=feed.into_iter().enumerate().map(|(index,p)|{
        let date=w.label_date(p.key().1);
        let inner=match p {
            Feed::Announcement(p)=>{
                let author=w.person(p.content.author);
                let pid=p.id;
                let pinned=p.pinned;
                let body=p.content.body.clone();
                let original=p.files.clone();
                let controls=(!c.archived && (w.me.teacher() || author.id==w.me.id)).then(||view!{
                    <details class="menu">
                        <summary class="ib" aria-label="Opsi pengumuman">{icon("more",20)}</summary>
                        <div class="popup">
                            {w.me.teacher().then(||view!{
                                <button on:click=move |_|ui.edit(id,Edit::Pin{id:pid})>{icon("pin",19)}{if pinned{"Lepas sematan"}else{"Sematkan"}}</button>
                            })}
                            <button on:click=move |_|{
                                editing.set(pid);text.set(body.clone());files.set(original.clone());expanded.set(true);
                                if let Some(el)=document().get_element_by_id("announcement"){el.scroll_into_view();}
                            }>{icon("edit",19)}"Ubah"</button>
                            <button class="red" on:click=move |_|ui.confirm("Hapus pengumuman?","Komentar pada pengumuman ini juga akan dihapus.","Hapus",true,move ||ui.edit(id,Edit::DeletePost{id:pid}))>{icon("trash",19)}"Hapus"</button>
                        </div>
                    </details>
                });
                view!{
                    <div class="row" data-paper=format!("post-{pid}")>
                        {profile_photo(&author,40)}<div class="grow"><strong>{profile_name(&author)}</strong><small>{date}</small></div>
                        {pinned.then(||chip("Disematkan","info"))}{controls}
                    </div>
                    {(!p.content.body.is_empty()).then(||view!{<p class="post-body">{p.content.body.clone()}</p>})}
                    {attachment_list(&p.files)}
                    {comment_box(ui,w,c,Thread::Post(pid),&p.comments).0}
                }.into_any()
            }
            Feed::Assignment(t)=>automatic(ui,"task",w.task_href(c,t),w.person(t.author),format!("memposting tugas baru · {}",t.title),date,w.deadline(t.due)),
            Feed::Lesson(m)=>automatic(ui,"folder",c.href(&format!("materi/{}",m.id)),w.person(m.author),format!("memposting materi baru · {}",m.title),date,format!("Topik · {}",c.topic(m.topic))),
        };
        view!{<article class="post" hidden=move ||{index>=limit.get()}>{inner}</article>}
    }).collect_view();
    let code = c.code.clone();
    let subtitle = [c.section(), c.info.semester.clone()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    view!{
        <div class="pad">
            <section class="class-banner" style:background-color=c.color()>
                <h1>{c.info.name.clone()}</h1><p>{subtitle}</p>
            </section>
            <div class="feed-grid">
                <div class="stack">
                    {post_form}
                    {(len==0).then(||empty("Belum ada postingan","Pengumuman, materi, dan tugas baru akan muncul di sini."))}
                    {posts}
                    <button class="btn outline" hidden=move ||{limit.get()>=len} on:click=move |_|limit.update(|n|*n+=8)>"Tampilkan lebih banyak"</button>
                </div>
                <aside class="stack" aria-label="Informasi kelas">
                    {(!code.is_empty() && !c.archived).then(||view!{
                        <section class="box">
                            <h2>"Kode kelas"</h2>
                            <button class="code link" title="Salin kode kelas" on:click=move |_|ui.copy(code.clone())>{c.code.clone()}</button>
                            {share_button(ui,c,false)}
                            {(!c.info.join).then(||view!{<small>"Pendaftaran dengan kode dan tautan dinonaktifkan."</small>})}
                        </section>
                    })}
                    <section class="box">
                        <h2>"Mendatang"</h2>
                        {next.is_empty().then(||view!{<p class="muted">"Tidak ada tugas mendatang."</p>})}
                        {next.into_iter().take(3).map(|t|view!{
                            <a class="mini-row" href=w.task_href(c,t)><span class="grow"><strong>{t.title.clone()}</strong><small>{format!("Tenggat {}",w.label_date(t.due))}</small></span></a>
                        }).collect_view()}
                    </section>
                </aside>
            </div>
        </div>
    }.into_any()
}

fn automatic(
    ui: Ui,
    ic: &str,
    href: String,
    author: Person,
    title: String,
    date: String,
    detail: String,
) -> AnyView {
    let url = href.clone();
    view!{
        <div class="row">
            {circle(ic,if ic=="task"{COLORS[0]}else{COLORS[1]})}
            <div class="grow">{profile_name(&author)}" "<a href=href><strong>{title}</strong></a><small>{date}</small></div>
            <details class="menu">
                <summary class="ib" aria-label="Opsi postingan">{icon("more",20)}</summary>
                <div class="popup">
                    <button on:click=move |_|ui.copy(format!("{}{}",ui.origin(),url))>{icon("copy",18)}"Salin tautan"</button>
                </div>
            </details>
        </div>
        <p class="muted post-sub">{detail}</p>
    }.into_any()
}
