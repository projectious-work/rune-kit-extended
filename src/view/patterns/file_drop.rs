//! `FileDrop`: a place to drop files, and a button that asks for a file dialog
//! (`advanced-inputs`). It opens and reads no file (`RKA-055`): it hands Rune's handles to the
//! host.

use crate::view::tokens::Readable;
use std::fmt;
use std::rc::Rc;

use rune::{El, FileDialogOptions, FileHandle, LiveRegion, Tx, TxHandler, col, text};
use rune_kit::{Button, Kit};

use super::field_frame::{Frame, frame_setters};
use crate::model::form::{FileInfo, FileRefusal, FileRules};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::measures;

/// What one drop place remembers: whether files are over it, and what it refused last. The host
/// keeps it. Its debug output names no file.
#[derive(Clone, Default)]
pub struct FileDropState {
    over: bool,
    refused: Vec<(String, FileRefusal)>,
}

impl fmt::Debug for FileDropState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileDropState")
            .field("over", &self.over)
            .field("refused", &self.refused.len())
            .finish()
    }
}

impl FileDropState {
    /// Whether files are dragged over the place.
    pub fn is_over(&self) -> bool {
        self.over
    }

    /// The files that were refused last, each with its reason.
    pub fn refused(&self) -> &[(String, FileRefusal)] {
        &self.refused
    }

    /// Checks offered files and gives the event to report, or `None` if none is accepted. The
    /// component calls it for dropped files; the host calls it with what its file dialog gave.
    /// `held` is how many files the host holds already. The size of a file is asked for only if
    /// the rules limit it.
    pub fn offer(
        &mut self,
        rules: &FileRules,
        held: usize,
        files: &[FileHandle],
    ) -> Option<FileDropEvent> {
        self.over = false;
        let infos: Vec<FileInfo> = files
            .iter()
            .map(|file| FileInfo {
                name: file.name().to_string(),
                size: rules.max_size.and_then(|_| file.size()),
            })
            .collect();
        let check = rules.check(&infos, held);
        self.refused = check
            .refused
            .iter()
            .map(|&(at, refusal)| (infos[at].name.clone(), refusal))
            .collect();
        let accepted: Vec<FileHandle> =
            check.accepted.iter().map(|&at| files[at].clone()).collect();
        (!accepted.is_empty()).then(|| FileDropEvent::Files {
            accepted,
            refused: self.refused.clone(),
        })
    }
}

/// What the user did.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum FileDropEvent {
    /// Dropped or chose files that the rules accept. The host reads them.
    Files {
        /// Rune's handles of the accepted files.
        accepted: Vec<FileHandle>,
        /// The names of the refused files of the same action, with their reasons.
        refused: Vec<(String, FileRefusal)>,
    },
    /// Asked for a file dialog. The host opens one, for example with `Tx::pick_files` and
    /// [`FileDrop::dialog_options`], and hands the answer to [`FileDropState::offer`].
    Browse,
}

type Handler<S> = Rc<dyn Fn(&mut S, FileDropEvent, &mut Tx)>;

/// Connects the place to the host, whose type the component does not name.
trait Wire {
    fn zone(&self, zone: El, parts: Parts) -> El;
    fn browse(&self, button: Button) -> Button;
}

struct Parts {
    rules: Rc<FileRules>,
    held: usize,
    messages: Rc<Messages>,
}

struct Host<S> {
    state: fn(&mut S) -> &mut FileDropState,
    handler: Handler<S>,
}

impl<S: 'static> Wire for Host<S> {
    fn zone(&self, zone: El, parts: Parts) -> El {
        let (state, hover, handler) = (self.state, self.state, Rc::clone(&self.handler));
        zone.on_drop_file_handles(move |s: &mut S, files, tx| {
            let event = state(s).offer(&parts.rules, parts.held, files);
            for (name, refusal) in state(s).refused() {
                let said = refusal_text(&parts.messages, name, *refusal);
                tx.announce(said, LiveRegion::Polite);
            }
            if let Some(event) = event {
                handler(s, event, tx);
            }
        })
        .on_drop_hover(move |s: &mut S, over, _| hover(s).over = over)
    }

    fn browse(&self, button: Button) -> Button {
        let handler = Rc::clone(&self.handler);
        button.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            handler(s, FileDropEvent::Browse, tx);
        }))
    }
}

/// A place to drop files.
///
/// ```
/// # use rune_kit_extended::model::form::FileRules;
/// # use rune_kit_extended::view::patterns::{FileDrop, FileDropEvent, FileDropState};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     drop: FileDropState,
///     files: Vec<String>,
/// }
/// let rules = FileRules { extensions: vec!["csv".into()], ..FileRules::default() };
/// let app = App { drop: FileDropState::default(), files: Vec::new() };
/// let element = FileDrop::new("import", "Import", &app.drop, &rules)
///     .on_event(
///         |app: &mut App| &mut app.drop,
///         |app, event, _| match event {
///             FileDropEvent::Files { accepted, .. } => {
///                 app.files.extend(accepted.iter().map(|f| f.name().to_string()));
///             }
///             // Open a dialog here.
///             FileDropEvent::Browse => {}
///             _ => {}
///         },
///     )
///     .build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct FileDrop<'a> {
    frame: Frame,
    state: &'a FileDropState,
    rules: &'a FileRules,
    held: usize,
    wire: Option<Box<dyn Wire>>,
}

