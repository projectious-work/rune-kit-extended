//! Sets letters: ligatures, kerns and the spaces between words.

use crate::arith::{Scaled, xn_over_d};
use crate::engine::{Code, Machine, Mode, number};
use crate::font::{AFTER, BEFORE, Font, Join, SPACE};
use crate::host::Run;
use crate::meaning::{Kind, Meaning};
use crate::node::{Discretionary, FontId, GlueKind, KernKind, Ligature, Node, Whatsit};
use crate::param::at;
use crate::prim::Prim;
use crate::token::cat;

/// A sign to the right of the place where ligatures are looked for.
#[derive(Clone, Copy, Debug)]
struct Ahead {
    sign: char,
    /// Whether it is a letter of the text and not one that a ligature put in.
    real: bool,
    /// The letter of the text that the sign took the place of.
    from: Option<char>,
}

/// A word while it is set. The place where ligatures are looked for is between `left` and `right`.
struct Word {
    font: FontId,
    left: Option<char>,
    right: Option<char>,
    /// Where the letters begin in the list that belong to `left`.
    start: usize,
    ahead: Vec<Ahead>,
    /// The sign that stands for the end of the word.
    edge: Option<char>,
    /// Whether `left` is a ligature.
    ligature: bool,
    left_hit: bool,
    right_hit: bool,
    /// Whether a break is allowed after `left`, because it is a hyphen.
    hyphen: bool,
    /// The kern that comes after `left` from the codes of the letters.
    kern: Scaled,
}

/// What comes next with a word.
enum Step {
    WrapUp,
    Move,
    Take,
    LookAhead,
    Join,
    Done,
}

