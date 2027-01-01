//! What helps to write a Mermaid text: what can stand at the caret, how the parts of the kind of diagram
//! are written, and what is wrong (`notation-source`).

use super::{DiagramProblem, DiagramState};
use crate::model::base::aid::{Aid, Entry, Say, hints, short, whole_line};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

/// How one kind of diagram is written.
struct Kind {
    /// The words that begin it; the first one is offered.
    heads: &'static [&'static str],
    means: &'static str,
    /// Its lines: how one shows, what it means, and what it puts in.
    lines: &'static [Entry],
    /// What stands between two names.
    arrows: &'static [(&'static str, &'static str)],
}

const FLOW: &[Entry] = &[
    ("a[Text]", "a box with a text", "a[‸]"),
    ("a(Text)", "a box with round corners", "a(‸)"),
    ("a([Text])", "a start or an end", "a([‸])"),
    ("a{Text}", "a question", "a{‸}"),
    ("a[(Text)]", "a store of data", "a[(‸)]"),
    ("a --> b", "an arrow between two boxes", "a --> b‸"),
    ("a -- Text --> b", "an arrow with a text", "a -- ‸ --> b"),
    ("a -.-> b", "a dashed arrow", "a -.-> b‸"),
    ("subgraph Name", "a frame around boxes", "subgraph ‸\nend\n"),
];
const SEQUENCE: &[Entry] = &[
    ("participant A", "someone who takes part", "participant ‸"),
    ("actor A", "a person who takes part", "actor ‸"),
    ("A->>B: Text", "a message", "A->>B: ‸"),
    ("A-->>B: Text", "an answer", "A-->>B: ‸"),
    (
        "Note over A: Text",
        "a note above someone",
        "Note over A: ‸",
    ),
    ("loop Text", "messages that repeat", "loop ‸\nend\n"),
    ("alt Text", "one way or another", "alt ‸\nelse\nend\n"),
    ("opt Text", "messages that may be left out", "opt ‸\nend\n"),
    ("activate A", "someone begins to work", "activate ‸"),
];
const STATES: &[Entry] = &[
    ("[*] --> a", "where it begins", "[*] --> ‸"),
    ("a --> b: Text", "a change of the state", "a --> b: ‸"),
    ("a --> [*]", "where it ends", "a --> [*]"),
    (
        "state \"Text\" as a",
        "a state with a longer name",
        "state \"‸\" as a",
    ),
    (
        "state a { … }",
        "states within a state",
        "state a {\n  ‸\n}\n",
    ),
];
const CLASSES: &[Entry] = &[
    ("class A", "a class", "class ‸"),
    (
        "class A { … }",
        "a class with its members",
        "class A {\n  +name String\n  +run()\n}\n",
    ),
    ("A <|-- B", "B is a kind of A", "A <|-- B"),
    ("A *-- B", "B is a part of A", "A *-- B"),
    ("A o-- B", "A has B", "A o-- B"),
    ("A --> B : Text", "A knows B", "A --> B : ‸"),
];
const RELATIONS: &[Entry] = &[
    (
        "A ||--o{ B : has",
        "one A has any number of B",
        "A ||--o{ B : ‸",
    ),
    ("A ||--|| B : has", "one A has one B", "A ||--|| B : ‸"),
    ("A }o--o{ B : has", "many A have many B", "A }o--o{ B : ‸"),
    (
        "A { … }",
        "an entity with its attributes",
        "A {\n  int id PK\n  string name\n}\n",
    ),
];
const GANTT: &[Entry] = &[
    ("title Text", "a title", "title ‸"),
    (
        "dateFormat YYYY-MM-DD",
        "how the days are written",
        "dateFormat YYYY-MM-DD",
    ),
    ("section Name", "a group of tasks", "section ‸"),
    (
        "Text :a, 2026-01-05, 5d",
        "a task: its name, its day and how long it takes",
        "‸ :a, 2026-01-05, 5d",
    ),
    (
        "Text :after a, 3d",
        "a task that follows another one",
        "‸ :after a, 3d",
    ),
    (
        "Text :done, a, 2026-01-05, 5d",
        "a task that is done",
        "‸ :done, a, 2026-01-05, 5d",
    ),
    (
        "Text :milestone, 2026-01-12, 0d",
        "a milestone",
        "‸ :milestone, 2026-01-12, 0d",
    ),
];
const PIE: &[Entry] = &[
    ("title Text", "a title", "title ‸"),
    ("\"Name\" : 40", "a part and its value", "\"‸\" : 40"),
];
const MIND: &[Entry] = &[
    ("root((Text))", "the middle", "root((‸))"),
    (
        "Text",
        "a branch; more spaces before it put it below the line above",
        "‸",
    ),
    ("[Text]", "a branch in a box", "[‸]"),
];
const TIMELINE: &[Entry] = &[
    ("title Text", "a title", "title ‸"),
    ("section Name", "a part of the time", "section ‸"),
    ("2026 : Text", "a time and what happened", "2026 : ‸"),
];
const JOURNEY: &[Entry] = &[
    ("title Text", "a title", "title ‸"),
    ("section Name", "a part of the way", "section ‸"),
    (
        "Text: 4: Ann",
        "a step, how good it is from 1 to 5, and who takes it",
        "‸: 4: Ann",
    ),
];
const GIT: &[Entry] = &[
    ("commit", "a commit", "commit"),
    (
        "commit id: \"Text\"",
        "a commit with a name",
        "commit id: \"‸\"",
    ),
    ("branch name", "a new branch", "branch ‸"),
    ("checkout name", "goes to a branch", "checkout ‸"),
    ("merge name", "brings a branch in", "merge ‸"),
];
const QUADRANT: &[Entry] = &[
    ("title Text", "a title", "title ‸"),
    (
        "x-axis Low --> High",
        "the ends across",
        "x-axis ‸ --> High",
    ),
    (
        "y-axis Low --> High",
        "the ends upward",
        "y-axis ‸ --> High",
    ),
    (
        "quadrant-1 Text",
        "the name of the field at the upper right",
        "quadrant-1 ‸",
    ),
    (
        "Name: [0.3, 0.6]",
        "a point; both numbers from 0 to 1",
        "‸: [0.3, 0.6]",
    ),
];
const XY: &[Entry] = &[
    ("title \"Text\"", "a title", "title \"‸\""),
    ("x-axis [Jan, Feb]", "the names across", "x-axis [‸]"),
    (
        "y-axis \"Text\" 0 --> 100",
        "the name and the ends upward",
        "y-axis \"‸\" 0 --> 100",
    ),
    ("bar [20, 40]", "bars", "bar [‸]"),
    ("line [20, 40]", "a line", "line [‸]"),
];
const SANKEY: &[Entry] = &[("From,To,10", "a flow and how wide it is", "‸,To,10")];
const BLOCKS: &[Entry] = &[
    ("columns 3", "how many stand beside each other", "columns 3"),
    ("a[\"Text\"]", "a block", "a[\"‸\"]"),
    ("a:2", "a block that takes two columns", "a:2"),
    ("space", "an empty place", "space"),
    ("a --> b", "an arrow", "a --> b"),
];
const REQUIREMENTS: &[Entry] = &[
    (
        "requirement a { … }",
        "a requirement",
        "requirement a {\n  id: 1\n  text: ‸\n  risk: low\n  verifymethod: test\n}\n",
    ),
    (
        "element b { … }",
        "what meets it",
        "element b {\n  type: ‸\n}\n",
    ),
    ("b - satisfies -> a", "b meets a", "b - satisfies -> a"),
];
const C4: &[Entry] = &[
    ("Person(a, \"Name\")", "a person", "Person(a, \"‸\")"),
    ("System(a, \"Name\")", "a system", "System(a, \"‸\")"),
    (
        "System_Ext(a, \"Name\")",
        "a system of others",
        "System_Ext(a, \"‸\")",
    ),
    (
        "Rel(a, b, \"Text\")",
        "what one has to do with another",
        "Rel(a, b, \"‸\")",
    ),
];

