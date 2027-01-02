//! German texts and conventions for everything that the library shows (`german-texts`).
//!
//! [`german`] turns a kit to German at once. The parts stand open, too, so that a host can replace
//! single texts: `Messages { form_submit: "Senden".into(), ..Messages::german() }`.

use rune_kit::Kit;

#[cfg(feature = "algorithms")]
use super::AlgorithmMessages;
#[cfg(feature = "assistant")]
use super::AssistantMessages;
#[cfg(feature = "patterns")]
use super::AttachmentMessages;
#[cfg(feature = "bibliography")]
use super::BibliographyMessages;
#[cfg(feature = "biology")]
use super::BiologyMessages;
#[cfg(feature = "canvas")]
use super::CanvasCreateMessages;
#[cfg(feature = "canvas")]
use super::CanvasLibraryMessages;
#[cfg(feature = "canvas")]
use super::CanvasLookMessages;
#[cfg(feature = "canvas")]
use super::CanvasMessages;
#[cfg(feature = "canvas")]
use super::CanvasMindMessages;
#[cfg(feature = "canvas")]
use super::CanvasNoteMessages;
#[cfg(feature = "canvas")]
use super::CanvasPokerMessages;
#[cfg(feature = "canvas")]
use super::CanvasPresenceMessages;
#[cfg(feature = "canvas")]
use super::CanvasRecordsMessages;
#[cfg(feature = "canvas")]
use super::CanvasRemarkMessages;
#[cfg(feature = "canvas")]
use super::CanvasSlidesMessages;
#[cfg(feature = "canvas")]
use super::CanvasTableMessages;
#[cfg(feature = "canvas")]
use super::CanvasVoteMessages;
#[cfg(feature = "charts-core")]
use super::ChartMessages;
#[cfg(feature = "chemistry")]
use super::ChemistryMessages;
#[cfg(feature = "chess")]
use super::ChessMessages;
#[cfg(feature = "chords")]
use super::ChordMessages;
#[cfg(feature = "commands")]
use super::CommandMessages;
#[cfg(any(feature = "canvas", feature = "editors", feature = "marks"))]
use super::CommentMessages;
#[cfg(feature = "conditions")]
use super::ConditionMessages;
#[cfg(feature = "drawings")]
use super::DrawingMessages;
#[cfg(feature = "editors")]
use super::EditorMessages;
#[cfg(feature = "export")]
use super::ExportMessages;
#[cfg(feature = "form-designer")]
use super::FormDesignerMessages;
#[cfg(feature = "node-editor")]
use super::GraphMessages;
#[cfg(feature = "data-grid")]
use super::GridTexts;
#[cfg(feature = "latex")]
use super::LatexMessages;
#[cfg(any(feature = "patterns", feature = "planning"))]
use super::Locale;
#[cfg(feature = "mailbox")]
use super::MailMessages;
#[cfg(feature = "maps")]
use super::MapMessages;
#[cfg(feature = "marks")]
use super::MarkMessages;
use super::Messages;
#[cfg(feature = "patterns")]
use super::MobileMessages;
#[cfg(feature = "charts-core")]
use super::MoveMessages;
#[cfg(feature = "operations")]
use super::OperationsMessages;
#[cfg(feature = "print")]
use super::PrintMessages;
#[cfg(any(feature = "document-view", feature = "print"))]
use super::ReferenceMessages;
#[cfg(feature = "rule-editor")]
use super::RuleMessages;
#[cfg(feature = "scheduling")]
use super::ScheduleMessages;
#[cfg(feature = "talks")]
use super::TalkMessages;
#[cfg(feature = "workbench")]
use super::WorkbenchMessages;
#[cfg(feature = "patterns")]
use super::{DateStyle, InputMessages};
#[cfg(feature = "viewers")]
use super::{FileManagerMessages, ViewerMessages};
#[cfg(feature = "charts-special")]
use super::{FunctionMessages, SpecialMessages};
#[cfg(feature = "planning")]
use super::{
    GanttDetailMessages, NetworkEditMessages, PlanEditMessages, PlanWorkMessages,
    PortfolioEditMessages, PortfolioMessages,
};
#[cfg(feature = "math")]
use super::{MathInputMessages, MathMessages};
#[cfg(feature = "patterns")]
use super::{NotationMessages, PeopleMessages, SourceMessages, SwimlaneMessages};
#[cfg(feature = "notices")]
use super::{NoticeMessages, TourMessages};

