//! What the buttons and keys of the input do with the TeX source: functions from a text and a
//! selection to one change, without a window.

use std::borrow::Cow;
use std::ops::Range;

/// One change of the source.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Change {
    pub(super) range: Range<usize>,
    pub(super) insert: String,
    /// Where the caret goes, in the new text.
    pub(super) caret: usize,
    /// Whether something is still to be written at the caret.
    pub(super) open: bool,
}

/// The signs that belong together: a command, `\begin` and `\end` with their name, or one character.
fn tokens(tex: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut at = 0;
    std::iter::from_fn(move || {
        let rest = tex.get(at..).filter(|rest| !rest.is_empty())?;
        let start = at;
        at += token(rest);
        Some(start..at)
    })
}

/// The length of the first token; at least one character.
fn token(rest: &str) -> usize {
    let first = rest.chars().next().map_or(0, char::len_utf8);
    let Some(behind) = rest.strip_prefix('\\') else {
        return first;
    };
    let letters = behind.bytes().take_while(u8::is_ascii_alphabetic).count();
    if letters == 0 {
        // An escaped sign, such as `\{`.
        return 1 + behind.chars().next().map_or(0, char::len_utf8);
    }
    let name = behind[letters..].strip_prefix('{');
    let name = name.filter(|_| matches!(&behind[..letters], "begin" | "end"));
    let name = name.and_then(|name| name.find('}'));
    1 + letters + name.map_or(0, |end| end + 2)
}

/// Moves a place out of the middle of a token, to its start or its end.
fn snap(tex: &str, at: usize, back: bool) -> usize {
    let at = tex.floor_char_boundary(at);
    let cut = tokens(tex).find(|t| t.start < at && at < t.end);
    cut.map_or(at, |t| if back { t.start } else { t.end })
}

/// Whether every group that opens in a part of a formula also closes in it.
fn is_whole(part: &str) -> bool {
    // The depth of braces, of `\left` and of `\begin`.
    let mut depth = [0_i32; 3];
    for range in tokens(part) {
        let token = &part[range];
        let (which, step) = match token {
            "{" => (0, 1),
            "}" => (0, -1),
            r"\left" => (1, 1),
            r"\right" => (1, -1),
            _ if token.starts_with(r"\begin{") => (2, 1),
            _ if token.starts_with(r"\end{") => (2, -1),
            _ => continue,
        };
        depth[which] += step;
        if depth[which] < 0 {
            return false;
        }
    }
    depth == [0; 3]
}

/// The places between the signs of an empty group: `{}`, and the `[]` of a root.
fn slots(tex: &str) -> impl Iterator<Item = usize> + '_ {
    let mut before = ["", ""];
    tokens(tex).filter_map(move |range| {
        let token = &tex[range.clone()];
        let slot = before[1] == "{" && token == "}" || before == [r"\sqrt", "["] && token == "]";
        before = [before[1], token];
        slot.then_some(range.start)
    })
}

/// The next empty group behind the caret, or the one before it.
pub(super) fn next_slot(tex: &str, at: usize, back: bool) -> Option<usize> {
    if back {
        slots(tex).filter(|slot| *slot < at).last()
    } else {
        slots(tex).find(|slot| *slot > at)
    }
}

/// The source with a box in every empty group, for the preview.
pub(super) fn with_boxes(tex: &str) -> Cow<'_, str> {
    let mut out = String::new();
    let mut done = 0;
    for slot in slots(tex) {
        // An empty group before an index holds its place on purpose, as in `{}^{14}C`.
        let holds = tex[slot + 1..].starts_with(['^', '_']);
        if holds && !tex[..slot - 1].ends_with(['^', '_']) {
            continue;
        }
        out.push_str(&tex[done..slot]);
        out.push_str(r"\square");
        done = slot;
    }
    if done == 0 {
        return Cow::Borrowed(tex);
    }
    out.push_str(&tex[done..]);
    Cow::Owned(out)
}

