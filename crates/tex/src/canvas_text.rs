//! The commands of PDF for text, and for what has a picture of pixels.

use crate::canvas::{Canvas, Objects};
use crate::drawing::{Figure, Mask, Picture, Transform, transformed};
use crate::file_font::FileFont;
use crate::filter::whole;
use crate::pdf_file::{Dict, Reader, Value};
use crate::raster::{Raster, raster};
use std::rc::Rc;
use std::sync::Arc;

/// How text is set; `q` saves it.
#[derive(Clone)]
pub(crate) struct TextState {
    font: Option<Rc<FileFont>>,
    size: f64,
    /// The space after each letter, and after each space between words.
    after: f64,
    after_space: f64,
    wide: f64,
    lead: f64,
    rise: f64,
    /// Filled, drawn as a line, both or hidden; from 4 on it also cuts what follows.
    pub mode: u8,
}

impl TextState {
    pub fn new() -> TextState {
        TextState {
            font: None,
            size: 1.0,
            after: 0.0,
            after_space: 0.0,
            wide: 1.0,
            lead: 0.0,
            rise: 0.0,
            mode: 0,
        }
    }
}

/// Where the next letter and the next line begin.
#[derive(Clone, Copy)]
pub(crate) struct TextPlace {
    now: Transform,
    line: Transform,
}

impl TextPlace {
    pub const START: TextPlace = TextPlace {
        now: Transform::SAME,
        line: Transform::SAME,
    };
}

impl Canvas<'_, '_> {
    /// Carries out a command for text, or tells that it is none.
    pub(crate) fn text(
        &mut self,
        word: &str,
        args: &[Value],
        n: &[f64],
        resources: &Dict,
        objects: &dyn Objects,
        deep: usize,
    ) -> bool {
        let first = n.first().copied().unwrap_or(0.0);
        let text = &mut self.state.text;
        match word {
            "BT" => self.text_place = TextPlace::START,
            "ET" => self.cut_with_text(),
            "Tc" => text.after = first,
            "Tw" => text.after_space = first,
            "Tz" => text.wide = first / 100.0,
            "TL" => text.lead = first,
            "Ts" => text.rise = first,
            "Tr" => {
                text.mode = (0..=7).find(|m| f64::from(*m) == first).unwrap_or(0);
            }
            "Tf" => {
                text.size = first;
                let name = args.first().and_then(Value::name);
                let fonts = objects.entry(resources, "Font");
                let fonts = fonts.as_ref().and_then(Value::dict);
                let value = fonts.zip(name).and_then(|(f, name)| f.get(name));
                text.font = value.and_then(|v| self.store.font(v, objects));
            }
            "Td" | "TD" => {
                let [x, y] = n else { return true };
                if word == "TD" {
                    text.lead = -y;
                }
                self.next_line(*x, *y);
            }
            "Tm" => {
                if let Ok(m) = <[f64; 6]>::try_from(n) {
                    self.text_place = TextPlace {
                        now: Transform(m),
                        line: Transform(m),
                    };
                }
            }
            "T*" => self.next_line(0.0, -self.state.text.lead),
            "Tj" | "'" | "\"" => {
                if let ("\"", [space, letter]) = (word, n) {
                    text.after_space = *space;
                    text.after = *letter;
                }
                if word != "Tj" {
                    self.next_line(0.0, -self.state.text.lead);
                }
                if let Some(Value::Text(t)) = args.last() {
                    self.show(t, objects, deep);
                }
            }
            "TJ" => {
                let Some(Value::Array(list)) = args.first() else {
                    return true;
                };
                for part in list {
                    match part {
                        Value::Text(t) => self.show(t, objects, deep),
                        Value::Number(n) => {
                            let text = &self.state.text;
                            self.go_on(-n / 1000.0 * text.size * text.wide);
                        }
                        _ => {}
                    }
                }
            }
            _ => return false,
        }
        true
    }

    fn next_line(&mut self, x: f64, y: f64) {
        let line = Transform::moved(x, y).then(&self.text_place.line);
        self.text_place = TextPlace { now: line, line };
    }

    fn go_on(&mut self, by: f64) {
        self.text_place.now = Transform::moved(by, 0.0).then(&self.text_place.now);
    }

    fn show(&mut self, bytes: &[u8], objects: &dyn Objects, deep: usize) {
        let text = self.state.text.clone();
        let Some(font) = text.font else {
            return;
        };
        let codes: Vec<u16> = if font.is_wide() {
            let pairs = bytes.as_chunks::<2>().0.iter();
            pairs.map(|b| u16::from_be_bytes(*b)).collect()
        } else {
            bytes.iter().map(|b| u16::from(*b)).collect()
        };
        for code in codes {
            if self.is_full() {
                return;
            }
            self.store.make_glyph(&font, code);
            let size = [text.size * text.wide, 0.0, 0.0, text.size, 0.0, text.rise];
            let at = Transform(size).then(&self.text_place.now);
            self.letter(font.face, code, &at);
            if let Some((matrix, Some(drawing), resources)) = font.drawing(code)
                && text.mode != 3
            {
                let place = self.text_place;
                self.save();
                let depth = self.depth();
                self.change(&matrix.then(&at));
                self.run_drawing(drawing, resources, objects, deep + 1);
                self.restore_to(depth);
                self.restore();
                self.text_place = place;
            }
            let is_space = code == 32 && !font.is_wide();
            let space = if is_space { text.after_space } else { 0.0 };
            self.go_on((font.width(code) * text.size + text.after + space) * text.wide);
        }
    }