impl Machine<'_> {
    pub fn font_number(&self) -> FontId {
        u16::try_from(self.values.int(at::FONT)).unwrap_or(0)
    }

    pub fn font(&self, id: FontId) -> &Font {
        &self.fonts[usize::from(id)]
    }

    fn adjust_space_factor(&mut self, sign: char) {
        let code = self.values.code(Code::Space, u32::from(sign));
        self.cur.factor = match code {
            0 => return,
            n if n > 1000 && self.cur.factor < 1000 => 1000,
            n => n,
        };
    }

    /// Says in the log that a font lacks a sign.
    pub fn lost_sign(&mut self, font: FontId, sign: char) -> Run<()> {
        if self.values.int(at::TRACINGLOSTCHARS) <= 0 {
            return Ok(());
        }
        let mut text = String::from("Missing character: There is no ");
        self.push_sign(sign, &mut text);
        text.push_str(&format!(" in font {}!\n", self.font(font).full_name()));
        self.log_line(&text)
    }

    /// A letter as a node, if the font has it.
    pub fn letter(&mut self, font: FontId, sign: char) -> Run<Option<Node>> {
        if self.font(font).extent(sign).is_some() {
            return Ok(Some(Node::Char(font, sign)));
        }
        self.lost_sign(font, sign)?;
        Ok(None)
    }

    /// Puts a change of `\language` into the paragraph.
    fn fix_language(&mut self) -> Run<()> {
        let now = self.language();
        if self.cur.inner || now.number == self.cur.language {
            return Ok(());
        }
        self.cur.language = now.number;
        self.append(Node::Whatsit(Box::new(Whatsit::Language(now))))
    }

    /// Sets a letter and all that follow it without a break.
    pub fn set_letters(&mut self, first: char) -> Run<()> {
        self.adjust_space_factor(first);
        self.fix_language()?;
        let id = self.font_number();
        let font = self.font(id);
        let starts = font.has_edge_program() && !self.no_boundary;
        let edge = font.edge.map(char::from);
        self.no_boundary = false;
        let before = self.letter_kern(id, None, Some(first));
        if before != 0 {
            self.append(Node::Kern(before, KernKind::Letter))?;
        }
        let mut w = Word {
            font: id,
            left: Some(first),
            right: None,
            start: self.cur.nodes.len(),
            ahead: vec![Ahead {
                sign: first,
                real: true,
                from: None,
            }],
            edge,
            ligature: false,
            left_hit: false,
            right_hit: false,
            hyphen: false,
            kern: 0,
        };
        let mut step = Step::Take;
        if starts {
            w.right = w.left.take();
            step = Step::Join;
        }
        loop {
            step = match step {
                Step::WrapUp => {
                    self.wrap_up(&mut w, true)?;
                    Step::Move
                }
                Step::Move => {
                    let Some(next) = w.ahead.last() else {
                        self.again = true;
                        return Ok(());
                    };
                    w.start = self.cur.nodes.len();
                    w.left = Some(next.sign);
                    Step::Take
                }
                Step::Take => self.take_ahead(&mut w)?,
                Step::LookAhead => self.look_ahead(&mut w)?,
                Step::Join => self.join(&mut w)?,
                Step::Done => return Ok(()),
            };
        }
    }

    /// Finishes `left`: makes its ligature and allows a break after a hyphen.
    fn wrap_up(&mut self, w: &mut Word, right: bool) -> Run<()> {
        let Some(left) = w.left else {
            return Ok(());
        };
        let hyphen = self.font(w.font).hyphen;
        if self.cur.nodes.len() > w.start
            && let Some(Node::Char(_, c)) = self.cur.nodes.last()
            && number(u32::from(*c)) == hyphen
        {
            w.hyphen = true;
        }
        if w.ligature {
            let from = self.cur.nodes.drain(w.start..);
            let from = from.filter_map(|n| match n {
                Node::Char(_, c) => Some(c),
                _ => None,
            });
            let mut ligature = Ligature {
                font: w.font,
                sign: left,
                from: from.collect(),
                left: std::mem::take(&mut w.left_hit),
                right: false,
            };
            if right && w.ahead.is_empty() {
                ligature.right = std::mem::take(&mut w.right_hit);
            }
            self.append(Node::Ligature(Box::new(ligature)))?;
            w.ligature = false;
        }
        let kern = std::mem::take(&mut w.kern);
        if kern != 0 {
            self.append(Node::Kern(kern, KernKind::Letter))?;
        }
        if std::mem::take(&mut w.hyphen) && !self.cur.inner {
            self.append(Node::Discretionary(Box::<Discretionary>::default()))?;
        }
        Ok(())
    }

    /// The kern between two letters that `\knaccode` and `\knbccode` ask for.
    fn letter_kern(&self, font: FontId, left: Option<char>, right: Option<char>) -> Scaled {
        let side = |on: u32, kind, sign: Option<char>| match sign {
            Some(c) if self.values.int(on) > 0 => self.font(font).code_size(kind, c),
            _ => 0,
        };
        side(at::PDFAPPENDKERN, AFTER, left) + side(at::PDFPREPENDKERN, BEFORE, right)
    }

    /// Goes past the next sign.
    fn take_ahead(&mut self, w: &mut Word) -> Run<Step> {
        let Some(next) = w.ahead.pop() else {
            return Ok(Step::WrapUp);
        };
        if next.real {
            return Ok(match self.letter(w.font, next.sign)? {
                Some(node) => {
                    self.append(node)?;
                    Step::LookAhead
                }
                None => Step::Done,
            });
        }
        if let Some(c) = next.from {
            self.append(Node::Char(w.font, c))?;
        }
        w.ligature = true;
        w.right = match w.ahead.last() {
            Some(a) => Some(a.sign),
            None if next.from.is_some() => return Ok(Step::LookAhead),
            None => w.edge,
        };
        Ok(Step::Join)
    }

    /// The letter that the token that was read stands for.
    fn letter_read(&mut self) -> Option<char> {
        match self.now {
            Meaning::Sign(cat::LETTER | cat::OTHER, c) => Some(c),
            Meaning::Char(c) => char::from_u32(c),
            _ => None,
        }
    }

    fn look_ahead(&mut self, w: &mut Word) -> Run<Step> {
        self.next()?;
        if self.now.is_expandable() {
            self.expand()?;
            self.next_expanded()?;
        }
        let sign = if self.now.is(Prim::Char) {
            char::from_u32(self.scan_sign_number()?)
        } else {
            self.letter_read()
        };
        let Some(sign) = sign else {
            if self.now.is(Prim::NoBoundary) {
                w.edge = None;
            }
            w.right = w.edge;
            return Ok(Step::Join);
        };
        self.adjust_space_factor(sign);
        w.ahead.push(Ahead {
            sign,
            real: true,
            from: None,
        });
        // A sign that stands for the edge but is none in the font joins nothing.
        let font = self.font(w.font);
        let false_edge = font.edge.map(char::from) == Some(sign) && font.extent(sign).is_none();
        w.right = (!false_edge).then_some(sign);
        Ok(Step::Join)
    }

    /// Looks whether the two signs join, and carries it out.
    fn join(&mut self, w: &mut Word) -> Run<Step> {
        self.step()?;
        // A kern of this kind takes the place of ligatures and kerns of the font.
        if w.left.is_some() {
            let next = w.ahead.last().filter(|a| a.real).map(|a| a.sign);
            w.kern = self.letter_kern(w.font, w.left, next);
            if w.kern != 0 {
                return Ok(Step::WrapUp);
            }
        }
        let found = w.right.and_then(|r| self.font(w.font).join(w.left, r));
        let (kind, sign) = match found {
            None => return Ok(Step::WrapUp),
            Some(Join::Kern(size)) => {
                self.wrap_up(w, true)?;
                self.append(Node::Kern(size, KernKind::Font))?;
                return Ok(Step::Move);
            }
            Some(Join::Ligature(kind, sign)) => (kind, char::from(sign)),
        };
        if w.left.is_none() {
            w.left_hit = true;
        } else if w.ahead.is_empty() {
            w.right_hit = true;
        }
        let put = Ahead {
            sign,
            real: false,
            from: None,
        };
        match kind {
            1 | 5 => {
                w.left = Some(sign);
                w.ligature = true;
            }
            2 | 6 => {
                w.right = Some(sign);
                match w.ahead.last_mut() {
                    None => {
                        w.ahead.push(put);
                        w.edge = None;
                    }
                    Some(next) if next.real => {
                        let from = Some(next.sign);
                        *next = Ahead { from, ..put };
                    }
                    Some(next) => next.sign = sign,
                }
            }
            3 => {
                w.right = Some(sign);
                w.ahead.push(put);
            }
            7 | 11 => {
                self.wrap_up(w, false)?;
                w.start = self.cur.nodes.len();
                w.left = Some(sign);
                w.ligature = true;
            }
            _ => {
                w.left = Some(sign);
                w.ligature = true;
                return Ok(if w.ahead.is_empty() {
                    Step::WrapUp
                } else {
                    Step::Take
                });
            }
        }
        Ok(if kind > 4 && kind != 7 {
            Step::WrapUp
        } else {
            Step::Join
        })
    }

    /// The space between words, as the last sign of the word wants it.
    pub fn append_space(&mut self, plain: bool) -> Run<()> {
        if self.values.int(at::PDFADJUSTINTERWORDGLUE) > 0 {
            let mut before = self.cur.nodes.iter().rev();
            let last = before.find(|n| !matches!(n, Node::Kern(_, KernKind::Letter)));
            let letter = match last {
                Some(Node::Char(font, sign)) => Some((*font, *sign)),
                Some(Node::Ligature(l)) => Some((l.font, l.sign)),
                _ => None,
            };
            return self.adjusted_space(letter);
        }
        let factor = if plain { 1000 } else { self.cur.factor };
        let given = self.values.glue(Kind::Glue, at::SPACESKIP);
        let extra = self.values.glue(Kind::Glue, at::XSPACESKIP);
        if factor >= 2000 && !extra.is_zero() {
            return self.append(self.param_glue(at::XSPACESKIP));
        }
        if factor == 1000 && !given.is_zero() {
            return self.append(self.param_glue(at::SPACESKIP));
        }
        let font = self.font(self.font_number());
        let mut glue = if given.is_zero() { font.space() } else { given };
        if factor != 1000 {
            if factor >= 2000 {
                glue.width = glue.width.wrapping_add(font.param(7));
            }
            glue.stretch = xn_over_d(glue.stretch, factor, 1000).map_or(glue.stretch, |s| s.0);
            glue.shrink = xn_over_d(glue.shrink, 1000, factor).map_or(glue.shrink, |s| s.0);
        }
        self.append(Node::Glue(glue, GlueKind::Plain))
    }

    /// The space with `\pdfadjustinterwordglue`, which leaves out the space factor.
    fn adjusted_space(&mut self, letter: Option<(FontId, char)>) -> Run<()> {
        let given = self.values.glue(Kind::Glue, at::SPACESKIP);
        let (mut glue, kind) = if given.is_zero() {
            (self.font(self.font_number()).space(), GlueKind::Plain)
        } else {
            (given, GlueKind::Param(at::SPACESKIP))
        };
        if let Some((font, sign)) = letter {
            let [width, stretch, shrink] = SPACE.map(|k| self.font(font).code_size(k, sign));
            glue.width = glue.width.wrapping_add(width);
            glue.stretch = glue.stretch.wrapping_add(stretch);
            glue.shrink = glue.shrink.wrapping_add(shrink);
        }
        self.append(Node::Glue(glue, kind))
    }

    /// `\noboundary`: the next word has no left edge.
    pub fn no_boundary(&mut self) -> Run<()> {
        self.next_expanded()?;
        self.no_boundary = self.letter_read().is_some() || self.now.is(Prim::Char);
        self.again = true;
        Ok(())
    }

    /// `\/`
    pub fn italic_correction(&mut self) -> Run<()> {
        let (font, sign) = match self.cur.nodes.last() {
            Some(Node::Char(f, c)) => (*f, *c),
            Some(Node::Ligature(l)) => (l.font, l.sign),
            _ => return Ok(()),
        };
        let size = self.extent(font, sign).italic;
        self.append(Node::Kern(size, KernKind::Explicit))
    }

    /// `\accent`
    pub fn make_accent(&mut self) -> Run<()> {
        let font = self.font_number();
        let sign = self.scan_letter()?;
        let Some(accent) = self.letter(font, sign)? else {
            return Ok(());
        };
        let (height, slant) = (self.font(font).param(5), self.font(font).param(1));
        let width = self.extent(font, sign).width;
        self.do_assignments()?;
        let font = self.font_number();
        let base = if self.now.is(Prim::Char) {
            let sign = self.scan_letter()?;
            self.letter(font, sign)?.map(|n| (n, sign))
        } else if let Some(sign) = self.letter_read() {
            self.letter(font, sign)?.map(|n| (n, sign))
        } else {
            self.back_input()?;
            None
        };
        if let Some((node, sign)) = base {
            let slope = f64::from(self.font(font).param(1)) / 65_536.0;
            let size = self.extent(font, sign);
            let mut accent = accent;
            if size.height != height {
                let mut b = self.hpack(vec![accent], crate::pack::Spec::NATURAL, None)?;
                b.shift = height - size.height;
                accent = Node::Box(std::rc::Rc::new(b));
            }
            let middle = f64::from(size.width - width) / 2.0 + f64::from(size.height) * slope
                - f64::from(height) * (f64::from(slant) / 65_536.0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a float cast stays in range"
            )]
            let delta = middle.round() as i32;
            self.append(Node::Kern(delta, KernKind::Accent))?;
            self.append(accent)?;
            let back = (-width).wrapping_sub(delta);
            self.append(Node::Kern(back, KernKind::Accent))?;
            self.append(node)?;
        } else {
            self.append(accent)?;
        }
        self.cur.factor = 1000;
        Ok(())
    }

    pub fn scan_letter(&mut self) -> Run<char> {
        Ok(char::from_u32(self.scan_sign_number()?).unwrap_or('\0'))
    }

    /// Carries out the assignments that follow; ends with the first other token read.
    pub fn do_assignments(&mut self) -> Run<()> {
        loop {
            self.next_not_space_or_relax()?;
            if !self.is_assignment() {
                return Ok(());
            }
            let may = std::mem::replace(&mut self.may_set_box, false);
            let done = self.assign(crate::define::Prefix::default());
            self.may_set_box = may;
            done?;
        }
    }

    /// Whether the mode is that of a paragraph or of a horizontal box.
    pub fn is_horizontal(&self) -> bool {
        self.cur.mode == Mode::Horizontal
    }
}
