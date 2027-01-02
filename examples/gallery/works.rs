//! The page `bibliography`: a short text about well-known works, with its citations in three styles
//! (`bibliography@v1`).

use std::rc::Rc;

use rune::El;
use rune_kit_extended::model::base::SourceMistake;
use rune_kit_extended::model::bibliography::{
    Bibliography, BibliographyFault, BibliographyLimits, CitationStyle, CitationWords,
};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::bibliography::{CitedState, CitedView, CitedViewEvent, FaultList};
use rune_kit_extended::view::document::DocumentLimits;
use rune_kit_extended::view::patterns::{SourceDraft, SourceEditor};

use super::patterns::button;
use super::written::{self, EDIT, Kind, Written};
use super::{Gallery, layout, phone, space};

const TEXT: &str = "\
# Where some ideas come from

@shannon48 gave the bit its name and measured how much a message can say. Twelve years before, \
@turing37 [pp. 230-265] had described a machine that computes whatever can be computed, as an answer to a \
question that @goedel31 had opened.

## Programs and data

- Large collections of data became tables [@codd70, p. 377].
- Programs lost their jumps [see @dijkstra68].
- Programs became something to read [@knuth84lit], and so did their printed pages [@knuth84tex, chap. 1].

## Many computers

Computers without a common clock can still agree on an order [@lamport78], even if some of them lie \
[@lamport82]. Messages stay secret without a key that both sides share [@rsa78]. All of it still counts \
[@shannon48; @codd70; @lamport78; @rsa78; @lamport82].
";

const FILE: &str = r#"@string{cacm = "Communications of the ACM"}