const FLOW_ARROWS: &[(&str, &str)] = &[
    ("-->", "an arrow"),
    ("---", "a line"),
    ("-.->", "a dashed arrow"),
    ("==>", "a strong arrow"),
];
const MESSAGES: &[(&str, &str)] = &[
    ("->>", "a message"),
    ("-->>", "an answer"),
    ("-)", "a message that nobody waits for"),
    ("-x", "a message that gets lost"),
];
const CHANGES: &[(&str, &str)] = &[("-->", "a change of the state")];
const BETWEEN: &[(&str, &str)] = &[
    ("<|--", "is a kind of"),
    ("*--", "is a part of"),
    ("o--", "has"),
    ("-->", "knows"),
    ("..>", "needs"),
];
const MANY: &[(&str, &str)] = &[
    ("||--o{", "one to any number"),
    ("||--|{", "one to one or more"),
    ("||--||", "one to one"),
    ("}o--o{", "many to many"),
];

const KINDS: [Kind; 17] = [
    Kind {
        heads: &["flowchart LR", "flowchart", "graph"],
        means: "boxes and arrows, from left to right",
        lines: FLOW,
        arrows: FLOW_ARROWS,
    },
    Kind {
        heads: &["flowchart TD"],
        means: "boxes and arrows, from top to bottom",
        lines: FLOW,
        arrows: FLOW_ARROWS,
    },
    Kind {
        heads: &["sequenceDiagram"],
        means: "messages in the order of time",
        lines: SEQUENCE,
        arrows: MESSAGES,
    },
    Kind {
        heads: &["stateDiagram-v2", "stateDiagram"],
        means: "states and their changes",
        lines: STATES,
        arrows: CHANGES,
    },
    Kind {
        heads: &["classDiagram", "classDiagram-v2"],
        means: "classes of a program",
        lines: CLASSES,
        arrows: BETWEEN,
    },
    Kind {
        heads: &["erDiagram"],
        means: "entities and their relations",
        lines: RELATIONS,
        arrows: MANY,
    },
    Kind {
        heads: &["gantt"],
        means: "tasks over the time",
        lines: GANTT,
        arrows: &[],
    },
    Kind {
        heads: &["pie"],
        means: "parts of a whole",
        lines: PIE,
        arrows: &[],
    },
    Kind {
        heads: &["mindmap"],
        means: "thoughts around a middle",
        lines: MIND,
        arrows: &[],
    },
    Kind {
        heads: &["timeline"],
        means: "what happened when",
        lines: TIMELINE,
        arrows: &[],
    },
    Kind {
        heads: &["journey"],
        means: "the steps of a user",
        lines: JOURNEY,
        arrows: &[],
    },
    Kind {
        heads: &["gitGraph", "gitGraph:"],
        means: "commits and branches",
        lines: GIT,
        arrows: &[],
    },
    Kind {
        heads: &["quadrantChart"],
        means: "points in four fields",
        lines: QUADRANT,
        arrows: &[],
    },
    Kind {
        heads: &["xychart-beta", "xychart"],
        means: "bars and lines",
        lines: XY,
        arrows: &[],
    },
    Kind {
        heads: &["sankey-beta", "sankey"],
        means: "flows between places",
        lines: SANKEY,
        arrows: &[],
    },
    Kind {
        heads: &["block-beta", "block"],
        means: "blocks in columns",
        lines: BLOCKS,
        arrows: FLOW_ARROWS,
    },
    Kind {
        heads: &["requirementDiagram"],
        means: "requirements and what meets them",
        lines: REQUIREMENTS,
        arrows: &[],
    },
];
const PLANS: Kind = Kind {
    heads: &[
        "C4Context",
        "C4Container",
        "C4Component",
        "C4Dynamic",
        "C4Deployment",
    ],
    means: "a software system and its surroundings",
    lines: C4,
    arrows: &[],
};

