//! The page `syntax-diagrams`: rules as text and as diagrams, for three small languages.

use rune::{El, TextEdit, Tx, col};
use rune_kit::{Kit, TextArea};
use rune_kit_extended::model::drawing::{Grammar, GrammarError, SyntaxDiagram};
use rune_kit_extended::view::graph::{DrawingEvent, DrawingState, DrawingView};

use super::super::{Gallery, export, layout, phone, space};
use super::choice;

/// The width of the column with the text of the rules.
const TEXT: f32 = 360.0;

/// Name and rules of each example. The first one is after the tutorial in the manual of PGF/TikZ.
const LANGUAGES: [(&str, &str); 3] = [
    (
        "Number",
        "unsigned number =
  unsigned integer,
  [ \".\", digit, { digit } ],
  [ \"E\", [ \"+\" | \"-\" ], unsigned integer ] ;

unsigned integer =
  digit, { digit } ;

digit = ? 0 to 9 ? ;
",
    ),
    (
        "Data",
        "value ::= object | array | string
  | number | 'true' | 'false' | 'null'

object ::= '{' (pair (',' pair)*)? '}'

pair ::= string ':' value

array ::= '[' (value (',' value)*)? ']'

string ::= '\"' (letter | '\\' sign)* '\"'

sign ::= [\"\\/bfnrt] | 'u' hex hex hex hex

hex ::= [0-9a-fA-F]
",
    ),
    (
        "Search",
        "query = term, { [ \"and\" | \"or\" ], term } ;

term = [ \"not\" ],
  ( condition | \"(\", query, \")\" ) ;

condition =
  field, ( \"=\" | \"<\" | \">\" ), value ;

value = word | '\"', { word }, '\"' | date ;

date = 4 * digit, \"-\", 2 * digit,
  \"-\", 2 * digit ;
",
    ),
];

/// The state of the page.
pub struct Languages {
    state: DrawingState,
    /// The rules, to find where a selected box leads.
    diagram: SyntaxDiagram,
    chosen: usize,
    text: TextEdit,
    wrong: Option<String>,
    said: String,
}

impl Languages {
    /// The rules of a number.
    pub fn new() -> Option<Languages> {
        let text = LANGUAGES[0].1;
        let diagram = SyntaxDiagram::new(Grammar::parse(text).ok()?);
        Some(Languages {
            state: DrawingState::new("syntax", diagram.clone()),
            diagram,
            chosen: 0,
            text: TextEdit::new(text),
            wrong: None,
            said: "Enter or a double press on a square box leads to its rule.".into(),
        })
    }

    fn choose(&mut self, at: usize) {
        self.chosen = at.min(LANGUAGES.len() - 1);
        self.text = TextEdit::new(LANGUAGES[self.chosen].1);
        self.draw();
        self.state.select(None);
        self.state.show_all();
    }

    /// Draws what the field holds. A text with a mistake leaves the last drawing.
    fn draw(&mut self) {
        match Grammar::parse(&self.text.text) {
            Ok(grammar) => {
                let missing = grammar.unknown();
                self.said = if missing.is_empty() {
                    "Every name has a rule.".into()
                } else {
                    format!("Without a rule: {}", missing.join(", "))
                };
                self.diagram = SyntaxDiagram::new(grammar);
                self.state.set_picture(self.diagram.clone());
                self.wrong = None;
            }
            Err(error) => self.wrong = Some(told(&error)),
        }
    }

    fn event(&mut self, event: &DrawingEvent) {
        let DrawingEvent::Activated(id) = event else {
            return;
        };
        let Some(rule) = self.diagram.rule_at(id) else {
            return;
        };
        self.said = if let Some(part) = self.diagram.part_of(rule) {
            self.state.select(Some(&part));
            format!("Went to: {rule}")
        } else {
            format!("Without a rule: {rule}")
        };
    }
}

/// An error in the words of the page.
fn told(error: &GrammarError) -> String {
    match error {
        GrammarError::Empty => "Write a rule, such as: digit = \"0\" | \"1\" ;".into(),
        GrammarError::Unexpected { at } => format!("Something is wrong at {at}."),
        GrammarError::Unclosed { at } => format!("Nothing closes what begins at {at}."),
        other => format!("This cannot be drawn: {other}."),
    }
}

fn own(g: &Gallery) -> &Languages {
    g.drawings
        .syntax
        .as_ref()
        .unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Languages {
    g.drawings
        .syntax
        .as_mut()
        .unwrap_or_else(|| unreachable!())
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> Option<El> {
    let page = state.drawings.syntax.as_ref()?;
    let view = DrawingView::new(
        "Syntax diagrams",
        |g| &own(g).state,
        |g| &mut own_mut(g).state,
    )
    .on_event(|g: &mut Gallery, event, _| own_mut(g).event(&event))
    .build_in(state, k, &mut state.layers.borrow_mut());
    let view = export::on(state, k, "syntax", |g| &own(g).state, view);
    let names = LANGUAGES.map(|(name, _)| name);
    let languages = choice(
        k,
        "syntax/language",
        ("Language", 90.0),
        &names,
        page.chosen,
        |g, at| own_mut(g).choose(at),
    );
    let field = TextArea::new(&page.text)
        .label("Rules in EBNF")
        .width(None)
        .rows(18)
        .return_inserts_newline(true)
        .on_edit(|g: &mut Gallery| &mut own_mut(g).text)
        .on_change(|g: &mut Gallery, _: &mut Tx| own_mut(g).draw());
    let field = match &page.wrong {
        Some(wrong) => field.invalid(true).description(wrong.clone()),
        None => field,
    };
    let text = col()
        .w(TEXT)
        .min_h(0.0)
        .padding(space::ring(k))
        .child(field.build(k).self_stretch().key("syntax/text"));
    let said = layout::status(k, "syntax/said", &page.said);
    let controls = layout::controls(k, [languages]);
    let work = layout::beside(k, "Text of the rules", layout::panel(k, view), Some(text));
    let body = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(space::of(k).group);
    Some(if phone::compact(k).on {
        body.child(controls).child(work).child(said)
    } else {
        body.child(controls.child(said)).child(work)
    })
}
