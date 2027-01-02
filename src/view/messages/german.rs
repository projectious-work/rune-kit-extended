//! German texts and conventions for everything that the library shows (`german-texts`).
//!
//! [`german`] turns a kit to German at once. The parts stand open, too, so that a host can replace
//! single texts: `Messages { form_submit: "Senden".into(), ..Messages::german() }`.

use rune_kit::Kit;

#[cfg(feature = "pseudocode")]
use super::AlgorithmMessages;
#[cfg(feature = "ai-conversation")]
use super::AssistantMessages;
#[cfg(feature = "citations")]
use super::BibliographyMessages;
#[cfg(feature = "biology-base")]
use super::BiologyMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasCreateMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasLibraryMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasLookMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasMindMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasNoteMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasPokerMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasPresenceMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasRecordsMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasRemarkMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasSlidesMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasTableMessages;
#[cfg(feature = "free-canvas")]
use super::CanvasVoteMessages;
#[cfg(feature = "charts-base")]
use super::ChartMessages;
#[cfg(feature = "chemical-formulas")]
use super::ChemistryMessages;
#[cfg(feature = "chess-board")]
use super::ChessMessages;
#[cfg(feature = "chord-sheets")]
use super::ChordMessages;
#[cfg(any(feature = "free-canvas", feature = "editors-base"))]
use super::CommentMessages;
#[cfg(feature = "drawings-base")]
use super::DrawingMessages;
#[cfg(feature = "editors-base")]
use super::EditorMessages;
#[cfg(feature = "file-export")]
use super::ExportMessages;
#[cfg(feature = "node-editor-base")]
use super::GraphMessages;
#[cfg(feature = "data-grid-base")]
use super::GridTexts;
#[cfg(any(feature = "patterns-base", feature = "planning-base"))]
use super::Locale;
#[cfg(feature = "map-view")]
use super::MapMessages;
use super::Messages;
#[cfg(feature = "patterns-base")]
use super::MobileMessages;
#[cfg(feature = "charts-base")]
use super::MoveMessages;
#[cfg(feature = "operations-base")]
use super::OperationsMessages;
#[cfg(feature = "print-view")]
use super::PrintMessages;
#[cfg(any(feature = "document-reader", feature = "print-view"))]
use super::ReferenceMessages;
#[cfg(feature = "scheduling-base")]
use super::ScheduleMessages;
#[cfg(feature = "workbench-base")]
use super::WorkbenchMessages;
#[cfg(feature = "patterns-base")]
use super::{DateStyle, InputMessages};
#[cfg(feature = "viewers-base")]
use super::{FileManagerMessages, ViewerMessages};
#[cfg(feature = "charts-special-base")]
use super::{FunctionMessages, SpecialMessages};
#[cfg(feature = "planning-base")]
use super::{
    GanttDetailMessages, NetworkEditMessages, PlanEditMessages, PlanWorkMessages,
    PortfolioEditMessages, PortfolioMessages,
};
#[cfg(feature = "formulas")]
use super::{MathInputMessages, MathMessages};
#[cfg(feature = "patterns-base")]
use super::{NotationMessages, PeopleMessages, SourceMessages, SwimlaneMessages};
#[cfg(feature = "notices-base")]
use super::{NoticeMessages, TourMessages};

/// Gives types of texts a function with the German ones. It lists each field and has no default to
/// fall back to, so the compiler names each field that has no German text yet.
#[cfg(feature = "patterns-base")]
macro_rules! german_texts {
    ($name:ident { $($field:ident: $text:literal,)+ }) => {
        impl $name {
            /// The same texts in German.
            pub fn german() -> $name {
                $name {
                    $($field: $text.into(),)+
                }
            }
        }
    };
}