/// The bytes of the line that names the kind: the first one that is neither empty, a comment nor a head
/// between lines of three hyphens.
fn header(text: &str) -> std::ops::Range<usize> {
    let mut head = false;
    let mut number = 0;
    for (at, line) in text.lines().enumerate() {
        number = at + 1;
        let line = line.trim();
        if line == "---" && (head || text[..whole_line(text, number).start].trim().is_empty()) {
            head = !head;
        } else if !head && !line.is_empty() && !line.starts_with("%%") {
            return whole_line(text, number);
        }
    }
    let end = whole_line(text, number.max(1));
    end.end..end.end
}

/// The kind that a line names.
fn kind(line: &str) -> Option<&'static Kind> {
    let first = line.split_whitespace().next()?;
    let own = |kind: &&Kind| kind.heads.contains(&first);
    if PLANS.heads.contains(&first) {
        return Some(&PLANS);
    }
    KINDS.iter().find(own)
}

/// The text in the brackets that `rest` begins with; only the beginning of a long one.
fn title(rest: &str) -> &str {
    const MOST: usize = 200;
    let end = rest
        .char_indices()
        .nth(MOST)
        .map_or(rest.len(), |(at, _)| at);
    let title = rest[..end].trim_start_matches(['[', '(', '{', '"', '/']);
    title
        .split(['"', ']', ')', '}', '/'])
        .next()
        .unwrap_or_default()
}

