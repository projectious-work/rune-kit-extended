//! A colour picker with the parts people know from office programs: a palette with theme, standard and
//! recent colours, and a dialog with a honeycomb of colours and a page for exact values.

use rune::{Color, Drag, El, Icon, Phase, TextEdit, TextStyle, Tx, col, el, icon, row, text};
use rune_kit_extended::rune_kit::*;

use super::helpers::caption;
use super::{close, is_open, toggle};
use super::super::G;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Model {
    Rgb,
    Hsl,
    Hsb,
}

impl Model {
    const ALL: [Model; 3] = [Model::Rgb, Model::Hsl, Model::Hsb];
    const NAMES: [&'static str; 3] = ["RGB", "HSL", "HSB"];

    /// Name, largest value and unit of each channel.
    fn channels(self) -> [(&'static str, f64, &'static str); 3] {
        match self {
            Model::Rgb => [("Red", 255.0, ""), ("Green", 255.0, ""), ("Blue", 255.0, "")],
            Model::Hsl => [("Hue", 360.0, "°"), ("Saturation", 100.0, "%"), ("Luminance", 100.0, "%")],
            Model::Hsb => [("Hue", 360.0, "°"), ("Saturation", 100.0, "%"), ("Brightness", 100.0, "%")],
        }
    }

    fn values(self, c: Hsv) -> [f64; 3] {
        let [h, s, v] = [c.h, c.s, c.v].map(f64::from);
        match self {
            Model::Rgb => c.to_srgb8().map(f64::from),
            Model::Hsb => [h, s * 100.0, v * 100.0],
            Model::Hsl => {
                let l = v * (1.0 - s / 2.0);
                let room = l.min(1.0 - l);
                let s = if room > 1e-6 { (v - l) / room } else { 0.0 };
                [h, s * 100.0, l * 100.0]
            }
        }
    }

    /// `old` keeps the hue of greys, which have none of their own.
    fn colour(self, [a, b, c]: [f64; 3], old: Hsv) -> Hsv {
        match self {
            Model::Rgb => Hsv::from_srgb([a, b, c].map(|x| (x / 255.0) as f32)).keep_hue(old),
            Model::Hsb => Hsv { h: a as f32, s: (b / 100.0) as f32, v: (c / 100.0) as f32 },
            Model::Hsl => {
                let (s, l) = (b / 100.0, c / 100.0);
                let v = l + s * l.min(1.0 - l);
                let s = if v > 0.0 { 2.0 * (1.0 - l / v) } else { 0.0 };
                Hsv { h: a as f32, s: s as f32, v: v as f32 }
            }
        }
    }
}

/// State of the picker: what is in use, and what the dialog shows until it is confirmed.
pub struct Colours {
    /// `None` is the automatic text colour.
    applied: Option<(Hsv, f64)>,
    recent: Vec<Hsv>,
    draft: Hsv,
    /// Transparency in percent, as office programs count it: 0 is solid.
    clear: f64,
    model: Model,
    fields: [NumberFieldState; 3],
    clear_field: NumberFieldState,
    hex: TextEdit,
}

impl Default for Colours {
    fn default() -> Self {
        let mut c = Colours {
            applied: Some((colour("#e05232"), 0.0)),
            recent: Vec::new(),
            draft: colour("#e05232"),
            clear: 0.0,
            model: Model::Rgb,
            fields: [0; 3].map(|_| NumberFieldState::empty()),
            clear_field: NumberFieldState::empty(),
            hex: TextEdit::new(""),
        };
        c.start();
        c
    }
}

impl Colours {
    /// The dialog opens with the colour in use.
    fn start(&mut self) {
        (self.draft, self.clear) = self.applied.unwrap_or((colour("#142438"), 0.0));
        self.set_clear(self.clear);
        self.show();
    }

    fn set_draft(&mut self, c: Hsv) {
        self.draft = c;
        self.show();
    }

    fn set_clear(&mut self, percent: f64) {
        self.clear = percent.round().clamp(0.0, 100.0);
        self.clear_field = NumberFieldState::new(Some(self.clear));
    }

    /// Writes the draft into every field.
    fn show(&mut self) {
        self.fields = self.model.values(self.draft).map(|v| NumberFieldState::new(Some(v.round())));
        ColorPicker::sync_hex(&mut self.hex, self.draft);
    }

