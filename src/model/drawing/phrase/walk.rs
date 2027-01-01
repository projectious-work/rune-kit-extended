//! The walk along the words of a line. Where the words end, it notes everything that could follow.

use std::ops::Range;

use super::{
    AGAIN, Extra, Form, Group, Kind, Named, NotationError, Read, Scale, Slot, Speech, Start, Value,
    Wired, Word,
};

/// Something that can stand where the words of a line end.
#[derive(Clone, Debug)]
pub(super) enum Expect {
    /// A word or sign with its meaning and what is put into the text.
    Word(&'static str, &'static str, String),
    /// A new name at the start of a line.
    New,
    /// The word of a form behind the name of a line.
    Form(&'static Form),
    /// The name of a line, and what follows it at once.
    Names(Group, &'static str),
    /// Two numbers, not too near to a point before them.
    Point(&'static Scale, Near),
    /// A colon and an output of a part, or only the output.
    Output(String, bool),
    /// A part of a formula.
    Formula,
}

/// A point, and how far from it the next one stands at least.
pub(super) type Near = Option<([f64; 2], f64)>;

/// Whether a point can follow.
pub(super) fn far_enough(at: [f64; 2], near: Near) -> bool {
    near.is_none_or(|(from, apart)| (at[0] - from[0]).hypot(at[1] - from[1]) >= apart)
}

const NAME: &str = "Write the name of another line here.";
const POINT: &str = "Write two numbers with a comma, such as: 4, 0";
const ARROW: &str = "Write an arrow and the next point, such as: 0, 0 -> 4, 0";
const NUMBER: &str = "Write a number here.";
const TEXT: &str = "Write a text here, in quotes if it has spaces.";
const CHOICE: &str = "Write one of the words that can stand here.";
const PIN: &str = "Write inputs as: S: set, R: reset";
const OUTPUT: &str = "Write the name of an output here.";
const FORMULA: &str = "Write a formula in x, such as: x^2 - 1";
const STRAY: &str = "This cannot stand here.";
const TWICE: &str = "The line says this already.";

const MORE: &str = "one more";
const FREE: &str = "a text";
const WAY: &str = "the next point";
pub(super) const OUT: &str = "the output of a block";
const PINS: &str = "an input and its signal";
const OUTPUTS: &str = "the outputs";
const GAP: &str = "the line is broken here";
pub(super) const DIGIT: &str = "a number";
const VALUES: [(&str, &str); 2] = [("1", "it is on"), ("0", "it is off")];

/// The texts of this file that a user can see.
#[cfg(test)]
pub(super) const SAID: [&str; 26] = [
    NAME,
    POINT,
    ARROW,
    NUMBER,
    TEXT,
    CHOICE,
    PIN,
    OUTPUT,
    FORMULA,
    STRAY,
    TWICE,
    MORE,
    FREE,
    WAY,
    OUT,
    PINS,
    OUTPUTS,
    GAP,
    DIGIT,
    VALUES[0].1,
    VALUES[1].1,
    super::suggest::POINT,
    super::suggest::JOINT,
    super::suggest::VARIABLE,
    super::suggest::FUNCTION,
    super::suggest::HERE,
];

pub(super) struct Walk<'a> {
    speech: &'a Speech,
    text: &'a str,
    words: &'a [Word],
    next: usize,
    /// The byte where the line ends.
    end: usize,
    pub(super) expect: Vec<Expect>,
}

type Done<T> = Result<T, NotationError>;

impl<'a> Walk<'a> {
    pub(super) fn new(speech: &'a Speech, text: &'a str, words: &'a [Word], end: usize) -> Self {
        Walk {
            speech,
            text,
            words,
            next: 0,
            end,
            expect: Vec::new(),
        }
    }

    fn peek(&self) -> Option<&'a Word> {
        self.words.get(self.next)
    }

    fn is_next(&self, sign: &str) -> bool {
        self.peek().is_some_and(|word| word.is(sign))
    }

    /// A mistake at the next word, or where one is missing.
    fn wrong(&self, words: &'static str) -> NotationError {
        let at = self.peek().map_or(self.end..self.end, |w| w.at.clone());
        NotationError::new(at, words)
    }

    /// Notes a word that can stand here, if the line ends here.
    fn note(&mut self, word: &'static str, means: &'static str) {
        if self.peek().is_none() {
            let space = if matches!(word, "," | ":" | "->") {
                " "
            } else {
                ""
            };
            let insert = format!("{word}{space}");
            self.expect.push(Expect::Word(word, means, insert));
        }
    }

    fn note_text(&mut self, means: &'static str) {
        if self.peek().is_none() {
            let quotes = Expect::Word("\"…\"", means, "\"\"".into());
            self.expect.push(quotes);
        }
    }

    fn takes(&mut self, sign: &'static str, means: &'static str) -> bool {
        self.note(sign, means);
        let there = self.is_next(sign);
        self.next += usize::from(there);
        there
    }

    fn named(&mut self, words: &'static str) -> Done<Named> {
        let found = self.peek().filter(|word| word.kind != Kind::Sign);
        let word = found.ok_or_else(|| self.wrong(words))?;
        self.next += 1;
        Ok(Named {
            name: word.text.clone(),
            at: word.at.clone(),
        })
    }

    pub(super) fn line(&mut self) -> Done<Read> {
        let speech = self.speech;
        let at = self.words.first().map_or(self.end, |w| w.at.start)..self.end;
        self.start();
        let own = speech.forms.iter().find(|form| {
            let plain = self.peek().is_some_and(|w| w.kind == Kind::Plain);
            form.start == Start::Word && plain && self.is_next(form.word)
        });
        let mut values = Vec::new();
        let (form, id) = if let Some(form) = own {
            self.next += 1;
            (form, Named::default())
        } else {
            let empty = self.peek().is_some_and(|word| word.text.is_empty());
            if empty {
                return Err(self.wrong(speech.empty));
            }
            let id = self.named(speech.empty)?;
            let mut forms = speech.forms.iter().filter(|f| f.start != Start::Word);
            if self.peek().is_none() {
                self.expect.extend(forms.clone().map(Expect::Form));
            }
            let form = forms.find(|form| self.is_next(form.word));
            let form = form.ok_or_else(|| self.wrong(speech.kind))?;
            self.next += 1;
            match form.start {
                Start::Known(group) => {
                    values.push(Value::Names(group, vec![id]));
                    (form, Named::default())
                }
                _ => (form, id),
            }
        };
        let mut read = Read {
            form,
            id,
            values,
            label: None,
            extras: Vec::new(),
            at,
        };
        self.early_label(&mut read);
        for slot in form.args {
            self.slot(slot, &mut read.values)?;
        }
        while self.extra(&mut read)? {}
        Ok(read)
    }

    /// What can begin a line.
    fn start(&mut self) {
        if self.peek().is_some() {
            return;
        }
        self.expect.push(Expect::New);
        for form in self.speech.forms {
            match form.start {
                Start::Word => {
                    let insert = put(form.word, form.args);
                    let word = Expect::Word(form.word, form.means, insert);
                    self.expect.push(word);
                }
                Start::Known(group) => self.expect.push(Expect::Names(group, form.word)),
                Start::New(_) => {}
            }
        }
    }

    /// A text in quotes can stand before what follows, if it cannot be a part of that.
    fn early_label(&mut self, read: &mut Read) {
        let apart = match read.form.args.first() {
            Some(Slot::Word(..) | Slot::Point(_) | Slot::Way(..)) => true,
            Some(Slot::Pins) => !self.words.get(self.next + 1).is_some_and(|w| w.is(":")),
            _ => false,
        };
        let Some(means) = read.form.label.filter(|_| apart) else {
            return;
        };
        self.note_text(means);
        self.label(read);
    }

    fn label(&mut self, read: &mut Read) -> bool {
        let quoted = self.peek().filter(|word| word.kind == Kind::Quoted);
        let Some(word) = quoted.filter(|_| read.form.label.is_some() && read.label.is_none())
        else {
            return false;
        };
        read.label = Some(word.text.clone());
        self.next += 1;
        true
    }

    /// Reads a word that the line can have. `false` at its end.
    fn extra(&mut self, read: &mut Read) -> Done<bool> {
        let there = |read: &Read, extra: &Extra| {
            read.extras.iter().any(|(own, ..)| {
                let one = extra.one_of != 0 && own.one_of == extra.one_of;
                extra.one_of != AGAIN && (one || own.word == extra.word)
            })
        };
        let Some(word) = self.peek() else {
            if let Some(means) = read.form.label.filter(|_| read.label.is_none()) {
                self.note_text(means);
            }
            let free = read.form.all_extras().filter(|extra| !there(read, extra));
            self.expect.extend(free.map(|extra| {
                let text = matches!(extra.args, [Slot::Text]);
                let mut insert = put(extra.word, extra.args);
                insert.push_str(if text { "\"\"" } else { "" });
                Expect::Word(extra.word, extra.means, insert)
            }));
            return Ok(false);
        };
        if self.label(read) {
            return Ok(true);
        }
        let mut extras = read.form.all_extras();
        let extra = extras.find(|extra| word.is(extra.word));
        let extra = extra.ok_or_else(|| self.wrong(STRAY))?;
        if there(read, extra) {
            return Err(self.wrong(TWICE));
        }
        self.next += 1;
        let mut values = Vec::new();
        for slot in extra.args {
            self.slot(slot, &mut values)?;
        }
        read.extras.push((extra, word.at.clone(), values));
        Ok(true)
    }

    fn slot(&mut self, slot: &'static Slot, out: &mut Vec<Value>) -> Done<()> {
        let value = match slot {
            Slot::Word(word, means, mistake) => {
                if self.takes(word, means) {
                    return Ok(());
                }
                return Err(self.wrong(mistake));
            }
            Slot::Name(group) => Value::Names(*group, vec![self.reference(*group)?]),
            Slot::Names(group) => {
                let mut names = vec![self.reference(*group)?];
                while self.takes(",", MORE) {
                    names.push(self.reference(*group)?);
                }
                Value::Names(*group, names)
            }
            Slot::Number(scale, example) => {
                self.note(example, DIGIT);
                Value::Numbers(vec![self.number(scale)?])
            }
            Slot::Point(scale) => Value::Numbers(self.point(scale, None)?.to_vec()),
            Slot::Way(scale, most) => self.way(scale, *most)?,
            Slot::Curve(scale) => self.curve(scale)?,
            Slot::Text => {
                self.note_text(FREE);
                Value::Texts(vec![self.named(TEXT)?.name])
            }
            Slot::Choice(words) => {
                for (word, means) in *words {
                    self.note(word, means);
                }
                let found = words.iter().position(|(word, _)| self.is_next(word));
                let found = found.ok_or_else(|| self.wrong(CHOICE))?;
                self.next += 1;
                Value::Chosen(found)
            }
            Slot::Signal => Value::Signals(vec![self.signal(String::new())?]),
            Slot::Signals => {
                let mut all = vec![self.signal(String::new())?];
                while self.takes(",", MORE) {
                    all.push(self.signal(String::new())?);
                }
                Value::Signals(all)
            }
            Slot::Pins => self.pins()?,
            Slot::Outputs => self.outputs()?,
            Slot::Ports => {
                let inputs = self.port_texts()?;
                let arrow = self.takes("->", OUTPUTS);
                let outputs = if arrow {
                    self.port_texts()?
                } else {
                    Vec::new()
                };
                out.push(Value::Texts(inputs));
                Value::Texts(outputs)
            }
            Slot::Entries => self.entries()?,
            Slot::Formula => self.formula()?,
        };
        out.push(value);
        Ok(())
    }

    fn reference(&mut self, group: Group) -> Done<Named> {
        if self.peek().is_none() {
            self.expect.push(Expect::Names(group, ""));
        }
        self.named(NAME)
    }

    fn number(&mut self, scale: &'static Scale) -> Done<f64> {
        let word = self.peek().filter(|word| word.kind == Kind::Plain);
        let word = word.ok_or_else(|| self.wrong(NUMBER))?;
        let value = word.text.parse::<f64>().ok();
        let good = value.filter(|v| {
            let whole = !scale.whole || v.fract() == 0.0;
            // Also refuses what is no number.
            whole && (scale.least..=scale.most).contains(v)
        });
        let good = good.ok_or_else(|| self.wrong(scale.mistake))?;
        self.next += 1;
        Ok(good)
    }

    fn point(&mut self, scale: &'static Scale, near: Near) -> Done<[f64; 2]> {
        if self.peek().is_none() {
            self.expect.push(Expect::Point(scale, near));
            return Err(self.wrong(POINT));
        }
        let x = self.number(scale)?;
        if !self.takes(",", DIGIT) {
            return Err(self.wrong(POINT));
        }
        // One of them is far enough from any point, because a part needs two steps.
        let y = ["0", "4"][usize::from(!far_enough([x, 0.0], near))];
        self.note(y, DIGIT);
        Ok([x, self.number(scale)?])
    }

    fn way(&mut self, scale: &'static Scale, most: usize) -> Done<Value> {
        let mut all = self.point(scale, None)?.to_vec();
        // A part between two points needs room for its symbol, a wire does not.
        let apart = if most == 2 { 2.0 } else { 1.0 };
        while all.len() / 2 < most {
            if !self.takes("->", WAY) {
                if all.len() < 4 {
                    return Err(self.wrong(ARROW));
                }
                break;
            }
            let last = all.last_chunk::<2>().map(|last| (*last, apart));
            all.extend(self.point(scale, last)?);
        }
        Ok(Value::Numbers(all))
    }

    fn ends(&self) -> bool {
        self.peek().is_none()
    }

    fn curve(&mut self, scale: &'static Scale) -> Done<Value> {
        let mut all = Vec::new();
        loop {
            self.note("gap", GAP);
            if self.takes("gap", GAP) {
                all.extend([f64::NAN; 2]);
            } else {
                all.extend(self.point(scale, None)?);
            }
            if !self.takes("->", WAY) {
                return Ok(Value::Numbers(all));
            }
        }
    }

    fn signal(&mut self, pin: String) -> Done<Wired> {
        if self.ends() {
            self.expect.push(Expect::Names(super::SIGNAL, ""));
        }
        let first = self.peek();
        let turned = first.filter(|w| w.kind == Kind::Plain && w.text.starts_with('!'));
        let mut from = self.named(NAME)?;
        if turned.is_some() {
            from.name.remove(0);
            from.at.start += 1;
            if from.name.is_empty() {
                // The name stands in quotes behind the sign.
                from = self.named(NAME)?;
            }
        }
        if self.ends() {
            self.expect.push(Expect::Output(from.name.clone(), true));
        }
        let mut output = None;
        if self.is_next(":") {
            self.next += 1;
            if self.ends() {
                self.expect.push(Expect::Output(from.name.clone(), false));
            }
            output = Some(self.named(OUTPUT)?);
        }
        Ok(Wired {
            pin,
            from,
            output,
            inverted: turned.is_some(),
        })
    }

    fn pins(&mut self) -> Done<Value> {
        let mut all = Vec::new();
        self.note_pin();
        while let Some(word) = self.peek() {
            let colon = self.words.get(self.next + 1);
            let label = word.kind == Kind::Quoted && !colon.is_some_and(|w| w.is(":"));
            if word.kind == Kind::Sign || (label && all.is_empty()) {
                break;
            }
            let pin = self.named(PIN)?.name;
            if !self.takes(":", PINS) {
                return Err(self.wrong(PIN));
            }
            all.push(self.signal(pin)?);
            if !self.takes(",", MORE) {
                return Ok(Value::Signals(all));
            }
            self.note_pin();
            if self.ends() {
                return Err(self.wrong(PIN));
            }
        }
        if !all.is_empty() {
            return Err(self.wrong(PIN));
        }
        Ok(Value::Signals(all))
    }

    fn note_pin(&mut self) {
        if self.ends() {
            let pin = Expect::Word("D:", PINS, "D: ".into());
            self.expect.push(pin);
        }
    }

    fn outputs(&mut self) -> Done<Value> {
        let mut all = Vec::new();
        if !self.takes("->", OUTPUTS) {
            return Ok(Value::Outputs(all));
        }
        loop {
            self.note("Q", OUTPUTS);
            let name = self.named(OUTPUT)?;
            let mut value = None;
            for (at, (word, means)) in VALUES.iter().enumerate() {
                if value.is_some() {
                    break;
                }
                self.note(word, means);
                if self.is_next(word) {
                    self.next += 1;
                    value = Some(at == 0);
                }
            }
            all.push((name, value));
            if !self.takes(",", MORE) {
                return Ok(Value::Outputs(all));
            }
        }
    }

    /// Texts that may be missing altogether.
    fn port_texts(&mut self) -> Done<Vec<String>> {
        let mut all = Vec::new();
        self.note_text(FREE);
        if self.peek().is_none_or(|word| word.kind == Kind::Sign) {
            return Ok(all);
        }
        loop {
            all.push(self.named(TEXT)?.name);
            if !self.takes(",", MORE) {
                return Ok(all);
            }
            self.note_text(FREE);
        }
    }

    fn entries(&mut self) -> Done<Value> {
        let mut all = Vec::new();
        loop {
            self.note_text(FREE);
            let first = self.named(TEXT)?;
            let (from, mut to) = (self.next - 1, first.at.end);
            // Words without quotes belong together up to the next comma.
            if self.words[from].kind == Kind::Plain {
                while let Some(word) = self.peek().filter(|word| word.kind == Kind::Plain) {
                    to = word.at.end;
                    self.next += 1;
                }
                all.push(self.slice(first.at.start..to).to_owned());
            } else {
                all.push(first.name);
            }
            if !self.takes(",", MORE) {
                return Ok(Value::Texts(all));
            }
        }
    }

    fn slice(&self, at: Range<usize>) -> &'a str {
        self.text.get(at).unwrap_or_default()
    }

    fn formula(&mut self) -> Done<Value> {
        let begin = self.next;
        while self.peek().is_some_and(|w| !w.is("from")) {
            if self.peek().is_some_and(|word| word.kind != Kind::Plain) {
                return Err(self.wrong(FORMULA));
            }
            self.next += 1;
        }
        if self.ends() {
            self.expect.push(Expect::Formula);
        }
        if begin == self.next {
            return Err(self.wrong(FORMULA));
        }
        let at = self.words[begin].at.start..self.words[self.next - 1].at.end;
        Ok(Value::Formula(at))
    }
}

/// What is put into the text for a word: with a space if something follows it.
fn put(word: &str, args: &[Slot]) -> String {
    let space = if args.is_empty() { "" } else { " " };
    format!("{word}{space}")
}