/// The names that a text uses, in their order, without `typed`.
fn names<'a>(text: &'a str, kind: &Kind, typed: &str) -> Vec<(&'a str, &'a str)> {
    const MOST: usize = 200;
    const WORDS: [&str; 24] = [
        "participant",
        "actor",
        "class",
        "state",
        "subgraph",
        "end",
        "loop",
        "alt",
        "else",
        "opt",
        "Note",
        "over",
        "note",
        "as",
        "activate",
        "deactivate",
        "direction",
        "style",
        "classDef",
        "linkStyle",
        "par",
        "and",
        "LR",
        "TD",
    ];
    let mut out: Vec<(&str, &str)> = Vec::new();
    for line in text.lines().skip(1) {
        // What stands behind a colon or in brackets is a text of the user.
        let mut rest = line.split("%%").next().unwrap_or_default();
        if kind.arrows != FLOW_ARROWS {
            rest = rest.split(':').next().unwrap_or_default();
        }
        let mut open = String::new();
        let mut from = None;
        for (at, c) in rest.char_indices().chain([(rest.len(), ' ')]) {
            let letter = c.is_alphanumeric() || c == '_';
            match (from, letter && open.is_empty()) {
                (None, true) => from = Some(at),
                (Some(start), false) => {
                    let name = &rest[start..at];
                    let known = WORDS.contains(&name) || name == typed || out.len() == MOST;
                    let title = if matches!(c, '[' | '(' | '{') {
                        title(&rest[at..])
                    } else {
                        ""
                    };
                    match out.iter_mut().find(|(other, _)| *other == name) {
                        Some(found) if found.1.is_empty() => found.1 = title,
                        None if !known => out.push((name, title)),
                        _ => {}
                    }
                    from = None;
                }
                _ => {}
            }
            match c {
                '[' | '(' | '{' => open.push(c),
                ']' | ')' | '}' => {
                    open.pop();
                }
                '"' if open.ends_with('"') => {
                    open.pop();
                }
                '"' => open.push('"'),
                _ => {}
            }
        }
    }
    out
}

impl DiagramState {
    /// What can stand at the byte `caret` of a Mermaid text: the kinds of diagrams that Rune draws at its
    /// beginning, then the lines of its kind, the arrows, and the names that the text already has. `say`
    /// gives the details in the language of the user, such as
    /// [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let header = header(text);
        let line = aid.line();
        let start = line.trim_start();
        if caret <= header.end {
            let typed = caret - start.len()..caret;
            for kind in KINDS.iter().chain([&PLANS]) {
                let head = kind.heads[0];
                aid.add(&typed, head, kind.means, &format!("{head}\n"));
            }
            return aid.done();
        }
        let Some(kind) = kind(&text[header.clone()]) else {
            return Vec::new();
        };
        let typed = aid.word(|c| c.is_alphanumeric() || c == '_');
        let word = &aid.before[typed.clone()];
        let used = names(&text[header.start..], kind, word);
        let place = start[..start.len() - word.len()].trim_end();
        let here = aid.here();
        if place.is_empty() {
            let all = caret - start.len()..caret;
            aid.all(&all, kind.lines);
            if !kind.arrows.is_empty() || kind.heads[0] == "gitGraph" {
                for (name, title) in used {
                    aid.add_said(&typed, name, short(title), name);
                }
            }
            return aid.done();
        }
        // A text of the user stands behind a colon and in brackets.
        let written = place.rfind(['[', '(', '{', '"']) > place.rfind([']', ')', '}'])
            || (kind.arrows != FLOW_ARROWS && place.contains(':'));
        if written
            || kind.arrows.is_empty()
                && !place.starts_with("checkout")
                && !place.starts_with("merge")
        {
            return aid.done();
        }
        let behind_arrow = place.ends_with(['>', '-', '=', '{', '|', ')', 'x', 'o', '<'])
            && !place.ends_with("])")
            || place.starts_with("Note")
            || !place.contains(char::is_whitespace) && FIRST.contains(&place);
        if behind_arrow || kind.arrows.is_empty() {
            for (name, title) in used {
                aid.add_said(&typed, name, short(title), name);
            }
        } else if word.is_empty() {
            let arrows: Vec<(String, &str)> = kind
                .arrows
                .iter()
                .map(|(arrow, means)| {
                    let gap = if aid.before.ends_with(' ') { "" } else { " " };
                    (format!("{gap}{arrow} "), *means)
                })
                .collect();
            for (arrow, means) in arrows {
                aid.add(&here, arrow.trim(), means, &arrow);
            }
        }
        aid.done()
    }

    /// How the lines of the kind of diagram are written that `text` is, for the help beside it. Without a
    /// known kind these are the kinds that Rune draws.
    pub fn hints(text: &str, say: Say<'_>) -> Vec<SourceHint> {
        if let Some(kind) = kind(&text[header(text)]) {
            let lines = kind.lines.iter().map(|(label, means, _)| (*label, *means));
            return hints(&lines.collect::<Vec<_>>(), say);
        }
        let kinds = KINDS.iter().chain([&PLANS]);
        let kinds: Vec<_> = kinds.map(|kind| (kind.heads[0], kind.means)).collect();
        hints(&kinds, say)
    }
}

