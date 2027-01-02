//! The commands for fonts.

use crate::arith::{UNITY, scaled_text, xn_over_d};
use crate::engine::Machine;
use crate::font::{Expansion, Font};
use crate::host::{Run, Stop};
use crate::meaning::Meaning;
use crate::node::FontId;
use crate::param::at;
use crate::prim::Prim;
use crate::token::Name;

/// The most fonts of a document.
pub(crate) const MOST_FONTS: usize = 9_000;
/// The most parameters of a font.
const MOST_PARAMS: usize = 1 << 20;

impl Machine<'_> {
    /// The place of the font of a family; the command was read.
    pub fn scan_family(&mut self, prim: Prim) -> Run<u32> {
        let first = match prim {
            Prim::TextFont => 0,
            Prim::ScriptFont => 16,
            _ => 32,
        };
        let n = self.scan_int()?;
        let family = u32::try_from(n).ok().filter(|n| *n < 16);
        if family.is_none() {
            self.error(&format!("Bad number ({n})"))?;
        }
        Ok(at::FAMILIES + first + family.unwrap_or(0))
    }

    pub fn scan_font(&mut self) -> Run<FontId> {
        self.next_not_space()?;
        match self.now {
            Meaning::Font(f) => Ok(f),
            Meaning::Prim(Prim::FontOf) => Ok(self.font_number()),
            Meaning::Prim(p @ (Prim::TextFont | Prim::ScriptFont | Prim::ScriptScriptFont)) => {
                let place = self.scan_family(p)?;
                Ok(u16::try_from(self.values.int(place)).unwrap_or(0))
            }
            _ => {
                self.error("Missing font identifier")?;
                self.back_input()?;
                Ok(0)
            }
        }
    }

    /// The font and the number of a parameter after `\fontdimen`; nothing if there is none.
    pub fn scan_font_dimen(&mut self) -> Run<Option<(FontId, usize)>> {
        let n = self.scan_int()?;
        let id = self.scan_font()?;
        let last = usize::from(id) + 1 == self.fonts.len();
        let font = &mut self.fonts[usize::from(id)];
        let has = font.params.len();
        if let Some(n) = usize::try_from(n).ok().filter(|n| *n > 0) {
            if n <= has {
                return Ok(Some((id, n)));
            }
            if last {
                if n > MOST_PARAMS {
                    return Err(Stop::Limit("parameters of a font"));
                }
                font.params.resize(n, 0);
                return Ok(Some((id, n)));
            }
        }
        let name = self.cs_text(self.font(id).cs);
        self.error(&format!("Font {name} has only {has} fontdimen parameters"))?;
        Ok(None)
    }

    /// `\font\name=file at 12pt`
    pub fn new_font(&mut self, global: bool) -> Run<()> {
        let cs = self.scan_definable()?;
        let word = match self.names.get(cs) {
            Some(Name::Active(c)) => format!("FONT{c}"),
            Some(Name::Word(w)) if w.is_empty() => "FONT".to_string(),
            Some(Name::Word(w)) => w.to_string(),
            _ => String::new(),
        };
        self.values.set_cs(cs, Meaning::Font(0), global);
        self.optional_equals()?;
        let name = self.scan_file_name()?;
        let size = self.scan_font_size()?;
        let id = self.load_font(cs, &name, size)?;
        self.values.set_cs(cs, Meaning::Font(id), global);
        let frozen = self.names.frozen(&word);
        self.values.set_cs(frozen, Meaning::Font(id), true);
        self.fonts[usize::from(id)].cs = frozen;
        Ok(())
    }

    /// The size in points, or the negative of the factor in thousandths.
    fn scan_font_size(&mut self) -> Run<i32> {
        if self.keyword("at")? {
            let size = self.scan_dimen()?;
            if size > 0 && size < 0o1_000_000_000 {
                return Ok(size);
            }
            let text = scaled_text(size);
            self.error(&format!("Improper `at' size ({text}pt), replaced by 10pt"))?;
            return Ok(10 * UNITY);
        }
        if self.keyword("scaled")? {
            let n = self.scan_int()?;
            if (1..=32_768).contains(&n) {
                return Ok(-n);
            }
            self.error(&format!(
                "Illegal magnification has been changed to 1000 ({n})"
            ))?;
        }
        Ok(-1000)
    }

    fn load_font(&mut self, cs: crate::token::Cs, name: &str, size: i32) -> Run<FontId> {
        for (id, font) in self.fonts.iter().enumerate().skip(1) {
            let wanted = if size > 0 {
                Some(size)
            } else {
                xn_over_d(font.design, -size, 1000).map(|s| s.0)
            };
            let changed = font.made || font.expansion.is_some();
            if !changed && font.name == name && wanted == Some(font.size) {
                return Ok(u16::try_from(id).unwrap_or(0));
            }
        }
        if self.fonts.len() >= MOST_FONTS {
            return Err(Stop::Limit("fonts"));
        }
        let content = self.read_file(&format!("{name}.tfm"));
        let found = content.is_some();
        let Some(mut font) = content.and_then(|c| Font::read(&c, cs, name, size)) else {
            let what = if found {
                "Bad metric (TFM) file"
            } else {
                "Metric (TFM) file not found"
            };
            let at = match size {
                -1000 => String::new(),
                n if n < 0 => format!(" scaled {}", -n),
                n => format!(" at {}pt", scaled_text(n)),
            };
            let cs = self.cs_text(cs);
            self.error(&format!("Font {cs}={name}{at} not loadable: {what}"))?;
            return Ok(0);
        };
        font.hyphen = self.values.int(at::DEFAULTHYPHENCHAR);
        font.skew = self.values.int(at::DEFAULTSKEWCHAR);
        self.fonts.push(font);
        Ok(u16::try_from(self.fonts.len() - 1).unwrap_or(0))
    }

    /// Sets a value of a font: `\fontdimen`, `\hyphenchar`, `\skewchar`, or the font of a family.
    pub fn assign_font(&mut self, prim: Prim, global: bool) -> Run<()> {
        match prim {
            Prim::FontOf => self.new_font(global),
            Prim::FontDimen => {
                let place = self.scan_font_dimen()?;
                self.optional_equals()?;
                let size = self.scan_dimen()?;
                if let Some((id, n)) = place {
                    self.fonts[usize::from(id)].params[n - 1] = size;
                }
                Ok(())
            }
            Prim::HyphenChar | Prim::SkewChar => {
                let id = self.scan_font()?;
                self.optional_equals()?;
                let n = self.scan_int()?;
                let font = &mut self.fonts[usize::from(id)];
                if prim == Prim::HyphenChar {
                    font.hyphen = n;
                } else {
                    font.skew = n;
                }
                Ok(())
            }
            _ => {
                let place = self.scan_family(prim)?;
                self.optional_equals()?;
                let id = self.scan_font()?;
                self.values.set_int(place, i32::from(id), global);
                Ok(())
            }
        }
    }

    /// The commands of pdfTeX that change a font or make one from another.
    pub fn assign_pdf_font(&mut self, prim: Prim, global: bool) -> Run<()> {
        if let Some(kind) = prim.font_code() {
            let id = self.scan_font()?;
            let sign = self.scan_letter()?;
            self.optional_equals()?;
            let value = self.scan_int()?;
            self.fonts[usize::from(id)].set_code(kind, sign, value);
            return Ok(());
        }
        match prim {
            Prim::PdfNoLigatures => {
                let id = self.scan_font()?;
                self.fonts[usize::from(id)].drop_ligatures();
                Ok(())
            }
            Prim::PdfFontExpand => {
                let id = self.scan_font()?;
                self.optional_equals()?;
                let stretch = self.scan_int()?;
                let shrink = self.scan_int()?;
                let step = self.scan_int()?;
                let auto = self.keyword("autoexpand")?;
                self.fonts[usize::from(id)].expansion = Some(Expansion {
                    stretch,
                    shrink,
                    step,
                    auto,
                });
                self.bounds_of_font(id);
                self.optional_space()
            }
            _ => self.copy_font(prim, global),
        }
    }

    /// `\pdfcopyfont` and `\letterspacefont`
    fn copy_font(&mut self, prim: Prim, global: bool) -> Run<()> {
        let cs = self.scan_definable()?;
        let word = match self.names.get(cs) {
            Some(Name::Word(w)) => w.to_string(),
            _ => String::new(),
        };
        self.values.set_cs(cs, Meaning::Font(0), global);
        self.optional_equals()?;
        let from = self.scan_font()?;
        let mut font = self.font(from).clone();
        font.made = true;
        if prim == Prim::LetterSpaceFont {
            let amount = self.scan_int()?;
            font.letter_space(amount);
            if self.keyword("nolig")? {
                font.drop_ligatures();
            }
        }
        if self.fonts.len() >= MOST_FONTS {
            return Err(Stop::Limit("fonts"));
        }
        let id = u16::try_from(self.fonts.len()).unwrap_or(0);
        font.cs = self.names.frozen(&word);
        self.values.set_cs(font.cs, Meaning::Font(id), true);
        self.fonts.push(font);
        self.values.set_cs(cs, Meaning::Font(id), global);
        Ok(())
    }

    /// Whether a token can name a font, as after `\the`.
    pub fn is_font(&self) -> bool {
        matches!(
            self.now,
            Meaning::Font(_)
                | Meaning::Prim(
                    Prim::FontOf | Prim::TextFont | Prim::ScriptFont | Prim::ScriptScriptFont
                )
        )
    }
}
