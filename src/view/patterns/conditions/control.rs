//! The control for one value: a text, a number, yes or no, an option or a day. Conditions and the
//! values of actions use the same one.

use std::rc::Rc;

use rune::{El, TextEdit, TextStyle, Tx, col, text};
use rune_kit::{
    DateField, DateFieldState, Kit, Select, SelectAppearance, SelectOption, TextArea, TextInput,
};

use super::drafts::Drafts;
use crate::model::base::Id;
use crate::model::base::effort::{self, slow_code};
use crate::model::form::{
    FACT_LENGTH, Fact, FactKind, Number, NumberRules, format_number, read_number,
};
use crate::view::messages::{ConditionMessages, DateStyle, InputMessages, Locale, fill};
use crate::view::patterns::form::kinds::{LINES, first_day, text_of};
use crate::view::patterns::number_format;
use crate::view::tokens::{Readable, caption, measures};

/// Finds the drafts in the host.
pub(in crate::view) type Find<S> = Rc<dyn Fn(&mut S) -> &mut Drafts>;
/// Takes a value over; `Some` is the key of the field that was typed in.
pub(in crate::view) type Take<S> = Rc<dyn Fn(&mut S, Option<Fact>, Option<&str>, &mut Tx)>;

/// The value that the host has.
pub(in crate::view) type Now<S> = Rc<dyn Fn(&S) -> Option<Fact>>;

/// How a control reaches the host.
pub(in crate::view) struct Wire<S> {
    /// The value that the host has now. A frame can bring several keys, so the one that was drawn
    /// may be older.
    pub(in crate::view) now: Now<S>,
    pub(in crate::view) drafts: Find<S>,
    pub(in crate::view) take: Take<S>,
    /// How the host writes a typed text, if not as it is.
    pub(in crate::view) plain: Option<Plain>,
}

/// Turns a typed text into the way in which it comes back from the host.
pub(in crate::view) type Plain = Rc<dyn Fn(&str) -> String>;

/// What a control shows.
pub(in crate::view) struct Shown<'a> {
    pub(in crate::view) key: String,
    pub(in crate::view) label: String,
    pub(in crate::view) kind: &'a FactKind,
    pub(in crate::view) value: Option<&'a Fact>,
    pub(in crate::view) invalid: bool,
    /// Whether an entry for no choice stands in a list.
    pub(in crate::view) optional: bool,
}

/// The identity of the entry without a choice. No option can have it: their identities are escaped.
const NONE: &str = "none/";

/// The text of a value as its field shows it.
pub(in crate::view) fn entered(kit: &Kit, value: Option<&Fact>) -> String {
    match value {
        Some(Fact::Text(text) | Fact::Day(text)) => text.clone(),
        Some(Fact::Number(number)) => format_number(*number, &number_format(kit)),
        Some(Fact::Flag(_) | Fact::Choice(_)) | None => String::new(),
    }
}

/// The number that a text says in the way of the host's locale.
fn number(kit: &Kit, text: &str) -> Option<Number> {
    let rules = NumberRules {
        places: None,
        ..NumberRules::default()
    };
    read_number(text, &number_format(kit), &rules)
        .ok()
        .flatten()
}

/// Why what is entered is no value: a text that is no number, or a day of which a part is missing.
/// Only the field knows it, because the host then has no value.
pub(in crate::view) fn unread(kit: &Kit, drafts: &Drafts, shown: &Shown<'_>) -> Option<String> {
    let said = entered(kit, shown.value);
    match shown.kind {
        FactKind::Number => {
            let edit = drafts.text(&shown.key, &said);
            let wrong = !edit.text.trim().is_empty() && number(kit, &edit.text).is_none();
            wrong.then(|| kit.ext::<ConditionMessages>().no_number.clone())
        }
        FactKind::Day => {
            let text = text_of(&drafts.day(&shown.key, &said));
            let wrong = !text.is_empty() && !FactKind::Day.takes(&Fact::Day(text));
            wrong.then(|| kit.ext::<InputMessages>().date_incomplete.clone())
        }
        _ => None,
    }
}

/// A line below a control that says what is wrong.
pub(in crate::view) fn mistake(kit: &Kit, key: String, words: String) -> El {
    let style = TextStyle {
        weight: kit.ty.small_medium.weight,
        ..caption(kit)
    };
    text(words)
        .readable(kit)
        .key(key)
        .role("status")
        .w_full()
        .font(style)
        .color(kit.c.danger.fg)
        .wrap()
}