#[cfg(feature = "ai-conversation")]
mod assistant;
#[cfg(feature = "citations")]
mod bibliography;
#[cfg(feature = "biology-base")]
mod biology;
#[cfg(feature = "patterns-base")]
mod board;
#[cfg(feature = "free-canvas")]
mod canvas;
#[cfg(feature = "free-canvas")]
mod canvas_create;
#[cfg(feature = "free-canvas")]
mod canvas_library;
#[cfg(feature = "free-canvas")]
mod canvas_look;
#[cfg(feature = "free-canvas")]
mod canvas_mind;
#[cfg(feature = "free-canvas")]
mod canvas_notes;
#[cfg(feature = "free-canvas")]
mod canvas_poker;
#[cfg(feature = "free-canvas")]
mod canvas_presence;
#[cfg(feature = "free-canvas")]
mod canvas_records;
#[cfg(feature = "free-canvas")]
mod canvas_remarks;
#[cfg(feature = "free-canvas")]
mod canvas_slides;
#[cfg(feature = "free-canvas")]
mod canvas_table;
#[cfg(feature = "free-canvas")]
mod canvas_votes;
#[cfg(feature = "charts-base")]
mod charts;
#[cfg(feature = "chemical-formulas")]
mod chemistry;
#[cfg(feature = "chess-board")]
mod chess;
#[cfg(feature = "chord-sheets")]
mod chords;
#[cfg(any(feature = "free-canvas", feature = "editors-base"))]
mod comments;
#[cfg(feature = "editors-base")]
mod editor;
#[cfg(feature = "file-export")]
mod export;
#[cfg(feature = "data-grid-base")]
mod grid;
mod labels;
mod library;
#[cfg(feature = "map-view")]
mod map;
#[cfg(feature = "formulas")]
mod math_input;
#[cfg(feature = "patterns-base")]
mod mobile;
#[cfg(feature = "charts-base")]
mod moves;
#[cfg(feature = "notices-base")]
mod notices;
#[cfg(feature = "operations-base")]
mod operations;
#[cfg(feature = "patterns-base")]
mod people;
#[cfg(feature = "planning-base")]
mod planning;
#[cfg(any(feature = "document-reader", feature = "print-view"))]
mod references;
#[cfg(feature = "scheduling-base")]
mod schedule;
#[cfg(feature = "patterns-base")]
mod source;
#[cfg(feature = "charts-special-base")]
mod special;
#[cfg(feature = "notices-base")]
mod tour;
#[cfg(feature = "viewers-base")]
mod viewers;
#[cfg(feature = "workbench-base")]
mod workbench;

pub use labels::german_label;

impl Messages {
    /// The same texts in German.
    pub fn german() -> Messages {
        library::texts()
    }
}

#[cfg(any(feature = "patterns-base", feature = "planning-base"))]
impl Locale {
    /// The conventions of German: `1.234,50`, and weeks from Monday.
    pub fn german() -> Locale {
        Locale::default().decimal(',').group(Some('.'))
    }
}

