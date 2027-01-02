//! `Rating` and `RatingValue`: a judgement in stars, to give and to show (`special-inputs`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Orientation, Tx, TxHandler, icon, row, text};
use rune_kit::headless::{RadioGroup, RadioItem};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit, glyphs};

use super::super::field_frame::{Frame, frame_setters};
use crate::view::messages::{InputMessages, Messages, fill};
use crate::view::tokens::{caption, measures};

/// The most stars.
const MOST: u8 = 10;

type Wired = Box<dyn FnOnce(RadioGroup) -> RadioGroup>;
type Change<S> = Rc<dyn Fn(&mut S, Option<u8>, &mut Tx)>;

/// Stars to give a judgement with. The arrow keys, Home and End move and choose.
///
/// ```
/// # use rune_kit_extended::view::patterns::Rating;
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     stars: Option<u8>,
/// }
/// let app = App { stars: Some(4) };
/// let element = Rating::new("quality", "Quality", app.stars)
///     .on_change(|app: &mut App, stars, _| app.stars = stars)
///     .build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct Rating {
    frame: Frame,
    value: Option<u8>,
    most: u8,
    choose: Option<Wired>,
    clear: Option<TxHandler>,
}

impl Rating {
    /// A field with this label and five stars, of which `value` are given.
    pub fn new(key: impl Into<String>, label: impl Into<String>, value: Option<u8>) -> Rating {
        Rating {
            frame: Frame::new(key, label),
            value,
            most: 5,
            choose: None,
            clear: None,
        }
    }

    frame_setters!();

    /// How many stars there are, from 2 to 10.
    pub fn stars(mut self, most: u8) -> Self {
        self.most = most.clamp(2, MOST);
        self
    }

    /// Reports the new count of stars, or none after the button that takes them back. Without it
    /// the field is disabled.
    pub fn on_change<S: 'static>(
        mut self,
        change: impl Fn(&mut S, Option<u8>, &mut Tx) + 'static,
    ) -> Self {
        let change: Change<S> = Rc::new(change);
        let choose = Rc::clone(&change);
        self.choose = Some(Box::new(move |group| {
            group.on_select_tx(move |s: &mut S, at, _: &str, tx: &mut Tx| {
                let stars = u8::try_from(at + 1).ok();
                choose(s, stars, tx);
            })
        }));
        let first = format!("{}/stars", self.frame.key);
        self.clear = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            change(s, None, tx);
            tx.focus(first.clone(), true);
        }));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let texts = kit.ext::<InputMessages>();
        let layout = measures(kit);
        let disabled = self.frame.disabled || self.choose.is_none();
        let given = self.value.filter(|v| (1..=self.most).contains(v));
        let key = format!("{}/stars", self.frame.key);
        let most = self.most.to_string();
        let items = (1..=self.most).map(|star| {
            let name = fill(
                &texts.rating_stars,
                &[("count", &star.to_string()), ("total", &most)],
            );
            let side = layout.size.row;
            let visual = row()
                .w(side)
                .h(side)
                .items_center()
                .justify_center()
                .radius(layout.shape.control)
                .child(star_sign(kit, given.is_some_and(|g| star <= g)));
            RadioItem::new(star.to_string(), name).visual(visual)
        });
        // The first star stands under the label, not the room around it.
        let before = (layout.icon.regular - layout.size.row) / 2.0;
        let mut group = RadioGroup::new(key)
            .label(self.frame.shown_label(&messages))
            .orientation(Orientation::Horizontal)
            .wrap(false)
            .selected_opt(given.map(|g| usize::from(g) - 1))
            .disabled(disabled)
            .container(row().flex_wrap().ml(before))
            .items(items);
        if let Some(choose) = self.choose.filter(|_| !disabled) {
            group = choose(group);
        }
        let mut control = row()
            .items_center()
            .gap(layout.space.control)
            .child(group.build());
        if let (Some(clear), Some(_), false) = (self.clear, given, disabled || self.frame.required)
        {
            let button = IconButton::new(kit.glyph.close)
                .variant(IconButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .help(texts.rating_clear.clone())
                .press_on_return(true)
                .on_press(clear);
            control = control.child(button.build(kit).key(format!("{}/clear", self.frame.key)));
        }
        self.frame.wrap(kit, &messages, None, control)
    }
}

fn star_sign(kit: &Kit, full: bool) -> El {
    let size = measures(kit).icon.regular;
    if full {
        icon(&glyphs::STAR_FILLED, size).color(kit.c.icon_accent)
    } else {
        icon(&glyphs::STAR, size).color(kit.c.icon_muted)
    }
}

/// A judgement to read, such as the average of many: stars, the number and how many gave one.
///
/// ```
/// # use rune_kit_extended::view::patterns::RatingValue;
/// # use rune_kit_extended::rune_kit::Kit;
/// let element = RatingValue::new(4.3).count(128).build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
#[derive(Clone, Debug)]
pub struct RatingValue {
    value: f32,
    most: u8,
    count: Option<usize>,
}

impl RatingValue {
    /// A judgement out of five stars.
    pub fn new(value: f32) -> RatingValue {
        RatingValue {
            value,
            most: 5,
            count: None,
        }
    }

    /// How many stars there are, from 2 to 10.
    pub fn stars(mut self, most: u8) -> Self {
        self.most = most.clamp(2, MOST);
        self
    }

    /// How many judgements it stands for.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// The element. A value that is no number shows as none.
    pub fn build(self, kit: &Kit) -> El {
        let texts = kit.ext::<InputMessages>();
        let layout = measures(kit);
        let value = if self.value.is_finite() {
            self.value.clamp(0.0, f32::from(self.most))
        } else {
            0.0
        };
        // The number says the tenth; the stars are rounded to whole ones.
        let full = value.round() as u8;
        let number = super::decimal(kit, value);
        let most = self.most.to_string();
        let said = fill(&texts.rating_stars, &[("count", &number), ("total", &most)]);
        let stars = (1..=self.most).map(|star| star_sign(kit, star <= full));
        let (said, shown) = match self.count {
            Some(count) => (format!("{said} ({count})"), format!("{number} ({count})")),
            None => (said, number),
        };
        row()
            .role("img")
            .label(said)
            .items_center()
            .gap(layout.space.control)
            .child(
                row()
                    .a11y_hidden()
                    .gap(layout.space.hairline)
                    .children(stars.collect::<Vec<_>>()),
            )
            .child(
                text(shown)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .a11y_hidden(),
            )
    }
}
