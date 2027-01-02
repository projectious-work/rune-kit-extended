//! The fields of a trigger or an action (`rule-editor`, RUL-041, RUL-042).

use std::rc::Rc;

use rune::{El, Tx, TxHandler, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, glyphs};

use super::link::{Entry, Link};
use super::{Draw, line, open};
use crate::model::base::{Id, effort};
use crate::model::form::{Fact, FactKind};
use crate::model::rule::{
    Names, Rule, RuleCall, RuleDeed, RuleFault, RuleField, RulePlace, Setting, pieces_of,
};
use crate::view::messages::fill;
use crate::view::patterns::conditions::{Shown, Wire, control, insert, mistake, unread};
use crate::view::patterns::joined::{quiet_button, remove_button};
use crate::view::tokens::{Labelled, Readable, measures};

/// Which trigger or action: the step, or the trigger of the rule.
type Owner = Option<u32>;

fn call(rule: &Rule, owner: Owner) -> Option<&RuleCall> {
    match owner {
        None => rule.trigger(),
        Some(number) => match &rule.step(number)?.deed {
            RuleDeed::Act(call) => Some(call),
            RuleDeed::Branch(_) => None,
        },
    }
}

fn place(owner: Owner, field: &Id) -> RulePlace {
    match owner {
        None => RulePlace::TriggerField(field.clone()),
        Some(number) => RulePlace::StepField(number, field.clone()),
    }
}

