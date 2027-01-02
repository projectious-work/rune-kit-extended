//! The page `form-designer`: the registration for a made-up summer camp, which the user changes without
//! code (`form-designer@v1`). The gallery is the host: it applies each change, can take it back, and
//! says how many made-up answers each field has already.

use std::collections::BTreeMap;

use rune::{El, Tx};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    Conditions, DesignChange, DesignField, DesignGroup, DesignKind, DesignPage, DesignSection,
    Fact, FieldTest, FormDesign, TestGroup, TestOp, TestPart,
};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::patterns::{FormDesigner, FormDesignerEvent, FormDesignerState};

use super::{Gallery, Page, layout};

/// The state of the page.
pub struct Camp {
    design: FormDesign,
    designer: FormDesignerState,
    answers: BTreeMap<Id, usize>,
    undo: Vec<DesignChange>,
    redo: Vec<DesignChange>,
    said: String,
}

/// Only if a field has this answer.
fn only_if(field: &str, answer: Fact) -> Conditions {
    let test = FieldTest {
        number: 1,
        field: Id::new(field),
        op: TestOp::Is,
        value: Some(answer),
    };
    let root = TestGroup {
        parts: vec![TestPart::Test(test)],
        ..TestGroup::default()
    };
    Conditions::new(root).unwrap_or_default()
}

fn design() -> FormDesign {
    let field = DesignField::new;
    let child = vec![
        field("child", "Name of the child", DesignKind::Text)
            .required()
            .into(),
        field("born", "Date of birth", DesignKind::Date)
            .required()
            .limits("2011-01-01", "2020-12-31")
            .into(),
        field("week", "Week", DesignKind::Choice)
            .required()
            .options(&[
                ("first", "5 to 9 July"),
                ("second", "12 to 16 July"),
                ("both", "Both weeks"),
            ])
            .into(),
    ];
    let mut child = DesignSection::new("about", "The child", child);
    child.two_columns = true;
    let health = vec![
        field("swims", "The child can swim", DesignKind::Flag).into(),
        field("badge", "Swimming badge", DesignKind::List)
            .options(&[
                ("none", "None yet"),
                ("bronze", "Bronze"),
                ("silver", "Silver"),
            ])
            .shown_if(only_if("swims", Fact::Flag(true)))
            .into(),
        field("care", "What the team should know", DesignKind::Lines)
            .help("Allergies, medicine or anything else that matters.")
            .limits("", "500")
            .into(),
    ];
    let contact = vec![
        field("phone", "Phone", DesignKind::Text).required(),
        field("who", "Name", DesignKind::Text).required(),
    ];
    let mut contacts = DesignGroup::new("contacts", "Who to call", "Contact", contact);
    (contacts.min, contacts.max) = (1, 4);
    let parents = vec![
        field("email", "Email", DesignKind::Email).required().into(),
        contacts.into(),
    ];
    let pages = vec![
        DesignPage::new(
            "camp",
            "Summer camp",
            vec![child, DesignSection::new("health", "Good to know", health)],
        ),
        DesignPage::new(
            "parents",
            "How we reach you",
            vec![DesignSection::new("reach", "", parents)],
        ),
    ];
    let design = FormDesign::new("Registration for the summer camp", pages);
    design.unwrap_or_else(|_| FormDesign::empty("Registration for the summer camp"))
}

impl Camp {
    pub fn new() -> Camp {
        let answers = ["child", "born", "week", "email"].map(|id| (Id::new(id), 24));
        Camp {
            design: design(),
            designer: FormDesignerState::new("form-designer"),
            answers: answers.into(),
            undo: Vec::new(),
            redo: Vec::new(),
            said: "Made-up form. 24 families have answered already.".into(),
        }
    }

    fn event(&mut self, event: FormDesignerEvent) {
        let FormDesignerEvent::Changed { change, joins, .. } = event else {
            return;
        };
        match self.design.apply(change) {
            Ok(undo) => {
                // More typing in one field is one step: the change before brings back both.
                if !joins {
                    self.undo.push(undo);
                }
                self.redo.clear();
                self.said = format!("Changes: {}", self.undo.len());
            }
            Err(_) => self.said = "The form could not be changed.".into(),
        }
    }

    /// Takes the last change back, or makes it again.
    fn step(&mut self, back: bool) {
        let (from, to) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        let Some(change) = from.pop() else {
            return;
        };
        if let Ok(other) = self.design.apply(change) {
            to.push(other);
        }
        self.said = if back { "Undone" } else { "Made again" }.into();
    }
}

fn designer(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    FormDesigner::new(
        |g: &Gallery| &g.camp.designer,
        |g: &mut Gallery| &mut g.camp.designer,
        |g: &Gallery| &g.camp.design,
    )
    .answers(|g: &Gallery| &g.camp.answers)
    .on_event(|g: &mut Gallery, event, _: &mut Tx| g.camp.event(event))
    .build_in(state, k, layer)
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let button = |key: &str, label: &str, back: bool, steps: &[DesignChange]| {
        let button = Button::new(label.to_owned()).press_on_return(true);
        let button = if steps.is_empty() {
            button.disabled(true)
        } else {
            button.on_press(move |g: &mut Gallery| g.camp.step(back))
        };
        button.build(k).key(key.to_owned())
    };
    let controls = layout::controls(
        k,
        [
            button("form-designer-undo", "Undo", true, &state.camp.undo),
            button("form-designer-redo", "Redo", false, &state.camp.redo),
        ],
    );
    let said = layout::status(k, "form-designer/said", &state.camp.said);
    // The menus and questions go to the window, see `layer`.
    let designer = designer(state, k, &mut Vec::new());
    layout::told(k, Some(controls), said, designer, None)
}

/// The menus, lists and questions of the designer, over the whole window.
pub fn layer(state: &Gallery, k: &Kit) -> Vec<El> {
    let mut layer = Vec::new();
    if state.page() == Page::FormDesigner {
        let _ = designer(state, k, &mut layer);
    }
    layer
}
