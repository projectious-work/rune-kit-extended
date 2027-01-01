//! The page `entities`: the data of a shop in two notations, and its work as chains of steps
//! (`relations-and-chains@v1`). Each is drawn from the text beside it, which the buttons change too.

use std::ops::Range;

use rune_kit_extended::model::drawing::{Chain, EntityDiagram};
use rune_kit_extended::view::patterns::SourceDraft;

use super::written::{Notation, Written};
use super::{Action, Sample, Shelf, Source, short};

const TABLES: &str = "direction LR

customer {
  uuid id PK
  text name
  text email
  date created
}
address {
  uuid id PK
  uuid customer FK
  text city
}
order {
  uuid id PK
  uuid customer FK
  uuid address FK
  timestamp placed
}
weak line[\"order_line\"] {
  uuid order PK FK
  int position PK
  text product
  int quantity
}
invoice {
  int number PK
  uuid order FK
}

customer ||..o{ order : places
customer ||..|{ address : \"lives at\"
address ||..o{ order : \"delivered to\"
order ||--|{ line : contains
order ||..o| invoice : \"billed by\"
";

const SHOP: &str = "direction LR
notation chen

customer[\"Customer\"] {
  number PK
  name
  phone many
  age derived
}
employee[\"Employee\"] {
  name
}
order[\"Order\"] {
  number PK
  date
}
product[\"Product\"] {
  code PK
  price
  name
}
weak parcel[\"Parcel\"] {
  day PK
}

customer ||..o{ order : places
employee \"manager\" |o..o{ \"team\" employee : leads
employee ||..o{ order : handles
order }o..|{ product : contains {
  quantity
}
order ||--|{ parcel : \"is sent as\"
";

const PROCESS: &str = "course right

start \"Order received\" round
stock \"In stock?\" diamond
pack \"Pack goods\" via \"yes\" detail \"Warehouse\"
note \"Delivery note\" document
ship \"Ship\" detail \"Carrier\"
end \"Order closed\" round

branch stock -> pack
buy \"Order from supplier\" via \"no\" detail \"Purchasing\"
arrive \"Goods arrive\" hexagon

branch start opposite
mail \"Confirm by mail\" series 1
told \"Customer knows\" hexagon series 1

branch pack
records \"Stock records\" cylinder series 2
";

const STAGES: &str = "course right

request \"Request\" signal done
offer \"Offer\" signal done
contract \"Contract\" signal current
delivery \"Delivery\" signal ahead
invoice \"Invoice\" signal ahead
";

const CIRCLE: &str = "course circle

plan \"Plan\" detail \"What shall change\"
do \"Do\" detail \"Try it on a small scale\"
check \"Check\" detail \"Compare the numbers\"
act \"Act\" detail \"Keep it or drop it\"
";

/// Numbers on their way to a report.
const REPORT: &str = "course right

raw \"Raw data\" cylinder
clean arrow series 1
table \"Table\"
draw arrow series 1
report \"Report\" document
";

/// The position of the stages of a sale among the samples.
const SALE: usize = 3;

struct Shop {
    samples: [Sample; 6],
    texts: [Written; 6],
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    fn one<T: Notation>(name: &'static str, key: &str, text: &str) -> Option<(Sample, Written)> {
        let (written, state) = Written::new::<T>(&format!("entities-{key}"), text)?;
        Some((Sample::new(name, state), written))
    }
    let (tables, mut first) = one::<EntityDiagram>("Tables", "tables", TABLES)?;
    first.draft = first.draft.with_help();
    let (chen, second) = one::<EntityDiagram>("Chen", "chen", SHOP)?;
    let (process, mut third) = one::<Chain>("Process", "process", PROCESS)?;
    third.draft = third.draft.with_help();
    let (stages, fourth) = one::<Chain>("Stages", "stages", STAGES)?;
    let (circle, fifth) = one::<Chain>("Circle", "circle", CIRCLE)?;
    let (arrows, sixth) = one::<Chain>("Arrows", "arrows", REPORT)?;
    Some(Box::new(Shop {
        samples: [tables, chen, process, stages, circle, arrows],
        texts: [first, second, third, fourth, fifth, sixth],
    }))
}

/// The two words for a direction, and the word before them.
struct Turn {
    key: &'static str,
    right: &'static str,
    down: &'static str,
}

impl Turn {
    fn of(shown: usize) -> Turn {
        let (key, right, down) = if shown < 2 {
            ("direction", "LR", "TB")
        } else {
            ("course", "right", "down")
        };
        Turn { key, right, down }
    }

    /// The place of the word for the direction in a text, if it has one.
    fn place(&self, text: &str) -> Option<Range<usize>> {
        lines(text).find_map(|(from, line)| {
            let begin = line.len() - line.trim_start().len();
            let rest = line[begin..].strip_prefix(self.key)?;
            let word = rest.trim_start();
            let at = from + line.len() - word.len();
            let end = word.find(char::is_whitespace).unwrap_or(word.len());
            (word.len() < rest.len()).then_some(at..at + end)
        })
    }

    /// Whether the drawing leads downwards; none for a circle or rows.
    fn is_down(&self, text: &str) -> Option<bool> {
        let word = self.place(text).map_or(self.right, |at| &text[at]);
        (word == self.right || word == self.down).then_some(word == self.down)
    }
}

/// The lines of a text, each with its first byte.
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut from = 0;
    text.split_inclusive('\n').map(move |line| {
        let begin = from;
        from += line.len();
        (begin, line.trim_end())
    })
}

/// The stages of a sale, which are the lines that say how far they are: the place of that word, and what
/// the stage is called.
fn stages(text: &str) -> Vec<(Range<usize>, &str)> {
    let stages = lines(text).filter_map(|(from, line)| {
        let first = line.split_whitespace().next()?;
        let place = state(line).filter(|_| !["course", "branch"].contains(&first))?;
        let named = line[..place.start].split('"').nth(1);
        Some((from + place.start..from + place.end, named.unwrap_or(first)))
    });
    stages.collect()
}

/// The place of the word in a line that says how far a stage is. In quotes and behind `#` is none, and the
/// first word is its name.
fn state(line: &str) -> Option<Range<usize>> {
    let (mut quoted, mut escaped, mut named, mut start) = (false, false, false, 0);
    for (at, c) in line.char_indices().chain([(line.len(), ' ')]) {
        if !quoted && c.is_whitespace() {
            let word = &line[start..at];
            if named && ["done", "current", "ahead"].contains(&word) {
                return Some(start..at);
            }
            named |= !word.is_empty();
            start = at + c.len_utf8();
        } else if !quoted && c == '#' && at == start {
            return None;
        }
        quoted ^= c == '"' && !escaped;
        escaped = c == '\\' && !escaped;
    }
    None
}

impl Shop {
    fn text(&self, shown: usize) -> &str {
        self.texts[shown].draft.text()
    }

    /// Says how far each stage is, as one step of undo.
    fn mark(&mut self, words: &[&str]) {
        let text = self.text(SALE);
        let stages = stages(text);
        let (Some(first), Some(last)) = (stages.first(), stages.last()) else {
            return;
        };
        let whole = first.0.start..last.0.end;
        let (mut out, mut from) = (String::new(), whole.start);
        for ((at, _), word) in stages.iter().zip(words) {
            out.push_str(&text[from..at.start]);
            out.push_str(word);
            from = at.end;
        }
        self.texts[SALE].draft.replace(whole, &out);
    }
}

impl Shelf for Shop {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    fn actions(&self, shown: usize) -> Vec<Action> {
        // The buttons change the text, so they wait until it can be read.
        let good = self.texts[shown].draft.mistake().is_none();
        let action = |id: &str, label: &str, enabled| Action {
            id: id.into(),
            label: label.into(),
            enabled: enabled && good,
        };
        let text = self.text(shown);
        let mut actions = Vec::new();
        if shown == SALE {
            let stages = stages(text);
            let some = |word: &str| stages.iter().any(|(at, _)| &text[at.clone()] == word);
            actions.push(action("next", "Finish stage", some("current")));
            actions.push(action("again", "Start again", some("done")));
        }
        match Turn::of(shown).is_down(text) {
            Some(false) => actions.push(action("turn", "Show downwards", true)),
            Some(true) => actions.push(action("turn", "Show to the right", true)),
            None => {}
        }
        actions
    }

    fn act(&mut self, shown: usize, id: &str) -> Option<String> {
        let said = match id {
            "next" => {
                let text = self.text(shown);
                let stages = stages(text);
                let now = stages
                    .iter()
                    .position(|(at, _)| &text[at.clone()] == "current")?;
                let words = stages.iter().enumerate().map(|(at, (place, _))| match at {
                    _ if at == now => "done",
                    _ if at == now + 1 => "current",
                    _ => &text[place.clone()],
                });
                let words: Vec<String> = words.map(str::to_owned).collect();
                let said = format!("{} is done.", short(stages[now].1));
                let words: Vec<_> = words.iter().map(String::as_str).collect();
                self.mark(&words);
                said
            }
            "again" => {
                let mut words = vec!["ahead"; stages(self.text(shown)).len()];
                *words.first_mut()? = "current";
                self.mark(&words);
                "The sale begins.".into()
            }
            _ => {
                let turn = Turn::of(shown);
                let text = self.text(shown);
                let (word, said) = if turn.is_down(text)? {
                    (turn.right, "Drawn to the right")
                } else {
                    (turn.down, "Drawn downwards")
                };
                let (place, word) = match turn.place(text) {
                    Some(place) => (place, word.to_owned()),
                    None => (0..0, format!("{} {word}\n", turn.key)),
                };
                self.texts[shown].draft.replace(place, &word);
                said.into()
            }
        };
        self.typed(shown)?;
        Some(said)
    }

    fn source(&self, shown: usize) -> Option<Source<'_>> {
        Some(self.texts.get(shown)?.source())
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        Some(&mut self.texts.get_mut(shown)?.draft)
    }

    fn typed(&mut self, shown: usize) -> Option<String> {
        let drawn = self.texts[shown].draw(&mut self.samples[shown].state);
        drawn.then(|| super::HOW.into())
    }
}
