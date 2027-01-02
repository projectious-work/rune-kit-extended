//! The state of a run, in one place, and the changes that a group takes back at its end.

use crate::Job;
use crate::align::Align;
use crate::arith::{Glue, Scaled};
use crate::condition::Condition;
use crate::drawing::Drawing;
use crate::font::Font;
use crate::held;
use crate::host::{Clock, Host, Limits, Run, Stop};
use crate::hyphen::Hyphens;
use crate::input::{Input, LongState, Status};
use crate::letters::Letters;
use crate::list::{List, Pending};
use crate::meaning::{Kind, Macro, Meaning};
use crate::node::BoxNode;
use crate::page::Page;
use crate::param::{DIMEN_NAMES, GLUE_NAMES, INT_NAMES, MU_NAMES, REGISTERS, TOKS_NAMES, at};
use crate::pdf::Pdf;
use crate::prim::{PRIMS, Prim};
use crate::script::Script;
use crate::table::{Level, Table};
use crate::token::{Cs, Names, Token, Tokens, cat, frozen};
use crate::write::Streams;
use std::collections::HashMap;
use std::rc::Rc;

/// What kind of list is being built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Vertical,
    Horizontal,
    Math,
    /// While `\write` expands its text.
    None,
}

/// What began a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    /// `{`
    Simple,
    /// `\hbox`
    HBox,
    /// `\hbox` in a vertical list, where its `\vadjust` goes below it.
    AdjustedHBox,
    VBox,
    VTop,
    /// `\halign` and `\valign`, and each of their cells
    Align,
    NoAlign,
    /// `\output`
    Output,
    Discretionary,
    /// `\insert` and `\vadjust`
    Insert,
    /// `\begingroup`
    SemiSimple,
    /// A part of an atom.
    Math,
    VCenter,
    MathChoice,
    /// `$`
    MathShift,
    /// `\left`
    MathLeft,
}

impl Group {
    /// The number that `\currentgrouptype` gives.
    pub fn number(self) -> i32 {
        match self {
            Group::Simple => 1,
            Group::HBox => 2,
            Group::AdjustedHBox => 3,
            Group::VBox => 4,
            Group::VTop => 5,
            Group::Align => 6,
            Group::NoAlign => 7,
            Group::Output => 8,
            Group::Discretionary => 10,
            Group::Insert => 11,
            Group::SemiSimple => 14,
            Group::Math => 9,
            Group::VCenter => 12,
            Group::MathChoice => 13,
            Group::MathShift => 15,
            Group::MathLeft => 16,
        }
    }
}

/// The six tables of numbers for signs, as `\catcode` and its relatives set them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Code {
    Cat,
    Lower,
    Upper,
    Space,
    Math,
    Delimiter,
}

/// What a group has to put back.
enum Saved {
    Cs(u32, Meaning, Level),
    Int(u32, i32, Level),
    Dimen(u32, Scaled, Level),
    Glue(u32, Glue, Level),
    Mu(u32, Glue, Level),
    Toks(u32, Option<Tokens>, Level),
    Code(Code, u32, i32, Level),
    Box(u32, Option<Rc<BoxNode>>, Level),
    Shape(u32, Option<Shape>, Level),
    /// `\aftergroup`
    After(Token),
    Start(Group),
}

/// The numbers of `\parshape` or of `\interlinepenalties` and its relatives.
pub(crate) type Shape = Rc<[i32]>;

/// Everything that a document can change.
pub(crate) struct Values {
    pub cs: Table<Meaning>,
    pub ints: Table<i32>,
    pub dimens: Table<Scaled>,
    pub glues: Table<Glue>,
    pub mus: Table<Glue>,
    pub toks: Table<Option<Tokens>>,
    pub codes: [Table<i32>; 6],
    pub boxes: Table<Option<Rc<BoxNode>>>,
    /// `\parshape`, then the four lists of penalties.
    pub shapes: Table<Option<Shape>>,
    saved: Vec<Saved>,
    pub level: Level,
    /// Whether an outer macro was ever defined. Without one, tokens need no look at what they
    /// stand for while they are only collected.
    pub outer_known: bool,
    /// The same for names that stand for `#`.
    pub param_known: bool,
}

