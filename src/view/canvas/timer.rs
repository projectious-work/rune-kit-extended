//! The timer of a session in the panel and above the drawing.

use rune::{El, Icon, text};
use rune_kit::Kit;

use super::session::{DIGITS, button, buttons, section as titled};
use super::state::CanvasState;
use super::view::Link;
use crate::model::base::Id;
use crate::model::canvas::{SessionChange, Timer, TimerChange, TimerRun};
use crate::view::messages::{CanvasVoteMessages, fill};
use crate::view::tokens::text_roles;

/// A minute in milliseconds.
pub(super) const MINUTE: i64 = 60_000;
/// The minutes that are offered.
const LENGTHS: [i64; 5] = [1, 3, 5, 10, 15];

pub(super) static CLOCK: Icon = Icon {
    name: "canvas-timer",
    view: 16.0,
    body: r#"<path d="M8 3.6A5.2 5.2 0 1 1 8 14A5.2 5.2 0 1 1 8 3.6ZM8 6V8.8L9.8 10M6.4 1.6H9.6M12.2 3.4L13.2 4.4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// Hours, minutes and seconds. A second that has begun still shows.
pub(super) fn clock(left: i64) -> String {
    let seconds = left.max(0).saturating_add(999) / 1_000;
    let (hours, minutes, seconds) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// How the timer stands, and whether it has ended.
pub(super) fn brief(state: &CanvasState, messages: &CanvasVoteMessages) -> Option<(String, bool)> {
    let timer = &state.session().timer;
    let left = timer.left(state.millis()?)?;
    if left == 0 {
        return Some((messages.time_up.clone(), true));
    }
    let words = match timer.run() {
        TimerRun::Paused(_) => &messages.paused,
        _ => &messages.left,
    };
    Some((fill(words, &[("time", &clock(left))]), false))
}

/// Changes the timer as the user at the time of now.
fn change(
    state: &mut CanvasState,
    f: impl FnOnce(&Timer, &Id, i64) -> Option<TimerChange>,
) -> bool {
    let (me, Some(now)) = (state.me(), state.millis()) else {
        return false;
    };
    let change = f(&state.session().timer, &me, now);
    state.meet(change.map(SessionChange::Timer))
}

/// The part of the panel. Without a time of the host there is no timer.
pub(super) fn section<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    messages: &CanvasVoteMessages,
    kit: &Kit,
) -> Option<El> {
    state.millis()?;
    let Some((words, over)) = brief(state, messages) else {
        let lengths = LENGTHS.map(|count| {
            let number = count.to_string();
            let name = fill(&messages.minutes, &[("count", &number)]);
            let part = format!("start/{count}");
            let said = fill(&messages.start_minutes, &[("count", &number)]);
            button(link, &part, &name, false, kit, move |link, s, tx| {
                link.meets(s, tx, Some("pause"), |state| {
                    change(state, |timer, me, now| {
                        Some(timer.start(me, now, count * MINUTE))
                    });
                });
            })
            .label(said)
        });
        return Some(titled(
            &messages.timer,
            vec![buttons(lengths.into(), kit)],
            kit,
        ));
    };
    let paused = matches!(state.session().timer.run(), TimerRun::Paused(_));
    let roles = text_roles(kit);
    let ink = if over {
        kit.c.danger.fg
    } else {
        kit.c.text_base
    };
    let shown = text(words)
        .role("timer")
        .key(format!("{}/session/time", link.key))
        .font(roles.style(roles.h3).features(DIGITS))
        .color(ink)
        .wrap();
    let mut all = Vec::new();
    if !over {
        let name = if paused {
            &messages.go_on
        } else {
            &messages.pause
        };
        all.push(button(link, "pause", name, true, kit, |link, s, tx| {
            link.meets(s, tx, None, |state| {
                change(state, |timer, me, now| {
                    timer.go_on(me, now).or_else(|| timer.pause(me, now))
                });
            });
        }));
    }
    let more = button(link, "more", &messages.more, over, kit, |link, s, tx| {
        link.meets(s, tx, None, |state| {
            change(state, |timer, me, now| timer.add(me, now, MINUTE));
        });
    });
    all.push(more.label(messages.more_name.clone()));
    all.push(button(
        link,
        "stop",
        &messages.stop,
        false,
        kit,
        |link, s, tx| {
            link.meets(s, tx, Some("start/5"), |state| {
                change(state, |timer, me, _| timer.stop(me));
            });
        },
    ));
    Some(titled(&messages.timer, vec![shown, buttons(all, kit)], kit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cnv345_a_second_that_has_begun_still_shows() {
        let shown = [0, 1, 1_000, 1_001, 5 * MINUTE, 61 * MINUTE + 1_000].map(clock);
        assert_eq!(shown, ["0:00", "0:01", "0:01", "0:02", "5:00", "1:01:01"]);
        assert_eq!(clock(i64::MAX).split(':').count(), 3);
    }
}
