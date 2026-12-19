use super::brand;
use leptos::prelude::*;

#[component]
pub fn FooterHomeBasic() -> impl IntoView {
    let columns = [
        (
            "Produk",
            [
                ("Materi", "/bantuan/materi"),
                ("Tugas", "/bantuan/tugas"),
                ("Penilaian", "/bantuan/penilaian"),
            ],
        ),
        (
            "Sumber",
            [
                ("Bantuan", "/bantuan"),
                ("Panduan guru", "/bantuan/guru"),
                ("Panduan siswa", "/bantuan/siswa"),
            ],
        ),
        (
            "Perusahaan",
            [
                ("Tentang", "/tentang"),
                ("Privasi", "/privasi"),
                ("Ketentuan", "/ketentuan"),
            ],
        ),
    ];
    view! {
        <footer class="public-footer">
            {brand(false)}
            {columns.into_iter().map(|(title,links)|view!{
                <section><h2>{title}</h2>
                {links.into_iter().map(|(text,url)|view!{<a href=url>{text}</a>}).collect_view()}</section>
            }).collect_view()}
        </footer>
    }
}