impl<S: 'static> Link<S> {
    /// Another value of a field, or none.
    fn set(
        &self,
        s: &mut S,
        (owner, field): (Owner, &Id),
        value: Option<Setting>,
        typed: Option<&str>,
        tx: &mut Tx,
    ) {
        let rule = (self.rule)(s);
        let put = |call: &mut RuleCall| match value {
            Some(value) => {
                call.values.insert(field.clone(), value);
            }
            None => {
                call.values.remove(field);
            }
        };
        let after = match owner {
            None => {
                let mut call = rule.trigger().cloned();
                if let Some(call) = &mut call {
                    put(call);
                }
                rule.triggered(call)
            }
            Some(number) => rule.with_step(number, |deed| {
                if let RuleDeed::Act(call) = deed {
                    put(call);
                }
            }),
        };
        self.change(s, after.ok(), typed, tx);
    }

    fn field_key(&self, owner: Owner, field: &Id) -> String {
        let part = field.key_part();
        match owner {
            None => self.part(&format!("trigger/field/{part}")),
            Some(number) => self.of(number, &format!("field/{part}")),
        }
    }

    /// The fields of a call, and what it still has for fields that are gone.
    pub(super) fn fields(
        &self,
        draw: &mut Draw<'_>,
        owner: Owner,
        call: &RuleCall,
        fields: &[RuleField],
    ) -> Vec<El> {
        let mut all: Vec<El> = Vec::with_capacity(fields.len());
        for field in fields {
            all.push(self.field(draw, owner, call, field));
        }
        for id in call.values.keys() {
            if fields.iter().any(|f| f.id == *id) {
                continue;
            }
            let (link, gone) = (self.clone(), id.clone());
            let drop = self.press(move |s, tx| {
                link.set(s, (owner, &gone), None, None, tx);
            });
            let key = self.field_key(owner, id);
            let button = quiet_button(
                draw.kit,
                format!("{key}/drop"),
                &draw.words.drop_field,
                drop,
            );
            let faults = draw.faults(&key, &place(owner, id));
            all.push(
                col()
                    .key(key)
                    .w_full()
                    .items_start()
                    .children(faults)
                    .child(button),
            );
        }
        all
    }

    fn field(&self, draw: &mut Draw<'_>, owner: Owner, call: &RuleCall, field: &RuleField) -> El {
        let (kit, layout) = (draw.kit, measures(draw.kit));
        let key = self.field_key(owner, &field.id);
        let setting = call.values.get(&field.id);
        let name = effort::name(&field.label).into_owned();
        let label = if field.required {
            name.clone()
        } else {
            fill(&draw.words.optional, &[("label", &name)])
        };
        let at = place(owner, &field.id);
        let fault = draw.first_fault(&at);
        let invalid = fault.is_some_and(|fault| !open(fault));
        let from = match setting {
            Some(Setting::From(id)) if !field.is_text() => Some(id),
            _ => None,
        };
        let (entry, wrong) = if let Some(id) = from {
            (self.taken(draw, owner, field, (&key, &name), id), None)
        } else {
            self.entered(draw, owner, field, (&key, &name), setting, invalid)
        };
        // A text that is no number is a mistake in the field; the host only knows that none is there.
        let says = wrong.map_or_else(
            || draw.faults(&key, &at),
            |wrong| Some(mistake(kit, format!("{key}/says"), wrong)),
        );
        let labelled = Labelled {
            label: Some(label),
            help: field.help.as_ref().map(|help| draw.room.text(help.clone())),
            error: None,
        };
        col()
            .key(format!("{key}/part"))
            .w_full()
            .gap(layout.space.control)
            .child(labelled.around(kit, entry))
            .children(says)
    }

    /// A value that the trigger brings, in a field that holds no text.
    fn taken(
        &self,
        draw: &Draw<'_>,
        owner: Owner,
        field: &RuleField,
        (key, name): (&str, &str),
        id: &Id,
    ) -> El {
        let (kit, layout) = (draw.kit, measures(draw.kit));
        let value = effort::name(draw.names.name(id)).into_owned();
        let (link, own) = (self.clone(), field.id.clone());
        let next = key.to_owned();
        let clear = self.press(move |s, tx| {
            link.set(s, (owner, &own), None, None, tx);
            tx.focus_when_shown(format!("{next}/insert"), true);
        });
        let values = [("label", name), ("value", value.as_str())];
        let words = fill(&draw.words.clear_value, &values);
        let words_of = text(format!("{{{value}}}"))
            .readable(kit)
            .font(kit.ty.ui)
            .color(kit.c.text_base)
            .wrap()
            .min_w(0.0);
        let chip = row()
            .key(key.to_owned())
            .items_center()
            .min_h(layout.size.row)
            .px(layout.space.related)
            .radius(layout.shape.control)
            .fill(kit.c.layer_01)
            .border(layout.shape.line, kit.c.border_muted)
            .min_w(0.0)
            .child(words_of);
        row()
            .w_full()
            .items_center()
            .gap(layout.space.control)
            .child(chip)
            .child(remove_button(kit, format!("{key}/clear"), words, clear))
    }

    /// The control of a field, and why what is entered is no value.
    fn entered(
        &self,
        draw: &mut Draw<'_>,
        owner: Owner,
        field: &RuleField,
        (key, name): (&str, &str),
        setting: Option<&Setting>,
        invalid: bool,
    ) -> (El, Option<String>) {
        let kit = draw.kit;
        // Nothing comes before the trigger, so braces are words there.
        let names = match owner {
            Some(_) => Rc::clone(&draw.names),
            None => Rc::new(Names::new(&[], setting.iter().flat_map(|s| s.values()))),
        };
        let fact = if field.is_text() {
            let pieces = pieces_of(setting);
            (!pieces.is_empty()).then(|| Fact::Text(names.write(&pieces)))
        } else {
            match setting {
                Some(Setting::Fixed(fact)) => Some(fact.clone()),
                _ => None,
            }
        };
        let mut shown = Shown {
            key: key.to_owned(),
            label: name.to_owned(),
            kind: &field.kind,
            value: fact.as_ref(),
            invalid,
            optional: !field.required,
        };
        let wrong = unread(kit, &draw.state.drafts, &shown);
        shown.invalid |= wrong.is_some();
        let wire = self.emit.is_some().then(|| self.wire(&names, owner, field));
        let entry = control(kit, &draw.state.drafts, &shown, wire, draw.layer);
        // Values of the trigger have no place in the fields of the trigger itself.
        let fits: Vec<(Id, FactKind)> = draw
            .values
            .iter()
            .filter(|value| owner.is_some() && field.takes_from(&value.kind))
            .map(|value| (value.id.clone(), value.kind.clone()))
            .collect();
        if fits.is_empty() {
            return (entry, wrong);
        }
        let menu = self.value_menu(draw, owner, field, &shown, fits);
        let gap = measures(kit).space.related;
        let entry = col()
            .w_full()
            .gap(gap)
            .child(entry)
            .child(line(kit).child(menu));
        (entry, wrong)
    }

    fn wire(&self, shared: &Rc<Names>, owner: Owner, field: &RuleField) -> Wire<S> {
        let (link, own, text) = (self.clone(), field.id.clone(), field.is_text());
        let names = Rc::clone(shared);
        let take = move |s: &mut S, value: Option<Fact>, typed: Option<&str>, tx: &mut Tx| {
            let value = match value {
                Some(Fact::Text(words)) if text => names.read(&words),
                value => value.map(Setting::Fixed),
            };
            link.set(s, (owner, &own), value, typed, tx);
        };
        let (rule, own) = (Rc::clone(&self.rule), field.id.clone());
        let names = Rc::clone(shared);
        let now = move |s: &S| {
            let setting = call(rule(s), owner)?.values.get(&own)?;
            match setting {
                setting if text => Some(Fact::Text(names.write(&pieces_of(Some(setting))))),
                Setting::Fixed(fact) => Some(fact.clone()),
                _ => None,
            }
        };
        let names = Rc::clone(shared);
        let plain = move |words: &str| names.write(&pieces_of(names.read(words).as_ref()));
        let state = Rc::clone(&self.state_mut);
        Wire {
            now: Rc::new(now),
            drafts: Rc::new(move |s| &mut state(s).drafts),
            take: Rc::new(take),
            plain: text.then(|| Rc::new(plain) as Rc<_>),
        }
    }

    /// The menu of the values that fit into a field.
    fn value_menu(
        &self,
        draw: &mut Draw<'_>,
        owner: Owner,
        field: &RuleField,
        shown: &Shown<'_>,
        fits: Vec<(Id, FactKind)>,
    ) -> El {
        let kit = draw.kit;
        let (long, short) = if field.is_text() {
            (&draw.words.insert_value, &draw.words.insert_short)
        } else {
            (&draw.words.use_value, &draw.words.use_short)
        };
        let name = fill(long, &[("label", &shown.label)]);
        let short = short.clone();
        let size = measures(kit).icon.small;
        let button = move |press: Option<TxHandler>| {
            let button = Button::new(short)
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .leading_with(move |color| icon(&glyphs::PLUS, size).color(color))
                .press_on_return(true)
                .disabled(press.is_none());
            match press {
                Some(press) => button.on_press(press),
                None => button,
            }
            .build(kit)
        };
        let key = format!("{}/insert", shown.key);
        let names = Rc::clone(&draw.names);
        let wire = || self.wire(&names, owner, field);
        let entries = || {
            let put = field.is_text().then(|| Rc::new(insert(kit, shown, wire())));
            let entries = fits.iter().map(|(id, _)| {
                let name = names.name(id).to_owned();
                let words = effort::name(&name).into_owned();
                let key = id.key_part().into_owned();
                let (link, own, id) = (self.clone(), field.id.clone(), id.clone());
                let (put, field) = (put.clone(), shown.key.clone());
                let act = move |s: &mut S, tx: &mut Tx| {
                    if let Some(put) = &put {
                        put(s, &name, tx);
                        tx.focus_when_shown(field.clone(), true);
                    } else {
                        let value = Some(Setting::From(id.clone()));
                        link.set(s, (owner, &own), value, None, tx);
                        (link.state_mut)(s).drafts.drop_entry(&field);
                        tx.focus_when_shown(format!("{field}/clear"), true);
                    }
                };
                Entry {
                    key,
                    words,
                    sign: None,
                    act: Some(Rc::new(act) as Rc<_>),
                }
            });
            entries.collect()
        };
        self.menu(draw.state, kit, draw.layer, (key, &name), button, entries)
    }
}

