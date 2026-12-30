//! `CanvasSlidesMessages`: the texts of presentations, of the overview map and of the contents of a
//! canvas.

use rune_kit::{Kit, KitExt};

use super::fill;

/// The texts of the presentation, the list of slides, the overview map and the contents of a canvas, in
/// English by default. The `Kit` carries them, so a host replaces them once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanvasSlidesMessages {
    /// The name of the list of slides.
    pub slides: String,
    /// Says that there is no slide yet, and how to get one.
    pub no_slides: String,
    /// More about it.
    pub no_slides_detail: String,
    /// The name of a slide without one; knows `{number}`.
    pub unnamed: String,
    /// The mark of a slide that presentations leave out.
    pub left_out: String,
    /// The mark of a slide with notes.
    pub has_notes: String,
    /// The button that starts a presentation at the first slide.
    pub present: String,
    /// The button that starts a presentation at the chosen slide.
    pub present_here: String,
    /// The button that moves a slide towards the start.
    pub move_up: String,
    /// The button that moves a slide towards the end.
    pub move_down: String,
    /// The button that leaves a slide out of presentations.
    pub leave_out: String,
    /// The button that takes it in again.
    pub take_in: String,
    /// The name of the notes of the speaker.
    pub notes: String,
    /// Shown where a slide has no notes.
    pub no_notes: String,
    /// Says where a slide went; knows `{name}`, `{number}` and `{count}`.
    pub moved: String,
    /// The role of a presentation, for a screen reader.
    pub presentation: String,
    /// Which slide shows; knows `{number}` and `{count}`.
    pub place: String,
    /// The same with its name; knows `{number}`, `{count}` and `{name}`.
    pub shows: String,
    /// The button to the slide before.
    pub back: String,
    /// The button to the next slide.
    pub next: String,
    /// The switch of the pointer to show things with.
    pub laser: String,
    /// The button that fills the screen, or gives it back.
    pub full_screen: String,
    /// The button that ends a presentation.
    pub end: String,
    /// The heading of the next slide, beside the notes.
    pub coming: String,
    /// Shown in place of the next slide after the last one.
    pub last: String,
    /// The name of the overview map.
    pub overview: String,
    /// How to use it with keys, for a screen reader.
    pub overview_keys: String,
    /// The name of the list of all that stands on the canvas.
    pub contents: String,
    /// Shown in place of the list for a canvas with nothing on it.
    pub nothing: String,
    /// The name of an element with its text; knows `{kind}` and `{name}`.
    pub named: String,
    /// A line between two elements; knows `{line}`, `{from}` and `{to}`.
    pub between: String,
    /// A line of which only the start is known; knows `{line}` and `{from}`.
    pub from: String,
    /// A line of which only the end is known; knows `{line}` and `{to}`.
    pub to: String,
    /// Several lines drawn by hand; knows `{count}`.
    pub pen_lines: String,
    /// The names of the kinds of elements: frame, rectangle, diamond, ellipse, other shape, line, arrow,
    /// line drawn by hand, text, picture, note, card, table, records, mind map and view of the host.
    pub kinds: [String; 16],
}

impl Default for CanvasSlidesMessages {
    fn default() -> CanvasSlidesMessages {
        CanvasSlidesMessages {
            slides: "Slides".into(),
            no_slides: "No slides yet".into(),
            no_slides_detail: "Each frame on the canvas is a slide.".into(),
            unnamed: "Slide {number}".into(),
            left_out: "Left out".into(),
            has_notes: "Notes".into(),
            present: "Present".into(),
            present_here: "Present from here".into(),
            move_up: "Move up".into(),
            move_down: "Move down".into(),
            leave_out: "Leave out".into(),
            take_in: "Take in".into(),
            notes: "Speaker notes".into(),
            no_notes: "No notes for this slide.".into(),
            moved: "{name} is now slide {number} of {count}".into(),
            presentation: "Presentation".into(),
            place: "{number} of {count}".into(),
            shows: "Slide {number} of {count}: {name}".into(),
            back: "Previous slide".into(),
            next: "Next slide".into(),
            laser: "Laser pointer".into(),
            full_screen: "Full screen".into(),
            end: "End presentation".into(),
            coming: "Next".into(),
            last: "This is the last slide.".into(),
            overview: "Overview map".into(),
            overview_keys: "The arrow keys move the view.".into(),
            contents: "Contents".into(),
            nothing: "The canvas is empty".into(),
            named: "{kind}: {name}".into(),
            between: "{line}, from {from} to {to}".into(),
            from: "{line}, from {from}".into(),
            to: "{line}, to {to}".into(),
            pen_lines: "Drawing of {count} lines".into(),
            kinds: [
                "Frame",
                "Rectangle",
                "Diamond",
                "Ellipse",
                "Shape",
                "Line",
                "Arrow",
                "Drawing",
                "Text",
                "Picture",
                "Note",
                "Card",
                "Table",
                "Records",
                "Mind map",
                "View",
            ]
            .map(Into::into),
        }
    }
}

impl CanvasSlidesMessages {
    /// The name of the slide at a place, counted from 0.
    pub(crate) fn slide(&self, name: &str, at: usize) -> String {
        if name.is_empty() {
            fill(&self.unnamed, &[("number", &(at + 1).to_string())])
        } else {
            name.to_owned()
        }
    }

    /// `text` with a place, counted from 0, among so many.
    pub(crate) fn at(&self, text: &str, at: usize, count: usize, name: &str) -> String {
        let (number, count) = ((at + 1).to_string(), count.to_string());
        fill(
            text,
            &[("number", &number), ("count", &count), ("name", name)],
        )
    }
}

impl KitExt for CanvasSlidesMessages {
    fn derive(_: &Kit) -> CanvasSlidesMessages {
        CanvasSlidesMessages::default()
    }
}
