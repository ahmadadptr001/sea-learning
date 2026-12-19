use super::*;
use axum::extract::{Path, Query};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Options {
    pub format: Option<String>,
    pub task: Option<Id>,
}

pub async fn download(
    State(db): State<Database>,
    headers: HeaderMap,
    Path(class): Path<Id>,
    Query(options): Query<Options>,
) -> Result<Response> {
    let key = cookie(&headers);
    db.run(move |con| {
        let me = db::user(con, &key)?;
        allow(me.teacher())?;
        let c = db::load(con, class, Some(&me))?;
        let table = rows(&c, options.task)?;
        let (data, mime, disposition) = if options.format.as_deref() == Some("xlsx") {
            (
                xlsx(&table)?,
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                "attachment; filename=nilai.xlsx",
            )
        } else {
            (
                csv(&table)?,
                "text/csv; charset=utf-8",
                "attachment; filename=nilai.csv",
            )
        };
        Ok((
            [
                (header::CONTENT_TYPE, mime),
                (header::CONTENT_DISPOSITION, disposition),
            ],
            data,
        )
            .into_response())
    })
    .await
}

fn rows(c: &Class, task: Option<Id>) -> Result<Vec<Vec<String>>> {
    let tasks: Vec<_> = c
        .grades()
        .filter(|t| task.is_none_or(|id| t.id == id))
        .collect();
    if task.is_some() && tasks.is_empty() {
        return Err(Problem::missing());
    }
    let mut header = vec!["Siswa".to_string()];
    for t in &tasks {
        header.push(format!("{} (dari {})", t.title, t.points));
    }
    header.push(
        if task.is_some() {
            "Status"
        } else {
            "Rata-rata"
        }
        .into(),
    );
    let mut rows = vec![header];
    for student in c.students() {
        if task.is_some() && !tasks[0].assigned(student.id) {
            continue;
        }
        let mut row = vec![student.name.clone()];
        for t in &tasks {
            row.push(if !t.assigned(student.id) {
                "—".into()
            } else {
                t.work(student.id)
                    .returned_score()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "Belum".into())
            });
        }
        if task.is_some() {
            row.push(tasks[0].work(student.id).status().0.into());
        } else {
            row.push(percent(c.average(student.id)));
        }
        rows.push(row);
    }
    Ok(rows)
}
fn csv(rows: &[Vec<String>]) -> Result<Vec<u8>> {
    let mut out = csv::Writer::from_writer(vec![0xef, 0xbb, 0xbf]);
    for row in rows {
        out.write_record(row.iter().map(|value| {
            if value.trim_start().starts_with(['=', '+', '-', '@'])
                || value.starts_with(['\t', '\r', '\n'])
            {
                format!("'{value}")
            } else {
                value.clone()
            }
        }))
        .map_err(Problem::system)?;
    }
    out.into_inner().map_err(Problem::system)
}
fn xlsx(rows: &[Vec<String>]) -> Result<Vec<u8>> {
    use rust_xlsxwriter::{Format, Workbook};
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    let header = Format::new().set_bold().set_background_color(0xd3e3fd);
    let pct = Format::new().set_num_format("0%");
    for (i, row) in rows.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            let (r, col) = (i as u32, j as u16);
            if r == 0 {
                sheet
                    .write_string_with_format(r, col, cell, &header)
                    .map_err(Problem::system)?;
            } else if j != 0 && cell.ends_with('%') {
                if let Ok(n) = cell.trim_end_matches('%').parse::<f64>() {
                    sheet
                        .write_number_with_format(r, col, n / 100.0, &pct)
                        .map_err(Problem::system)?;
                }
            } else if j != 0 && cell.parse::<u32>().is_ok() {
                sheet
                    .write_number(r, col, cell.parse::<u32>().unwrap_or(0))
                    .map_err(Problem::system)?;
            } else {
                sheet.write_string(r, col, cell).map_err(Problem::system)?;
            }
        }
    }
    sheet
        .set_freeze_panes(1, 1)
        .map_err(Problem::system)?
        .autofit();
    book.save_to_buffer().map_err(Problem::system)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_formats_preserve_ungraded_cells_and_treat_names_as_text() -> Result<()> {
        let mut class = Class::default();
        class.people.push(Person {
            id: 1,
            role: Role::Siswa,
            name: "=2+3".into(),
            ..Default::default()
        });
        let mut item = Task {
            id: 1,
            state: Visibility::Published,
            title: "Ujian".into(),
            points: 50,
            ..Default::default()
        };
        let mut work = Work::default();
        work.grade.score = Some(45);
        item.works.insert(1, work);
        class.tasks.push(item);
        let draft = rows(&class, None)?;
        assert_eq!(draft[1], ["=2+3", "Belum", "—"]);
        class.tasks[0].works.get_mut(&1).unwrap().returned = true;
        let graded = rows(&class, None)?;
        assert_eq!(graded[1], ["=2+3", "45", "90%"]);
        let data = csv(&graded)?;
        assert!(String::from_utf8(data).unwrap().contains("'=2+3,45,90%"));
        use std::io::{Cursor, Read};
        let mut book = zip::ZipArchive::new(Cursor::new(xlsx(&graded)?)).unwrap();
        let mut sheet = String::new();
        book.by_name("xl/worksheets/sheet1.xml")
            .unwrap()
            .read_to_string(&mut sheet)?;
        assert!(sheet.contains("<v>45</v>"));
        assert!(!sheet.contains("<f>"));
        Ok(())
    }
}
