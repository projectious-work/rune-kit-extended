//! Export for any view: a button in its toolbar, a choice of formats, and the finished file.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rune::{El, Icon, LiveRegion, Tx, col, row};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit, Menu, MenuItem, Placement};

use super::{ExportFormat, PictureEvent, PictureStage, PictureState};
use crate::model::base::{ModelError, RequestId};
use crate::model::export::{Delimiter, PdfWriter, Sheet, WorkbookLimits, WriteOptions, workbook};
use crate::model::time::Zone;
use crate::view::messages::{ExportMessages, fill};
use crate::view::render::{Copied, copied, into_toolbar};
use crate::view::tokens::measures;

/// An arrow down into a tray.
static SAVE: Icon = Icon {
    name: "export-save",
    view: 16.0,
    body: r#"<path d="M8 2.5V10M4.8 7L8 10.2L11.2 7M2.8 10.5V13.2H13.2V10.5" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};

/// The formats that a view offers if the host chooses no others.
const FORMATS: [ExportFormat; 5] = [
    ExportFormat::Csv,
    ExportFormat::Excel,
    ExportFormat::Png,
    ExportFormat::Svg,
    ExportFormat::Pdf,
];
/// The most letters of the name of a file, and its most bytes: file systems count those, up to 255
/// with the ending.
const NAME: usize = 80;
const NAME_BYTES: usize = 200;

/// What a view gives to a file beside its picture. The states of the charts, maps, networks and
/// plans of this library have it; a host adds it to its own.
pub trait Exportable {
    /// The title in the file, from which its name is made; a view without a title of its own takes
    /// one from the texts of `kit`.
    fn export_name(&self, kit: &Kit) -> String;

    /// The data behind the view as rows, with times on the clock of `zone` and with the titles that
    /// the texts of `kit` give. `None` offers no formats for data.
    fn export_sheet(&self, zone: &Zone, kit: &Kit) -> Option<Sheet>;

    /// Says that a picture is being made, or no more. A view that builds only what is in its window
    /// builds everything meanwhile; the others need not listen. A list of Rune's virtual rows
    /// comes whole by itself.
    fn export_whole(&self, whole: bool) {
        let _ = whole;
    }
}

/// A finished file in memory. The host asks where it goes and writes it.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ExportFile {
    /// The name with its ending, without characters that a file system refuses.
    pub name: String,
    /// Its format.
    pub format: ExportFormat,
    /// Its content.
    pub bytes: Vec<u8>,
}

impl std::fmt::Debug for ExportFile {
    /// Without the content, which is data of the host (`RKA-060`).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ExportFile({:?}, {} bytes)",
            self.format,
            self.bytes.len()
        )
    }
}

/// Why there is no file.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ExportFailure {
    /// The view could not be drawn, its drawing holds too much, or the view was gone before.
    Drawing,
    /// The data or the picture is larger than a file may be.
    Limit(ModelError),
}

#[derive(Clone, Debug)]
struct Job {
    key: String,
    format: ExportFormat,
    title: String,
}

/// What belongs above the content of the window until [`Exporter::layer`] takes it.
#[derive(Clone, Default)]
struct Above {
    parts: Rc<RefCell<Vec<El>>>,
    /// Whether the view whose picture is being made was built since the last layer.
    copied: Rc<Cell<bool>>,
}

impl std::fmt::Debug for Above {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Above({})", self.parts.borrow().len())
    }
}

/// Which view shows its formats and which file is being made. The host keeps one for a window, for
/// all its views.
#[derive(Clone, Debug)]
pub struct ExportState {
    stage: PictureState,
    open: Option<String>,
    size: [f32; 2],
    job: Option<Job>,
    above: Above,
}

impl Default for ExportState {
    fn default() -> ExportState {
        ExportState::new("export")
    }
}

impl ExportState {
    /// Nothing is open and nothing is made. The key is that of the hidden element for pictures.
    pub fn new(key: impl Into<String>) -> ExportState {
        ExportState {
            stage: PictureState::new(key),
            open: None,
            size: [0.0; 2],
            job: None,
            above: Above::default(),
        }
    }

    /// Whether a picture is being made.
    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    /// Closes the choice of formats and gives up the picture that is being made.
    pub fn cancel(&mut self) {
        self.open = None;
        self.job = None;
        let _ = self.stage.cancel();
    }
}

type Report<S> = Rc<dyn Fn(&mut S, Result<ExportFile, ExportFailure>, &mut Tx)>;

/// Gives views their export. One value serves all views of a window; [`Exporter::enabled`] turns it
/// off for one or for all.
#[must_use = "attach gives a view its export"]
pub struct Exporter<S> {
    get: fn(&S) -> &ExportState,
    get_mut: fn(&mut S) -> &mut ExportState,
    report: Option<Report<S>>,
    formats: Rc<[ExportFormat]>,
    zone: Zone,
    title: Option<String>,
    enabled: bool,
}