    /// A letter whose outline has the size 1; `at` puts it into the current system.
    pub fn letter(&mut self, font: usize, code: u16, at: &Transform) {
        let at = at.then(&self.state.at);
        let mode = self.state.text.mode;
        let shape = Figure::Letter { font, code, at };
        let paint = self.state.fill.paint();
        if mode == 0 {
            self.push(shape, paint, self.state.fill_alpha);
            return;
        }
        let is_filled = matches!(mode, 2 | 4 | 6);
        // A letter that does not show still has its text.
        let alpha = if is_filled {
            self.state.fill_alpha
        } else {
            0.0
        };
        self.push(shape, paint, alpha);
        let glyph = self.store.fonts.get(font).and_then(|f| f.glyphs.get(&code));
        let Some(path) = glyph.map(|g| transformed(&g.outline, &at)) else {
            return;
        };
        if matches!(mode, 1 | 2 | 5 | 6) && !path.is_empty() {
            self.stroke(path.clone());
        }
        if mode >= 4 {
            self.text_cut.get_or_insert_with(Vec::new).extend(path);
        }
    }

    /// Letters that were set to cut do so once the text is over.
    pub(crate) fn cut_with_text(&mut self) {
        if let Some(path) = self.text_cut.take() {
            self.add_clip(path, false);
        }
    }

    /// A picture that lies in a PDF file, in the square from 0 to 1.
    pub(crate) fn file_picture(
        &mut self,
        number: i32,
        dict: &Dict,
        resources: &Dict,
        objects: &dyn Objects,
    ) {
        let fill = self.state.fill.color();
        let is_stencil = objects.entry(dict, "ImageMask") == Some(Value::Word("true".to_string()));
        let color = if is_stencil { fill } else { [0.0; 3] };
        let key = format!("{} {number} {color:?}", objects.id());
        let found = match self.store.known.get(&key) {
            Some(found) => found.clone(),
            None => {
                let data = objects.stream(number);
                let made = data.and_then(|d| raster(dict, d, color, resources, objects));
                let found = made.map(|made| self.keep_picture(made));
                self.store.known.insert(key, found.clone());
                found
            }
        };
        let Some((picture, mask)) = found else {
            return;
        };
        let before = self.state.mask;
        if let Some(Value::Ref(mask)) = mask
            && mask != number
            && let Some(Value::Dict(dict)) = objects.value(mask)
        {
            self.mask_with(true, |canvas| {
                canvas.file_picture(mask, &dict, resources, objects);
            });
        }
        self.picture(picture, &Transform::SAME);
        self.state.mask = before;
    }

    fn keep_picture(&mut self, made: Raster) -> (usize, Option<Value>) {
        let pictures = &mut self.store.pictures;
        pictures.push(Picture {
            name: format!("picture-{}.{}", pictures.len() + 1, made.ending),
            content: Arc::from(made.content),
        });
        (pictures.len() - 1, made.mask)
    }

    /// A picture whose data stands among the commands, after `BI`.
    pub(crate) fn inline_picture(
        &mut self,
        reader: &mut Reader,
        resources: &Dict,
        objects: &dyn Objects,
    ) {
        let mut dict = Dict::default();
        loop {
            match reader.next() {
                Some(Value::Name(name)) => {
                    let Some(value) = reader.next() else { return };
                    dict.0.push((name, value));
                }
                Some(Value::Word(w)) if w == "ID" => break,
                Some(_) => {}
                None => return,
            }
        }
        let of = |long, short| whole(&dict, long).or_else(|| whole(&dict, short));
        let is_packed = dict.get("F").or(dict.get("Filter")).is_some();
        // The data could hold `EI` itself; each row has at least one bit for each pixel.
        let least = if is_packed {
            0
        } else {
            let row = of("Width", "W").unwrap_or(0).div_ceil(8);
            row.saturating_mul(of("Height", "H").unwrap_or(0))
        };
        let data = reader.picture_data(least);
        let fill = self.state.fill.color();
        let data = crate::filter::unpack(data, &dict, &|v| Some(v.clone()));
        if let Some(made) = data.and_then(|d| raster(&dict, d, fill, resources, objects)) {
            let (picture, _) = self.keep_picture(made);
            self.picture(picture, &Transform::SAME);
        }
    }

    /// Lets what follows show only as far as what `draw` draws is there, or is bright.
    pub(crate) fn mask_with(&mut self, by_light: bool, draw: impl FnOnce(&mut Self)) {
        let items = std::mem::take(&mut self.page.items);
        let path = std::mem::take(&mut self.path);
        self.hidden += items.len();
        let (place, cut) = (self.text_place, self.text_cut.take());
        self.save();
        let depth = self.depth();
        self.state.begin_group();
        draw(self);
        self.restore_to(depth);
        self.restore();
        (self.text_place, self.text_cut) = (place, cut);
        self.path = path;
        let drawn = std::mem::replace(&mut self.page.items, items);
        self.hidden -= self.page.items.len();
        self.hidden += drawn.len();
        self.page.masks.push(Mask {
            items: drawn,
            by_light,
        });
        self.state.mask = Some(self.page.masks.len() - 1);
    }
}