/// Gives types of texts a function with the German ones. It lists each field and has no default to
/// fall back to, so the compiler names each field that has no German text yet.
#[cfg(feature = "patterns")]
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

#[cfg(feature = "assistant")]
mod assistant;
#[cfg(feature = "patterns")]
mod attachments;
#[cfg(feature = "bibliography")]
mod bibliography;
#[cfg(feature = "biology")]
mod biology;
#[cfg(feature = "patterns")]
mod board;
#[cfg(feature = "canvas")]
mod canvas;
#[cfg(feature = "canvas")]
mod canvas_create;
#[cfg(feature = "canvas")]
mod canvas_library;
#[cfg(feature = "canvas")]
mod canvas_look;
#[cfg(feature = "canvas")]
mod canvas_mind;
#[cfg(feature = "canvas")]
mod canvas_notes;
#[cfg(feature = "canvas")]
mod canvas_poker;
#[cfg(feature = "canvas")]
mod canvas_presence;
#[cfg(feature = "canvas")]
mod canvas_records;
#[cfg(feature = "canvas")]
mod canvas_remarks;
#[cfg(feature = "canvas")]
mod canvas_slides;
#[cfg(feature = "canvas")]
mod canvas_table;
#[cfg(feature = "canvas")]
mod canvas_votes;
#[cfg(feature = "charts-core")]
mod charts;
#[cfg(feature = "chemistry")]
mod chemistry;
#[cfg(feature = "chess")]
mod chess;
#[cfg(feature = "chords")]
mod chords;
#[cfg(feature = "commands")]
mod commands;
#[cfg(any(feature = "canvas", feature = "editors", feature = "marks"))]
mod comments;
#[cfg(feature = "conditions")]
mod conditions;
#[cfg(feature = "editors")]
mod editor;
#[cfg(feature = "export")]
mod export;
#[cfg(feature = "form-designer")]
mod form_designer;
#[cfg(feature = "data-grid")]
mod grid;
mod labels;
#[cfg(feature = "latex")]
mod latex;
mod library;
#[cfg(feature = "mailbox")]
mod mailbox;
#[cfg(feature = "maps")]
mod map;
#[cfg(feature = "marks")]
mod marks;
#[cfg(feature = "math")]
mod math_input;
#[cfg(feature = "patterns")]
mod mobile;
#[cfg(feature = "charts-core")]
mod moves;
#[cfg(feature = "notices")]
mod notices;
#[cfg(feature = "operations")]
mod operations;
#[cfg(feature = "patterns")]
mod people;
#[cfg(feature = "planning")]
mod planning;
#[cfg(any(feature = "document-view", feature = "print"))]
mod references;
#[cfg(feature = "rule-editor")]
mod rules;
#[cfg(feature = "scheduling")]
mod schedule;
#[cfg(feature = "patterns")]
mod source;
#[cfg(feature = "charts-special")]
mod special;
#[cfg(feature = "talks")]
mod talks;
#[cfg(feature = "notices")]
mod tour;
#[cfg(feature = "viewers")]
mod viewers;
#[cfg(feature = "workbench")]
mod workbench;

pub use labels::german_label;

impl Messages {
    /// The same texts in German.
    pub fn german() -> Messages {
        library::texts()
    }
}

