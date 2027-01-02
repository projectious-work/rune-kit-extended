//! What several contracts of this package need: a window for one element, its pixels, and its drawing for files.

use std::rc::Rc;

use rune_kit_extended::model::export::Drawing;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Key, Mods, Runtime, col, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::export::{PictureEvent, PictureStage, PictureState};

use crate::support::{press_with, settle};

/// Pixels for a point in every picture of this package.
pub const SHARP: f32 = 2.0;

/// A window of a state of its own, light, two pixels for a point, at rest.
pub fn window<S: 'static>(
    state: S,
    view: fn(&S, &mut Cx<S>) -> El,
    size: (f32, f32),
) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, size, Env::new(false, SHARP));
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

pub type Build = Rc<dyn Fn(&Kit) -> El>;

/// One element in a window, and its drawing when it is asked for.
pub struct Show {
    pub kit: Kit,
    pub build: Build,
    pub picture: PictureState,
    pub drawn: Option<Drawing>,
}

fn show_view(s: &Show, _: &mut Cx<Show>) -> El {
    let build = s.build.clone();
    let kit = s.kit.clone();
    let stage = PictureStage::new(|s: &mut Show| &mut s.picture)
        .on_picture(|s, event, _| {
            if let PictureEvent::Drawn { drawing, .. } = event {
                s.drawn = Some(drawing);
            }
        })
        .build(&s.picture, &s.kit, move |_| build(&kit));
    // 20 points of air on every side; the element takes the width that it wants.
    let held = row().w_full().padding(20.0).child((s.build)(&s.kit));
    let mut all = col().w_full().h_full().child(held);
    if let Some(stage) = stage {
        all = all.child(stage);
    }
    all
}

/// Shows what `build` gives, 20 points from the edges of a window of this size.
pub fn show(kit: Kit, size: (f32, f32), build: impl Fn(&Kit) -> El + 'static) -> Runtime<Show> {
    let state = Show {
        kit,
        build: Rc::new(build),
        picture: PictureState::new("contract"),
        drawn: None,
    };
    window(state, show_view, size)
}

/// The drawing of what the window shows, as a file of SVG or PDF would hold it.
pub fn drawing(rt: &mut Runtime<Show>, size: [f32; 2]) -> Drawing {
    rt.state.picture.request_drawing(size).unwrap();
    settle(rt);
    rt.state.drawn.take().expect("no drawing came")
}

/// The pixels of a window: red, green, blue.
pub struct Ink {
    pub width: usize,
    pub height: usize,
    pixels: Vec<[u8; 3]>,
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
impl Ink {
    pub fn of<S: 'static>(rt: &mut Runtime<S>) -> Ink {
        let (wide, high) = rt.viewport();
        let (width, height) = ((wide * SHARP) as u32, (high * SHARP) as u32);
        let mut painter = CpuPainter::new(2);
        let _ = painter.fill_masks(&mut rt.text.atlas);
        let scene = Scene::new(
            &rt.instances,
            &rt.text.atlas,
            &rt.images,
            (width, height),
            rt.clear_color(),
        )
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
        let mut bytes = vec![0_u8; (width * height * 4) as usize];
        let _ = painter.paint(&scene, &mut Target::new(&mut bytes, width, height));
        // The painter writes blue, green, red, alpha.
        let pixels = bytes.as_chunks::<4>().0;
        let pixels = pixels.iter().map(|p| [p[2], p[1], p[0]]).collect();
        Ink {
            width: width as usize,
            height: height as usize,
            pixels,
        }
    }

    pub fn at(&self, x: usize, y: usize) -> [u8; 3] {
        self.pixels[y * self.width + x]
    }

    /// Whether two pictures have the same pixels.
    pub fn same(&self, other: &Ink) -> bool {
        self.width == other.width && self.pixels == other.pixels
    }

    /// The color in the corner, where nothing stands.
    pub fn ground(&self) -> [u8; 3] {
        self.at(0, 0)
    }

    /// How much a pixel differs from the ground, from 0 to 765.
    pub fn strength(&self, x: usize, y: usize) -> u32 {
        let (a, b) = (self.at(x, y), self.ground());
        (0..3).map(|i| u32::from(a[i].abs_diff(b[i]))).sum()
    }

    /// The edges of the pixels that `is` picks, as left, top, right, bottom in points.
    pub fn edges(&self, is: impl Fn(usize, usize) -> bool) -> Option<[f32; 4]> {
        let mut found: Option<[usize; 4]> = None;
        for y in 0..self.height {
            for x in 0..self.width {
                if is(x, y) {
                    let [l, t, r, b] = found.unwrap_or([x, y, x, y]);
                    found = Some([l.min(x), t.min(y), r.max(x), b.max(y)]);
                }
            }
        }
        found.map(|[l, t, r, b]| [l, t, r + 1, b + 1].map(|v| v as f32 / SHARP))
    }