/// The control. Without a wire it is disabled.
pub(in crate::view) fn control<S: 'static>(
    kit: &Kit,
    drafts: &Drafts,
    shown: &Shown<'_>,
    wire: Option<Wire<S>>,
    layer: &mut Vec<El>,
) -> El {
    match shown.kind {
        FactKind::Text | FactKind::Number => line(kit, drafts, shown, wire),
        FactKind::Lines => lines(kit, drafts, shown, wire),
        FactKind::Day => day(kit, drafts, shown, wire, layer),
        FactKind::Flag => {
            let words = kit.ext::<ConditionMessages>();
            let options = [(true, &words.yes), (false, &words.no)];
            let options = options.map(|(set, name)| (Fact::Flag(set), name.clone()));
            list(kit, drafts, shown, options.into(), wire, layer)
        }
        FactKind::Choice(all) => {
            let mut options: Vec<(Fact, String)> = Vec::new();
            // Only an open list needs all of them.
            let open = drafts.is_open(&shown.key);
            let chosen = |id: &Id| matches!(shown.value, Some(Fact::Choice(c)) if c == id);
            for option in all.iter().filter(|o| open || chosen(&o.id)) {
                let name = effort::name(&option.label).into_owned();
                options.push((Fact::Choice(option.id.clone()), name));
            }
            if let Some(Fact::Choice(id)) = shown.value
                && !all.iter().any(|o| o.id == *id)
            {
                let gone = &kit.ext::<ConditionMessages>().gone;
                let name = effort::name(id.as_str());
                options.push((Fact::Choice(id.clone()), fill(gone, &[("label", &name)])));
            }
            list(kit, drafts, shown, options, wire, layer)
        }
    }
}

/// What a typed text means: the value, or nothing for an empty text and for one that is no number.
fn read(kit: &Kit, kind: &FactKind, text: &str) -> Option<Fact> {
    match kind {
        _ if text.is_empty() => None,
        FactKind::Number => number(kit, text).map(Fact::Number),
        _ => Some(Fact::Text(text.to_owned())),
    }
}

/// A field that is typed in.
struct Field<S> {
    wire: Wire<S>,
    key: String,
    kind: FactKind,
    kit: Kit,
}

impl<S> Field<S> {
    fn new(kit: &Kit, shown: &Shown<'_>, wire: Wire<S>) -> Rc<Field<S>> {
        Rc::new(Field {
            wire,
            key: shown.key.clone(),
            kind: shown.kind.clone(),
            kit: kit.clone(),
        })
    }

    fn now(&self, s: &S) -> String {
        entered(&self.kit, (self.wire.now)(s).as_ref())
    }

    fn edit<'a>(&self, s: &'a mut S) -> &'a mut TextEdit {
        let now = self.now(s);
        (self.wire.drafts)(s).text_mut(&self.key, &now)
    }

    /// Takes the typed text over. One that is too long, or that would stop the window, goes back.
    fn typed(&self, s: &mut S, tx: &mut Tx) {
        let now = self.now(s);
        let edit = self.edit(s);
        let text = edit.text.clone();
        if text.len() > FACT_LENGTH || slow_code(&text) {
            edit.replace_text(now);
            return;
        }
        let value = match &self.wire.plain {
            Some(plain) => read(&self.kit, &self.kind, &plain(&text)),
            None => read(&self.kit, &self.kind, &text),
        };
        // `1.5` and `1.50` are the same number: the host then keeps what it has.
        let same = (self.wire.now)(s) == value;
        let told = if same {
            now
        } else {
            entered(&self.kit, value.as_ref())
        };
        (self.wire.drafts)(s).tell(&self.key, told);
        (self.wire.take)(s, value, Some(&self.key), tx);
    }

    fn left(&self, s: &mut S, focused: bool) {
        if !focused {
            (self.wire.drafts)(s).rest(&self.key);
        }
    }

    fn day<'a>(&self, s: &'a mut S) -> &'a mut DateFieldState {
        let now = self.now(s);
        (self.wire.drafts)(s).day_mut(&self.key, &now)
    }

    fn day_changed(&self, s: &mut S, tx: &mut Tx) {
        // A day of which a part is missing is no value yet.
        let day = Some(Fact::Day(text_of(self.day(s)))).filter(|day| FactKind::Day.takes(day));
        let told = entered(&self.kit, day.as_ref());
        (self.wire.drafts)(s).tell_day(&self.key, told);
        (self.wire.take)(s, day, Some(&self.key), tx);
    }
}

/// Puts a text at the cursor of a field, as if it were typed. `{` before the cursor counts as the
/// start of a value that is put there.
#[cfg(feature = "rule-editor")]
pub(in crate::view) fn insert<S: 'static>(
    kit: &Kit,
    shown: &Shown<'_>,
    wire: Wire<S>,
) -> impl Fn(&mut S, &str, &mut Tx) + 'static {
    let field = Field::new(kit, shown, wire);
    move |s, name, tx| {
        let edit = field.edit(s);
        let before = &edit.text[..edit.anchor.min(edit.focus).min(edit.text.len())];
        let open = before.len() - before.trim_end_matches('{').len();
        let start = if open % 2 == 1 { "" } else { "{" };
        edit.insert(&format!("{start}{name}}}"));
        field.typed(s, tx);
    }
}