/// The words before a name.
const FIRST: [&str; 9] = [
    "participant",
    "actor",
    "activate",
    "deactivate",
    "class",
    "state",
    "style",
    "checkout",
    "merge",
];

impl DiagramProblem {
    /// The problem in words, with the bytes of `text` that it is about. `say` gives the words in the
    /// language of the user.
    pub fn mistake(self, text: &str, say: Say<'_>) -> SourceMistake {
        let first = header(text);
        match self {
            DiagramProblem::Unsupported => SourceMistake::new(
                first,
                say(
                    "This kind of diagram is not known. The first line names it, such as flowchart LR.",
                ),
            ),
            DiagramProblem::Nothing => {
                // The first line below the header is the one that Rune looked at.
                let below = text[first.end..]
                    .lines()
                    .skip(1)
                    .position(|line| !line.trim().is_empty());
                let before = text[..first.end].matches('\n').count() + 2;
                let line = below.map_or(first.clone(), |at| whole_line(text, before + at));
                SourceMistake::new(
                    line,
                    say("Nothing of this can be drawn. The help shows how a line is written."),
                )
            }
            DiagramProblem::TooManyItems | DiagramProblem::TooComplex => {
                SourceMistake::anywhere(say("This is too much to draw."))
            }
            DiagramProblem::TooDeep => SourceMistake::anywhere(say("This is nested too deeply.")),
            DiagramProblem::Unavailable => {
                SourceMistake::anywhere(say("The drawing is not available."))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::graph::DiagramLimits;

    /// What Rune says about a text.
    fn problem(text: &str) -> Option<DiagramProblem> {
        let mut state = DiagramState::new("t");
        state.set_source(text, &DiagramLimits::default()).unwrap();
        state.problem()
    }

    #[test]
    fn every_line_that_is_offered_is_drawn() {
        for kind in KINDS.iter().chain([&PLANS]) {
            for (label, _, insert) in kind.lines {
                // Bars and lines take numbers.
                let word = if kind.heads[0] == "xychart-beta" {
                    "5"
                } else {
                    "Text"
                };
                let own = insert.replace('‸', word);
                let own = own.replace("else\nend", "A->>B: Text\nelse\nA->>B: Text\nend");
                let own = own.replace("Text\nend", "Text\nA->>B: Text\nend");
                // A title alone is no diagram, so one of the lines stands with it.
                let any = kind.lines.iter().any(|(_, _, more)| {
                    let more = more.replace('‸', word);
                    let both = format!("{}\n{own}\n{more}\n{own}\n", kind.heads[0]);
                    problem(&both).is_none()
                });
                assert!(any, "{}: {label}", kind.heads[0]);
            }
            for head in kind.heads {
                assert_eq!(
                    super::kind(head).map(|k| k.means),
                    super::kind(kind.heads[0]).map(|k| k.means)
                );
            }
        }
    }

    #[test]
    fn names_and_arrows_of_the_text_are_offered() {
        let say = |text: &str| text.to_owned();
        let labels = |text: &str| -> Vec<String> {
            let caret = text.find('^').unwrap();
            let text = text.replace('^', "");
            let all = DiagramState::suggest(&text, caret, &say);
            all.into_iter().map(|o| o.label).collect()
        };
        let flow = "flowchart LR\n  order[Order received] --> stock{In stock?}\n  ";
        assert_eq!(labels(&format!("{flow}stock --> ^")), ["order", "stock"]);
        assert_eq!(labels(&format!("{flow}stock ^"))[0], "-->");
        assert!(labels(&format!("{flow}stock[In ^")).is_empty());
        assert!(labels(&format!("{flow}^")).contains(&"order".to_owned()));
        let sequence = "sequenceDiagram\n participant App\n App->>Server: Save it\n ";
        assert_eq!(labels(&format!("{sequence}App->>^")), ["App", "Server"]);
        assert!(labels("^").contains(&"sequenceDiagram".to_owned()));
        assert!(labels("kanban\n ^").is_empty());
    }

    #[test]
    fn a_problem_names_its_line() {
        let say = |text: &str| text.to_owned();
        let at = |text: &str| {
            let found = problem(text).unwrap().mistake(text, &say);
            text[found.at.unwrap()].to_owned()
        };
        assert_eq!(at("%% first\nkanban\n todo"), "kanban");
        assert_eq!(
            at("sankey-beta\n\n  not,a number,here"),
            "not,a number,here"
        );
    }
}
