//! The box in which a formula is written (`formula-input`), and how it stands in Markdown.

use std::ops::Range;
use std::rc::Rc;

use rune::{El, Tx, col, row};
use rune_kit::{Button, ButtonVariant, Kit, Popover, SegmentedControl};

#[cfg(feature = "markdown-editor")]
use super::source;
#[cfg(feature = "markdown-editor")]
use super::state::MarkdownEditorState;
#[cfg(feature = "markdown-editor")]
use super::view::Link;
use crate::model::editor::{BlockDocument, BlockKind, RichText, TextChange, insert_block};
use crate::model::math::{MathPart, MathStyle, math_parts};
use crate::view::math::{FormulaDraft, FormulaInput, FormulaInputEvent};
use crate::view::messages::MathInputMessages;
use crate::view::tokens::{measures, segments};

/// The widest the box gets, in points.
const WIDTH: f32 = 440.0;

/// A formula that is being written.
pub(super) struct Writing {
    pub(super) draft: FormulaDraft,
    /// What it replaces: the place and the words that stood there.
    pub(super) old: Option<(Range<usize>, String)>,
    /// Whether there was a formula before.
    pub(super) change: bool,
}

impl Writing {
    /// A box that shows `tex`; without it if it is too long to be a formula.
    pub(super) fn new(style: MathStyle, tex: &str) -> Writing {
        let mut draft = FormulaDraft::new(style);
        // A longer text stays where it is, and the box is empty.
        let _ = draft.open(tex);
        Writing {
            draft,
            old: None,
            change: false,
        }
    }

    /// Follows what others change in the text; `moved` gives where a place is now. Where the words
    /// are not the same any more, the formula replaces nothing.
    pub(super) fn follow(&mut self, moved: impl Fn(usize) -> Option<usize>) {
        self.old = self.old.take().and_then(|(range, words)| {
            // What comes in just before the words does not belong to them.
            let end = moved(range.end)?;
            Some((end.checked_sub(range.len())?..end, words))
        });
    }

    /// A box for a formula that is there already: it stands at `range` as `words`.
    pub(super) fn again(style: MathStyle, tex: &str, range: Range<usize>, words: &str) -> Writing {
        Writing {
            old: Some((range, words.to_owned())),
            change: true,
            ..Writing::new(style, tex)
        }
    }

    /// A box for a new formula, which begins with the selected `words` at `range`.
    pub(super) fn fresh(style: MathStyle, range: Range<usize>, words: &str) -> Writing {
        let writing = Writing::new(style, words);
        // What is too long to be a formula is not replaced by one.
        let old = (!writing.draft.is_empty()).then(|| (range, words.to_owned()));
        Writing { old, ..writing }
    }

    /// The formula as it goes into a document: a blank line would end it there.
    pub(super) fn tex(&self) -> Option<(String, MathStyle)> {
        let formula = self.draft.formula()?;
        let lines = formula.tex().lines().map(str::trim_end);
        let lines: Vec<&str> = lines.filter(|line| !line.is_empty()).collect();
        Some((lines.join("\n").trim().to_owned(), self.draft.style()))
    }
}

/// Says for a closure that what it finds lives as long as the host.
pub(super) fn finder<S, F>(find: F) -> F
where
    F: for<'s> Fn(&'s mut S) -> &'s mut Option<Writing> + Copy + 'static,
{
    find
}

/// The key of the box of an editor.
pub(super) fn key(editor: &str) -> String {
    format!("{editor}/formula-box")
}

/// The key of the field in it.
pub(super) fn field(editor: &str) -> String {
    format!("{}/input/tex", key(editor))
}

/// The button `trigger` with the box, which goes to `layer` while it is open.
pub(super) struct FormulaBox<'a, F, I> {
    pub(super) editor: &'a str,
    pub(super) writing: Option<&'a Writing>,
    /// Finds what is written in the host.
    pub(super) of: F,
    pub(super) insert: I,
    /// Where the focus goes when the box closes.
    pub(super) back: Option<String>,
}

impl<F, I> FormulaBox<'_, F, I> {
    pub(super) fn build<S: 'static>(self, kit: &Kit, trigger: El, layer: &mut Vec<El>) -> El
    where
        F: for<'s> Fn(&'s mut S) -> &'s mut Option<Writing> + Copy + 'static,
        I: Fn(&mut S, &mut Tx) + 'static,
    {
        let texts = kit.ext::<MathInputMessages>();
        let layout = measures(kit);
        let (key, of) = (key(self.editor), self.of);
        let window = rune::memo::window_size().map_or(f32::INFINITY, |(width, _)| width);
        let mut frame = Popover::new(key.clone())
            .trigger(trigger)
            .label(texts.formula.clone())
            .open(self.writing.is_some())
            .width(WIDTH.min(window - 2.0 * layout.space.panel))
            .on_close(move |s: &mut S| *of(s) = None);
        if let Some(back) = self.back.clone() {
            frame = frame.focus_return_key(back);
        }
        if let Some(writing) = self.writing {
            frame = frame.child(content(kit, &key, writing, of, self.insert, self.back));
        }
        frame.build(kit, layer)
    }
}

