//! The page `bibliography`: a short text about well-known works, with its citations in three styles
//! (`bibliography@v1`).

use rune::El;
use rune_kit_extended::model::bibliography::{
    Bibliography, BibliographyFault, BibliographyLimits, CitationStyle, CitationWords,
};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::bibliography::{CitedState, CitedView, CitedViewEvent, FaultList};
use rune_kit_extended::view::document::DocumentLimits;

use super::patterns::button;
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

/// The state of the page.
pub struct Works {
    pub(super) state: CitedState,
    style: usize,
    /// Whether the file has mistakes.
    broken: bool,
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
            broken: false,
            faults: Vec::new(),
            said: String::new(),
        };
        works.read();
        works
    }

    fn read(&mut self) {
        let file = if self.broken { broken() } else { FILE.into() };
        let Ok(read) = Bibliography::read(&file, &BibliographyLimits::default()) else {
            return;
        };
        self.faults = read.faults;
        let _ = self.state.set_text(
            TEXT,
            &read.bibliography,
            &STYLES[self.style].1(),
            &CitationWords::default(),
            &DocumentLimits::default(),
        );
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
    let label = if works.broken {
        "Read the correct file"
    } else {
        "Read a file with mistakes"
    };
    let file = button(k, "works-file", label, |s| {
        s.works.broken = !s.works.broken;
        s.works.read();
    });
    let controls = layout::controls(k, [layout::choice(k, styles, CHOICE).build(k), file]);
    let view = CitedView::new(
        |s: &Gallery| &s.works.state,
        |s: &mut Gallery| &mut s.works.state,
    )
    .on_event(|s, event, _| s.works.event(event))
    .build(state, k);
    let said = layout::status(k, "works-said", &works.said);
    let faults = FaultList::new(&works.faults).build(k);
    if phone::compact(k).on {
        // The mistakes would hide behind a button in the side column.
        let main = rune::col().grow(1.0).min_h(0.0).self_stretch();
        let main = main.gap(space::of(k).group).children(faults).child(view);
        return layout::told(k, Some(controls), said, main, None);
    }
    let side = faults.map(|faults| layout::side(k, "works-faults", [faults]));
    layout::told(k, Some(controls), said, layout::card(k, view), side)
}
