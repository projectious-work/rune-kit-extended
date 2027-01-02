//! Carries out the commands that are not expanded.

use crate::arith::{Glue, INFINITY, MAX_DIMEN, mult_and_add, x_over_n};
use crate::define::Prefix;
use crate::engine::{Code, Group, Machine, Mode, number};
use crate::expression::add;
use crate::host::{Run, Stop};
use crate::input::Status;
use crate::list::Purpose;
use crate::meaning::{Kind, Meaning};
use crate::node::{Node, Whatsit};
use crate::param::at;
use crate::prim::Prim;
use crate::scan::Value;
use crate::token::{Cs, Token, Tokens, cat, frozen};
use crate::write::{InFile, Target};
use std::rc::Rc;

impl Machine<'_> {
    /// Runs the document to its end.
    pub fn run(&mut self) -> Run<()> {
        loop {
            if !std::mem::take(&mut self.again) {
                self.next_expanded()?;
            }
            self.execute()?;
        }
    }

    /// Notes a command in the log, as `\tracingcommands` asks for it.
    pub fn trace_command(&mut self) -> Run<()> {
        let mode = self.mode_text();
        let what = self.meaning_text(&self.now, false);
        let text = if self.traced == mode {
            format!("{{{what}}}")
        } else {
            self.traced = mode;
            format!("{{{mode}: {what}}}")
        };
        let text = self.printed(&text);
        self.log_line(&text)?;
        self.log("\n")
    }

    fn execute(&mut self) -> Run<()> {
        if let Some(cs) = self.tok.as_control() {
            self.about = cs;
        }
        if self.values.int(at::TRACINGCOMMANDS) > 0 {
            self.trace_command()?;
        }
        if self.is_math() {
            match self.now {
                Meaning::Sign(
                    k @ (cat::BEGIN | cat::MATH | cat::SUP | cat::SUB | cat::LETTER | cat::OTHER),
                    c,
                ) => return self.math_token(k, c),
                Meaning::Char(c) => {
                    let c = char::from_u32(c).unwrap_or('\0');
                    return self.math_token(cat::OTHER, c);
                }
                Meaning::MathChar(c) => return self.math_given(c),
                Meaning::EndCell => return self.missing_dollar(),
                _ => {}
            }
        }
        let letter = match self.now.clone() {
            Meaning::Sign(cat::SUP | cat::SUB, _) | Meaning::MathChar(_) => {
                return self.missing_dollar();
            }
            Meaning::Sign(cat::MATH, _) if self.is_horizontal() => return self.begin_math(),
            Meaning::Sign(cat::MATH, _) => {
                self.back_input()?;
                return self.begin_paragraph(true);
            }
            Meaning::Sign(cat::BEGIN, _) => return self.values.open(Group::Simple),
            Meaning::Sign(cat::END, _) => return self.right_brace(),
            Meaning::Sign(cat::SPACE, _) => {
                if self.is_horizontal() {
                    self.append_space(false)?;
                }
                return Ok(());
            }
            Meaning::Sign(cat::LETTER | cat::OTHER, c) => c,
            Meaning::Sign(cat::TAB, _) => return self.misplaced_cell_end(),
            Meaning::EndCell => return self.end_cell(),
            Meaning::Sign(cat::PARAM, _) => return self.illegal_case(),
            Meaning::Char(c) => char::from_u32(c).unwrap_or('\0'),
            Meaning::Prim(p) => {
                if self.build(p)? {
                    return Ok(());
                }
                return self.execute_prim(p);
            }
            Meaning::Register(..) | Meaning::Font(_) => return self.assign(Prefix::default()),
            // Formulas and tables come with the next part of the engine.
            _ => return Ok(()),
        };
        if self.cur.mode == Mode::Vertical {
            self.back_input()?;
            return self.begin_paragraph(true);
        }
        self.set_letters(letter)
    }

    fn execute_prim(&mut self, prim: Prim) -> Run<()> {
        match prim {
            Prim::BeginGroup => self.values.open(Group::SemiSimple),
            Prim::EndGroup if self.values.group() == Some(Group::SemiSimple) => self.end_level(),
            Prim::EndGroup => self.off_save(),
            Prim::AfterGroup => {
                self.next()?;
                if self.values.level > 1 {
                    self.values.save_after(self.tok);
                }
                Ok(())
            }
            Prim::AfterAssignment => {
                self.next()?;
                self.after_assignment = Some(self.tok);
                Ok(())
            }
            Prim::IgnoreSpaces => {
                self.next_not_space()?;
                self.again = true;
                Ok(())
            }
            Prim::Message | Prim::ErrMessage => {
                let tokens = self.scan_text(true)?;
                if prim == Prim::Message {
                    return self.message(&tokens);
                }
                let text = self.printed(&self.list_text(&tokens));
                self.error(&text)
            }
            Prim::Immediate => {
                self.next_expanded()?;
                match self.now {
                    Meaning::Prim(p @ (Prim::Write | Prim::OpenOut | Prim::CloseOut)) => {
                        self.output(p, true)
                    }
                    Meaning::Prim(p @ (Prim::PdfObj | Prim::PdfXForm | Prim::PdfXImage)) => {
                        self.execute_pdf(p)?;
                        Ok(())
                    }
                    _ => self.back_input(),
                }
            }
            Prim::Write | Prim::OpenOut | Prim::CloseOut => self.output(prim, false),
            Prim::OpenIn | Prim::CloseIn => self.open_input(prim == Prim::OpenIn),
            Prim::Uppercase => self.change_case(Code::Upper),
            Prim::Lowercase => self.change_case(Code::Lower),
            Prim::Show | Prim::ShowThe | Prim::ShowTokens => self.show(prim),
            Prim::End | Prim::Dump if self.cur.inner => self.illegal_case(),
            Prim::End | Prim::Dump => {
                if self.end_document()? {
                    if prim == Prim::Dump {
                        self.dump()?;
                    }
                    return Err(Stop::End);
                }
                Ok(())
            }
            Prim::EndCsName => {
                let escape = self.escape();
                self.error(&format!("Extra {escape}endcsname"))
            }
            Prim::Relax => Ok(()),
            p if self.execute_pdf(p)? => Ok(()),
            _ => self.assign(Prefix::default()),
        }
    }

    /// An assignment with what may stand before it.
    pub fn assign(&mut self, mut prefix: Prefix) -> Run<()> {
        while let Meaning::Prim(p) = self.now {
            match p {
                Prim::Long => prefix.long = true,
                Prim::Outer => prefix.outer = true,
                Prim::Protected => prefix.protected = true,
                Prim::Global => prefix.global = true,
                _ => break,
            }
            self.next_not_space_or_relax()?;
            if !self.is_assignment() {
                let what = self.meaning_text(&self.now, false);
                self.error(&format!("You can't use a prefix with `{what}'"))?;
                return self.back_input();
            }
        }
        let defines = matches!(
            self.now,
            Meaning::Prim(Prim::Def | Prim::GDef | Prim::EDef | Prim::XDef)
        );
        if (prefix.long || prefix.outer || prefix.protected) && !defines {
            let what = self.meaning_text(&self.now, false);
            let e = self.escape();
            self.error(&format!(
                "You can't use `{e}long' or `{e}outer' or `{e}protected' with `{what}'"
            ))?;
        }
        match self.values.int(at::GLOBALDEFS) {
            0 => {}
            n => prefix.global = n > 0,
        }
        match self.now.clone() {
            Meaning::Register(kind, index) => self.set_register(kind, index, prefix.global)?,
            Meaning::Font(f) => self.values.set_int(at::FONT, i32::from(f), prefix.global),
            Meaning::Prim(p) => self.assign_prim(p, prefix)?,
            _ => {}
        }
        if let Some(token) = self.after_assignment.take() {
            self.unread(token)?;
        }
        Ok(())
    }

    pub fn is_assignment(&self) -> bool {
        use Prim as P;
        match self.now {
            Meaning::Register(..) | Meaning::Font(_) => true,
            Meaning::Prim(p) => {
                Self::code_table(p).is_some()
                    || p.font_code().is_some()
                    || p.sets_font()
                    || matches!(
                        p,
                        P::Def
                            | P::GDef
                            | P::EDef
                            | P::XDef
                            | P::Let
                            | P::FutureLet
                            | P::Long
                            | P::Outer
                            | P::Global
                            | P::Protected
                            | P::CharDef
                            | P::MathCharDef
                            | P::CountDef
                            | P::DimenDef
                            | P::SkipDef
                            | P::MuSkipDef
                            | P::ToksDef
                            | P::Count
                            | P::Dimen
                            | P::Skip
                            | P::MuSkip
                            | P::Toks
                            | P::Advance
                            | P::Multiply
                            | P::Divide
                            | P::Read
                            | P::ReadLine
                            | P::BatchMode
                            | P::NonstopMode
                            | P::ScrollMode
                            | P::ErrorStopMode
                            | P::FontOf
                            | P::TextFont
                            | P::ScriptFont
                            | P::ScriptScriptFont
                            | P::FontDimen
                            | P::HyphenChar
                            | P::SkewChar
                            | P::Wd
                            | P::Ht
                            | P::Dp
                            | P::SetBox
                            | P::PrevDepth
                            | P::SpaceFactor
                            | P::PrevGraf
                            | P::Patterns
                            | P::PageGoal
                            | P::PageTotal
                            | P::PageStretch
                            | P::PageFilStretch
                            | P::PageFillStretch
                            | P::PageFilllStretch
                            | P::PageShrink
                            | P::PageDepth
                            | P::DeadCycles
                            | P::InsertPenalties
                            | P::Hyphenation
                            | P::ParShape
                            | P::InterLinePenalties
                            | P::ClubPenalties
                            | P::WidowPenalties
                            | P::DisplayWidowPenalties
                    )
            }
            _ => false,
        }
    }

    fn assign_prim(&mut self, prim: Prim, prefix: Prefix) -> Run<()> {
        let global = prefix.global;
        if let Some(code) = Self::code_table(prim) {
            return self.set_code(code, global);
        }
        match prim {
            Prim::Def | Prim::EDef => self.define(prefix, prim == Prim::EDef),
            Prim::GDef | Prim::XDef => {
                let global = self.values.int(at::GLOBALDEFS) >= 0;
                self.define(Prefix { global, ..prefix }, prim == Prim::XDef)
            }
            Prim::Let | Prim::FutureLet => self.assign_let(prim, global),
            Prim::CharDef
            | Prim::MathCharDef
            | Prim::CountDef
            | Prim::DimenDef
            | Prim::SkipDef
            | Prim::MuSkipDef
            | Prim::ToksDef => self.short_define(prim, global),
            Prim::Count | Prim::Dimen | Prim::Skip | Prim::MuSkip | Prim::Toks => {
                let (kind, index) = self.register_place(prim)?;
                self.set_register(kind, index, global)
            }
            Prim::Advance | Prim::Multiply | Prim::Divide => self.calculate(prim, global),
            Prim::Read | Prim::ReadLine => self.read_to(prim, global),
            Prim::BatchMode | Prim::NonstopMode | Prim::ScrollMode | Prim::ErrorStopMode => Ok(()),
            Prim::FontOf
            | Prim::TextFont
            | Prim::ScriptFont
            | Prim::ScriptScriptFont
            | Prim::FontDimen
            | Prim::HyphenChar
            | Prim::SkewChar => self.assign_font(prim, global),
            Prim::Wd | Prim::Ht | Prim::Dp => self.assign_box_size(prim),
            Prim::PrevDepth | Prim::SpaceFactor | Prim::PrevGraf => self.assign_state(prim),
            Prim::PageGoal
            | Prim::PageTotal
            | Prim::PageStretch
            | Prim::PageFilStretch
            | Prim::PageFillStretch
            | Prim::PageFilllStretch
            | Prim::PageShrink
            | Prim::PageDepth
            | Prim::DeadCycles
            | Prim::InsertPenalties => self.assign_page(prim),
            Prim::Patterns => self.new_patterns(),
            Prim::Hyphenation => self.new_exceptions(),
            Prim::SetBox => {
                let n = self.scan_register()?;
                self.optional_equals()?;
                if self.may_set_box {
                    return self.scan_box(Purpose::Register(n, global));
                }
                let escape = self.escape();
                self.error(&format!("Improper {escape}setbox"))
            }
            p if p.font_code().is_some() || p.sets_font() => self.assign_pdf_font(p, global),
            p if p.shape().is_some() => self.assign_shape(p, global),
            _ => self.illegal_case(),
        }
    }

    fn assign_let(&mut self, prim: Prim, global: bool) -> Run<()> {
        let cs = self.scan_definable()?;
        if prim == Prim::Let {
            self.next_raw_not_space()?;
            if self.tok.is_other('=') {
                self.next()?;
                if self.now.is_sign(cat::SPACE) {
                    self.next()?;
                }
            }
        } else {
            self.next()?;
            let first = self.tok;
            self.next()?;
            self.back_input()?;
            self.unread(first)?;
        }
        let meaning = self.now.clone();
        self.values.set_cs(cs, meaning, global);
        Ok(())
    }

    fn next_raw_not_space(&mut self) -> Run<()> {
        loop {
            self.next()?;
            if !self.now.is_sign(cat::SPACE) {
                return Ok(());
            }
        }
    }

    fn short_define(&mut self, prim: Prim, global: bool) -> Run<()> {
        let cs = self.scan_definable()?;
        self.values.set_cs(cs, Meaning::Prim(Prim::Relax), global);
        self.optional_equals()?;
        let kind = match prim {
            Prim::CharDef => {
                let sign = self.scan_sign_number()?;
                self.values.set_cs(cs, Meaning::Char(sign), global);
                return Ok(());
            }
            Prim::MathCharDef => {
                let n = self.scan_int()?;
                let given = n;
                let n = u32::try_from(n).ok().filter(|n| *n <= 0x7FFF);
                if n.is_none() {
                    self.error(&format!("Bad mathchar ({given})"))?;
                }
                let meaning = Meaning::MathChar(n.unwrap_or(0));
                self.values.set_cs(cs, meaning, global);
                return Ok(());
            }
            Prim::CountDef => Kind::Int,
            Prim::DimenDef => Kind::Dimen,
            Prim::SkipDef => Kind::Glue,
            Prim::MuSkipDef => Kind::Mu,
            _ => Kind::Toks,
        };
        let index = self.scan_register()?;
        self.values
            .set_cs(cs, Meaning::Register(kind, index), global);
        Ok(())
    }

    fn set_value(&mut self, index: u32, value: Value, global: bool) {
        match value {
            Value::Int(n) => self.values.set_int(index, n, global),
            Value::Dimen(d) => self.values.set_dimen(index, d, global),
            Value::Glue(g) => self.values.set_glue(Kind::Glue, index, g, global),
            Value::Mu(g) => self.values.set_glue(Kind::Mu, index, g, global),
            Value::Toks(t) => self.values.set_toks(index, t, global),
        }
    }

    fn scan_value(&mut self, kind: Kind) -> Run<Value> {
        Ok(match kind {
            Kind::Int => Value::Int(self.scan_int()?),
            Kind::Dimen => Value::Dimen(self.scan_dimen()?),
            Kind::Glue => Value::Glue(self.scan_glue(false)?),
            Kind::Mu => Value::Mu(self.scan_glue(true)?),
            Kind::Toks => Value::Toks(self.scan_toks_value(false)?),
        })
    }

    fn set_register(&mut self, kind: Kind, index: u32, global: bool) -> Run<()> {
        self.optional_equals()?;
        let value = if kind == Kind::Toks && index == at::OUTPUT {
            Value::Toks(self.scan_toks_value(true)?)
        } else {
            self.scan_value(kind)?
        };
        self.set_value(index, value, global);
        Ok(())
    }

    /// The right side of `\toks0=`: another register, or a text in braces.
    fn scan_toks_value(&mut self, braces: bool) -> Run<Tokens> {
        self.next_not_space_or_relax()?;
        match self.now.clone() {
            Meaning::Register(Kind::Toks, index) => {
                return Ok(self.values.toks(index).unwrap_or_else(|| Tokens::from([])));
            }
            Meaning::Prim(Prim::Toks) => {
                let index = self.scan_register()?;
                return Ok(self.values.toks(index).unwrap_or_else(|| Tokens::from([])));
            }
            _ => self.back_input()?,
        }
        let tokens = self.scan_text(false)?;
        if !braces || tokens.is_empty() {
            return Ok(tokens);
        }
        // The text of `\output` is a group.
        let begin = [Token::sign(cat::BEGIN, '{')];
        let end = [Token::sign(cat::END, '}')];
        let all = begin.iter().chain(tokens.iter()).chain(&end);
        Ok(all.copied().collect::<Vec<_>>().into())
    }

    fn set_code(&mut self, code: Code, global: bool) -> Run<()> {
        let most = match code {
            Code::Cat => 15,
            Code::Space => 0x7FFF,
            Code::Math => 0x8000,
            Code::Delimiter => 0x00FF_FFFF,
            Code::Lower | Code::Upper => number(self.last_sign()),
        };
        let sign = self.scan_sign_number()?;
        self.optional_equals()?;
        let mut value = self.scan_int()?;
        if value > most || (value < 0 && code != Code::Delimiter) {
            let range = if code == Code::Delimiter {
                String::new()
            } else {
                " in the range 0..".to_string()
            };
            let text = if range.is_empty() {
                format!("Invalid code ({value}), should be at most {most}")
            } else {
                format!("Invalid code ({value}), should be{range}{most}")
            };
            self.error(&text)?;
            value = 0;
        }
        self.values.set_code(code, sign, value, global);
        Ok(())
    }

    /// The register after `\advance` and its relatives.
    fn scan_target(&mut self, prim: Prim) -> Run<Option<(Kind, u32)>> {
        self.next_expanded()?;
        let place = match self.now.clone() {
            Meaning::Register(kind, index) => Some((kind, index)),
            Meaning::Prim(p @ (Prim::Count | Prim::Dimen | Prim::Skip | Prim::MuSkip)) => {
                Some(self.register_place(p)?)
            }
            _ => None,
        };
        if let Some(place) = place.filter(|p| p.0 != Kind::Toks) {
            return Ok(Some(place));
        }
        let what = self.meaning_text(&self.now, false);
        let name = format!("{}{}", self.escape(), prim.name());
        self.error(&format!("You can't use `{what}' after {name}"))?;
        Ok(None)
    }

    fn calculate(&mut self, prim: Prim, global: bool) -> Run<()> {
        let Some((kind, index)) = self.scan_target(prim)? else {
            return Ok(());
        };
        self.keyword("by")?;
        let old = self.register_value(kind, index);
        let most = if kind == Kind::Int {
            INFINITY
        } else {
            MAX_DIMEN
        };
        let result = if prim == Prim::Advance {
            let by = self.scan_value(kind)?;
            match (old, by) {
                // Whole numbers wrap around, as in the original.
                (Value::Int(a), Value::Int(b)) => Some(Value::Int(a.wrapping_add(b))),
                (Value::Dimen(a), Value::Dimen(b)) => Some(Value::Dimen(a.wrapping_add(b))),
                (Value::Glue(a), Value::Glue(b)) => add(a, b, INFINITY).map(Value::Glue),
                (Value::Mu(a), Value::Mu(b)) => add(a, b, INFINITY).map(Value::Mu),
                _ => None,
            }
        } else {
            let by = self.scan_int()?;
            let f = |x: i32| {
                if prim == Prim::Multiply {
                    mult_and_add(x, by, 0, most)
                } else {
                    x_over_n(x, by)
                }
            };
            let glue = |g: Glue| {
                Some(Glue {
                    width: f(g.width)?,
                    stretch: f(g.stretch)?,
                    shrink: f(g.shrink)?,
                    ..g
                })
            };
            match old {
                Value::Int(a) => f(a).map(Value::Int),
                Value::Dimen(a) => f(a).map(Value::Dimen),
                Value::Glue(g) => glue(g).map(Value::Glue),
                Value::Mu(g) => glue(g).map(Value::Mu),
                Value::Toks(_) => None,
            }
        };
        match result {
            Some(value) => {
                self.set_value(index, value, global);
                Ok(())
            }
            None => self.error("Arithmetic overflow"),
        }
    }

    fn change_case(&mut self, code: Code) -> Run<()> {
        let tokens = self.scan_text(false)?;
        let mut out = Vec::with_capacity(tokens.len());
        for token in tokens.iter() {
            let active = token.as_control().and_then(|cs| match self.names.get(cs) {
                Some(crate::token::Name::Active(c)) => Some(*c),
                _ => None,
            });
            let sign = token.as_sign().map(|s| s.1).or(active);
            let changed = sign
                .and_then(|c| u32::try_from(self.values.code(code, u32::from(c))).ok())
                .filter(|c| *c != 0)
                .and_then(char::from_u32);
            out.push(match (changed, token.as_sign()) {
                (Some(c), Some((kind, _))) => Token::sign(kind, c),
                (Some(c), None) => Token::control(self.names.active(c)),
                (None, _) => *token,
            });
        }
        self.push_list(out.into())
    }

    fn show(&mut self, prim: Prim) -> Run<()> {
        let text = match prim {
            Prim::Show => {
                let status = std::mem::replace(&mut self.status, Status::Normal);
                self.next()?;
                self.status = status;
                let meaning = self.meaning_text(&self.now, true);
                match self.tok.as_control() {
                    Some(cs) => format!("> {}={meaning}", self.cs_text(cs)),
                    None => format!("> {meaning}"),
                }
            }
            Prim::ShowThe => {
                let tokens = self.the()?;
                format!("> {}", self.list_text(&tokens))
            }
            _ => {
                let tokens = self.scan_text(false)?;
                format!("> {}", self.list_text(&tokens))
            }
        };
        let text = self
            .printed(&text.replace('\n', "\u{E000}"))
            .replace('\u{E000}', "\n");
        self.log_line(&format!("{text}.\n"))
    }

    fn output(&mut self, prim: Prim, now: bool) -> Run<()> {
        let n = self.scan_int()?;
        let what = match prim {
            Prim::OpenOut => {
                self.optional_equals()?;
                Whatsit::Open(n, self.scan_file_name()?)
            }
            Prim::CloseOut => Whatsit::Close(n),
            _ => Whatsit::Write(n, self.scan_text(false)?),
        };
        if now {
            return self.write_out(&what);
        }
        self.append(Node::Whatsit(Box::new(what)))
    }

    /// Carries out `\openout`, `\write` or `\closeout`.
    pub fn write_out(&mut self, what: &Whatsit) -> Run<()> {
        let stream = |n: i32| usize::try_from(n).ok().filter(|n| *n < 16);
        match what {
            Whatsit::Open(n, name) => {
                let mut name = name.clone();
                if !name.rsplit('/').next().is_some_and(|n| n.contains('.')) {
                    name.push_str(".tex");
                }
                if let Some(n) = stream(*n) {
                    self.close_output(n);
                    let escape = self.escape();
                    self.log_line(&format!("{escape}openout{n} = `{name}'.\n"))?;
                    // From now on the old content is gone, also for who reads it meanwhile.
                    self.host.write(&name, &[]);
                    self.streams.output[n] = Some((name, Vec::new()));
                }
                Ok(())
            }
            Whatsit::Close(n) => {
                if let Some(n) = stream(*n) {
                    self.close_output(n);
                }
                Ok(())
            }
            Whatsit::Write(n, tokens) => {
                let tokens = self.expanded(tokens)?;
                let text = self.list_text(&tokens);
                self.write_line(stream(*n).map_or(Target::Log, Target::File), &text)
            }
            Whatsit::Special(_) | Whatsit::Language(_) | Whatsit::Later(..) => Ok(()),
        }
    }

    /// A list with its macros replaced, as `\write` does when it writes.
    pub fn expanded(&mut self, tokens: &Tokens) -> Run<Tokens> {
        let mut list = vec![Token::sign(cat::BEGIN, '{')];
        list.extend(tokens.iter());
        list.push(Token::sign(cat::END, '}'));
        let end = Token::control(frozen::END_WRITE);
        list.push(end);
        self.push_list(list.into())?;
        let mode = std::mem::replace(&mut self.cur.mode, Mode::None);
        let text = self.scan_text(true)?;
        self.cur.mode = mode;
        self.next()?;
        if self.tok != end {
            self.error("Unbalanced write command")?;
            while self.tok != end {
                self.next()?;
            }
        }
        Ok(text)
    }

    fn open_input(&mut self, open: bool) -> Run<()> {
        let n = self.scan_int()?;
        let name = if open {
            self.optional_equals()?;
            let name = self.scan_file_name()?;
            let long = format!("{name}.tex");
            let found = [long, name]
                .into_iter()
                .find(|n| self.host.size(n).is_some());
            found
        } else {
            None
        };
        let slot = usize::try_from(n).ok();
        if let Some(slot) = slot.and_then(|n| self.streams.input.get_mut(n)) {
            *slot = name.map(|name| InFile {
                name,
                content: None,
                at: 0,
            });
        }
        Ok(())
    }

    fn read_to(&mut self, prim: Prim, global: bool) -> Run<()> {
        let n = self.scan_int()?;
        if !self.keyword("to")? {
            self.error("Missing `to' inserted")?;
        }
        let cs = self.scan_definable()?;
        let tokens = self.read_line(n, prim == Prim::ReadLine, cs)?;
        let meaning = Meaning::Macro(Rc::new(crate::meaning::Macro {
            pattern: Tokens::from([]),
            body: tokens.into(),
            long: false,
            outer: false,
            protected: false,
        }));
        self.values.set_cs(cs, meaning, global);
        Ok(())
    }

    /// The tokens of the next line, or of more lines if braces stay open.
    fn read_line(&mut self, n: i32, raw: bool, about: Cs) -> Run<Vec<Token>> {
        let slot = usize::try_from(n).ok().filter(|n| *n < 16);
        let mut out = Vec::new();
        let mut depth = 0_i32;
        let braces = std::mem::replace(&mut self.braces, crate::align::NO_CELL);
        loop {
            let file = slot.and_then(|n| self.streams.input.get_mut(n)?.as_mut());
            let Some(file) = file else {
                return Err(Stop::Fatal("nobody is there to answer \\read".to_string()));
            };
            let content = file
                .content
                .get_or_insert_with(|| self.host.read(&file.name).unwrap_or_default());
            let line = crate::input::split_line(content, file.at, self.bytes);
            let text: String = match line {
                Some((line, next)) => {
                    file.at = next;
                    line.into_iter().collect()
                }
                None => {
                    if let Some(slot) = slot.and_then(|n| self.streams.input.get_mut(n)) {
                        *slot = None;
                    }
                    if depth > 0 {
                        self.about = about;
                        let name = self.escape();
                        self.error(&format!("File ended within {name}read"))?;
                        self.braces = braces;
                        return Ok(Vec::new());
                    }
                    String::new()
                }
            };
            self.push_file(text.into_bytes(), false, true)?;
            if raw {
                out.extend(self.raw_line());
                self.braces = braces;
                return Ok(out);
            }
            loop {
                self.next()?;
                if matches!(self.now, Meaning::LineDone) {
                    break;
                }
                if self.tok.has_cat(cat::BEGIN) {
                    depth += 1;
                } else if self.tok.has_cat(cat::END) {
                    depth -= 1;
                    if depth < 0 {
                        // An extra brace ends the line.
                        depth = 0;
                        break;
                    }
                }
                out.push(self.tok);
                self.check_length(out.len())?;
            }
            self.input.sources.pop();
            if depth == 0 {
                self.braces = braces;
                return Ok(out);
            }
        }
    }

    /// The signs of the line that was opened last, for `\readline`.
    fn raw_line(&mut self) -> Vec<Token> {
        let Some(crate::input::Source::File(file)) = self.input.sources.pop() else {
            return Vec::new();
        };
        let kind = |c: char| if c == ' ' { cat::SPACE } else { cat::OTHER };
        file.line
            .iter()
            .map(|c| Token::sign(kind(*c), *c))
            .collect()
    }

    /// What the log says when the document ends within something.
    /// `\dump`: keeps the state for later runs.
    fn dump(&mut self) -> Run<()> {
        if self.values.level > 1 {
            return self.error("You can't dump inside a group");
        }
        self.format = Some(self.stored()?);
        Ok(())
    }

    pub fn unfinished(&mut self) -> Run<()> {
        let level = self.values.level - 1;
        let escape = self.escape();
        if level > 0 {
            self.log_line(&format!(
                "({escape}end occurred inside a group at level {level})\n"
            ))?;
        }
        while let Some(c) = self.conditions.pop() {
            let name = format!("{escape}{}", c.kind.name());
            let line = c.line;
            self.log_line(&format!(
                "({escape}end occurred when {name} on line {line} was incomplete)\n"
            ))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::arith::Glue;
    use crate::scan::{glue_text, size_text};

    #[test]
    fn texts_of_spaces() {
        let g = Glue {
            width: 65_536,
            stretch: 131_072,
            stretch_order: 2,
            ..Glue::default()
        };
        assert_eq!(glue_text(g, "pt"), "1.0pt plus 2.0fill");
        assert_eq!(size_text(-32_768, 0, "mu"), "-0.5mu");
    }
}