/// The kit with German texts, numbers and dates in every component of the library. What the host
/// set in the kit before for these types is replaced; what it sets afterwards counts.
///
/// The few words that Rune itself shows, such as the menu of a text field, belong to the whole
/// program and not to a kit; [`german_label`] has them.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::messages::{Messages, german, german_label};
/// let kit = german(Kit::neutral(false));
/// assert_eq!(kit.ext::<Messages>().loading, "Wird geladen");
/// rune::set_labels(german_label);
/// ```
#[must_use]
pub fn german(kit: Kit) -> Kit {
    let kit = kit.with_ext(Messages::german());
    #[cfg(any(feature = "patterns-base", feature = "planning-base"))]
    let kit = kit.with_ext(Locale::german());
    #[cfg(feature = "patterns-base")]
    let kit = kit
        .with_ext(InputMessages::german())
        .with_ext(DateStyle::german());
    #[cfg(feature = "workbench-base")]
    let kit = kit.with_ext(WorkbenchMessages::german());
    #[cfg(feature = "free-canvas")]
    let kit = kit.with_ext(CanvasLookMessages::german());
    #[cfg(feature = "ai-conversation")]
    let kit = kit.with_ext(AssistantMessages::german());
    #[cfg(feature = "patterns-base")]
    let kit = kit
        .with_ext(PeopleMessages::german())
        .with_ext(SourceMessages::german())
        .with_ext(NotationMessages::german())
        .with_ext(SwimlaneMessages::german())
        .with_ext(MobileMessages::german());
    #[cfg(feature = "biology-base")]
    let kit = kit.with_ext(BiologyMessages::german());
    #[cfg(feature = "free-canvas")]
    let kit = kit
        .with_ext(CanvasMessages::german())
        .with_ext(CanvasTableMessages::german())
        .with_ext(CanvasPokerMessages::german())
        .with_ext(CanvasVoteMessages::german())
        .with_ext(CanvasRecordsMessages::german())
        .with_ext(CanvasSlidesMessages::german())
        .with_ext(CanvasMindMessages::german())
        .with_ext(CanvasRemarkMessages::german())
        .with_ext(CommentMessages::german())
        .with_ext(CanvasNoteMessages::german())
        .with_ext(CanvasCreateMessages::german())
        .with_ext(CanvasLibraryMessages::german())
        .with_ext(CanvasPresenceMessages::german())
        .with_ext(crate::model::canvas::TemplateWords::german());
    #[cfg(feature = "charts-base")]
    let kit = kit
        .with_ext(ChartMessages::german())
        .with_ext(MoveMessages::german());
    #[cfg(feature = "chess-board")]
    let kit = kit.with_ext(ChessMessages::german());
    #[cfg(feature = "citations")]
    let kit = kit.with_ext(BibliographyMessages::german());
    #[cfg(feature = "chemical-formulas")]
    let kit = kit.with_ext(ChemistryMessages::german());
    #[cfg(feature = "editors-base")]
    let kit = kit
        .with_ext(CommentMessages::german())
        .with_ext(EditorMessages::german());
    #[cfg(feature = "file-export")]
    let kit = kit.with_ext(ExportMessages::german());
    #[cfg(feature = "data-grid-base")]
    let kit = kit.with_ext(GridTexts::german());
    #[cfg(feature = "map-view")]
    let kit = kit.with_ext(MapMessages::german());
    #[cfg(feature = "pseudocode")]
    let kit = kit.with_ext(AlgorithmMessages::german());
    #[cfg(feature = "chord-sheets")]
    let kit = kit.with_ext(ChordMessages::german());
    #[cfg(feature = "formulas")]
    let kit = kit
        .with_ext(MathInputMessages::german())
        .with_ext(MathMessages::german());
    #[cfg(feature = "notices-base")]
    let kit = kit
        .with_ext(NoticeMessages::german())
        .with_ext(TourMessages::german());
    #[cfg(feature = "operations-base")]
    let kit = kit.with_ext(OperationsMessages::german());
    #[cfg(feature = "planning-base")]
    let kit = kit
        .with_ext(GanttDetailMessages::german())
        .with_ext(PlanEditMessages::german())
        .with_ext(PlanWorkMessages::german())
        .with_ext(NetworkEditMessages::german())
        .with_ext(PortfolioEditMessages::german())
        .with_ext(PortfolioMessages::german());
    #[cfg(feature = "scheduling-base")]
    let kit = kit.with_ext(ScheduleMessages::german());
    #[cfg(feature = "charts-special-base")]
    let kit = kit
        .with_ext(SpecialMessages::german())
        .with_ext(FunctionMessages::german());
    #[cfg(feature = "viewers-base")]
    let kit = kit
        .with_ext(FileManagerMessages::german())
        .with_ext(ViewerMessages::german());
    #[cfg(feature = "print-view")]
    let kit = kit.with_ext(PrintMessages::german());
    #[cfg(any(feature = "document-reader", feature = "print-view"))]
    let kit = kit.with_ext(ReferenceMessages::german());
    #[cfg(feature = "node-editor-base")]
    let kit = kit.with_ext(GraphMessages::german());
    #[cfg(feature = "drawings-base")]
    let kit = kit.with_ext(DrawingMessages::german());
    kit
}
