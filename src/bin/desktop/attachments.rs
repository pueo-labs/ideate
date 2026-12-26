//! Dropped material stays in the composer until explicitly submitted.
use super::*;
use std::{io::Cursor, sync::Arc};
#[derive(Default)]
pub(super) struct Attachment {
    picture: Option<(Arc<[u8]>, egui::TextureHandle)>,
    message: String,
    reading: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
}
fn decode(bytes: &[u8]) -> Result<image::DynamicImage, String> {
    let format = image::guess_format(bytes).map_err(|_| "Unknown image")?;
    if !matches!(format, image::ImageFormat::Png | image::ImageFormat::Jpeg) {
        return Err("Drop a PNG or JPEG picture".into());
    }
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    reader
        .decode()
        .map_err(|_| "Invalid or oversized image".to_string())
}
fn document(ext: &str, data: &[u8]) -> Result<String, String> {
    let bad = "Cannot read this document. Check the format and remove any password.";
    let limit = 16 * 1024 * 1024;
    if data.starts_with(b"PK") {
        let mut archive = zip::ZipArchive::new(Cursor::new(data)).map_err(|_| bad)?;
        let mut budget = limit as u64;
        if archive.len() > 2048 {
            return Err("Too many document parts".into());
        }
        for n in 0..archive.len() {
            budget = budget
                .checked_sub(archive.by_index(n).map_err(|_| bad)?.size())
                .ok_or("Document expands past 16 MB")?;
        }
    }
    let mut out = String::new();
    match ext {
        "pdf" => {
            let pdf = lopdf::Document::load_mem(data).map_err(|_| bad)?;
            if pdf.is_encrypted() {
                return Err(bad.into());
            }
            let pages = pdf.get_pages();
            for n in pages.keys().take(32) {
                if let Ok(page) = pdf.extract_text_with_limit(&[*n], limit) {
                    out.push_str(&page);
                    out.push('\n');
                }
                if out.len() > 1200 {
                    break;
                }
            }
            if out.trim().is_empty() {
                return Err("No text in the first 32 pages. Scanned PDFs need OCR.".into());
            }
        }
        "doc" => out = unword::parse_doc(data).map_err(|_| bad)?.body_text,
        "docx" => {
            use quick_xml::{Reader, events::Event};
            let mut archive = zip::ZipArchive::new(Cursor::new(data)).map_err(|_| bad)?;
            let mut xml = String::new();
            archive
                .by_name("word/document.xml")
                .map_err(|_| bad)?
                .take(limit as u64)
                .read_to_string(&mut xml)
                .map_err(|_| bad)?;
            let mut reader = Reader::from_str(&xml);
            let mut visible = false;
            loop {
                match reader.read_event().map_err(|_| bad)? {
                    Event::Start(e) => visible = e.local_name().as_ref() == "t",
                    Event::Text(t) if visible => out.push_str(t.as_ref()),
                    Event::GeneralRef(e) if visible => {
                        if let Some(c) = e.resolve_char_ref().map_err(|_| bad)? {
                            out.push(c);
                        } else if let Some(value) =
                            quick_xml::escape::resolve_predefined_entity(e.as_ref())
                        {
                            out.push_str(value);
                        }
                    }
                    Event::End(e) => {
                        visible = false;
                        if matches!(e.local_name().as_ref(), "p" | "tc") {
                            out.push('\n');
                        }
                    }
                    Event::Eof => break,
                    _ => {}
                }
            }
        }
        "xlsx" | "xls" | "xlsb" | "ods" => {
            use calamine::{Reader, open_workbook_auto_from_rs};
            let mut book = open_workbook_auto_from_rs(Cursor::new(data)).map_err(|_| bad)?;
            'sheets: for name in book.sheet_names() {
                let sheet = book.worksheet_range(&name).map_err(|_| bad)?;
                for row in sheet.rows() {
                    let cells = row
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(" | ");
                    if !cells.trim_matches([' ', '|']).is_empty() {
                        out.push_str(&cells);
                        out.push('\n');
                    }
                    if out.len() > 1200 {
                        break 'sheets;
                    }
                }
            }
        }
        _ => {
            out = std::str::from_utf8(data)
                .map_err(|_| "Drop Word, Excel, PDF, UTF-8 text, PNG or JPEG")?
                .into()
        }
    }
    if out.contains('\0') || out.trim().is_empty() {
        return Err("No readable text in this file".into());
    }
    Ok(out)
}
fn append(draft: &mut String, text: &str) -> Result<(), String> {
    if text.trim().is_empty() || text.contains('\0') {
        return Err("Drop plain text, PNG or JPEG".into());
    }
    let new = if draft.is_empty() {
        text.trim().into()
    } else {
        format!("{draft}\n{}", text.trim())
    };
    if new.len() > ideate::local::ASK_LIMIT {
        return Err("Use a shorter excerpt. The idea can hold 1,200 bytes.".into());
    }
    *draft = new;
    Ok(())
}
impl Attachment {
    pub fn busy(&self) -> bool {
        self.reading.is_some()
    }
    pub fn picture(&self) -> Option<Arc<[u8]>> {
        self.picture.as_ref().map(|p| p.0.clone())
    }
    fn load(&mut self, ctx: &egui::Context, path: &Path) -> Result<(), String> {
        let data =
            read_bounded(path, 8 * 1024 * 1024).map_err(|_| "Drop a regular file up to 8 MB")?;
        if image::guess_format(&data).is_err() {
            if self.reading.is_some() {
                return Err("Drop one document at a time".into());
            }
            let ext = path
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            let (tx, rx) = std::sync::mpsc::channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let result = std::panic::catch_unwind(|| document(&ext, &data))
                    .unwrap_or_else(|_| Err("Invalid document".into()));
                let _ = tx.send(result);
                ctx.request_repaint();
            });
            self.reading = Some(rx);
            return Ok(());
        }
        if self.picture.is_some() {
            return Err("Remove the first picture to attach another.".into());
        }
        let image = decode(&data)?.thumbnail(1024, 1024);
        let mut png = Cursor::new(Vec::new());
        image
            .write_to(&mut png, image::ImageFormat::Png)
            .map_err(|_| "Could not prepare image")?;
        let small = image.thumbnail(112, 80).to_rgba8();
        let preview = egui::ColorImage::from_rgba_unmultiplied(
            [small.width() as usize, small.height() as usize],
            &small,
        );
        self.picture = Some((
            png.into_inner().into(),
            ctx.load_texture("Attached picture", preview, Default::default()),
        ));
        Ok(())
    }
    pub fn show(&mut self, ui: &mut Ui, field: &egui::Response, draft: &mut String) {
        if field.contains_pointer() {
            for file in ui.input(|i| i.raw.dropped_files.clone()) {
                match self.load(ui.ctx(), file.path()) {
                    Ok(()) => self.message.clear(),
                    Err(e) => {
                        self.message = e;
                        break;
                    }
                }
            }
        }
        if let Some(rx) = &self.reading {
            use std::sync::mpsc::TryRecvError;
            match rx.try_recv() {
                Err(TryRecvError::Empty) => {
                    ui.weak("Reading document locally...");
                }
                result => {
                    self.reading = None;
                    self.message = match result {
                        Ok(Ok(text)) => {
                            let available =
                                ideate::local::ASK_LIMIT.saturating_sub(draft.len() + 1);
                            let end = text.floor_char_boundary(available.min(text.len()));
                            match append(draft, &text[..end]) {
                                Err(e) => e,
                                Ok(()) if end < text.len() => {
                                    "Only the beginning fits. Review the excerpt before sending."
                                        .into()
                                }
                                Ok(()) => "Review the imported text before sending.".into(),
                            }
                        }
                        Ok(Err(e)) => e,
                        Err(_) => "Could not read that file".into(),
                    }
                }
            }
        }
        if let Some((_, preview)) = &self.picture {
            let remove = ui
                .horizontal(|ui| {
                    ui.image(preview);
                    ui.label("A local vision model will describe this picture for the team.");
                    ui.button("Remove").clicked()
                })
                .inner;
            if remove {
                self.picture = None;
            }
        }
        if !self.message.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(&self.message);
                if ui.button("Dismiss").clicked() {
                    self.message.clear();
                }
            });
        }
    }
}
#[test]
fn attachments_preserve_the_draft() {
    assert_eq!(document("txt", b"meal plan").unwrap(), "meal plan");
    for ext in ["pdf", "doc", "xlsx", "docx", "txt"] {
        assert!(document(ext, b"\0bad").is_err());
    }
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(
        "word/document.xml",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(b"<w:p><w:t>Bread &amp; butter</w:t></w:p>")
        .unwrap();
    assert_eq!(
        document("docx", zip.finish().unwrap().get_ref())
            .unwrap()
            .trim(),
        "Bread & butter"
    );
    let mut draft = "Idea".to_string();
    append(&mut draft, "Notes").unwrap();
    for bad in ["", "x\0y", &"z".repeat(1200)] {
        assert!(append(&mut draft, bad).is_err());
    }
    assert_eq!(draft, "Idea\nNotes");
    assert!(decode(b"fake").is_err());
    let mut data = Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(12, 8)
        .write_to(&mut data, image::ImageFormat::Png)
        .unwrap();
    assert_eq!(decode(data.get_ref()).unwrap().width(), 12);
}

#[test]
fn spreadsheets_and_searchable_pdfs() {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (file, xml) in [
        (
            "_rels/.rels",
            r#"<Relationships><Relationship Id="rId1" Target="xl/workbook.xml" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"/></Relationships>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet"/></Relationships>"#,
        ),
        (
            "xl/workbook.xml",
            r#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Budget" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
        ),
        (
            "xl/worksheets/sheet1.xml",
            r#"<worksheet><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Henchmen</t></is></c><c r="B1"><v>15</v></c></row></sheetData></worksheet>"#,
        ),
    ] {
        zip.start_file(file, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
    }
    assert!(
        document("xlsx", zip.finish().unwrap().get_ref())
            .unwrap()
            .contains("Henchmen | 15")
    );
    use lopdf::{Document, Stream, dictionary};
    let mut doc = Document::with_version("1.5");
    let root = doc.new_object_id();
    let font =
        doc.add_object(dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica"});
    let content = doc.add_object(Stream::new(
        dictionary! {},
        b"BT /F1 12 Tf (The getaway) Tj ET".to_vec(),
    ));
    let page=doc.add_object(dictionary!{"Type"=>"Page","Parent"=>root,"Contents"=>content,"Resources"=>dictionary!{"Font"=>dictionary!{"F1"=>font}}});
    doc.objects.insert(
        root,
        dictionary! {"Type"=>"Pages","Count"=>1,"Kids"=>vec![page.into()]}.into(),
    );
    let catalog = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>root});
    doc.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    assert!(document("pdf", &bytes).unwrap().contains("The getaway"));
}