    /// One channel got a value. The others come from their fields and not from the colour, which cannot
    /// hold the saturation of black, for example. The field itself is left alone while someone types in it.
    fn channel(&mut self, index: usize, value: f64) {
        let mut values: [f64; 3] = std::array::from_fn(|i| self.fields[i].value().unwrap_or(0.0));
        let max = self.model.channels()[index].1;
        values[index] = value.clamp(0.0, max);
        self.draft = self.model.colour(values, self.draft);
        ColorPicker::sync_hex(&mut self.hex, self.draft);
    }

    #[cfg(test)]
    pub(crate) fn applied_hex(&self) -> Option<String> {
        self.applied.map(|(c, _)| c.hex())
    }

    fn apply(&mut self, c: Hsv, clear: f64) {
        self.applied = Some((c, clear));
        self.recent.retain(|old| old.hex() != c.hex());
        self.recent.insert(0, c);
        self.recent.truncate(10);
    }
}

fn colour(hex: &str) -> Hsv {
    Hsv::from_hex(hex).expect("a color")
}

fn solid(c: Hsv, clear: f64) -> Color {
    c.to_color().alpha(1.0 - (clear / 100.0) as f32)
}

const THEME: [(&str, &str); 10] = [
    ("White", "#ffffff"),
    ("Text", "#142438"),
    ("Mist", "#f4f5f7"),
    ("Navy", "#1d3352"),
    ("Orange", "#e05232"),
    ("Slate", "#546a82"),
    ("Sky", "#8aacc8"),
    ("Teal", "#0d7d82"),
    ("Green", "#1f7a52"),
    ("Plum", "#752f5c"),
];

const STANDARD: [(&str, &str); 10] = [
    ("Dark red", "#c00000"),
    ("Red", "#ff0000"),
    ("Orange", "#ffc000"),
    ("Yellow", "#ffff00"),
    ("Light green", "#92d050"),
    ("Green", "#00b050"),
    ("Light blue", "#00b0f0"),
    ("Blue", "#0070c0"),
    ("Dark blue", "#002060"),
    ("Purple", "#7030a0"),
];

/// The five shades under a theme colour, by the usual office rule: light colours only get darker, dark
/// ones only lighter, and those in between both.
fn shades(base: Hsv) -> [(String, Hsv); 5] {
    let [h, s, l] = Model::Hsl.values(base);
    let steps: [i32; 5] = if l >= 80.0 {
        [-5, -15, -25, -35, -50]
    } else if l <= 20.0 {
        [90, 75, 50, 25, 10]
    } else {
        [80, 60, 40, -25, -50]
    };
    steps.map(|step| {
        let part = f64::from(step.abs()) / 100.0;
        let to = if step > 0 { l + (100.0 - l) * part } else { l * (1.0 - part) };
        let name = format!("{} {}%", if step > 0 { "lighter" } else { "darker" }, step.abs());
        (name, Model::Hsl.colour([h, s, to], base))
    })
}

/// One colour to choose, with its name for screen readers and as a hint.
fn choice(k: &Kit, key: String, name: String, chosen: bool, look: El, pick: impl Fn(&mut G) + 'static) -> El {
    k.focus_ring(look.key(key), 2.0, 1.0)
        .role("radio")
        .label(name.clone())
        .help(name)
        .checked(chosen)
        .focusable(true)
        .focus_selected(chosen)
        .on_press(pick)
}

fn swatch(k: &Kit, key: String, name: &str, c: Hsv, chosen: bool) -> El {
    let mut look = el().size(22.0, 22.0).radius(k.radius.sm).fill(c.to_color()).border(1.0, k.c.border_weak);
    if chosen {
        look = look.outline(2.0, 1.0, k.c.border_strong);
    }
    choice(k, key, format!("{name}, {}", c.hex()), chosen, look, move |s: &mut G| {
        s.colours.apply(c, 0.0);
        s.open = None;
    })
}

fn set(label: &str, body: El) -> El {
    body.role("radiogroup").label(label.to_owned()).focus_group()
}

/// What opens below the button: theme colours with their shades, standard and recent colours.
fn palette(s: &G, k: &Kit) -> El {
    let used = s.colours.applied.map(|(c, _)| c.hex());
    let is = |c: Hsv| used.as_deref() == Some(c.hex().as_str());
    let columns = THEME.iter().map(|(name, hex)| {
        let base = colour(hex);
        col()
            .gap(4.0)
            .child(swatch(k, format!("theme-{name}"), name, base, is(base)).mb(4.0))
            .children(shades(base).into_iter().enumerate().map(|(i, (shade, c))| {
                // A shade can equal another colour; only the first row marks the colour in use then.
                swatch(k, format!("theme-{name}-{i}"), &format!("{name}, {shade}"), c, is(c) && !is(base))
            }))
    });
    let mut body = col()
        .gap(10.0)
        .child(
            Button::new("Automatic")
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut G| {
                    s.colours.applied = None;
                    s.open = None;
                })
                .build(k)
                .key("colour-automatic"),
        )
        .child(caption(k, "Theme colors"))
        .child(set("Theme colors", row().gap(4.0)).children(columns))
        .child(caption(k, "Standard colors"))
        .child(set("Standard colors", row().gap(4.0)).children(STANDARD.iter().map(|(name, hex)| {
            let c = colour(hex);
            swatch(k, format!("standard-{name}"), name, c, is(c))
        })));
    if !s.colours.recent.is_empty() {
        body = body.child(caption(k, "Recent colors")).child(set("Recent colors", row().gap(4.0)).children(
            s.colours.recent.iter().enumerate().map(|(i, c)| swatch(k, format!("recent-{i}"), "Recent", *c, is(*c))),
        ));
    }
    body.child(
        Button::new("More colors…")
            .variant(ButtonVariant::Outline)
            .on_press(|s: &mut G| {
                s.colours.start();
                s.open = Some("colour-dialog".into());
            })
            .build(k)
            .key("colour-more"),
    )
}

