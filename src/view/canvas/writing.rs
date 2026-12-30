//! Texts on the canvas: their size, where they stand, and writing them.

use rune::{Family, TextEdit, TextStyle};

use super::object::table_roomy;
use super::state::CanvasState;
use crate::model::base::Id;
use crate::model::canvas::{
    Canvas, CanvasFont, Element, Form, Object, Outline, TEXT, TextAlign, Words, fitted,
};
use crate::view::render::written_size;

/// How often a shape is made larger until its label fits.
const TRIES: usize = 12;
/// The room between the edge of a shape and its label, in points of the drawing.
const PAD: f32 = 6.0;
/// The widest label of a line before it wraps, in points of the drawing.
const LABEL: f32 = 240.0;
/// The height of a line of text, as a share of the size of the letters.
const LINE: f32 = 1.25;

/// The families of the three fonts of a canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fonts {
    pub(super) hand: Family,
    pub(super) plain: Family,
    pub(super) code: Family,
}

impl Fonts {
    /// The style of a text that is drawn at this scale.
    pub(super) fn style(&self, words: &Words, scale: f32) -> TextStyle {
        let family = match words.font {
            CanvasFont::Hand => self.hand,
            CanvasFont::Plain => self.plain,
            CanvasFont::Code => self.code,
        };
        let size = words.size * scale;
        TextStyle::new(size, 400.0).family(family).lh(size * LINE)
    }

    /// The size of a text in points of the drawing, wrapped at a width where there is one.
    fn size(&self, words: &Words, width: Option<f32>) -> [f32; 2] {
        // An empty line has the height of a line.
        let text = if words.text.is_empty() || words.text.ends_with('\n') {
            format!("{} ", words.text)
        } else {
            words.text.clone()
        };
        written_size(&text, self.style(words, 1.0), width)
    }
}

/// The part of the box of a shape in which its label stands: the shares of both sides.
fn share(form: &Form) -> f32 {
    match form {
        Form::Ellipse => std::f32::consts::FRAC_1_SQRT_2,
        Form::Diamond => 0.5,
        _ => 1.0,
    }
}

