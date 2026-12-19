//! Small, self-contained files for the sample classes. Generate the downloadable
//! documents from the same text used by the accessible reading view.
use super::*;
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, ZipWriter};

pub fn sample(
    con: &Connection,
    db: &Database,
    class: Id,
    owner: Id,
    name: &str,
    pages: Vec<String>,
    at: Timestamp,
) -> Result<Attachment> {
    let mut file = Attachment {
        key: token(),
        name: name.to_owned(),
        uploaded: at,
        ..Default::default()
    };
    let bytes = match file.ext().as_str() {
        "pdf" => pdf(&pages),
        "docx" | "pptx" => office(&pages, file.ext() == "pptx")?,
        "mp4" => include_bytes!("latihan.mp4").to_vec(),
        _ => pages.join("\n\n").into_bytes(),
    };
    file.size = bytes.len() as u64;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    std::fs::write(db.file(&file.key), bytes)?;
    let start = if pages.len() == 12 { 2 } else { 0 };
    let doc = (!pages.is_empty()).then_some(Document { pages, start });
    files::save_file(con, owner, Some(class), &file, doc, digest)?;
    Ok(file)
}

/// Wrap short lines of demo text for Helvetica. Use a fixed page layout in the
/// source file itself, so the downloaded PDF and its on-screen view agree.
fn lines_for_page(line: &str, size: f32) -> Vec<String> {
    let mut out = vec![];
    let mut current = String::new();
    let mut width = 0.;
    for word in line.split_whitespace() {
        let word_width = word
            .chars()
            .map(|c| match c {
                'i' | 'l' | 'I' | '.' | ',' | ':' | '\'' | '!' => 0.26,
                'r' | 'f' | 't' | 'j' => 0.34,
                'm' | 'w' | 'M' | 'W' => 0.88,
                'A'..='Z' => 0.72,
                _ => 0.56,
            })
            .sum::<f32>()
            * size;
        if width + word_width > 468. && !current.is_empty() {
            out.push(std::mem::take(&mut current));
            width = 0.;
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
        width += word_width + 0.3 * size;
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn page_stream(page: &str, number: usize) -> String {
    let mut stream = String::new();
    let mut top = 707;
    let mut title = true;
    for line in page.lines().filter(|l| !l.trim().is_empty()) {
        let chapter = title && line.starts_with("BAB ");
        let (size, step, gap, font, ink) = if chapter {
            (13, 22, 10, "F2", "0.24 0.3 0.39")
        } else if title {
            (32, 39, 14, "F2", "0.08 0.11 0.16")
        } else {
            (18, 27, 14, "F1", "0.13 0.15 0.18")
        };
        for text in lines_for_page(line, size as f32) {
            let s = text
                .replace('\\', "\\\\")
                .replace('(', "\\(")
                .replace(')', "\\)")
                .replace('·', "\\267")
                .replace('—', "\\227")
                .replace('–', "\\226");
            stream.push_str(&format!(
                "BT {ink} rg /{font} {size} Tf 58 {top} Td ({s}) Tj ET\n"
            ));
            top -= step;
        }
        top -= gap;
        title = chapter;
    }
    stream.push_str(&format!(
        "0.83 0.87 0.92 RG 0.7 w 58 61 m 537 61 l S\nBT 0.28 0.34 0.42 rg /F1 11 Tf 58 36 Td (Sejarah Indonesia    /    XI-A) Tj ET\nBT /F2 11 Tf 516 36 Td ({number:02}) Tj ET\n"
    ));
    stream
}

fn pdf(pages: &[String]) -> Vec<u8> {
    let kids = (0..pages.len())
        .map(|i| format!("{} 0 R", 5 + 2 * i))
        .collect::<Vec<_>>()
        .join(" ");
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!("<< /Type /Pages /Count {} /Kids [{kids}] >>", pages.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .into(),
    ];
    for (index, page) in pages.iter().enumerate() {
        let stream = page_stream(page, index + 1);
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 768] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",6+2*index));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{stream}endstream",
            stream.len()
        ));
    }
    let mut output = "%PDF-1.4\n".to_string();
    let mut positions = "0000000000 65535 f \n".to_string();
    for (i, obj) in objects.iter().enumerate() {
        positions.push_str(&format!("{:010} 00000 n \n", output.len()));
        output.push_str(&format!("{} 0 obj\n{obj}\nendobj\n", i + 1));
    }
    let start = output.len();
    let size = objects.len() + 1;
    output.push_str(&format!("xref\n0 {size}\n{positions}trailer\n<< /Root 1 0 R /Size {size} >>\nstartxref\n{start}\n%%EOF\n"));
    output.into_bytes()
}

