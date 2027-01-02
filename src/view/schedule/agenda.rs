//! What comes, as a list by days (`REC-020` to `REC-022`).

use crate::view::tokens::Readable;
use rune::{El, GrowthSpec, ScrollPos, ScrollSpec, col, el, row, text};
use rune_kit::Kit;

use super::input::Ties;
use super::month::dot;
use super::parts::{quiet, signs, strong};
use super::state::{ScheduleState, part};
use super::view::nothing;
use crate::model::base::effort;
use crate::model::schedule::Occurrence;
use crate::model::time::Date;
use crate::view::patterns::people;
use crate::view::tokens::{PlanningTokens, measures};

/// The room of the day at the left and of the time.
const DAY: f32 = 64.0;
const TIME: f32 = 92.0;

/// The day of an appointment in the list: its first one that is shown.
fn day_of(state: &ScheduleState, occurrence: &Occurrence) -> i64 {
    occurrence.when.days(state.zone())[0].max(state.left)
}

pub(super) fn body<S: 'static>(link: &Ties<S>, state: &ScheduleState, kit: &Kit) -> El {
    let found = state.found();
    let count = found.occurrences.len();
    if count == 0 {
        return nothing(link, kit);
    }
    if !link.live {
        // A picture has no state from which rows could be made later.
        let rows = (0..count).map(|at| listed(link, state, kit, at));
        return col().w_full().children(rows.collect::<Vec<_>>());
    }
    let (keys, rows, kit) = (link.clone(), link.clone(), kit.clone());
    let list = col().w_full().growth(GrowthSpec::default()).virtual_rows(
        count,
        state.look.get().line,
        move |s: &S, at| {
            let state = (keys.get)(s);
            match state.found().occurrences.get(at) {
                Some(o) => format!("{}/row/{}", state.key, part(&o.id)).into(),
                None => format!("{}/row/none/{at}", state.key).into(),
            }
        },
        move |s: &S, at| listed(&rows, (rows.get)(s), &kit, at),
    );
    let mut out = col()
        .key(format!("{}/scroll", state.key))
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(list);
    if link.live {
        let link = link.clone();
        let mounted = link.clone();
        out = out.on_mount(move |s: &mut S, _| (mounted.get_mut)(s).anew = true);
        out = out.on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
            let state = (link.get_mut)(s);
            if let Some((key, [x, y])) = state.returning(at.viewport[1]) {
                tx.scroll_to_instant(key, x, y);
                return;
            }
            (state.offset, state.viewport) = (at.offset[1], at.viewport[1]);
            state.settled = true;
            tx.live_only();
        });
    }
    out
}

/// The appointment at a position, with its day where that begins.
fn listed<S: 'static>(link: &Ties<S>, state: &ScheduleState, kit: &Kit, at: usize) -> El {
    let found = state.found();
    let Some(occurrence) = found.occurrences.get(at) else {
        return el();
    };
    let day = day_of(state, occurrence);
    let before = at.checked_sub(1).and_then(|at| found.occurrences.get(at));
    let first = before.is_none_or(|b| day_of(state, b) != day);
    let of = (occurrence, at, found.occurrences.len());
    entry(link, state, kit, of, Some((day, first)))
}

/// One appointment in a list. `day` names its day at the left, if it is the first one there.
pub(super) fn entry<S: 'static>(
    link: &Ties<S>,
    state: &ScheduleState,
    kit: &Kit,
    (occurrence, at, count): (&Occurrence, usize, usize),
    day: Option<(i64, bool)>,
) -> El {
    let layout = measures(kit);
    let item = &state.schedule().appointments()[occurrence.at];
    let marks = state.desk.marks(&occurrence.id, &link.locked);
    let label = link
        .words
        .occurrence(state.schedule(), state.zone(), occurrence, marks);
    let label = people::described(label, people::said(kit, state.desk.others(&occurrence.id)));
    let title = text(effort::name(item.title()))
        .readable(kit)
        .font(kit.ty.ui)
        .color(kit.c.text_base)
        .single_line()
        .truncate()
        .min_w(0.0);
    let mut words = col().grow(1.0).min_w(0.0).child(
        row()
            .items_center()
            .gap(layout.space.control)
            .min_w(0.0)
            .child(title)
            .children(signs(kit, marks, item)),
    );
    let below = item.place_text().or(item.note_text());
    words = words.children(below.map(|below| quiet(kit, below)));
    let [first, after] = occurrence.when.days(state.zone());
    // More than one day needs its last day, not two times that seem to be on one.
    let time = if after - first > 1 && occurrence.when.is_days() {
        let last = Date::from_day_number(after - 1);
        let last = last.map(|d| format!("– {} {}", d.day(), link.words.month(d.month())));
        last.unwrap_or_default()
    } else {
        link.words.short(&occurrence.when, state.zone())
    };
    let mut press = row()
        .key(format!("{}/item/{}", state.key, part(&occurrence.id)))
        .role(if day.is_some() { "option" } else { "listitem" })
        .label(label)
        .a11y_selected(marks.selected)
        .position_in_set(at + 1, count)
        .min_w(0.0)
        .h(state.look.get().line)
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
        .radius(layout.shape.control)
        .hover(kit.c.hover)
        .child(dot(kit, item.color_number()))
        .child(quiet(kit, time).w(TIME))
        .child(words.a11y_hidden())
        .children(people::over(
            kit,
            state.desk.others(&occurrence.id),
            layout.shape.control,
        ));
    if marks.selected {
        press = press
            .fill(kit.c.layer_02)
            .border(layout.shape.line_strong, kit.c.border_focus);
    } else if marks.waiting {
        let pending = kit.ext::<PlanningTokens>().pending;
        press = press.border(layout.shape.line_strong, pending);
    }
    if link.live {
        // A list has no place to drag to: a press only.
        let (link, id) = (link.clone(), occurrence.id.clone());
        if link.layered {
            let (link, id) = (link.clone(), id.clone());
            press = press.on_secondary_press(move |s: &mut S, at, tx| {
                link.item_menu(s, &id, Some(at), tx);
            });
        }
        press = press.focusable(false).on_press(rune::TxHandler::new(
            move |s: &mut S, tx: &mut rune::Tx| link.press(s, &id, tx),
        ));
    }
    let Some((day, first)) = day else {
        return press.self_stretch();
    };
    let mut head = col().w(DAY).justify_center().a11y_hidden();
    if first {
        let date = Date::from_day_number(day);
        let weekday = date.map_or(0, |d| d.weekday() as u8);
        let month = date.map_or(1, Date::month);
        let number = date.map_or(0, Date::day);
        let today = link.today(state) == Some(day);
        let mut name = quiet(kit, link.words.weekday(weekday));
        if today {
            name = strong(kit, link.words.base.gantt_today.clone()).color(kit.c.text_accent);
        }
        head = head
            .child(strong(kit, format!("{number} {}", link.words.month(month))))
            .child(name);
    }
    let mut out = row()
        .w_full()
        .items_center()
        .child(head)
        .child(press.grow(1.0));
    if first && at > 0 {
        out = out.border_sides([layout.shape.line, 0.0, 0.0, 0.0], kit.c.border_muted);
    }
    out
}