impl<S> Clone for Exporter<S> {
    fn clone(&self) -> Self {
        Exporter {
            get: self.get,
            get_mut: self.get_mut,
            report: self.report.clone(),
            formats: Rc::clone(&self.formats),
            zone: self.zone.clone(),
            title: self.title.clone(),
            enabled: self.enabled,
        }
    }
}

impl<S: 'static> Exporter<S> {
    /// The export whose state `get` and `get_mut` find: CSV, Excel, PNG, SVG and PDF, with times in
    /// UTC.
    pub fn new(
        get: fn(&S) -> &ExportState,
        get_mut: fn(&mut S) -> &mut ExportState,
    ) -> Exporter<S> {
        Exporter {
            get,
            get_mut,
            report: None,
            formats: Rc::new(FORMATS),
            zone: Zone::utc(),
            title: None,
            enabled: true,
        }
    }

    /// Reports each finished file, or why there is none.
    pub fn on_file(
        mut self,
        f: impl Fn(&mut S, Result<ExportFile, ExportFailure>, &mut Tx) + 'static,
    ) -> Self {
        self.report = Some(Rc::new(f));
        self
    }

    /// The formats, in the order of the menu.
    pub fn formats(mut self, formats: &[ExportFormat]) -> Self {
        self.formats = formats.into();
        self
    }

    /// The title in the files and of their names, instead of the one that the view has.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The clock of the times in the data. Plans and calendars have one of their own.
    pub fn zone(mut self, zone: Zone) -> Self {
        self.zone = zone;
        self
    }

    /// Without it, [`Exporter::attach`] gives the view back as it is.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The view with a button that opens the choice of formats: in its toolbar, or above it in a
    /// line of its own where it has none. `key` names it within the window, `of` finds the state
    /// whose data the files hold.
    ///
    /// The picture shows the view as it stands, in its size and look, but without its toolbars.
    pub fn attach<T: Exportable + 'static>(
        &self,
        s: &S,
        kit: &Kit,
        key: &str,
        of: impl Fn(&S) -> &T + 'static,
        mut view: El,
    ) -> El {
        let state = (self.get)(s);
        let job = state.job.as_ref().filter(|job| job.key == key);
        if !self.enabled {
            if job.is_some() || state.job.is_none() {
                of(s).export_whole(false);
            }
            return view;
        }
        if let Some(job) = job {
            self.copy(state, kit, job, &view);
        } else if state.job.is_none() {
            of(s).export_whole(false);
        }
        let open = state.open.as_deref() == Some(key);
        let button = self.button(state, kit, key, open, of);
        into_toolbar(&mut view, button, |button| {
            row()
                .key("export-line")
                .self_stretch()
                .justify_end()
                .child(button)
        });
        if !open {
            return view;
        }
        // It is new when the menu opens, so its size is reported.
        let get_mut = self.get_mut;
        let measure = col()
            .key("export-size")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                get_mut(s).size = [width, height];
            });
        view.child(measure.a11y_hidden())
    }

    /// The menus and the hidden copy of the view whose picture is being made, for the layer above
    /// the content of the window. Call it after all views are built.
    pub fn layer(&self, s: &S) -> Vec<El> {
        let state = (self.get)(s);
        let mut parts = state.above.parts.take();
        let copied = state.above.copied.replace(false);
        if let Some(request) = state.stage.asked().filter(|_| !copied) {
            parts.push(self.lost(request));
        }
        parts
    }

    /// Gives up a picture whose view is gone, as nobody else would end it.
    fn lost(&self, request: RequestId) -> El {
        let own = self.clone();
        // It is new, so its layout is reported.
        col()
            .key(format!("export-lost/{}", request.0))
            .absolute(-2.0, -2.0)
            .size(1.0, 1.0)
            .a11y_hidden()
            .on_layout_tx(move |s: &mut S, _, tx| {
                let state = (own.get_mut)(s);
                if state.stage.asked() == Some(request) {
                    state.cancel();
                    own.send(s, Err(ExportFailure::Drawing), tx);
                }
            })
    }

    fn button<T: Exportable + 'static>(
        &self,
        state: &ExportState,
        kit: &Kit,
        key: &str,
        open: bool,
        of: impl Fn(&S) -> &T + 'static,
    ) -> El {
        let messages = kit.ext::<ExportMessages>();
        let get_mut = self.get_mut;
        let name = key.to_owned();
        let trigger = IconButton::new(&SAVE)
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .help(messages.export.clone())
            .press_on_return(true)
            .disabled(state.is_busy())
            .on_press(rune::TxHandler::new(move |s: &mut S, _: &mut Tx| {
                let state = get_mut(s);
                let open = state.open.as_ref() == Some(&name);
                state.open = (!open).then(|| name.clone());
            }))
            .build(kit)
            .key(format!("{key}/export-button"))
            .label(messages.export.clone());
        let mut menu = Menu::new(format!("{key}/export"))
            .label(messages.export.clone())
            .trigger(trigger)
            .placement(Placement::BottomEnd)
            .open(open)
            .on_close(move |s: &mut S| get_mut(s).open = None);
        if open {
            let of: Rc<dyn Fn(&S) -> &T> = Rc::new(of);
            for format in self.formats.iter().copied() {
                let (own, key, kit) = (self.clone(), key.to_owned(), kit.clone());
                let of = Rc::clone(&of);
                let words = format.name(&messages);
                menu = menu.item(
                    MenuItem::new(words)
                        .key(format.extension())
                        .a11y_label(fill(&messages.export_as, &[("format", words)]))
                        .on_select_tx(move |s: &mut S, tx| {
                            own.start(s, &kit, &key, format, &*of, tx);
                        }),
                );
            }
        }
        menu.build(kit, &mut state.above.parts.borrow_mut())
    }

    /// Makes the file at once, or asks for the picture that it needs.
    fn start<T: Exportable>(
        &self,
        s: &mut S,
        kit: &Kit,
        key: &str,
        format: ExportFormat,
        of: &dyn Fn(&S) -> &T,
        tx: &mut Tx,
    ) {
        let subject = of(s);
        let title = self.title.clone();
        let title = title.unwrap_or_else(|| subject.export_name(kit));
        let data = matches!(
            format,
            ExportFormat::Csv | ExportFormat::Tsv | ExportFormat::Excel
        );
        let sheet = data
            .then(|| subject.export_sheet(&self.zone, kit))
            .flatten();
        let state = (self.get_mut)(s);
        state.open = None;
        if let Some(sheet) = sheet {
            let file = written(&sheet, format).map(|bytes| finished(&title, format, bytes));
            self.send(s, file.map_err(ExportFailure::Limit), tx);
            return;
        }
        let margin = 2.0 * measures(kit).space.group;
        let size = state.size.map(|side| side + margin);
        let lines = format != ExportFormat::Png;
        let asked = state.stage.request_view(size, margin / 2.0, lines);
        match asked {
            Ok(_) => {
                state.job = Some(Job {
                    key: key.to_owned(),
                    format,
                    title,
                });
                of(s).export_whole(true);
                let words = kit.ext::<ExportMessages>().exporting.clone();
                tx.announce(words, LiveRegion::Polite);
            }
            Err(error) => self.send(s, Err(ExportFailure::Limit(error)), tx),
        }
    }

    /// Puts a copy of the view beside the window, of which the picture is taken.
    fn copy(&self, state: &ExportState, kit: &Kit, job: &Job, view: &El) {
        let own = self.clone();
        let Job { format, title, .. } = job.clone();
        let get_mut = self.get_mut;
        let margin = measures(kit).space.group;
        let stage = PictureStage::new(move |s: &mut S| &mut get_mut(s).stage)
            .on_picture(move |s: &mut S, event, tx| {
                get_mut(s).job = None;
                let bytes = match event {
                    PictureEvent::Ready {
                        picture, per_point, ..
                    } => Some(picture.png(per_point)),
                    PictureEvent::Drawn { drawing, .. } if format == ExportFormat::Svg => {
                        Some(drawing.svg(&title))
                    }
                    PictureEvent::Drawn { drawing, .. } => {
                        let mut pdf = PdfWriter::new(title.clone());
                        let added = pdf.add_drawing(&drawing);
                        added.ok().and_then(|()| pdf.finish())
                    }
                    PictureEvent::Failed { .. } => None,
                };
                let file = bytes.map(|bytes| finished(&title, format, bytes));
                own.send(s, file.ok_or(ExportFailure::Drawing), tx);
            })
            .build(&state.stage, kit, |_| {
                let Copied(copy) = copied(view, "export-copy");
                let copy = copy.w_full().h_full();
                col().w_full().h_full().padding(margin).child(copy)
            });
        state.above.parts.borrow_mut().extend(stage);
        state.above.copied.set(true);
    }

    fn send(&self, s: &mut S, file: Result<ExportFile, ExportFailure>, tx: &mut Tx) {
        if let Some(report) = &self.report {
            report(s, file, tx);
        }
    }
}

/// A sheet as the bytes of a file.
fn written(sheet: &Sheet, format: ExportFormat) -> Result<Vec<u8>, ModelError> {
    let delimiter = match format {
        ExportFormat::Excel => {
            return workbook(std::slice::from_ref(sheet), WorkbookLimits::default());
        }
        ExportFormat::Tsv => Delimiter::Tsv,
        _ => Delimiter::Csv,
    };
    // Excel shows letters such as ä right only behind a byte order mark.
    let text = sheet.text(delimiter, WriteOptions::default());
    Ok(format!("\u{feff}{text}").into_bytes())
}

fn finished(title: &str, format: ExportFormat, bytes: Vec<u8>) -> ExportFile {
    // Windows refuses these, and a point at the start hides a file elsewhere.
    let plain = |c: char| {
        if c.is_control() || r#"/\:*?"<>|"#.contains(c) {
            ' '
        } else {
            c
        }
    };
    let name: String = title.chars().map(plain).take(NAME).collect();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = &name[..name.floor_char_boundary(NAME_BYTES)];
    let name = name.trim_matches(['.', ' ']);
    let name = if name.is_empty() { "export" } else { name };
    ExportFile {
        name: format!("{name}.{}", format.extension()),
        format,
        bytes,
    }
}
