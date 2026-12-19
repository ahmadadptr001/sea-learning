use crate::{components::*, model::*};
use leptos::prelude::*;

pub fn book(c: &Class, student: Option<Id>) -> AnyView {
    let tasks = c.grades().collect::<Vec<_>>();
    let averages = c
        .students()
        .filter_map(|p| c.average(p.id))
        .collect::<Vec<_>>();
    let average =
        (!averages.is_empty()).then(|| averages.iter().sum::<f64>() / averages.len() as f64);
    let highest = averages.iter().copied().reduce(f64::max);
    let attention = averages.iter().filter(|n| **n < 75.0).count();
    let selected = c.students().find(|p| Some(p.id) == student);
    let title = if c.info.equal_weight {
        "Setiap tugas yang sudah dinilai memiliki bobot yang sama."
    } else {
        "Total nilai yang dikembalikan dibagi total poin maksimal tugas tersebut."
    };
    let rows=c.students().filter(|p|selected.is_none_or(|s|s.id==p.id)).map(|p|{
        let score=percent(c.average(p.id));
        let cells=tasks.iter().map(|t|{
            if !t.assigned(p.id){return view!{<td><span title="Tidak ditugaskan">"—"</span></td>}.into_any();}
            let work=t.work(p.id);
            let accessible=if let Some(n)=work.returned_score(){format!("{n} dari {}",t.points)}else{format!("Belum dinilai, {}",work.status().0)};
            let label=format!("{} · {} · {accessible}",p.name,t.title);
            let grade=if let Some(n)=work.returned_score(){n.to_string().into_any()}else{chip("Belum","error")};
            view!{
                <td><a class="score-cell" href=c.href(&format!("tugas/{}/{}",t.id,p.id)) title=accessible aria-label=label>{grade}</a></td>
            }.into_any()
        }).collect_view();
        view!{
            <tr>
                <th scope="row"><a class="row" href=p.profile()>{avatar(p,32)}<strong>{p.name.clone()}</strong></a></th>
                {cells}
                <td>{score}</td>
            </tr>
        }
    }).collect_view();
    let grid = if c.students().next().is_none() {
        empty("Belum ada siswa", "Undang siswa untuk mulai merekap nilai.").into_any()
    } else if tasks.is_empty() {
        empty(
            "Belum ada tugas yang terbit",
            "Tugas yang Anda terbitkan akan muncul di buku nilai.",
        )
        .into_any()
    } else {
        view!{
            <div class="grade-scroll" tabindex="0" role="region" aria-label="Nilai siswa per tugas">
                <table>
                    <caption class="sr">{format!("Buku nilai {}",c.title(false))}</caption>
                    <thead><tr>
                        <th scope="col">"Siswa"</th>
                        {tasks.iter().map(|t|view!{
                            <th scope="col"><a href=c.href(&format!("tugas/{}",t.id))><strong>{t.title.clone()}</strong><small>{format!("dari {}",t.points)}</small></a></th>
                        }).collect_view()}
                        <th scope="col" title=title>"Rata-rata"</th>
                    </tr></thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        }.into_any()
    };
    view!{
        <div class="inner book">
            <h1 class="sr">"Buku nilai"</h1>
            <header class="spread">
                <div class="actions">
                    <span class="chip info" title="Rata-rata nilai keseluruhan siswa yang sudah memiliki nilai.">{format!("Rata-rata kelas {}",percent(average))}</span>
                    <span class="chip success" title="Nilai keseluruhan tertinggi di kelas.">{format!("Tertinggi {}",percent(highest))}</span>
                    <span class="chip error" title="Siswa dengan rata-rata di bawah 75%.">{format!("Perlu perhatian {attention}")}</span>
                </div>
                {export_dialog(c.id,None)}
            </header>
            {selected.map(|p|view!{<div class="banner-info spread"><strong>{profile_name(p)}</strong><a class="link" href=c.href("nilai")>"Lihat semua siswa"</a></div>})}
            {grid}
            <p class="hint">{title}" Perlu perhatian berarti rata-rata di bawah 75%. Tanda — berarti tugas tidak diberikan atau belum ada nilai keseluruhan."</p>
        </div>
    }.into_any()
}