/// Puts `template` in place of the selection. `#` in it stands for what was selected.
pub(super) fn insert(tex: &str, selection: Range<usize>, template: &str) -> Change {
    let (start, end) = (
        selection.start.min(selection.end),
        selection.start.max(selection.end),
    );
    let caret = start == end;
    let end = snap(tex, end, false);
    let start = if caret { end } else { snap(tex, start, true) };
    // Half a group cannot go into another one: nothing is replaced then.
    let whole = start < end && is_whole(&tex[start..end]);
    let range = if whole { start..end } else { end..end };
    let chosen = &tex[range.clone()];
    let after = &tex[range.end..];

    let (before, behind) = template.split_once('#').unwrap_or((template, ""));
    let takes = template.contains('#');
    let many = tokens(chosen).nth(1).is_some();
    let braces = takes && before.is_empty() && behind.starts_with(['^', '_']) && many;
    let mut new = String::from(before);
    if takes {
        new.push_str(if braces { "{" } else { "" });
        new.push_str(chosen);
        new.push_str(if braces { "}" } else { "" });
    }
    let mut hole = new.len();
    new.push_str(behind);
    // An index takes one sign, so more of them need a group.
    let index = tokens(&tex[..range.start])
        .map(|t| &tex[t])
        .filter(|t| !t.trim().is_empty())
        .last();
    if matches!(index, Some("^" | "_")) && tokens(&new).nth(1).is_some() {
        new = format!("{{{new}}}");
        hole += 1;
    }

    let slot = slots(&new).next();
    let slot = slot.or_else(|| (takes && chosen.is_empty()).then_some(hole));
    // A letter behind a command would become a part of its name.
    let ends_in_name = tokens(&new)
        .last()
        .is_some_and(|t| new[t].bytes().skip(1).any(|b| b.is_ascii_alphabetic()))
        && !new.ends_with('}');
    let mut past = 0;
    if ends_in_name {
        if after.starts_with(' ') {
            past = 1;
        } else {
            new.push(' ');
        }
    }
    let caret = range.start + slot.unwrap_or(new.len() + past);
    Change {
        range,
        insert: new,
        caret,
        open: slot.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Applies a template to a text with `|` at the ends of the selection; `|` in the result is the
    /// caret.
    fn put(marked: &str, template: &str) -> String {
        let from = marked.find('|').unwrap();
        let to = marked.rfind('|').unwrap();
        let tex = marked.replace('|', "");
        let to = if to > from { to - 1 } else { to };
        let change = insert(&tex, from..to, template);
        let mut new = tex;
        new.replace_range(change.range, &change.insert);
        new.insert(change.caret, '|');
        new
    }

    #[test]
    fn a_template_takes_the_selection_and_the_caret_goes_to_the_next_empty_group() {
        let fraction = r"\frac{#}{}";
        assert_eq!(put("a+|b|", fraction), r"a+\frac{b}{|}");
        assert_eq!(put("a+|", fraction), r"a+\frac{|}{}");
        assert_eq!(put("|x|", r"\sqrt{#}"), r"\sqrt{x}|");
        assert_eq!(put("|x|", r"\sqrt[]{#}"), r"\sqrt[|]{x}");
        assert_eq!(put("|x|", r"\sum_{}^{} #"), r"\sum_{|}^{} x");
        assert_eq!(put("|", r"\left( # \right)"), r"\left( | \right)");
        assert_eq!(put("|a|", r"\left( # \right)"), r"\left( a \right)|");
    }

    #[test]
    fn an_index_gets_braces_only_around_several_signs() {
        assert_eq!(put("|x|", "#^{}"), "x^{|}");
        assert_eq!(put(r"|\alpha|", "#^{}"), r"\alpha^{|}");
        assert_eq!(put("|a+b|", "#^{}"), "{a+b}^{|}");
        assert_eq!(put("x|", "#^{}"), "x^{|}");
    }

    #[test]
    fn a_structure_in_an_index_stands_in_a_group() {
        assert_eq!(put("x^|", r"\sqrt{#}"), r"x^{\sqrt{|}}");
        assert_eq!(put("x_ |", r"\frac{#}{}"), r"x_ {\frac{|}{}}");
        assert_eq!(put("x^|a|", "#^{}"), "x^{a^{|}}");
        assert_eq!(put("x^|", r"\alpha"), r"x^\alpha |");
        assert_eq!(put(r"x\_|", r"\sqrt{#}"), r"x\_\sqrt{|}");
    }

    #[test]
    fn a_command_never_runs_into_the_next_letter() {
        assert_eq!(put("a|b", r"\alpha"), r"a\alpha |b");
        assert_eq!(put("a| b", r"\alpha"), r"a\alpha |b");
        assert_eq!(put("a|", r"\alpha"), r"a\alpha |");
    }

    #[test]
    fn no_command_and_no_group_is_cut() {
        assert_eq!(put(r"\al|pha", r"\beta"), r"\alpha\beta |");
        assert_eq!(put(r"\begin{mat|rix}", r"\beta"), r"\begin{matrix}\beta |");
        assert_eq!(put(r"\|{a", r"\beta"), r"\{\beta |a");
        // Half of two groups stays as it is.
        assert_eq!(put(r"\frac{|a}{b|}", r"\sqrt{#}"), r"\frac{a}{b\sqrt{|}}");
        assert_eq!(put(r"|\left( a|", r"\sqrt{#}"), r"\left( a\sqrt{|}");
        assert_eq!(
            put(r"|\left( a \right)|", r"\sqrt{#}"),
            r"\sqrt{\left( a \right)}|"
        );
    }

    #[test]
    fn the_empty_groups_follow_each_other() {
        let tex = r"\frac{}{} + \sqrt[]{x} \{\}";
        let first = next_slot(tex, 0, false).unwrap();
        let second = next_slot(tex, first, false).unwrap();
        let third = next_slot(tex, second, false).unwrap();
        assert_eq!([first, second, third], [6, 8, 18]);
        assert_eq!(
            next_slot(tex, third, false),
            None,
            "an escaped brace is a sign"
        );
        assert_eq!(next_slot(tex, third, true), Some(second));
        assert_eq!(next_slot(tex, first, true), None);
    }

    #[test]
    fn the_preview_shows_where_something_is_missing() {
        assert_eq!(with_boxes(r"\frac{a}{}"), r"\frac{a}{\square}");
        assert_eq!(with_boxes(r"x_{}^{2}"), r"x_{\square}^{2}");
        assert_eq!(with_boxes(r"{}^{14}C"), r"{}^{14}C");
        assert_eq!(with_boxes("a+b"), "a+b");
    }

    #[test]
    fn any_place_in_any_text_is_safe() {
        let texts = [
            r"\",
            r"ä\ö{}",
            r"\begin{",
            r"\begin{ä",
            "}{",
            "🙂^",
            r"\\{}\left",
        ];
        for tex in texts {
            for from in 0..=tex.len() + 1 {
                for to in 0..=tex.len() + 1 {
                    for template in [r"\frac{#}{}", r"\alpha", "#^{}"] {
                        let change = insert(tex, from..to, template);
                        let mut new = tex.to_owned();
                        new.replace_range(change.range, &change.insert);
                        assert!(new.is_char_boundary(change.caret), "{tex} {from} {to}");
                    }
                }
                next_slot(tex, from, false);
            }
            with_boxes(tex);
        }
    }
}