impl Draw<'_> {
    /// The words for what is wrong.
    pub(super) fn fault(&self, place: &RulePlace, fault: &RuleFault) -> String {
        let words = &self.words;
        let named = |words: &str, id: &Id| {
            let id = effort::name(id.as_str());
            fill(words, &[("label", &id)])
        };
        match fault {
            RuleFault::NoTrigger => words.no_trigger.clone(),
            RuleFault::UnknownTrigger => words.unknown_trigger.clone(),
            RuleFault::UnknownAction => words.unknown_action.clone(),
            RuleFault::NoSteps => words.no_steps.clone(),
            RuleFault::NeverReached => words.never_reached.clone(),
            RuleFault::Required => words.required.clone(),
            RuleFault::UnknownField => match place {
                RulePlace::TriggerField(id) | RulePlace::StepField(_, id) => {
                    named(&words.unknown_field, id)
                }
                _ => words.unfit_value.clone(),
            },
            RuleFault::UnknownValue(id) => named(&words.unknown_value, id),
            // The editor of the conditions says what is wrong with a test.
            RuleFault::UnfitValue | RuleFault::Test(_) => words.unfit_value.clone(),
            RuleFault::Host(own) => self.room.text(own.clone()),
        }
    }

    pub(super) fn gone(&self, id: &Id) -> String {
        let id = effort::name(id.as_str());
        fill(&self.words.gone, &[("label", &id)])
    }
}