fn content<S: 'static>(
    kit: &Kit,
    key: &str,
    writing: &Writing,
    of: impl for<'s> Fn(&'s mut S) -> &'s mut Option<Writing> + Copy + 'static,
    insert: impl Fn(&mut S, &mut Tx) + 'static,
    back: Option<String>,
) -> El {
    let texts = kit.ext::<MathInputMessages>();
    let space = measures(kit).space;
    let insert = Rc::new(insert);
    let enter = Rc::clone(&insert);
    let input = FormulaInput::new(
        format!("{key}/input"),
        texts.formula.clone(),
        &writing.draft,
    )
    .on_event_opt(
        move |s: &mut S| of(s).as_mut().map(|writing| &mut writing.draft),
        move |s: &mut S, event, tx| match event {
            FormulaInputEvent::Changed => {}
            FormulaInputEvent::Submitted => enter(s, tx),
            FormulaInputEvent::Cancelled => {
                *of(s) = None;
                if let Some(back) = &back {
                    tx.focus(back.clone(), tx.by_keys());
                }
            }
        },
    );
    let own = writing.draft.style() == MathStyle::Display;
    let place = SegmentedControl::new(&[&texts.in_line, &texts.own_line], Some(usize::from(own)))
        .key(format!("{key}/place"))
        .label(texts.place.clone())
        .fit()
        .on_pick(move |s: &mut S, at, _| {
            if let Some(writing) = of(s) {
                let styles = [MathStyle::Text, MathStyle::Display];
                writing.draft.set_style(styles[at.min(1)]);
            }
        });
    let name = if writing.change {
        &texts.change
    } else {
        &texts.insert
    };
    let button = Button::new(name.clone())
        .variant(ButtonVariant::Contrast)
        .press_on_return(true)
        .disabled(writing.draft.formula().is_none())
        .on_press(move |s: &mut S, tx: &mut Tx| insert(s, tx));
    col()
        .self_stretch()
        .gap(space.group)
        .child(input.build(kit))
        .child(
            row()
                .self_stretch()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(space.related)
                .child(place.build(&segments(kit)))
                .child(
                    row()
                        .grow(1.0)
                        .justify_end()
                        .child(button.build(kit).key(format!("{key}/insert"))),
                ),
        )
}

// --- Markdown ---

#[cfg(feature = "markdown-editor")]
/// Opens the box for the formula at the caret, the selected words, or a new one.
pub(super) fn open(state: &mut MarkdownEditorState, tx: &mut Tx) {
    let selection = state.selection();
    let writing = if let Some((range, tex, style)) = at(state.text(), &selection) {
        Writing::again(style, &tex, range.clone(), &state.text()[range])
    } else {
        let line = state.text()[..selection.start].rsplit('\n').next();
        let alone = selection.is_empty() && line.is_some_and(|line| line.trim().is_empty());
        let style = if alone {
            MathStyle::Display
        } else {
            MathStyle::Text
        };
        let words = &state.text()[selection.clone()];
        Writing::fresh(style, selection.clone(), words)
    };
    state.menu = false;
    state.formula = Some(writing);
    // A text that still says that it has the focus would take it back.
    state.edit.focused = false;
    tx.focus(field(&state.key), false);
}

/// The fence of `math` around the selection, with its lines, and the formula in it.
pub(super) fn fence(text: &str, selection: &Range<usize>) -> Option<(Range<usize>, String)> {
    // The start of the open fence, its signs, and where its content begins if that is a formula.
    let mut open: Option<(usize, &str, Option<usize>)> = None;
    let mut at = 0;
    for whole in text.split_inclusive('\n') {
        let (start, line) = (at, whole.trim_end());
        at += whole.len();
        let bare = line.trim_start_matches(' ');
        let deep = line.len() - bare.len();
        let sign = bare.chars().next().filter(|c| matches!(c, '`' | '~'));
        let rest = sign.map_or(bare, |sign| bare.trim_start_matches(sign));
        let signs = &bare[..bare.len() - rest.len()];
        let fences = signs.len() >= 3 && deep < 4;
        match open {
            None if start > selection.start => return None,
            None if fences && !(signs.starts_with('`') && rest.contains('`')) => {
                // One that stands in a list would lose its place there.
                let formula = deep == 0 && rest.trim() == "math";
                open = Some((start, signs, formula.then_some(at)));
            }
            Some((from, first, content))
                if fences && rest.is_empty() && signs.starts_with(first) =>
            {
                let to = start + line.len();
                if from <= selection.start && selection.end <= to {
                    let tex = text[content?..start].trim().to_owned();
                    return Some((from..to, tex));
                }
                open = None;
            }
            _ => {}
        }
    }
    None
}