fn line<S: 'static>(kit: &Kit, drafts: &Drafts, shown: &Shown<'_>, wire: Option<Wire<S>>) -> El {
    let said = entered(kit, shown.value);
    let edit = drafts.text(&shown.key, &said);
    let input = TextInput::new(&edit)
        .label(shown.label.clone())
        .width(None)
        .invalid(shown.invalid);
    let input = match wire {
        Some(wire) => {
            let field = Field::new(kit, shown, wire);
            let (edits, left) = (Rc::clone(&field), Rc::clone(&field));
            input
                .on_edit(move |s: &mut S| edits.edit(s))
                .on_change(move |s: &mut S, tx: &mut Tx| field.typed(s, tx))
                .on_focus_change(move |s: &mut S, focused, _| left.left(s, focused))
        }
        None => input.disabled(true),
    };
    input.build(kit).key(shown.key.clone())
}

fn lines<S: 'static>(kit: &Kit, drafts: &Drafts, shown: &Shown<'_>, wire: Option<Wire<S>>) -> El {
    let said = entered(kit, shown.value);
    let edit = drafts.text(&shown.key, &said);
    let area = TextArea::new(&edit)
        .label(shown.label.clone())
        .width(None)
        .auto_grow(LINES.0, LINES.1)
        .return_inserts_newline(true)
        .invalid(shown.invalid);
    let area = match wire {
        Some(wire) => {
            let field = Field::new(kit, shown, wire);
            let (edits, left) = (Rc::clone(&field), Rc::clone(&field));
            area.on_edit(move |s: &mut S| edits.edit(s))
                .on_change(move |s: &mut S, tx: &mut Tx| field.typed(s, tx))
                .on_focus_change(move |s: &mut S, focused, _| left.left(s, focused))
        }
        None => area.disabled(true),
    };
    area.build(kit).key(shown.key.clone())
}

fn day<S: 'static>(
    kit: &Kit,
    drafts: &Drafts,
    shown: &Shown<'_>,
    wire: Option<Wire<S>>,
    layer: &mut Vec<El>,
) -> El {
    let said = entered(kit, shown.value);
    let state = drafts.day(&shown.key, &said);
    let style = kit.ext::<DateStyle>();
    let field = DateField::new(&state)
        .key(shown.key.clone())
        .label(shown.label.clone())
        .labels(kit.ext::<InputMessages>().date_labels())
        .date_order(style.order)
        .separator(style.separator.encode_utf8(&mut [0; 4]))
        .first_day_of_week(first_day(&kit.ext::<Locale>()))
        .width(None)
        .invalid(shown.invalid);
    let field = match wire {
        Some(wire) => {
            let wired = Field::new(kit, shown, wire);
            let (edits, commits) = (Rc::clone(&wired), Rc::clone(&wired));
            field
                .on_edit(move |s: &mut S| edits.day(s))
                .on_change_tx(move |s: &mut S, _, tx| wired.day_changed(s, tx))
                .on_commit_tx(move |s: &mut S, _, tx| commits.day_changed(s, tx))
        }
        None => field.disabled(true),
    };
    col().w_full().child(field.build(kit, layer))
}

/// A list of values with their names.
pub(in crate::view) fn list<S: 'static>(
    kit: &Kit,
    drafts: &Drafts,
    shown: &Shown<'_>,
    options: Vec<(Fact, String)>,
    wire: Option<Wire<S>>,
    layer: &mut Vec<El>,
) -> El {
    let id = |fact: &Fact| match fact {
        Fact::Flag(true) => "true".to_owned(),
        Fact::Flag(false) => "false".to_owned(),
        Fact::Choice(id) => id.key_part().into_owned(),
        _ => String::new(),
    };
    let words = kit.ext::<InputMessages>();
    let none = shown
        .optional
        .then(|| SelectOption::new(NONE, words.list_none.clone()));
    let named = options.iter();
    let named = named.map(|(fact, name)| SelectOption::new(id(fact), name.clone()));
    let all: Vec<SelectOption> = none.into_iter().chain(named).collect();
    let current = shown.value.map(id);
    let opens = drafts.list(&shown.key);
    let select = Select::options(shown.key.clone(), &all)
        .appearance(SelectAppearance::Field)
        .fill()
        .label(shown.label.clone())
        .placeholder(words.list_placeholder.clone())
        .press_on_return(true)
        .current(current.as_deref())
        .invalid(shown.invalid);
    let select = match wire {
        Some(wire) => {
            let (find, key) = (Rc::clone(&wire.drafts), shown.key.clone());
            let kind = shown.kind.clone();
            select
                .open_state(&opens, move |s: &mut S| find(s).list_mut(&key))
                .on_choose(move |s: &mut S, chosen: &str, tx: &mut Tx| {
                    let value = match &kind {
                        FactKind::Flag if chosen != NONE => Some(Fact::Flag(chosen == "true")),
                        FactKind::Choice(all) => {
                            let option = all.iter().find(|o| o.id.key_part() == chosen);
                            option.map(|o| Fact::Choice(o.id.clone()))
                        }
                        _ => None,
                    };
                    // The option that is gone stays as long as it is chosen.
                    if value.is_some() || chosen == NONE {
                        (wire.take)(s, value, None, tx);
                    }
                })
        }
        None => select.disabled(true),
    };
    let select = select.build(kit, layer).min_h(measures(kit).target);
    col().w_full().child(select)
}