/// Sets a value, and keeps the one before if the group has to put it back.
fn change<T: Clone>(
    table: &mut Table<T>,
    saved: &mut Vec<Saved>,
    level: Level,
    (index, value): (u32, T),
    global: bool,
    keep: fn(u32, T, Level) -> Saved,
) {
    if global {
        table.replace(index, value, 1);
        return;
    }
    let (old, old_level) = table.replace(index, value, level);
    if old_level != level {
        saved.push(keep(index, old, old_level));
    }
}

/// Puts a value back, unless a global one was set since.
fn restore<T: Clone>(table: &mut Table<T>, index: u32, value: T, level: Level) {
    if table.level(index) != 1 {
        table.replace(index, value, level);
    }
}

/// 72.27 points
const INCH: i32 = 4_736_287;
/// After how many steps the host is asked whether the run may go on.
const ASK_EVERY: u64 = 1 << 16;

impl Values {
    pub fn new() -> Values {
        Values {
            cs: Table::new(|_| Meaning::Undefined),
            ints: Table::new(|_| 0),
            dimens: Table::new(|_| 0),
            glues: Table::new(|_| Glue::default()),
            mus: Table::new(|_| Glue::default()),
            toks: Table::new(|_| None),
            codes: [
                Table::new(first_cat),
                Table::new(first_lower),
                Table::new(first_upper),
                Table::new(|c| if (65..=90).contains(&c) { 999 } else { 1000 }),
                Table::new(first_math),
                Table::new(|c| if c == u32::from(b'.') { 0 } else { -1 }),
            ],
            boxes: Table::new(|_| None),
            shapes: Table::new(|_| None),
            saved: Vec::new(),
            level: 1,
            outer_known: false,
            param_known: false,
        }
    }

    pub fn cs(&self, cs: Cs) -> Meaning {
        self.cs.get(cs.0)
    }

    /// Whether the name begins a condition or ends a part of one.
    pub fn is_of_condition(&self, cs: Cs) -> bool {
        let Some(Meaning::Prim(p)) = self.cs.value(cs.0) else {
            return false;
        };
        p.is_condition() || matches!(p, Prim::Fi | Prim::Else | Prim::Or)
    }

    pub fn int(&self, index: u32) -> i32 {
        self.ints.get(index)
    }

    pub fn dimen(&self, index: u32) -> Scaled {
        self.dimens.get(index)
    }

    pub fn glue(&self, kind: Kind, index: u32) -> Glue {
        if kind == Kind::Mu {
            self.mus.get(index)
        } else {
            self.glues.get(index)
        }
    }

    /// A space to change in place, which no group takes back.
    pub fn glue_mut(&mut self, index: u32) -> Option<&mut Glue> {
        self.glues.value_mut(index)
    }

    pub fn toks(&self, index: u32) -> Option<Tokens> {
        self.toks.get(index)
    }

    pub fn code(&self, code: Code, sign: u32) -> i32 {
        self.codes[code as usize].get(sign)
    }

    /// The kind of a sign.
    pub fn cat(&self, sign: char) -> u8 {
        u8::try_from(self.code(Code::Cat, u32::from(sign))).unwrap_or(cat::OTHER)
    }

    pub fn set_cs(&mut self, cs: Cs, meaning: Meaning, global: bool) {
        self.outer_known |= meaning.is_outer();
        self.param_known |= meaning.is_sign(cat::PARAM);
        let change_to = (cs.0, meaning);
        change(
            &mut self.cs,
            &mut self.saved,
            self.level,
            change_to,
            global,
            Saved::Cs,
        );
    }

    pub fn set_int(&mut self, index: u32, value: i32, global: bool) {
        let to = (index, value);
        change(
            &mut self.ints,
            &mut self.saved,
            self.level,
            to,
            global,
            Saved::Int,
        );
    }