fn office(pages: &[String], slides: bool) -> Result<Vec<u8>> {
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let mut put = |name: &str, content: String| -> Result<()> {
        z.start_file(name, SimpleFileOptions::default())
            .map_err(Problem::system)?;
        z.write_all(content.as_bytes())?;
        Ok(())
    };
    let ns = "http://schemas.openxmlformats.org";
    let types = "application/vnd.openxmlformats-officedocument";
    let (main, kind) = if slides {
        ("ppt/presentation.xml", "presentationml.presentation")
    } else {
        ("word/document.xml", "wordprocessingml.document")
    };
    let mut overrides =
        format!(r#"<Override PartName="/{main}" ContentType="{types}.{kind}.main+xml"/>"#);
    let rel = |id: usize, kind: &str, target: &str| {
        format!(
            r#"<Relationship Id="rId{id}" Type="{ns}/officeDocument/2006/relationships/{kind}" Target="{target}"/>"#
        )
    };
    let relations = |items: &str| {
        format!(r#"<Relationships xmlns="{ns}/package/2006/relationships">{items}</Relationships>"#)
    };
    put("_rels/.rels", relations(&rel(1, "officeDocument", main)))?;
    if slides {
        let mut links = String::new();
        let mut ids = String::new();
        for (i, page) in pages.iter().enumerate() {
            let id = i + 1;
            let file = format!("slides/slide{id}.xml");
            links += &rel(id, "slide", &file);
            ids += &format!(r#"<p:sldId id="{}" r:id="rId{id}"/>"#, id + 255);
            overrides += &format!(
                r#"<Override PartName="/ppt/{file}" ContentType="{types}.presentationml.slide+xml"/>"#
            );
            let body = page
                .lines()
                .enumerate()
                .filter(|(_,line)|!line.trim().is_empty())
                .map(|(i, l)| {
                    let (sz, weight, color) = if i == 0 { (4900,1,"FFFFFF") } else { (2460,0,"DBEBFF") };
                    format!(
                        r#"<a:p><a:pPr><a:spcAft><a:spcPts val="2000"/></a:spcAft></a:pPr>
                          <a:r><a:rPr lang="id-ID" sz="{sz}" b="{weight}"><a:solidFill><a:srgbClr val="{color}"/></a:solidFill><a:latin typeface="Arial"/></a:rPr>
                          <a:t>{}</a:t></a:r></a:p>"#,
                        quick_xml::escape::escape(l)
                    )
                })
                .collect::<String>();
            let shape = |id, kind: &str, x, y, w, h, fill: &str| {
                format!(
                    r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="Bentuk {id}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>
                  <p:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{w}" cy="{h}"/></a:xfrm>
                    <a:prstGeom prst="{kind}"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="{fill}"/></a:solidFill><a:ln><a:noFill/></a:ln>
                  </p:spPr></p:sp>"#
                )
            };
            let accents = [
                shape(2, "ellipse", 8850000, -1470000, 5410000, 5410000, "164685"),
                shape(3, "ellipse", 9660000, -660000, 3790000, 3790000, "2266C5"),
                shape(4, "ellipse", 10470000, 150000, 2170000, 2170000, "88C7FA"),
                shape(5, "rect", 850000, 1220000, 1390000, 72000, "6FE0CC"),
            ]
            .join("");
            put(
                &format!("ppt/{file}"),
                format!(
                    r#"<p:sld xmlns:p="{ns}/presentationml/2006/main" xmlns:a="{ns}/drawingml/2006/main"><p:cSld>
              <p:bg><p:bgPr><a:solidFill><a:srgbClr val="0B2A52"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>
              <p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>
              {accents}
              <p:sp><p:nvSpPr><p:cNvPr id="6" name="Materi"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr>
              <p:spPr><a:xfrm><a:off x="830000" y="1680000"/><a:ext cx="8000000" cy="3700000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr>
              <p:txBody><a:bodyPr lIns="0"/><a:lstStyle/>{body}</p:txBody></p:sp>
              <p:sp><p:nvSpPr><p:cNvPr id="7" name="Nomor slide"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr>
              <p:spPr><a:xfrm><a:off x="850000" y="5870000"/><a:ext cx="8000000" cy="540000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr>
              <p:txBody><a:bodyPr lIns="0"/><a:lstStyle/><a:p><a:r><a:rPr sz="1380" b="1"><a:solidFill><a:srgbClr val="80DECD"/></a:solidFill><a:latin typeface="Arial"/></a:rPr><a:t>SEJARAH INDONESIA    /    {id:02}</a:t></a:r></a:p></p:txBody></p:sp>
              </p:spTree></p:cSld></p:sld>"#
                ),
            )?;
        }
        put("ppt/_rels/presentation.xml.rels", relations(&links))?;
        put(
            main,
            format!(
                r#"<p:presentation xmlns:p="{ns}/presentationml/2006/main" xmlns:r="{ns}/officeDocument/2006/relationships"><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx="12192000" cy="6858000" type="screen16x9"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#
            ),
        )?;
    } else {
        let body = pages
            .iter()
            .flat_map(|s| s.lines().enumerate())
            .filter(|(_,line)|!line.trim().is_empty())
            .map(|(i,line)| {
                let (size, color, weight, space, spacing) = match i {
                    0 => (50,"172A45","<w:b/>",260,270),
                    1 => (28,"50647D","",450,290),
                    _ => (32,"242D3B","",200,355),
                };
                format!(
                    r#"<w:p><w:pPr><w:spacing w:after="{space}" w:line="{spacing}" w:lineRule="auto"/></w:pPr>
                       <w:r><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial"/>{weight}<w:color w:val="{color}"/><w:sz w:val="{size}"/></w:rPr>
                       <w:t>{}</w:t></w:r></w:p>"#,
                    quick_xml::escape::escape(line)
                )
            })
            .collect::<String>();
        put(
            main,
            format!(
                r#"<w:document xmlns:w="{ns}/wordprocessingml/2006/main"><w:body>{body}
                 <w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1100" w:right="1100" w:bottom="1100" w:left="1100" w:header="480" w:footer="480" w:gutter="0"/></w:sectPr>
                 </w:body></w:document>"#
            ),
        )?;
    }
    put(
        "[Content_Types].xml",
        format!(
            r#"<Types xmlns="{ns}/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>{overrides}</Types>"#
        ),
    )?;
    Ok(z.finish().map_err(Problem::system)?.into_inner())
}