static HEXAGON: Icon = Icon {
    name: "colour-cell",
    view: 24.0,
    body: r#"<path d="M12 0L22.4 6V18L12 24L1.6 18V6Z" fill="currentColor"/>"#,
};
static HEXAGON_RING: Icon = Icon {
    name: "colour-cell-ring",
    view: 24.0,
    body: r#"<path d="M12 2L20.7 7V17L12 22L3.3 17V7Z" fill="none" stroke="currentColor" stroke-width="3"/>"#,
};

const CELL: f32 = 26.0;
/// Half the rows of the honeycomb above its middle row.
const RINGS: i32 = 6;

/// The colour of a honeycomb cell: white in the middle, the hue by its direction, darker outside.
fn cell_colour(x: i32, y: i32) -> Hsv {
    // `x` counts half cells, so that both rows of a honeycomb share one grid.
    let distance = y.abs().max((x.abs() + y.abs()) / 2);
    let angle = f64::from(y * 2).mul_add(0.866, 0.0).atan2(f64::from(x)).to_degrees().rem_euclid(360.0);
    let l = 100.0 - 65.0 * f64::from(distance) / f64::from(RINGS);
    Hsv::from_srgb8(Model::Hsl.colour([angle, 100.0, l], Hsv::default()).to_srgb8())
}

fn cell(k: &Kit, key: String, c: Hsv, chosen: bool) -> El {
    let mut look = el().size(CELL, CELL).child(icon(&HEXAGON, CELL).absolute(0.0, 0.0).color(c.to_color()));
    if chosen {
        let light = Model::Hsl.values(c)[2] > 55.0;
        let ring = if light { Color::BLACK } else { Color::WHITE };
        look = look.child(icon(&HEXAGON_RING, CELL).absolute(0.0, 0.0).color(ring));
    }
    choice(k, key, c.hex(), chosen, look, move |s: &mut G| s.colours.set_draft(c))
}

fn honeycomb(s: &G, k: &Kit) -> El {
    let used = s.colours.draft.hex();
    let rows = (-RINGS..=RINGS).map(|y| {
        let n = 2 * RINGS + 1 - y.abs();
        row().h(CELL * 0.79).justify_center().children((0..n).map(|i| {
            let x = 2 * i - (n - 1);
            let c = cell_colour(x, y);
            cell(k, format!("cell-{y}-{x}"), c, c.hex() == used)
        }))
    });
    let greys = (0..13u8).map(|i| {
        let g = 255 - (f32::from(i) * 255.0 / 12.0).round() as u8;
        let c = Hsv::from_srgb8([g, g, g]);
        // White is the middle of the honeycomb already.
        cell(k, format!("grey-{i}"), c, i > 0 && c.hex() == used)
    });
    col()
        .gap(18.0)
        .items_center()
        .child(set("Colors", col().items_center()).children(rows))
        .child(set("Greys", row()).children(greys))
}

const STRIP: f32 = 14.0;
const THUMB: f32 = 18.0;