    pub fn set_dimen(&mut self, index: u32, value: Scaled, global: bool) {
        let to = (index, value);
        change(
            &mut self.dimens,
            &mut self.saved,
            self.level,
            to,
            global,
            Saved::Dimen,
        );
    }

    pub fn set_glue(&mut self, kind: Kind, index: u32, value: Glue, global: bool) {
        let to = (index, value);
        if kind == Kind::Mu {
            change(
                &mut self.mus,
                &mut self.saved,
                self.level,
                to,
                global,
                Saved::Mu,
            );
        } else {
            change(
                &mut self.glues,
                &mut self.saved,
                self.level,
                to,
                global,
                Saved::Glue,
            );
        }
    }

    pub fn set_toks(&mut self, index: u32, value: Tokens, global: bool) {
        let to = (index, (!value.is_empty()).then_some(value));
        change(
            &mut self.toks,
            &mut self.saved,
            self.level,
            to,
            global,
            Saved::Toks,
        );
    }

    pub fn set_code(&mut self, code: Code, sign: u32, value: i32, global: bool) {
        let saved = &mut self.saved;
        let table = &mut self.codes[code as usize];
        if global {
            table.replace(sign, value, 1);
            return;
        }
        let (old, old_level) = table.replace(sign, value, self.level);
        if old_level != self.level {
            saved.push(Saved::Code(code, sign, old, old_level));
        }
    }

    pub fn shape(&self, index: u32) -> Option<Shape> {
        self.shapes.get(index)
    }

    pub fn set_shape(&mut self, index: u32, value: Option<Shape>, global: bool) {
        let to = (index, value);
        change(
            &mut self.shapes,
            &mut self.saved,
            self.level,
            to,
            global,
            Saved::Shape,
        );
    }

    pub fn get_box(&self, index: u32) -> Option<Rc<BoxNode>> {
        self.boxes.get(index)
    }

    /// A box to change in place, which no group takes back.
    pub fn box_mut(&mut self, index: u32) -> Option<&mut BoxNode> {
        self.boxes.value_mut(index)?.as_mut().map(Rc::make_mut)
    }

    /// `\box`: takes the box away, whatever group it was set in.
    pub fn take_box(&mut self, index: u32) -> Option<Rc<BoxNode>> {
        self.boxes.value_mut(index)?.take()
    }

    /// Puts a box where one was taken away, in the same group.
    pub fn put_box(&mut self, index: u32, value: Option<Rc<BoxNode>>) {
        match self.boxes.value_mut(index) {
            Some(place) => *place = value,
            None => self.set_box(index, value, true),
        }
    }

    pub fn set_box(&mut self, index: u32, value: Option<Rc<BoxNode>>, global: bool) {
        let to = (index, value);
        change(
            &mut self.boxes,
            &mut self.saved,
            self.level,
            to,
            global,
            Saved::Box,
        );
    }

    pub fn save_after(&mut self, token: Token) {
        self.saved.push(Saved::After(token));
    }

    /// The group that is open.
    pub fn group(&self) -> Option<Group> {
        self.saved.iter().rev().find_map(|s| match s {
            Saved::Start(g) => Some(*g),
            _ => None,
        })
    }

    pub fn open(&mut self, group: Group) -> Run<()> {
        if self.level == Level::MAX {
            return Err(Stop::Limit("groups in each other"));
        }
        self.saved.push(Saved::Start(group));
        self.level += 1;
        Ok(())
    }