/// The point in the middle of the way of a line.
fn halfway(points: &[[f32; 2]]) -> [f32; 2] {
    let long = |p: &[[f32; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
    let mut rest = points.windows(2).map(long).sum::<f32>() / 2.0;
    for part in points.windows(2) {
        let length = long(part);
        if rest <= length && length > 0.0 {
            let t = rest / length;
            return [0, 1].map(|i| part[0][i] + (part[1][i] - part[0][i]) * t);
        }
        rest -= length;
    }
    points.first().copied().unwrap_or_default()
}

/// Where the text of an element stands before it is turned, and whether it wraps there.
pub(super) fn text_box(element: &Element, fonts: &Fonts) -> Option<([f32; 4], bool)> {
    let words = element.words()?;
    let [x, y, w, h] = element.area;
    Some(match &element.form {
        Form::Text(words) => (element.area, words.wraps),
        Form::Line(line) => {
            let [wide, _] = fonts.size(words, None);
            let limit = (wide > LABEL).then_some(LABEL);
            let [wide, high] = fonts.size(words, limit);
            let wide = limit.unwrap_or(wide);
            let own = crate::model::canvas::way(line);
            let [mx, my] = halfway(&own);
            (
                [x + mx - wide / 2.0, y + my - high / 2.0, wide, high],
                limit.is_some(),
            )
        }
        // Such a shape says itself where its label has room.
        Form::Shape(shape) => {
            let [left, top, wide, room] = shape.room([w, h]);
            let inner = (wide - 2.0 * PAD).max(words.size);
            let [_, high] = fonts.size(words, Some(inner));
            let left = x + left + (wide - inner) / 2.0;
            ([left, y + top + (room - high) / 2.0, inner, high], true)
        }
        form => {
            let inner = (w * share(form) - 2.0 * PAD).max(words.size);
            let [_, high] = fonts.size(words, Some(inner));
            (
                [x + (w - inner) / 2.0, y + (h - high) / 2.0, inner, high],
                true,
            )
        }
    })
}

/// A shape of the list that is high enough for its label, or larger as a whole if its height alone gives
/// the label no room.
fn shape_roomy(element: &Element, shape: Outline, fonts: &Fonts) -> Element {
    let [x, y, w, h] = element.area;
    // How much room there is, as a share of what the label needs.
    let share = |size: [f32; 2]| {
        let mut now = element.clone();
        now.area = [x, y, size[0], size[1]];
        let high = text_box(&now, fonts).map_or(0.0, |([_, _, _, high], _)| high);
        shape.room(size)[3] / (high + 2.0 * PAD)
    };
    let mut size = [w, h];
    for _ in 0..TRIES {
        let now = share(size);
        if now >= 1.0 {
            break;
        }
        let taller = [size[0], size[1] / now.max(0.1)];
        size = if share(taller) > now {
            taller
        } else {
            size.map(|side| side * 1.25)
        };
    }
    if size == [w, h] {
        return element.clone();
    }
    fitted(element, [x + (w - size[0]) / 2.0, y, size[0], size[1]])
}

/// The element with the room that its text needs: a text is as large as its words, and a shape grows
/// downwards when its label does not fit.
pub(super) fn roomy(element: &Element, fonts: &Fonts) -> Element {
    let [x, y, w, h] = element.area;
    match &element.form {
        Form::Text(words) => {
            let [wide, high] = fonts.size(words, words.wraps.then_some(w));
            let wide = if words.wraps { w } else { wide };
            let left = match words.align {
                TextAlign::Left => x,
                TextAlign::Center => x + (w - wide) / 2.0,
                TextAlign::Right => x + w - wide,
            };
            let mut out = element.clone();
            out.area = [left, y, wide, high];
            out
        }
        Form::Rectangle | Form::Diamond | Form::Ellipse if element.label.is_some() => {
            let Some(([_, _, _, high], _)) = text_box(element, fonts) else {
                return element.clone();
            };
            let need = (high + 2.0 * PAD) / share(&element.form);
            if need > h {
                fitted(element, [x, y, w, need])
            } else {
                element.clone()
            }
        }
        Form::Shape(shape) if element.label.is_some() => shape_roomy(element, *shape, fonts),
        Form::Object(object) => {
            let mut out = element.clone();
            if let Object::Table(table) = &**object
                && let Some((table, [w, h])) = table_roomy(table, [w, h], fonts)
            {
                out.form = Form::Object(Box::new(Object::Table(table)));
                out.area = [x, y, w, h];
            }
            out
        }
        _ => element.clone(),
    }
}

/// Gives these elements the room that their texts need.
pub(super) fn make_room(canvas: &mut Canvas, ids: &[Id], fonts: &Fonts) {
    canvas.change(ids, |element| *element = roomy(element, fonts));
}

impl CanvasState {
    /// Gives new objects the room that their texts need, which belongs to the step that brought them.
    pub(super) fn fit_objects(&mut self, fonts: &Fonts) {
        if self.live.is_some() || !std::mem::take(&mut self.fresh) {
            return;
        }
        let objects = self.canvas.elements();
        let objects = objects.filter(|e| matches!(e.form, Form::Object(_)));
        let mut objects: Vec<Id> = objects.map(|e| e.id.clone()).collect();
        // What became a text or a shape has a new text of its own.
        let more = self.chosen.iter().filter(|id| !objects.contains(id));
        let more: Vec<Id> = more.cloned().collect();
        objects.extend(more);
        make_room(&mut self.canvas, &objects, fonts);
        crate::model::canvas::settle(&mut self.canvas, &objects);
        self.publish(true);
    }
}

/// A text that is being written.
#[derive(Debug)]
pub(super) struct Writing {
    /// The element that it belongs to.
    pub(super) id: Id,
    pub(super) edit: TextEdit,
    /// The canvas before.
    pub(super) before: Canvas,
}

impl CanvasState {
    /// Begins to write the text or the label of an element.
    pub(super) fn write(&mut self, id: &Id) -> bool {
        let before = self.canvas.clone();
        self.write_new(id, before)
    }

    /// Like [`Self::write`], for a text that was added a moment ago, after `before`.
    pub(super) fn write_new(&mut self, id: &Id, before: Canvas) -> bool {
        self.finish_writing();
        let Some(element) = self.canvas.get(id) else {
            return false;
        };
        let writes = matches!(element.form, Form::Text(_)) || element.takes_label();
        if !writes || element.locked {
            return false;
        }
        let mut edit = TextEdit::new(element.words().map_or("", |words| &words.text));
        edit.set_max_len(Some(TEXT));
        edit.set_selection(0, edit.text.len());
        if element.words().is_none() {
            let words = Words {
                align: TextAlign::Center,
                text: String::new(),
                ..self.words.clone()
            };
            self.canvas.change(std::slice::from_ref(id), |element| {
                element.label = Some(words.clone());
            });
        }
        self.chosen = vec![id.clone()];
        self.writing = Some(Writing {
            id: id.clone(),
            edit,
            before,
        });
        true
    }

    /// Takes over what was typed so far.
    pub(super) fn typed(&mut self, fonts: &Fonts) {
        let Some(writing) = &self.writing else {
            return;
        };
        let text = writing.edit.text.clone();
        let ids = [writing.id.clone()];
        self.canvas.change(&ids, |element| {
            if let Form::Text(words) = &mut element.form {
                words.text.clone_from(&text);
            } else if let Some(words) = &mut element.label {
                words.text.clone_from(&text);
            }
            *element = roomy(element, fonts);
        });
        crate::model::canvas::settle(&mut self.canvas, &ids);
    }

    /// Ends the writing. A text without letters goes away.
    pub(super) fn finish_writing(&mut self) -> bool {
        let Some(writing) = self.writing.take() else {
            return false;
        };
        let empty = writing.edit.text.trim().is_empty();
        let id = writing.id;
        if empty {
            let own = self.canvas.get(&id);
            if own.is_some_and(|e| matches!(e.form, Form::Text(_))) {
                self.canvas.remove(std::slice::from_ref(&id));
                self.chosen.clear();
            } else {
                self.canvas.change(&[id], |element| element.label = None);
            }
        }
        self.commit(writing.before);
        true
    }
}