#[cfg(any(feature = "patterns", feature = "planning"))]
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
    #[cfg(any(feature = "patterns", feature = "planning"))]
    let kit = kit.with_ext(Locale::german());
    #[cfg(feature = "patterns")]
    let kit = common(kit);
    #[cfg(feature = "workbench")]
    let kit = kit.with_ext(WorkbenchMessages::german());
    #[cfg(feature = "canvas")]
    let kit = kit.with_ext(CanvasLookMessages::german());
    #[cfg(feature = "assistant")]
    let kit = kit.with_ext(AssistantMessages::german());
    #[cfg(feature = "talks")]
    let kit = kit.with_ext(TalkMessages::german());
    #[cfg(feature = "mailbox")]
    let kit = kit.with_ext(MailMessages::german());
    #[cfg(feature = "biology")]
    let kit = kit.with_ext(BiologyMessages::german());
    #[cfg(feature = "canvas")]
    let kit = german_canvas(kit);
    #[cfg(feature = "charts-core")]
    let kit = kit
        .with_ext(ChartMessages::german())
        .with_ext(MoveMessages::german());
    #[cfg(feature = "chess")]
    let kit = kit.with_ext(ChessMessages::german());
    #[cfg(feature = "bibliography")]
    let kit = kit.with_ext(BibliographyMessages::german());
    #[cfg(feature = "chemistry")]
    let kit = kit.with_ext(ChemistryMessages::german());
    let kit = german_documents(kit);
    #[cfg(feature = "commands")]
    let kit = kit.with_ext(CommandMessages::german());
    #[cfg(feature = "export")]
    let kit = kit.with_ext(ExportMessages::german());
    #[cfg(feature = "data-grid")]
    let kit = kit.with_ext(GridTexts::german());
    #[cfg(feature = "maps")]
    let kit = kit.with_ext(MapMessages::german());
    #[cfg(feature = "algorithms")]
    let kit = kit.with_ext(AlgorithmMessages::german());
    #[cfg(feature = "chords")]
    let kit = kit.with_ext(ChordMessages::german());
    #[cfg(feature = "math")]
    let kit = kit
        .with_ext(MathInputMessages::german())
        .with_ext(MathMessages::german());
    #[cfg(feature = "notices")]
    let kit = kit
        .with_ext(NoticeMessages::german())
        .with_ext(TourMessages::german());
    #[cfg(feature = "operations")]
    let kit = kit.with_ext(OperationsMessages::german());
    #[cfg(feature = "planning")]
    let kit = kit
        .with_ext(GanttDetailMessages::german())
        .with_ext(PlanEditMessages::german())
        .with_ext(PlanWorkMessages::german())
        .with_ext(NetworkEditMessages::german())
        .with_ext(PortfolioEditMessages::german())
        .with_ext(PortfolioMessages::german());
    #[cfg(feature = "scheduling")]
    let kit = kit.with_ext(ScheduleMessages::german());
    #[cfg(feature = "charts-special")]
    let kit = kit
        .with_ext(SpecialMessages::german())
        .with_ext(FunctionMessages::german());
    #[cfg(feature = "viewers")]
    let kit = kit
        .with_ext(FileManagerMessages::german())
        .with_ext(ViewerMessages::german());
    #[cfg(feature = "print")]
    let kit = kit.with_ext(PrintMessages::german());
    #[cfg(any(feature = "document-view", feature = "print"))]
    let kit = kit.with_ext(ReferenceMessages::german());
    #[cfg(feature = "node-editor")]
    let kit = kit.with_ext(GraphMessages::german());
    #[cfg(feature = "drawings")]
    let kit = kit.with_ext(DrawingMessages::german());
    of_rules(kit)
}

/// The texts of conditions and rules.
fn of_rules(kit: Kit) -> Kit {
    #[cfg(feature = "conditions")]
    let kit = kit.with_ext(ConditionMessages::german());
    #[cfg(feature = "rule-editor")]
    let kit = kit.with_ext(RuleMessages::german());
    kit
}

/// The texts of what one reads, writes and marks.
fn german_documents(kit: Kit) -> Kit {
    #[cfg(feature = "editors")]
    let kit = kit
        .with_ext(CommentMessages::german())
        .with_ext(EditorMessages::german());
    #[cfg(feature = "marks")]
    let kit = kit
        .with_ext(CommentMessages::german())
        .with_ext(MarkMessages::german());
    #[cfg(feature = "latex")]
    let kit = kit.with_ext(LatexMessages::german());
    kit
}

/// The texts of the free canvas.
#[cfg(feature = "canvas")]
fn german_canvas(kit: Kit) -> Kit {
    kit.with_ext(CanvasMessages::german())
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
        .with_ext(crate::model::canvas::TemplateWords::german())
}

/// The texts of forms and of the other parts that are always there.
#[cfg(feature = "patterns")]
fn common(kit: Kit) -> Kit {
    #[cfg(feature = "form-designer")]
    let kit = kit.with_ext(FormDesignerMessages::german());
    kit.with_ext(InputMessages::german())
        .with_ext(AttachmentMessages::german())
        .with_ext(DateStyle::german())
        .with_ext(PeopleMessages::german())
        .with_ext(SourceMessages::german())
        .with_ext(NotationMessages::german())
        .with_ext(SwimlaneMessages::german())
        .with_ext(MobileMessages::german())
}
