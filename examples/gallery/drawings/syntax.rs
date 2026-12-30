//! The page `syntax-diagrams`: the rules of three small languages as text and as railroads.

use rune::TextEdit;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{Grammar, GrammarError, SyntaxDiagram};
use rune_kit_extended::view::graph::DrawingState;

use super::{Sample, Shelf, Source};

/// Name, key and rules of each example. The first one is after the tutorial in the manual of PGF/TikZ.
const LANGUAGES: [(&str, &str, &str); 3] = [
    (
        "Number",
        "syntax-diagrams",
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
        "syntax-data",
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
        "syntax-search",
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

/// The rules of one example.
struct Language {
    text: TextEdit,
    /// The rules as last read, to find where a selected box leads.
    diagram: SyntaxDiagram,
    mistake: Option<String>,
}

struct Languages {
    samples: Vec<Sample>,
    languages: Vec<Language>,
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let (mut samples, mut languages) = (Vec::new(), Vec::new());
    for (name, key, text) in LANGUAGES {
        let diagram = SyntaxDiagram::new(Grammar::parse(text).ok()?);
        samples.push(Sample::new(name, DrawingState::new(key, diagram.clone())));
        languages.push(Language {
            text: TextEdit::new(text),
            diagram,
            mistake: None,
        });
    }
    Some(Box::new(Languages { samples, languages }))
}

impl Shelf for Languages {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    /// Leads from a square box to the rule that it names.
    fn activated(&mut self, shown: usize, part: &str) -> Option<String> {
        let diagram = &self.languages[shown].diagram;
        let rule = diagram.rule_at(&Id::new(part))?;
        Some(match diagram.part_of(rule) {
            Some(name) => {
                self.samples[shown].state.select(Some(&name));
                format!("Went to: {rule}")
            }
            None => format!("Without a rule: {rule}"),
        })
    }

    fn named(&self, shown: usize, part: &str) -> String {
        let rule = self.languages[shown].diagram.rule_at(&Id::new(part));
        rule.unwrap_or("letters").to_owned()
    }

    fn source(&self, shown: usize) -> Option<Source<'_>> {
        let language = &self.languages[shown];
        Some(Source {
            label: "Rules in EBNF",
            text: &language.text,
            mistake: language.mistake.as_deref(),
        })
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut TextEdit> {
        Some(&mut self.languages[shown].text)
    }

    /// A text with a mistake leaves the last drawing.
    fn typed(&mut self, shown: usize) -> Option<String> {
        let language = &mut self.languages[shown];
        match Grammar::parse(&language.text.text) {
            Ok(grammar) => {
                let missing = grammar.unknown().join(", ");
                language.diagram = SyntaxDiagram::new(grammar);
                language.mistake = None;
                let picture = language.diagram.clone();
                self.samples[shown].state.set_picture(picture);
                Some(if missing.is_empty() {
                    "Every name has a rule.".into()
                } else {
                    format!("Without a rule: {missing}")
                })
            }
            Err(error) => {
                language.mistake = Some(told(&error));
                None
            }
        }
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