impl<'a> FileDrop<'a> {
    /// A place with this label.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: &'a FileDropState,
        rules: &'a FileRules,
    ) -> FileDrop<'a> {
        FileDrop {
            frame: Frame::new(key, label),
            state,
            rules,
            held: 0,
            wire: None,
        }
    }

    frame_setters!();

    /// How many files the host holds already; they count against the limit of files.
    pub fn held(mut self, files: usize) -> Self {
        self.held = files;
        self
    }

    /// Options for a file dialog with the endings of the rules.
    pub fn dialog_options(rules: &FileRules, title: impl Into<String>) -> FileDialogOptions {
        let options = FileDialogOptions {
            title: title.into(),
            ..FileDialogOptions::default()
        };
        if rules.extensions.is_empty() {
            return options;
        }
        let endings: Vec<&str> = rules
            .extensions
            .iter()
            .map(|e| e.trim_start_matches('.'))
            .collect();
        options.filter(endings.join(", "), &endings)
    }

    /// Reports what the user does; `state` finds the [`FileDropState`] in the host. Without it
    /// the place is disabled.
    pub fn on_event<S: 'static>(
        mut self,
        state: fn(&mut S) -> &mut FileDropState,
        handler: impl Fn(&mut S, FileDropEvent, &mut Tx) + 'static,
    ) -> Self {
        self.wire = Some(Box::new(Host {
            state,
            handler: Rc::new(handler),
        }));
        self
    }

    /// The element.
    pub fn build(mut self, kit: &Kit) -> El {
        let messages = Rc::new(kit.ext::<Messages>().into_owned());
        let wire = self.wire.take().filter(|_| !self.frame.disabled);
        let own = self.state.refused.iter();
        let own: Vec<_> = own
            .map(|(name, refusal)| refusal_text(&messages, name, *refusal))
            .collect();
        let own = (!own.is_empty()).then(|| own.join("\n"));
        let zone = self.zone(kit, &messages, wire.as_deref());
        let zone = match wire {
            Some(wire) => wire.zone(
                zone,
                Parts {
                    rules: Rc::new(self.rules.clone()),
                    held: self.held,
                    messages: Rc::clone(&messages),
                },
            ),
            None => zone,
        };
        self.frame.wrap(kit, &messages, own, zone)
    }

    fn zone(&self, kit: &Kit, messages: &Messages, wire: Option<&dyn Wire>) -> El {
        let layout = measures(kit);
        let over = self.state.over && wire.is_some();
        let said = if over {
            &messages.file_drop_over
        } else {
            &messages.file_drop
        };
        let key = &self.frame.key;
        let button = Button::new(messages.file_browse.clone()).press_on_return(true);
        let button = match wire {
            Some(wire) => wire.browse(button),
            None => button.disabled(true),
        };
        let mut zone = col()
            .key(format!("{key}/zone"))
            .role("group")
            .label(self.frame.label.clone())
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .padding(layout.space.section)
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .child(
                text(said.clone())
                    .readable(kit)
                    .font(kit.ty.body)
                    .color(kit.c.text_base),
            )
            .child(button.build(kit).key(format!("{key}/browse")));
        if !self.rules.extensions.is_empty() {
            let endings = self.rules.extensions.join(", ");
            let endings = fill(&messages.file_endings, &[("endings", &endings)]);
            zone = zone.child(
                text(endings)
                    .readable(kit)
                    .font(kit.ty.small)
                    .color(kit.c.text_muted),
            );
        }
        if over {
            // The edge and the text change, not the color alone.
            zone = zone
                .fill(kit.c.hover)
                .border(layout.shape.line_strong, kit.c.icon_accent);
        }
        zone
    }
}

/// A limit of bytes in the largest unit that says it exactly.
fn size_text(messages: &Messages, bytes: u64) -> String {
    let (template, count) = if bytes >= 1_000_000 && bytes.is_multiple_of(1_000_000) {
        (&messages.file_megabytes, bytes / 1_000_000)
    } else if bytes >= 1_000 && bytes.is_multiple_of(1_000) {
        (&messages.file_kilobytes, bytes / 1_000)
    } else {
        (&messages.file_bytes, bytes)
    };
    fill(template, &[("count", &count.to_string())])
}

fn refusal_text(messages: &Messages, name: &str, refusal: FileRefusal) -> String {
    let with_max = |template: &str, max: &str| fill(template, &[("name", name), ("max", max)]);
    match refusal {
        FileRefusal::Ending => fill(&messages.file_ending, &[("name", name)]),
        FileRefusal::TooLarge(max) => with_max(&messages.file_too_large, &size_text(messages, max)),
        FileRefusal::SizeUnknown => fill(&messages.file_size_unknown, &[("name", name)]),
        FileRefusal::TooMany(max) => with_max(&messages.file_too_many, &max.to_string()),
    }
}

/// The story: a place that refused a file.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_files(kit: &Kit) -> El {
    let rules = FileRules {
        extensions: vec!["csv".into()],
        ..FileRules::default()
    };
    let state = FileDropState {
        over: false,
        refused: vec![("photo.png".into(), FileRefusal::Ending)],
    };
    FileDrop::new("files", "Import", &state, &rules)
        .on_event(|s: &mut FileDropState| s, |_, _, _| {})
        .build(kit)
        .inert()
}