/// The formula around the selection: its place, its text and how it stands.
fn at(text: &str, selection: &Range<usize>) -> Option<(Range<usize>, String, MathStyle)> {
    if let Some((range, tex)) = fence(text, selection) {
        return Some((range, tex, MathStyle::Display));
    }
    // A dollar sign in another paragraph has nothing to do with this one.
    let from = text[..selection.start].rfind("\n\n").map_or(0, |i| i + 2);
    let to = text[selection.end..].find("\n\n");
    let to = to.map_or(text.len(), |i| selection.end + i);
    let mut place = from;
    for part in math_parts(&text[from..to]) {
        let (MathPart::Words(source) | MathPart::Formula { source, .. }) = part;
        // The backslash of `\$` is in no part.
        place += usize::from(!text[place..].starts_with(source));
        let start = place;
        match part {
            MathPart::Words(words) => place += words.len(),
            MathPart::Formula { tex, style, source } => {
                place += source.len();
                if start <= selection.start && selection.end <= place {
                    return Some((start..place, tex.trim().to_owned(), style));
                }
            }
        }
    }
    None
}

#[cfg(feature = "markdown-editor")]
/// Puts the formula in the text and closes the box.
pub(super) fn insert<S: 'static>(link: &Link<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.state_mut)(s);
    let Some((tex, style)) = state.formula.as_ref().and_then(Writing::tex) else {
        return;
    };
    let old = state.formula.take().and_then(|writing| writing.old);
    let focus = source::key(state);
    link.act(s, tx, |state| {
        // The host may have changed the text since the box opened.
        let there = |(range, words): &(Range<usize>, String)| {
            state.text().get(range.clone()) == Some(words.as_str())
        };
        let place = old.filter(there).map(|(range, _)| range);
        Some(change(
            state.text(),
            state.selection().end,
            place,
            &tex,
            style,
        ))
    });
    tx.focus(focus, false);
}

/// A formula as it stands in a sentence; `None` if a dollar sign within it would end it there, or a
/// comment would go on over the next line. A paragraph of its own can hold that.
pub(super) fn in_line(tex: &str) -> Option<String> {
    let comment = |line: &str| {
        let mut signs = line.chars();
        while let Some(sign) = signs.next() {
            match sign {
                '%' => return true,
                '\\' => drop(signs.next()),
                _ => {}
            }
        }
        false
    };
    let last = tex.rfind('\n').unwrap_or(0);
    if tex[..last].lines().any(comment) {
        return None;
    }
    let line = format!("${}$", tex.replace('\n', " "));
    let found = RichText::new(line.as_str()).formulas();
    let whole = found.first() == Some(&(0..line.len()));
    whole.then_some(line)
}

/// The gaps that a formula in a sentence needs before and behind it: beside a letter or a digit its
/// signs would be dollar signs, as in `US$5`, and beside another dollar sign or a backslash too.
pub(super) fn gaps(text: &str, at: &Range<usize>) -> (&'static str, &'static str) {
    let touches = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '\\');
    let touches = |c: Option<char>| c.is_some_and(touches);
    let gap = |c| if touches(c) { " " } else { "" };
    let before = text[..at.start].chars().next_back();
    (gap(before), gap(text[at.end..].chars().next()))
}