    /// Ends the group; gives the tokens of `\aftergroup` in their order.
    pub fn close(&mut self) -> Vec<Token> {
        let mut after = Vec::new();
        while let Some(saved) = self.saved.pop() {
            match saved {
                Saved::Cs(i, v, l) => restore(&mut self.cs, i, v, l),
                Saved::Int(i, v, l) => restore(&mut self.ints, i, v, l),
                Saved::Dimen(i, v, l) => restore(&mut self.dimens, i, v, l),
                Saved::Glue(i, v, l) => restore(&mut self.glues, i, v, l),
                Saved::Mu(i, v, l) => restore(&mut self.mus, i, v, l),
                Saved::Toks(i, v, l) => restore(&mut self.toks, i, v, l),
                Saved::Code(c, i, v, l) => restore(&mut self.codes[c as usize], i, v, l),
                Saved::Box(i, v, l) => restore(&mut self.boxes, i, v, l),
                Saved::Shape(i, v, l) => restore(&mut self.shapes, i, v, l),
                Saved::After(t) => after.push(t),
                Saved::Start(_) => {
                    self.level -= 1;
                    break;
                }
            }
        }
        after.reverse();
        after
    }
}

fn first_cat(sign: u32) -> i32 {
    i32::from(match char::from_u32(sign) {
        Some('\\') => cat::ESCAPE,
        Some('\r') => cat::LINE_END,
        Some(' ') => cat::SPACE,
        Some('%') => cat::COMMENT,
        Some('\u{7F}') => cat::INVALID,
        Some('\0') => cat::IGNORE,
        Some(c) if c.is_ascii_alphabetic() => cat::LETTER,
        _ => cat::OTHER,
    })
}

fn sign_number(sign: u32, other: fn(&char) -> char) -> i32 {
    char::from_u32(sign)
        .filter(char::is_ascii_alphabetic)
        .map_or(0, |c| number(u32::from(other(&c))))
}

fn first_lower(sign: u32) -> i32 {
    sign_number(sign, char::to_ascii_lowercase)
}

fn first_upper(sign: u32) -> i32 {
    sign_number(sign, char::to_ascii_uppercase)
}

fn first_math(sign: u32) -> i32 {
    number(match char::from_u32(sign) {
        Some(c) if c.is_ascii_alphabetic() => sign + 0x7100,
        Some(c) if c.is_ascii_digit() => sign + 0x7000,
        _ => sign,
    })
}

/// A number of a sign or a place as TeX counts.
pub(crate) fn number(n: u32) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// A run of TeX.
pub(crate) struct Machine<'h> {
    pub host: &'h mut dyn Host,
    pub limits: Limits,
    pub steps: u64,
    pub values: Values,
    pub names: Names,
    pub input: Input,
    /// The token that was read last, and what it stands for.
    pub tok: Token,
    pub now: Meaning,
    /// Whether `\noexpand` stood before it.
    pub blocked: bool,
    pub status: Status,
    pub long: LongState,
    /// The control sequence that is being defined or called, for messages.
    pub about: Cs,
    pub conditions: Vec<Condition>,
    /// Whether the space that was read last came from a register that holds none.
    pub nothing: bool,
    /// Room for the argument that is being read.
    pub argument: Vec<Token>,
    /// The mode that `\tracingcommands` named last.
    pub traced: &'static str,
    /// How many macros and commands are being expanded in each other.
    pub nested: usize,
    pub after_assignment: Option<Token>,
    /// The list that is built now, and those around it.
    pub cur: List,
    pub outer: Vec<List>,
    /// The inner lists while `\showlists` goes outwards.
    pub pending_lists: Vec<List>,
    /// What the boxes that are open are for.
    pub pending: Vec<Pending>,
    pub fonts: Vec<Font>,
    /// The wider and narrower forms of fonts, by the font and the thousandths.
    pub expanded: HashMap<(u16, i32), u16>,
    /// The font whose numbers for the margins such a font uses.
    pub owners: HashMap<u16, u16>,
    pub hyphens: Hyphens,
    /// The tables that are open.
    pub aligns: Vec<Align>,
    /// How many more `{` than `}` were read in the cell: 0 where it can end.
    pub braces: i32,
    pub page: Page,
    /// Whether boxes of the wrong size are not reported.
    pub quiet: bool,
    /// How bad the last box was, for `\badness`.
    pub badness: i32,
    /// The line where the paragraph began that is broken now.
    pub packing: Option<i32>,
    /// Whether the token that was read last still has to be carried out.
    pub again: bool,
    /// `\noboundary` stood before the word.
    pub no_boundary: bool,
    /// Whether `\setbox` is allowed: not between an accent and its letter.
    pub may_set_box: bool,
    /// `\mag` when it was used first.
    pub magnified: Option<i32>,
    pub streams: Streams,
    pub clock: Clock,
    pub pdf: Pdf,
    pub letters: Letters,
    /// The steps of the finished pages.
    pub scripts: Vec<Script>,
    /// The picture files that are PDF files, and the places of all.
    pub documents: Vec<Vec<u8>>,
    pub pictures: crate::script::Names,
    /// What the program around the engine gets.
    pub drawing: Drawing,
    /// The files that were wanted and not there.
    pub missing: Vec<String>,
    /// Whether each byte of a file is a sign of its own.
    pub bytes: bool,
    /// The state that `\dump` stored.
    pub format: Option<Vec<u8>>,
    /// At how many steps the host is asked next whether the run may go on.
    next_ask: u64,
    /// How much the lists of the thread may take, with those of other runs.
    pub most_held: usize,
    /// How many names between `\csname` and `\endcsname` are being read.
    pub names_open: usize,
    pub job: String,
}