/// A strip that shows what each value of a channel would give. Keyboards use the field beside it.
fn strip(k: &Kit, key: String, at: f64, stops: Vec<(f32, Color)>, set: impl Fn(&mut G, f64) + 'static) -> El {
    let at = at.clamp(0.0, 1.0) as f32;
    let thumb = el()
        .size(THUMB, THUMB)
        .radius(THUMB / 2.0)
        .fill(Color::WHITE)
        .border(1.0, k.c.border_strong)
        .child(el().size(8.0, 8.0).absolute(4.0, 4.0).radius(4.0).fill(k.c.border_strong));
    // The thumb stands between two springs, so the strip can have any width.
    let spring = |part: f32| el().w(0.0).grow(part.max(0.0001));
    row()
        .key(key)
        .h(THUMB)
        .w(0.0)
        .grow(1.0)
        .center_y()
        .a11y_hidden()
        .touch_drags_at_once()
        .on_drag(move |s: &mut G, d: &mut Drag, _: &mut Tx| {
            if d.phase != Phase::Up {
                set(s, f64::from(((d.x - THUMB / 2.0) / (d.w - THUMB).max(1.0)).clamp(0.0, 1.0)));
            }
        })
        .child(
            row()
                .w_full()
                .h(STRIP)
                .center_y()
                .radius(STRIP / 2.0)
                .border(1.0, k.c.border_weak)
                .linear_gradient(std::f32::consts::FRAC_PI_2, stops)
                .child(spring(at))
                .child(thumb)
                .child(spring(1.0 - at)),
        )
}

fn line(k: &Kit, name: &str, strip: El, field: El) -> El {
    row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(text(name.to_owned()).w(92.0).font(k.ty.text_small).color(k.c.text_base).a11y_hidden())
        .child(strip)
        .child(field)
}

fn channel_line(s: &G, k: &Kit, index: usize) -> El {
    let c = &s.colours;
    let (name, max, unit) = c.model.channels()[index];
    let mut values: [f64; 3] = std::array::from_fn(|i| c.fields[i].value().unwrap_or(0.0));
    let at = values[index] / max;
    let (model, draft) = (c.model, c.draft);
    let stops = (0..=12)
        .map(|i| {
            let part = f64::from(i) / 12.0;
            values[index] = part * max;
            (part as f32, model.colour(values, draft).to_color())
        })
        .collect();
    let mut field = NumberField::new(&c.fields[index])
        .label(name)
        .range(0.0..=max)
        .integer()
        .page_step(10.0)
        .allow_empty(false)
        .stepper(true)
        .width(Some(96.0))
        .on_edit(move |s: &mut G| &mut s.colours.fields[index])
        .on_change(move |s: &mut G, value| {
            if let Some(value) = value {
                s.colours.channel(index, value);
            }
        });
    if !unit.is_empty() {
        field = field.suffix(unit);
    }
    let strip = strip(k, format!("strip-{index}"), at, stops, move |s, part| {
        let value = (part * max).round();
        s.colours.channel(index, value);
        s.colours.fields[index] = NumberFieldState::new(Some(value));
    });
    line(k, name, strip, field.build(k).key(format!("channel-{index}")))
}

fn clear_line(s: &G, k: &Kit) -> El {
    let c = &s.colours;
    let field = NumberField::new(&c.clear_field)
        .label("Transparency")
        .range(0.0..=100.0)
        .integer()
        .page_step(10.0)
        .allow_empty(false)
        .stepper(true)
        .suffix("%")
        .width(Some(96.0))
        .on_edit(|s: &mut G| &mut s.colours.clear_field)
        .on_change(|s: &mut G, value| {
            if let Some(value) = value {
                s.colours.clear = value.clamp(0.0, 100.0);
            }
        })
        .build(k)
        .key("transparency");
    let stops = vec![(0.0, solid(c.draft, 0.0)), (1.0, solid(c.draft, 100.0))];
    let strip = strip(k, "strip-clear".into(), c.clear / 100.0, stops, |s, part| s.colours.set_clear(part * 100.0));
    line(k, "Transparency", strip, field)
}

fn exact(s: &G, k: &Kit) -> El {
    let c = &s.colours;
    let area = ColorPicker::new(c.draft)
        .size(270.0, 210.0)
        .on_change(|s: &mut G, hsv, _| s.colours.set_draft(hsv))
        .on_commit(|s: &mut G, hsv, _| s.colours.set_draft(hsv))
        .on_cancel(|s: &mut G, hsv, _| s.colours.set_draft(hsv))
        .hex_field(&c.hex, |s: &mut G| &mut s.colours.hex)
        .build(k);
    let model = SegmentedControl::new(&Model::NAMES, Model::ALL.iter().position(|m| *m == c.model))
        .label("Color model")
        .fit()
        .on_pick(|s: &mut G, i: usize, _: &mut Tx| {
            s.colours.model = Model::ALL[i];
            s.colours.show();
        })
        .build(k)
        .key("colour-model");
    row().w_full().gap(28.0).items_start().child(area).child(
        col()
            .w(0.0)
            .grow(1.0)
            .gap(16.0)
            .items_start()
            .child(model)
            .children((0..3).map(|i| channel_line(s, k, i)))
            .child(clear_line(s, k)),
    )
}

