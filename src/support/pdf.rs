//! PDFs typeset with Typst from a template and a few in-memory files, with the bundled Noto fonts, so Arabic and
//! Bengali come out shaped and the server needs no other program.

use std::collections::HashMap;
use std::sync::LazyLock;

use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;

static LIBRARY: LazyLock<LazyHash<Library>> = LazyLock::new(|| LazyHash::new(Library::default()));

static FONTS: LazyLock<(LazyHash<FontBook>, Vec<Font>)> = LazyLock::new(|| {
    let files: [&'static [u8]; 6] = [
        include_bytes!("../../resources/fonts/NotoSans-Regular.ttf"),
        include_bytes!("../../resources/fonts/NotoSans-Bold.ttf"),
        include_bytes!("../../resources/fonts/NotoSansArabic-Regular.ttf"),
        include_bytes!("../../resources/fonts/NotoSansArabic-Bold.ttf"),
        include_bytes!("../../resources/fonts/NotoSansBengali-Regular.ttf"),
        include_bytes!("../../resources/fonts/NotoSansBengali-Bold.ttf"),
    ];
    let fonts: Vec<Font> = files
        .into_iter()
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .collect();

    (LazyHash::new(FontBook::from_fonts(&fonts)), fonts)
});

fn file_id(path: &str) -> FileId {
    FileId::new(RootedPath::new(
        VirtualRoot::Project,
        VirtualPath::new(path).expect("a valid virtual path"),
    ))
}

struct Document {
    main: Source,
    files: HashMap<FileId, Bytes>,
    today: Option<Datetime>,
}

impl World for Document {
    fn library(&self) -> &LazyHash<Library> {
        &LIBRARY
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &FONTS.0
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::NotSource)
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files
            .get(&id)
            .cloned()
            .ok_or_else(|| FileError::NotFound(id.get().vpath().get_without_slash().into()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        FONTS.1.get(index).cloned()
    }

    fn today(&self, _offset: Option<typst::foundations::Duration>) -> Option<Datetime> {
        self.today
    }
}

/// Typesets `template`, which can read each of `files` by its path, such as `json("/data.json")`.
pub async fn render(template: &'static str, files: Vec<(&'static str, Vec<u8>)>) -> laravel::Result<Vec<u8>> {
    let today = laravel::time::today();
    let today = Datetime::from_ymd(today.year() as i32, today.month() as u8, today.day() as u8);

    tokio::task::spawn_blocking(move || {
        let document = Document {
            main: Source::new(file_id("/main.typ"), template.to_owned()),
            files: files
                .into_iter()
                .map(|(path, data)| (file_id(path), Bytes::new(data)))
                .collect(),
            today,
        };
        let paged = typst::compile::<PagedDocument>(&document)
            .output
            .map_err(|errors| laravel::Error::msg(format!("PDF template failed: {errors:?}")))?;

        typst_pdf::pdf(&paged, &typst_pdf::PdfOptions::default())
            .map_err(|errors| laravel::Error::msg(format!("PDF export failed: {errors:?}")))
    })
    .await
    .map_err(|error| laravel::Error::msg(format!("PDF rendering stopped: {error}")))?
}