@article{shannon48,
  author  = {Shannon, Claude E.},
  title   = {A Mathematical Theory of Communication},
  journal = {Bell System Technical Journal},
  volume  = 27, number = 3, pages = {379--423}, year = 1948,
  doi     = {10.1002/j.1538-7305.1948.tb01338.x}
}
@article{turing37,
  author  = {Turing, Alan M.},
  title   = {On Computable Numbers, with an Application to the {Entscheidungsproblem}},
  journal = {Proceedings of the London Mathematical Society},
  volume  = {s2-42}, number = 1, pages = {230--265}, year = 1937,
  doi     = {10.1112/plms/s2-42.1.230}
}
@article{goedel31,
  author  = {G{\"o}del, Kurt},
  title   = {{\"U}ber formal unentscheidbare {S}{\"a}tze der {Principia Mathematica} und verwandter {Systeme} {I}},
  journal = {Monatshefte f{\"u}r Mathematik und Physik},
  volume  = 38, pages = {173--198}, year = 1931,
  doi     = {10.1007/BF01700692}
}
@article{codd70,
  author  = {Codd, Edgar F.},
  title   = {A Relational Model of Data for Large Shared Data Banks},
  journal = cacm, volume = 13, number = 6, pages = {377--387}, year = 1970,
  doi     = {10.1145/362384.362685}
}
@article{dijkstra68,
  author  = {Edsger W. Dijkstra},
  title   = {Go To Statement Considered Harmful},
  journal = cacm, volume = 11, number = 3, pages = {147--148}, year = 1968,
  doi     = {10.1145/362929.362947}
}
@article{knuth84lit,
  author  = {Donald E. Knuth},
  title   = {Literate Programming},
  journal = {The Computer Journal},
  volume  = 27, number = 2, pages = {97--111}, year = 1984,
  doi     = {10.1093/comjnl/27.2.97}
}
@book{knuth84tex,
  author    = {Donald E. Knuth},
  title     = {The {\TeX}book},
  publisher = {Addison-Wesley}, address = {Reading, Massachusetts}, year = 1984
}
@article{lamport78,
  author  = {Lamport, Leslie},
  title   = {Time, Clocks, and the Ordering of Events in a Distributed System},
  journal = cacm, volume = 21, number = 7, pages = {558--565}, year = 1978,
  doi     = {10.1145/359545.359563}
}
@article{lamport82,
  author  = {Lamport, Leslie and Shostak, Robert and Pease, Marshall},
  title   = {The {Byzantine} Generals Problem},
  journal = {ACM Transactions on Programming Languages and Systems},
  volume  = 4, number = 3, pages = {382--401}, year = 1982,
  doi     = {10.1145/357172.357176}
}
@article{rsa78,
  author  = {Rivest, Ronald L. and Shamir, Adi and Adleman, Leonard},
  title   = {A Method for Obtaining Digital Signatures and Public-Key Cryptosystems},
  journal = cacm, volume = 21, number = 2, pages = {120--126}, year = 1978,
  doi     = {10.1145/359340.359342}
}
"#;

/// A name and what makes the style.
type Style = (&'static str, fn() -> CitationStyle);

/// The styles with their names.
const STYLES: [Style; 3] = [
    ("Numbers", CitationStyle::numbers),
    ("Names and years", CitationStyle::author_year),
    ("Letters", CitationStyle::letters),
];
/// The width of the choice, in points.
const CHOICE: f32 = 420.0;

/// The lines that each of the two texts shows, at least and at most.
const ROWS: (usize, usize) = (6, 12);

/// A file of works. What is wrong in it leaves out a part, and the rest is read.
static BIBTEX: Kind<()> = Kind {
    label: "Works in BibTeX",
    read: |_| Ok(()),
    suggest: |text, caret| Bibliography::suggest(text, caret, &str::to_owned),
    hints: |_| Bibliography::hints(&str::to_owned),
};

/// The state of the page.
pub struct Works {
    pub(super) state: CitedState,
    style: usize,
    text: SourceDraft,
    file: Written<()>,
    /// The works of the file, whose names the text can cite.
    works: Rc<Bibliography>,
    faults: Vec<BibliographyFault>,
    said: String,
}

/// The file as it is when somebody forgot two signs.
fn broken() -> String {
    FILE.replacen("@article{codd70,", "@article{,", 1).replacen(
        "pages = {147--148}, year",
        "pages = {147--148} year",
        1,
    )
}

impl Works {
    pub fn new() -> Works {
        let mut works = Works {
            state: CitedState::new("works"),
            style: 0,
            text: SourceDraft::new(TEXT).with_help(),
            file: Written::new(&BIBTEX, FILE),
            works: Rc::default(),
            faults: Vec::new(),
            said: String::new(),
        };
        works.read();
        works
    }

    /// Whether the file is the one with the mistakes.
    fn is_broken(&self) -> bool {
        self.file.text() == broken()
    }

    fn read(&mut self) {
        let too_long = || Some(SourceMistake::anywhere("This text is too long."));
        let read = Bibliography::read(self.file.text(), &BibliographyLimits::default());
        let Ok(read) = read else {
            self.file.draft.set_mistake(too_long());
            return;
        };
        self.faults = read.faults;
        self.works = Rc::new(read.bibliography);
        let first = self.faults.first();
        let mistake = first.map(|fault| fault.mistake(self.file.text(), &str::to_owned));
        self.file.draft.set_mistake(mistake);
        let shown = self.state.set_text(
            self.text.text(),
            &self.works,
            &STYLES[self.style].1(),
            &CitationWords::default(),
            &DocumentLimits::default(),
        );
        let mistake = match shown {
            Ok(()) => self.missing(),
            Err(_) => too_long(),
        };
        self.text.set_mistake(mistake);
    }

    /// The first citation of a work that the file does not have.
    fn missing(&self) -> Option<SourceMistake> {
        let name = self.state.cited().missing().first()?;
        let words = "The file has no work with this name.";
        let at = self.text.text().find(&format!("@{name}"));
        let mistake = match at {
            Some(at) => SourceMistake::new(at..at + 1 + name.len(), words),
            None => SourceMistake::anywhere(words),
        };
        Some(mistake.still_drawn())
    }

    fn event(&mut self, event: CitedViewEvent) {
        if let CitedViewEvent::Link(_) = event {
            self.said = String::from("The host decides whether to open this address.");
        }
    }
}

/// The body of the page.
pub(super) fn page(state: &Gallery, k: &Kit) -> El {
    let works = &state.works;
    let names = STYLES.map(|(name, _)| name);
    let styles = SegmentedControl::new(&names, Some(works.style))
        .key("works-style")
        .label("Style of the citations")
        .on_pick(|s: &mut Gallery, at, _| {
            s.works.style = at.min(STYLES.len() - 1);
            s.works.read();
        });
    let broken = works.is_broken();
    let label = if broken {
        "Read the correct file"
    } else {
        "Read a file with mistakes"
    };
    let file = button(k, "works-file", label, move |s| {
        let file = if broken { FILE.into() } else { self::broken() };
        s.works.file.rewrite(&file);
        s.works.read();
    });
    let controls = layout::controls(k, [layout::choice(k, styles, CHOICE).build(k), file]);
    let view = CitedView::new(
        |s: &Gallery| &s.works.state,
        |s: &mut Gallery| &mut s.works.state,
    )
    .on_event(|s, event, _| s.works.event(event))
    .build(state, k)
    .label("Text with citations");
    let said = layout::status(k, "works-said", &works.said);
    let faults = FaultList::new(&works.faults).build(k);
    let texts = texts(state, k, works);
    if phone::compact(k).on {
        // The mistakes would hide behind a button in the side column.
        let main = rune::col().grow(1.0).min_h(0.0).self_stretch();
        let main = main.gap(space::of(k).group).children(faults).child(view);
        let side = Some(written::column(k, "works-texts", texts));
        let page = layout::work_with(k, EDIT, Some(controls), main, side);
        return if phone::compact(k).aside {
            page
        } else {
            page.child(said)
        };
    }
    let faults = faults.map(|faults| rune::col().key("works-faults").w_full().child(faults));
    let side = written::column(k, "works-texts", faults.into_iter().chain(texts));
    layout::told(k, Some(controls), said, layout::card(k, view), Some(side))
}

/// The text with the citations, and the file of the works that it cites.
fn texts(state: &Gallery, k: &Kit, works: &Works) -> [El; 2] {
    let known = Rc::clone(&works.works);
    let text = SourceEditor::new("works-text", "Text in Markdown", &works.text)
        .rows(ROWS.0, ROWS.1)
        .suggest(move |text, caret| known.suggest_citations(text, caret, &str::to_owned))
        .guide(Bibliography::citation_hints(&str::to_owned))
        .on_change(
            |g: &mut Gallery| Some(&mut g.works.text),
            |g: &mut Gallery, _| g.works.read(),
        )
        .build_in(k, &mut state.layers.borrow_mut());
    let file = written::editor(
        state,
        k,
        ("works-bibtex", ROWS),
        &works.file,
        |g| Some(&mut g.works.file),
        |g| g.works.read(),
    );
    [text, file]
}
