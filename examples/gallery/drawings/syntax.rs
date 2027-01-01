//! The page `syntax-diagrams`: the rules of three small languages as text and as railroads.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{Grammar, SyntaxDiagram};
use rune_kit_extended::view::graph::DrawingState;
use rune_kit_extended::view::patterns::SourceDraft;

use super::{Sample, Shelf, Source, told};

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
    draft: SourceDraft,
    /// The rules as last read, to find where a selected box leads.
    diagram: SyntaxDiagram,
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
            draft: SourceDraft::new(text).with_help(),
            diagram,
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
                format!("Went to: {}", told(rule))
            }
            None => format!("Without a rule: {}", told(rule)),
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
            draft: &language.draft,
            suggest: |text, caret| Grammar::suggest(text, caret, &str::to_owned),
            guide: Grammar::hints(language.draft.text(), &str::to_owned),
        })
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        Some(&mut self.languages[shown].draft)
    }

    fn typed(&mut self, shown: usize) -> Option<String> {
        let language = &mut self.languages[shown];
        let read = Grammar::parse(language.draft.text());
        let mistake = read.as_ref().err();
        let mistake = mistake.map(|error| error.mistake(language.draft.text(), &str::to_owned));
        language.draft.set_mistake(mistake);
        let grammar = read.ok()?;
        let missing = grammar.unknown().join(", ");
        language.diagram = SyntaxDiagram::new(grammar);
        let picture = language.diagram.clone();
        self.samples[shown].state.set_picture(picture);
        Some(if missing.is_empty() {
            "Every name has a rule.".into()
        } else {
            format!("Without a rule: {}", told(&missing))
        })
    }
}