/// The new colour beside the one in use, on light and dark squares that show transparency.
fn compare(s: &G, k: &Kit) -> El {
    let c = &s.colours;
    let half = |name: &str, fill: Color| {
        let squares = (0..3).map(|y| {
            row().children((0..8).map(move |x| {
                let grey = if (x + y) % 2 == 0 { Color::WHITE } else { rune::theme::hex("#c8ccd2").unwrap_or(Color::WHITE) };
                el().size(10.0, 10.0).fill(grey)
            }))
        });
        row().gap(8.0).center_y().child(text(name.to_owned()).font(k.ty.text_small).color(k.c.text_muted)).child(
            el().size(80.0, 30.0)
                .radius(k.radius.sm)
                .clip_rounded(k.radius.sm)
                .child(col().absolute(0.0, 0.0).children(squares))
                .child(el().size(80.0, 30.0).absolute(0.0, 0.0).fill(fill)),
        )
    };
    let used = c.applied.map_or(k.c.text_base, |(c, clear)| solid(c, clear));
    row().gap(20.0).center_y().child(half("New", solid(c.draft, c.clear))).child(half("Current", used))
}

fn dialog(s: &G, k: &Kit, layer: &mut Vec<El>) {
    let standard = s.is("colour-standard");
    let tabs = SegmentedControl::new(&["Standard", "Custom"], Some(usize::from(!standard)))
        .label("Kind of choice")
        .fit()
        .on_pick(|s: &mut G, i: usize, _: &mut Tx| {
            if (i == 0) != s.is("colour-standard") {
                s.flip("colour-standard");
            }
        })
        .build(k)
        .key("colour-tabs");
    let page = if standard { honeycomb(s, k) } else { exact(s, k) };
    let footer = row()
        .w_full()
        .center_y()
        .justify_between()
        .child(compare(s, k))
        .child(
            row()
                .gap(8.0)
                .child(Button::new("Cancel").variant(ButtonVariant::Ghost).on_press(close).build(k).key("colour-cancel"))
                .child(
                    Button::new("OK")
                        .variant(ButtonVariant::Submit)
                        .on_press(|s: &mut G| {
                            let (c, clear) = (s.colours.draft, s.colours.clear);
                            s.colours.apply(c, clear);
                            s.open = None;
                        })
                        .build(k)
                        .key("colour-ok"),
                ),
        );
    Dialog::new("colour-dialog", "Colors")
        .width(760.0)
        .fit()
        .body_padded(true)
        .open(is_open(s, "colour-dialog"))
        .on_close(close)
        .child(
            col()
                .w_full()
                .gap(20.0)
                .items_start()
                .child(tabs)
                .child(col().w_full().min_h(330.0).items_center().justify_center().child(page)),
        )
        .footer(footer)
        .build(k, layer);
}

pub(super) fn colour_choice(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let used = s.colours.applied.map_or(k.c.text_base, |(c, clear)| solid(c, clear));
    let trigger = Button::new("Text color")
        .variant(ButtonVariant::Outline)
        .label_with(move |font, ink| {
            row()
                .gap(8.0)
                .center_y()
                .child(el().size(16.0, 16.0).radius(3.0).fill(used))
                .child(text("Text color").font(font).color(ink))
        })
        .on_press(toggle("colour-menu"))
        .build(k);
    let popover = Popover::new("colour-menu")
        .trigger(trigger)
        .child(palette(s, k))
        .open(is_open(s, "colour-menu"))
        .on_close(close)
        .build(k, layer);
    dialog(s, k, layer);
    let line = match s.colours.applied {
        None => "Automatic: the text color of the theme.".to_owned(),
        Some((c, clear)) => {
            let [r, g, b] = c.to_srgb8();
            let [h, s, l] = Model::Hsl.values(c).map(f64::round);
            format!("{}, RGB {r} {g} {b}, HSL {h}° {s}% {l}%, transparency {clear}%", c.hex())
        }
    };
    col()
        .gap(20.0)
        .items_start()
        .child(popover)
        .child(
            text("Color that follows the choice")
                .key("colour-sample")
                .font(TextStyle { size: 30.0, line_height: 38.0, weight: 700.0, ..k.ty.body })
                .color(used)
                .wrap(),
        )
        .child(text(line).key("colour-line").font(k.ty.text_small).color(k.c.text_muted).wrap())
}