    /// The edges of everything that stands on the ground.
    pub fn all(&self) -> Option<[f32; 4]> {
        self.edges(|x, y| self.strength(x, y) > 90)
    }

    /// The edges of what stands in this rectangle, which is given as left, top, width and height.
    pub fn within(&self, [left, top, width, height]: [f32; 4]) -> Option<[f32; 4]> {
        self.edges(|x, y| {
            let (px, py) = (x as f32 / SHARP, y as f32 / SHARP);
            let inside = px >= left && px < left + width && py >= top && py < top + height;
            inside && self.strength(x, y) > 90
        })
    }

    /// The strongest pixel between these edges, which are left, top, right and bottom.
    pub fn darkest(&self, [left, top, right, bottom]: [f32; 4]) -> u32 {
        let xs = (left * SHARP) as usize..(right * SHARP) as usize;
        let ys = (top * SHARP) as usize..(bottom * SHARP) as usize;
        let all = ys.flat_map(|y| xs.clone().map(move |x| (x, y)));
        all.map(|(x, y)| self.strength(x, y)).max().unwrap_or(0)
    }

    pub fn is_red(&self, x: usize, y: usize) -> bool {
        let [r, g, b] = self.at(x, y);
        r > 150 && g < 110 && b < 110
    }

    pub fn is_blue(&self, x: usize, y: usize) -> bool {
        let [r, g, b] = self.at(x, y);
        b > 150 && r < 110 && g < 110
    }

    pub fn is_black(&self, x: usize, y: usize) -> bool {
        self.at(x, y).iter().all(|v| *v < 110)
    }
}

/// The places of `words` in `text`, each after the one before; fails when one is missing.
pub fn in_order(text: &str, words: &[&str]) {
    let mut from = 0;
    for word in words {
        let at = text[from..].find(word);
        let at = at.unwrap_or_else(|| panic!("{word:?} is not at its place in {text:?}"));
        from += at + word.len();
    }
}

/// What the window knows of the element with this key.
pub fn keyed<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    let all = rt.elements().into_iter();
    let mut found = all.filter(|e| e.key.as_deref() == Some(key));
    found.next().unwrap_or_else(|| panic!("{key} is not there"))
}

/// Whether an element can be pressed.
pub fn is_control(e: &ElementInfo) -> bool {
    let roles = [
        "button",
        "radio",
        "segment",
        "tab",
        "switch",
        "checkbox",
        "option",
        "menuitem",
        "link",
        "combobox",
        "menuitemradio",
        "menuitemcheckbox",
    ];
    e.focusable || roles.contains(&e.role)
}

fn holds(out: [f32; 4], [left, top, width, height]: [f32; 4]) -> bool {
    let (x, y) = (left + width / 2.0, top + height / 2.0);
    x >= out[0] && x <= out[0] + out[2] && y >= out[1] && y <= out[1] + out[3]
}

/// The control with this name that stands within the element `around`, by its rectangle.
pub fn place<S: 'static>(rt: &Runtime<S>, around: &str, name: &str) -> Option<[f32; 4]> {
    rt.find(around)?;
    let out = keyed(rt, around).rect;
    let all = rt.elements().into_iter().filter(is_control);
    let mut all = all.filter(|e| e.accessible_name.as_deref() == Some(name));
    all.find(|e| holds(out, e.rect)).map(|e| e.rect)
}

/// The key of the control with this name within `around`.
pub fn named<S: 'static>(rt: &Runtime<S>, around: &str, name: &str) -> Option<String> {
    let at = place(rt, around, name)?;
    let all = rt.elements().into_iter().filter(|e| e.rect == at);
    all.filter_map(|e| e.key).next_back()
}

/// Presses with the pointer in the middle of a rectangle.
pub fn press_at<S: 'static>(rt: &mut Runtime<S>, [left, top, width, height]: [f32; 4]) {
    let (x, y) = (left + width / 2.0, top + height / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

/// Presses the control with this name within `around`.
pub fn press_named<S: 'static>(rt: &mut Runtime<S>, around: &str, name: &str) {
    let at = place(rt, around, name);
    press_at(rt, at.unwrap_or_else(|| panic!("no {name:?} in {around}")));
}

/// Selects everything in the field with the focus.
pub fn select_all<S: 'static>(rt: &mut Runtime<S>) {
    let mods = Mods {
        cmd: true,
        ..Mods::default()
    };
    press_with(rt, Key::Command('a'), mods);
}
