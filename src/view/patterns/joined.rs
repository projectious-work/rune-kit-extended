//! What every view for joined conditions shares: the choice between and and or, the frame of an inner
//! group, its buttons, and the sentence with brackets. The conditions of a table (`filter-groups`) and
//! those on values of the host (`rule-editor`) are drawn with it, so that both look and work alike.

use std::rc::Rc;

use rune::{El, Tx, TxHandler};
use rune_kit::{
    Button, ButtonVariant, IconButton, IconButtonVariant, Kit, Select, SelectOption, SelectState,
    glyphs,
};

use crate::model::base::Join;
use crate::view::tokens::measures;

/// How wide the choices and the value are at least, in sizes of the text, so that two stand beside
/// each other on a phone.
const CHOICE: f32 = 11.0;

/// The least width of a choice.
pub(in crate::view) fn width(kit: &Kit) -> f32 {
    kit.ty.ui.size * CHOICE
}

/// The words of the two ways to join: all, then any.
pub(in crate::view) struct JoinWords<'a> {
    pub(in crate::view) label: &'a str,
    pub(in crate::view) all: &'a str,
    pub(in crate::view) any: &'a str,
}

impl<'a> JoinWords<'a> {
    pub(in crate::view) fn of(&self, join: Join) -> &'a str {
        match join {
            Join::All => self.all,
            Join::Any => self.any,
        }
    }
}

fn join_id(join: Join) -> &'static str {
    match join {
        Join::All => "all",
        Join::Any => "any",
    }
}

/// The choice whether all or one of the parts of a group have to hold.
pub(in crate::view) fn join_select<S: 'static>(
    kit: &Kit,
    layer: &mut Vec<El>,
    key: String,
    (join, words): (Join, &JoinWords<'_>),
    open: &SelectState,
    state: impl Fn(&mut S) -> &mut SelectState + 'static,
    choose: Option<impl Fn(&mut S, Join, &mut Tx) + 'static>,
) -> El {
    let options =
        [Join::All, Join::Any].map(|join| SelectOption::new(join_id(join), words.of(join)));
    let select = Select::options(key, options)
        .label(words.label)
        .current(Some(join_id(join)))
        .press_on_return(true);
    let select = match choose {
        Some(choose) => {
            let choose = Rc::new(choose);
            select
                .open_state(open, state)
                .on_choose(move |s: &mut S, chosen, tx: &mut Tx| {
                    let any = chosen == join_id(Join::Any);
                    choose(s, if any { Join::Any } else { Join::All }, tx);
                })
        }
        None => select.disabled(true),
    };
    select
        .build(kit, layer)
        .min_h(measures(kit).target)
        .shrink()
        .min_w(0.0)
}

/// A quiet button with words, such as the one that adds a condition.
pub(in crate::view) fn quiet_button(
    kit: &Kit,
    key: String,
    words: &str,
    press: Option<TxHandler>,
) -> El {
    let button = Button::new(words)
        .variant(ButtonVariant::Ghost)
        .press_on_return(true)
        .disabled(press.is_none());
    let button = match press {
        Some(press) => button.on_press(press),
        None => button,
    };
    button.build(kit).key(key)
}

/// The button that takes a condition or a group away.
pub(in crate::view) fn remove_button(
    kit: &Kit,
    key: String,
    label: String,
    press: Option<TxHandler>,
) -> El {
    let button = IconButton::new(&glyphs::CLOSE)
        .variant(IconButtonVariant::Ghost)
        .label(label)
        .press_on_return(true)
        .disabled(press.is_none());
    let button = match press {
        Some(press) => button.on_press(press),
        None => button,
    };
    button.build(kit).key(key)
}

/// The room within a frame inside `depth` others, the outermost being 1. Deep down it gets small, so that
/// the parts keep their width on a phone.
pub(in crate::view) fn inset(kit: &Kit, depth: usize) -> f32 {
    let space = measures(kit).space;
    match depth {
        0..=2 => space.panel,
        3..=4 => space.related,
        _ => space.control,
    }
}

/// A column of parts with the frame of an inner group around it.
pub(in crate::view) fn group_frame(
    kit: &Kit,
    (key, label): (String, &str),
    depth: usize,
    parts: El,
) -> El {
    let layout = measures(kit);
    parts
        .key(key)
        .role("group")
        .label(label.to_owned())
        .padding(inset(kit, depth))
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_muted)
}

/// The words of the parts of a group as one sentence. A part that is a group of several parts gets
/// brackets, unless it stands alone.
pub(in crate::view) fn sentence(parts: Vec<(String, bool)>, alone: bool, word: &str) -> String {
    let parts = parts.into_iter().map(|(words, several)| {
        if several && !alone {
            format!("({words})")
        } else {
            words
        }
    });
    parts.collect::<Vec<_>>().join(word)
}