/// The change that writes a formula in place of `old`, or at the caret.
fn change(
    text: &str,
    caret: usize,
    old: Option<Range<usize>>,
    tex: &str,
    style: MathStyle,
) -> TextChange {
    if let Some(line) = in_line(tex).filter(|_| style == MathStyle::Text) {
        let range = old.unwrap_or(caret..caret);
        let (before, after) = gaps(text, &range);
        let insert = format!("{before}{line}{after}");
        let caret = range.start + insert.len();
        return TextChange {
            range,
            insert,
            select: caret..caret,
        };
    }
    let block = BlockDocument::new([(BlockKind::Formula, 0, tex.into())]).to_markdown();
    let block = block.trim_end();
    let Some(range) = old else {
        return insert_block(text, caret, block);
    };
    let gap = |lines: usize| "\n".repeat(2_usize.saturating_sub(lines));
    let (before, after) = (&text[..range.start], &text[range.end..]);
    let ends = before.bytes().rev().take_while(|b| *b == b'\n').count();
    let begins = after.bytes().take_while(|b| *b == b'\n').count();
    let first = if before.is_empty() {
        String::new()
    } else {
        gap(ends)
    };
    let last = if after.trim().is_empty() {
        String::new()
    } else {
        gap(begins)
    };
    let caret = range.start + first.len() + block.len();
    TextChange {
        range,
        insert: format!("{first}{block}{last}"),
        select: caret..caret,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes a formula in place of the words between two `|`, or at one.
    fn write(marked: &str, tex: &str, style: MathStyle) -> String {
        let from = marked.find('|').unwrap();
        let to = marked.rfind('|').unwrap();
        let text = marked.replace('|', "");
        let old = (to > from).then(|| from..to - 1);
        change(&text, from, old, tex, style).apply(&text)
    }

    #[test]
    fn foi050_a_formula_stands_in_markdown_as_its_reader_wants_it() {
        use MathStyle::{Display, Text};
        assert_eq!(write("so | is", "a\nb", Text), "so $a b$ is");
        assert_eq!(write("costs |5", "a", Text), "costs $a$ 5");
        assert_eq!(write("a|b", "x", Text), "a $x$ b");
        assert_eq!(write("a|b", "x", Display), "ab\n\n$$\nx\n$$");
        assert_eq!(write("a |$x$| b", "x", Display), "a \n\n$$\nx\n$$\n\n b");
        assert_eq!(write("a\n\n|$$\nx\n$$|\n\nb", "y", Text), "a\n\n$y$\n\nb");
        assert_eq!(
            write("a\n\n|$$\nx\n$$|\n\nb", "y", Display),
            "a\n\n$$\ny\n$$\n\nb"
        );
        let words = r"\text{$$}";
        assert_eq!(write("|", words, Text), "```math\n\\text{$$}\n```");
    }

    #[test]
    fn foi051_the_formula_at_the_caret_is_found() {
        let text = "costs $5\n\nso $a+b$ is\n\n$$\nx\n$$\n";
        let find = |at_: usize| at(text, &(at_..at_)).map(|(r, tex, _)| (text[r].to_owned(), tex));
        let inline = text.find("a+b").unwrap();
        assert_eq!(find(inline), Some(("$a+b$".into(), "a+b".into())));
        let own = text.find("x\n").unwrap();
        assert_eq!(find(own), Some(("$$\nx\n$$".into(), "x".into())));
        assert_eq!(find(1), None);
    }

    /// What is found at the caret `|`: its source and its formula.
    fn found(marked: &str) -> Option<(String, String)> {
        let caret = marked.find('|').unwrap();
        let text = marked.replace('|', "");
        at(&text, &(caret..caret)).map(|(range, tex, _)| (text[range].to_owned(), tex))
    }

    #[test]
    fn foi051_an_escaped_dollar_sign_moves_no_place() {
        let formula = |source: &str, tex: &str| Some((source.to_owned(), tex.to_owned()));
        assert_eq!(found(r"costs \$5, so $a|+b$ is"), formula("$a+b$", "a+b"));
        assert_eq!(found(r"\$5 and \$6 are ä$x|$"), formula("$x$", "x"));
        assert_eq!(found(r"\$5| and $x$"), None);
    }

    #[test]
    fn foi051_a_fence_of_math_is_found_again() {
        let source = "```math\na\n\nb\n```";
        let formula = Some((source.to_owned(), "a\n\nb".to_owned()));
        assert_eq!(found("x\n\n```math\na\n\nb|\n```\n\ny"), formula);
        assert_eq!(found("```\n$a$\n```\n\n```math\na\n\n|b\n```"), formula);
        for other in [
            "```rust\na|\n```",
            "````\n```math\na|\n```\n````",
            "```math\na|",
        ] {
            assert_eq!(found(other), None, "{other}");
        }
    }

    #[test]
    fn foi050_what_a_sentence_cannot_hold_stands_alone() {
        use MathStyle::Text;
        assert_eq!(write("|", "a % c\nb", Text), "$$\na % c\nb\n$$");
        assert_eq!(write("|", "a\\% c\nb", Text), "$a\\% c b$");
        assert_eq!(write("US$|", "a", Text), "US$ $a$");
        assert_eq!(write(r"x\|$", "a", Text), r"x\ $a$ $");
    }
}