impl<'h> Machine<'h> {
    pub fn new(host: &'h mut dyn Host, job: &Job) -> Machine<'h> {
        let Job { limits, clock, .. } = *job;
        let mut m = Machine {
            host,
            limits,
            steps: 0,
            values: Values::new(),
            names: Names::new(),
            input: Input::default(),
            tok: Token::SPACE,
            now: Meaning::Undefined,
            blocked: false,
            status: Status::Normal,
            long: LongState::Call,
            about: frozen::NULL,
            conditions: Vec::new(),
            nested: 0,
            argument: Vec::new(),
            nothing: false,
            traced: "",
            after_assignment: None,
            cur: List::new(Mode::Vertical, false, 0),
            outer: Vec::new(),
            pending_lists: Vec::new(),
            pending: Vec::new(),
            fonts: Vec::new(),
            expanded: HashMap::new(),
            owners: HashMap::new(),
            hyphens: Hyphens::default(),
            aligns: Vec::new(),
            braces: crate::align::NO_CELL,
            page: Page::default(),
            quiet: false,
            badness: 0,
            packing: None,
            again: false,
            no_boundary: false,
            may_set_box: true,
            magnified: None,
            streams: Streams::default(),
            job: job.name.to_string(),
            clock,
            pdf: Pdf::default(),
            letters: Letters::default(),
            scripts: Vec::new(),
            documents: Vec::new(),
            pictures: crate::script::Names::new(),
            drawing: Drawing::default(),
            missing: Vec::new(),
            bytes: job.bytes,
            format: None,
            next_ask: 0,
            most_held: held::bytes().saturating_add(job.limits.memory),
            names_open: 0,
        };
        m.name_primitives();
        m.set_date();
        for (index, value) in [
            (at::MAG, 1000),
            (at::PDFMINORVERSION, 4),
            (at::PDFMAJORVERSION, 1),
            (at::PDFCOMPRESSLEVEL, 9),
            (at::PDFDECIMALDIGITS, 3),
            (at::PDFIMAGERESOLUTION, 72),
            (at::TOLERANCE, 10_000),
            (at::HANGAFTER, 1),
            (at::MAXDEADCYCLES, 25),
            (at::ESCAPECHAR, 92),
            (at::ENDLINECHAR, 13),
        ] {
            m.values.set_int(index, value, true);
        }
        for (index, value) in [
            (at::PDFHORIGIN, INCH),
            (at::PDFVORIGIN, INCH),
            (at::PDFIGNOREDDIMEN, -1000 * crate::arith::UNITY),
            (at::PDFEACHLINEHEIGHT, -1000 * crate::arith::UNITY),
            (at::PDFEACHLINEDEPTH, -1000 * crate::arith::UNITY),
            (at::PDFFIRSTLINEHEIGHT, -1000 * crate::arith::UNITY),
            (at::PDFLASTLINEDEPTH, -1000 * crate::arith::UNITY),
            (at::PDFPXDIMEN, (INCH + 36) / 72),
        ] {
            m.values.set_dimen(index, value, true);
        }
        m
    }

    /// Sets `\time`, `\day`, `\month` and `\year`, also after a stored state was read.
    pub fn set_date(&mut self) {
        let clock = self.clock;
        for (index, value) in [
            (at::TIME, clock.minutes),
            (at::DAY, clock.day),
            (at::MONTH, clock.month),
            (at::YEAR, clock.year),
        ] {
            self.values.set_int(index, value, true);
        }
    }

    /// Reads a file, and remembers it if it is not there.
    pub fn read_file(&mut self, name: &str) -> Option<Vec<u8>> {
        let content = self.host.read(name);
        if content.is_none() {
            self.missing(name);
        }
        content
    }

    pub fn missing(&mut self, name: &str) {
        if self.missing.len() < 1000 && !self.missing.iter().any(|m| m == name) {
            self.missing.push(name.to_string());
        }
    }

    fn name_primitives(&mut self) {
        for (name, prim) in PRIMS {
            let cs = self.names.word(name);
            self.values.set_cs(cs, Meaning::Prim(*prim), true);
        }
        for (kind, names) in [
            (Kind::Int, INT_NAMES),
            (Kind::Dimen, DIMEN_NAMES),
            (Kind::Glue, GLUE_NAMES),
            (Kind::Mu, MU_NAMES),
            (Kind::Toks, TOKS_NAMES),
        ] {
            for (index, name) in (REGISTERS..).zip(names) {
                let cs = self.names.word(name);
                self.values.set_cs(cs, Meaning::Register(kind, index), true);
            }
        }
        // Older names of pdfTeX, which packages still use.
        for (old, name) in [
            ("pdfoptionpdfminorversion", "pdfminorversion"),
            ("pdfoptionalwaysusepdfpagebox", "pdfforcepagebox"),
            ("pdfoptionpdfinclusionerrorlevel", "pdfinclusionerrorlevel"),
        ] {
            let same = self.names.word(name);
            let meaning = self.values.cs(same);
            let cs = self.names.word(old);
            self.values.set_cs(cs, meaning, true);
        }
        for (cs, prim) in [
            (frozen::RELAX, Prim::Relax),
            (frozen::FI, Prim::Fi),
            (frozen::END_GROUP, Prim::EndGroup),
            (frozen::CR, Prim::Cr),
            (frozen::RIGHT, Prim::Right),
        ] {
            self.values.set_cs(cs, Meaning::Prim(prim), true);
        }
        for (cs, meaning) in [
            (frozen::END_TEMPLATE, Meaning::EndTemplate),
            (frozen::END_CELL, Meaning::EndCell),
        ] {
            self.values.set_cs(cs, meaning, true);
        }
        let null = self.names.frozen("nullfont");
        self.fonts.push(Font::null(null));
        let word = self.names.word("nullfont");
        for cs in [null, word] {
            self.values.set_cs(cs, Meaning::Font(0), true);
        }
        let end = Meaning::Macro(Rc::new(Macro {
            pattern: Tokens::from([]),
            body: Tokens::from([]),
            long: false,
            outer: true,
            protected: false,
        }));
        self.values.set_cs(frozen::END_WRITE, end, true);
        // The names of the engine itself are looked at in any case.
        self.values.outer_known = false;
    }

    /// Counts a step, so that no document runs for ever.
    pub fn step(&mut self) -> Run<()> {
        self.steps += 1;
        if self.steps > self.limits.steps {
            return Err(Stop::Limit("steps"));
        }
        if held::bytes() > self.most_held {
            return Err(Stop::Limit("memory"));
        }
        if self.steps >= self.next_ask {
            self.next_ask = self.steps + ASK_EVERY;
            if !self.host.goes_on() {
                return Err(Stop::Host);
            }
        }
        Ok(())
    }
}
