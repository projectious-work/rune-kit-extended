//! Runs the commands of a picture: paths, scopes, loops and definitions. Every loop, value and style
//! takes from the same [`Work`], so that no code runs for long.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;

use super::bit::{Bit, Values, Walk, letters, next};
use super::calc;
use super::draw::Item;
use super::place::Frame;
use super::style::{Hue, Style};
use super::{DEEPEST, Fault, MOST_LEFT_OUT, Measure, SIZE, Work};
use crate::model::drawing::NotationError;

const PICTURE: &str = "\\begin{tikzpicture}";
const COMMAND: &str = "This command is not known here and was left out.";
const SURROUNDING: &str = "This environment is not known here and was left out.";
const NO_END: &str = "Nothing ends this environment.";
const SEMICOLON: &str = "A path ends with a semicolon.";
const DEEP: &str = "Loops and scopes lie too deep within each other.";
/// How deep places, options and nodes may lie within each other.
const NESTED: usize = 24;
const LAYER: &str = "Only the layer background is known here.";
const LOOP: &str = "Write a loop as: \\foreach \\x in {1,...,5} { .. }";
const MACRO: &str = "Only a macro without values is known here, such as: \\def\\r{2}";
const SECOND: &str = "Only what stands in the first picture is drawn.";
const STRAY: &str = "This belongs to no command and was left out.";

/// What counts within a scope.
#[derive(Clone)]
struct Scope {
    style: Style,
    values: Rc<Values>,
}

impl Scope {
    /// Sets a value. Shared values are copied before they change.
    fn set(&mut self, name: String, value: String, work: &mut Work, at: &Bit) -> Result<(), Fault> {
        let shared = Rc::strong_count(&self.values) > 1;
        let held = self.values.iter().filter(|_| shared);
        let held: usize = held.map(|(k, v)| k.len() + v.len() + 16).sum();
        let cost = 16 + name.len() + value.len() + held;
        work.spend(cost, || at.place())?;
        Rc::make_mut(&mut self.values).insert(name, value);
        Ok(())
    }
}

/// The head of a loop.
struct Head {
    names: Vec<String>,
    options: Option<Bit>,
    list: Bit,
}

pub(super) struct Machine<'m> {
    pub(super) measure: Measure<'m>,
    pub(super) work: Work,
    pub(super) items: Vec<Item>,
    pub(super) nodes: BTreeMap<String, Frame>,
    pub(super) colors: BTreeMap<String, Hue>,
    /// What `\xdef` and `\gdef` set, for the scopes around them too.
    pub(super) exported: Vec<(String, String)>,
    /// How many items stand on the layer behind.
    pub(super) behind: usize,
    /// How many places, options and nodes are being read within each other.
    pub(super) nested: usize,
    pub(super) left_out: Vec<NotationError>,
    /// The places that are named already: a loop comes to them again and again.
    pub(super) known: BTreeSet<(usize, usize)>,
}

impl Machine<'_> {
    /// Reads something that can lie within itself.
    pub(super) fn deeper<T>(
        &mut self,
        bit: &Bit,
        read: impl FnOnce(&mut Self) -> Result<T, Fault>,
    ) -> Result<T, Fault> {
        self.nested += 1;
        let out = if self.nested > NESTED {
            Err(Fault::ends(bit.place(), DEEP))
        } else {
            read(self)
        };
        self.nested -= 1;
        out
    }

    /// Names what is left out. What ends the drawing comes back.
    pub(super) fn leave_out(&mut self, fault: Fault) -> Result<(), Fault> {
        if fault.ends {
            return Err(fault);
        }
        let Range { start, end } = fault.error.at;
        if self.left_out.len() < MOST_LEFT_OUT && self.known.insert((start, end)) {
            self.left_out.push(fault.error);
        }
        Ok(())
    }

    /// Runs a picture, or the first one of a document with what is defined before it.
    pub(super) fn all(&mut self, code: &Bit) -> Result<(), Fault> {
        let mut scope = Scope {
            style: Style::new(),
            values: Rc::default(),
        };
        let Some(picture) = code.text().find(PICTURE) else {
            return self.block(code, &mut scope, 0);
        };
        let before = code.part(0..picture);
        let mut walk = Walk::new(before);
        while let Some(at) = walk.rest().find('\\') {
            walk.at += at;
            let name = letters(&walk.rest()[1..]).to_owned();
            let defines = matches!(
                name.as_str(),
                "tikzset"
                    | "tikzstyle"
                    | "def"
                    | "newcommand"
                    | "renewcommand"
                    | "definecolor"
                    | "colorlet"
                    | "pgfmathsetmacro"
                    | "pgfmathtruncatemacro"
            );
            if defines {
                // What a document says elsewhere must not stop its picture.
                match self.command(&mut walk, &mut scope, 0) {
                    Err(fault) if fault.error.words == super::TOO_MUCH => return Err(fault),
                    Err(fault) => self.leave_out(Fault {
                        ends: false,
                        ..fault
                    })?,
                    Ok(()) => {}
                }
            } else {
                let behind = walk.at + 1 + name.len();
                walk.at = if name.is_empty() {
                    next(walk.bit.text(), behind)
                } else {
                    behind
                };
            }
        }
        let mut walk = Walk::new(code.part(picture..code.text().len()));
        self.command(&mut walk, &mut scope, 0)?;
        // What comes behind the picture is often the rest of a document, but may be meant for it.
        let more = [PICTURE, "\\draw", "\\node", "\\fill", "\\path", "\\foreach"];
        let found = more
            .iter()
            .filter_map(|word| Some((walk.rest().find(word)?, word.len())));
        if let Some((at, long)) = found.min() {
            let begin = walk.at + at;
            let place = walk.bit.place_of(begin..begin + long);
            self.leave_out(Fault::new(place, SECOND))?;
        }
        Ok(())
    }

    fn block(&mut self, bit: &Bit, scope: &mut Scope, depth: usize) -> Result<(), Fault> {
        if depth > DEEPEST {
            return Err(Fault::ends(bit.place(), DEEP));
        }
        self.work.spend(bit.text().len() + 1, || bit.place())?;
        let mut walk = Walk::new(bit.clone());
        while let Some(sign) = walk.peek() {
            match sign {
                '\\' => {
                    let begin = walk.at;
                    if let Err(fault) = self.command(&mut walk, scope, depth) {
                        self.leave_out(fault)?;
                    }
                    debug_assert!(walk.at > begin);
                }
                ';' => walk.at += 1,
                '{' => {
                    if let Some(inside) = walk.group('{')? {
                        let mark = self.exported.len();
                        self.block(&inside, &mut scope.clone(), depth + 1)?;
                        self.import(scope, mark, &inside)?;
                    }
                }
                _ => {
                    let long = walk.rest().find(['\\', '{']);
                    let long = long.unwrap_or(walk.rest().len());
                    let stray = walk.bit.part(walk.at..walk.at + long).trim();
                    let ends = stray.text().starts_with(['}', ']']);
                    walk.at += long;
                    self.leave_out(Fault {
                        ends,
                        ..Fault::new(stray.place(), STRAY)
                    })?;
                }
            }
        }
        Ok(())
    }

    /// Takes the command that comes next, at least its name.
    fn command(&mut self, walk: &mut Walk, scope: &mut Scope, depth: usize) -> Result<(), Fault> {
        let here = walk.here();
        let name = letters(&walk.rest()[1..]).to_owned();
        walk.at += 1 + name.len();
        match name.as_str() {
            "draw" | "fill" | "filldraw" | "path" | "node" | "coordinate" | "shade"
            | "shadedraw" | "pattern" => {
                let path = statement(walk)?;
                let path = path.filled(&scope.values, &mut self.work)?;
                let mut style = scope.style.clone();
                if matches!(name.as_str(), "draw" | "filldraw" | "shadedraw") {
                    style.draw = Some(None);
                }
                if !matches!(name.as_str(), "draw" | "path" | "node" | "coordinate") {
                    style.fill = Some(None);
                }
                let first = matches!(name.as_str(), "node" | "coordinate");
                self.path(&path, style, first.then_some(name.as_str()))
            }
            "clip" | "matrix" | "graph" | "pic" | "calendar" | "spy" | "datavisualization" => {
                statement(walk)?;
                Err(Fault::new(here, COMMAND))
            }
            "useasboundingbox" => statement(walk).map(|_| ()),
            "foreach" => self.repeat(walk, scope, depth),
            "begin" => self.surrounding(walk, scope, depth),
            "end" => Err(Fault::ends(here, "Nothing begins this environment.")),
            "tikz" => {
                let mut own = scope.clone();
                if let Some(options) = walk.group('[')? {
                    self.options(&mut own, &options)?;
                }
                let body = body(walk, depth)?;
                let mark = self.exported.len();
                self.block(&body, &mut own, depth + 1)?;
                self.import(scope, mark, &body)
            }
            "tikzset" => {
                let options = walk.group('{')?.ok_or_else(|| walk.wrong(COMMAND))?;
                self.options(scope, &options)
            }
            "tikzstyle" => {
                let name = walk.group('{')?.ok_or_else(|| walk.wrong(COMMAND))?;
                let more = walk.takes("+");
                walk.takes("=");
                let options = walk.group('[')?.ok_or_else(|| walk.wrong(COMMAND))?;
                let options = options.filled(&scope.values, &mut self.work)?;
                let name = name.text().trim().to_owned();
                self.define(&mut scope.style, &name, options, more)
            }
            "definecolor" | "colorlet" => {
                let mut parts = Vec::new();
                while let Some(part) = walk.group('{')? {
                    parts.push(part.filled(&scope.values, &mut self.work)?);
                }
                self.define_color(&parts)
            }
            "def"
            | "newcommand"
            | "renewcommand"
            | "providecommand"
            | "pgfmathsetmacro"
            | "pgfmathtruncatemacro"
            | "pgfmathsetlengthmacro"
            | "let"
            | "edef"
            | "gdef"
            | "xdef" => self.macro_of(walk, scope, &name),
            _ if scope.values.contains_key(&name) => {
                let own = walk.bit.part(walk.at - name.len() - 1..walk.at);
                let own = own.filled(&scope.values, &mut self.work)?;
                self.block(&own, scope, depth + 1)
            }
            // They say nothing about the picture.
            "usetikzlibrary" | "usepackage" | "documentclass" | "pagestyle" | "centering"
            | "caption" | "label" | "small" | "footnotesize" | "scriptsize" | "large"
            | "noindent" | "hspace" | "vspace" | "hfill" | "tikzexternalize" | "pgfplotsset"
            | "par" | "pgfdeclarelayer" | "pgfsetlayers" => arguments(walk),
            "" => {
                walk.at = next(walk.bit.text(), walk.at);
                Err(Fault::new(here, STRAY))
            }
            _ => {
                arguments(walk)?;
                // The rest of a path that begins with an unknown command.
                while walk.peek().is_some_and(|c| !matches!(c, '\\' | '}' | ';')) {
                    let rest = walk.rest();
                    walk.at += rest.find(['\\', ';', '{', '}']).unwrap_or(rest.len());
                    arguments(walk)?;
                }
                Err(Fault::new(here, COMMAND))
            }
        }
    }

    /// Takes what an inner scope set for all.
    fn import(&mut self, scope: &mut Scope, mark: usize, bit: &Bit) -> Result<(), Fault> {
        for (name, value) in &self.exported[mark..] {
            scope.set(name.clone(), value.clone(), &mut self.work, bit)?;
        }
        Ok(())
    }

    fn options(&mut self, scope: &mut Scope, options: &Bit) -> Result<(), Fault> {
        let options = options.filled(&scope.values, &mut self.work)?;
        self.apply(&mut scope.style, &options, 0)
    }

    /// `\begin{..}` up to its `\end{..}`.
    fn surrounding(
        &mut self,
        walk: &mut Walk,
        scope: &mut Scope,
        depth: usize,
    ) -> Result<(), Fault> {
        let name = walk.group('{')?.ok_or_else(|| walk.wrong(COMMAND))?;
        let place = name.place();
        let (begins, ends) = (
            format!("\\begin{{{}}}", name.text()),
            format!("\\end{{{}}}", name.text()),
        );
        self.work.spend(walk.rest().len(), || place.clone())?;
        let (mut at, mut open) = (walk.at, 1_usize);
        let end = loop {
            let text = &walk.bit.text()[at..];
            let found = text.find('\\');
            let found = found.ok_or_else(|| Fault::ends(place.clone(), NO_END))?;
            let rest = &text[found..];
            at += found;
            if rest.starts_with(&begins) {
                open += 1;
            } else if rest.starts_with(&ends) {
                open -= 1;
                if open == 0 {
                    break at;
                }
            }
            // A backslash behind a backslash begins no command.
            at = next(walk.bit.text(), at + 1);
        };
        let mut inside = Walk::new(walk.bit.part(walk.at..end));
        walk.at = end + ends.len();
        let mut own = scope.clone();
        let (mark, first, mut behind) = (self.exported.len(), self.items.len(), false);
        match name.text().trim() {
            kind @ ("tikzpicture" | "scope") => {
                let every = if kind == "scope" {
                    "every scope"
                } else {
                    "every picture"
                };
                self.apply_named(&mut own.style, every, 0)?;
                if let Some(options) = inside.group('[')? {
                    self.options(&mut own, &options)?;
                }
            }
            "pgfonlayer" => {
                let layer = inside.group('{')?;
                let layer = layer.ok_or_else(|| inside.wrong(LAYER))?;
                match layer.text().trim() {
                    "background" => behind = true,
                    "main" => {}
                    _ => self.leave_out(Fault::new(layer.place(), LAYER))?,
                }
            }
            "document" | "figure" | "center" => arguments(&mut inside)?,
            _ => return Err(Fault::new(place, SURROUNDING)),
        }
        let inside = inside.bit.part(inside.at..inside.bit.text().len());
        self.block(&inside, &mut own, depth + 1)?;
        if behind {
            // It stands behind all that is drawn, but before what is there already.
            let count = self.items.len() - first;
            self.work.spend(self.items.len(), || inside.place())?;
            self.items[self.behind..].rotate_right(count);
            self.behind += count;
        }
        self.import(scope, mark, &inside)
    }

    /// `\def\r{2}`, `\newcommand{\r}{2}` and `\pgfmathsetmacro{\r}{1+1}`.
    fn macro_of(&mut self, walk: &mut Walk, scope: &mut Scope, how: &str) -> Result<(), Fault> {
        let place = walk.here();
        let wrong = || Fault::new(place.clone(), MACRO);
        let name = match walk.group('{')? {
            Some(name) => name.trim().text().to_owned(),
            None if walk.takes("\\") => {
                let name = format!("\\{}", walk.word());
                walk.at += name.len() - 1;
                name
            }
            None => return Err(wrong()),
        };
        let name = name.strip_prefix('\\').map(str::to_owned);
        let name = name.filter(|n| !n.is_empty() && letters(n).len() == n.len());
        let values = walk.peek() != Some('{');
        if values {
            arguments(walk)?;
            return Err(wrong());
        }
        let value = walk.group('{')?.ok_or_else(wrong)?;
        let name = name.ok_or_else(wrong)?;
        if value.text().contains('#') {
            return Err(wrong());
        }
        // As in TeX, the macros within a macro get their values where it is used.
        let late = !matches!(how, "edef" | "xdef") && !how.starts_with("pgfmath");
        let value = if late {
            value
        } else {
            value.filled(&scope.values, &mut self.work)?
        };
        let text = match how {
            "pgfmathsetmacro" => calc::written(self.number(&value)?),
            "pgfmathtruncatemacro" => calc::written(self.number(&value)?.trunc()),
            "pgfmathsetlengthmacro" => {
                format!("{}pt", calc::written(self.long(&value, SIZE)? / SIZE))
            }
            _ => value.text().to_owned(),
        };
        if matches!(how, "gdef" | "xdef") {
            self.work
                .spend(name.len() + text.len() + 16, || value.place())?;
            self.exported.push((name.clone(), text.clone()));
        }
        scope.set(name, text, &mut self.work, &value)
    }

    fn repeat(&mut self, walk: &mut Walk, outer: &mut Scope, depth: usize) -> Result<(), Fault> {
        let Head {
            names,
            options,
            list,
        } = head(walk)?;
        let body = body(walk, depth)?;
        let list = list.filled(&outer.values, &mut self.work)?.bare();
        let all = self.values_of(&list)?;
        for (count, own) in all.into_iter().enumerate() {
            self.work.spend(100, || list.place())?;
            let mark = self.exported.len();
            let mut scope = outer.clone();
            let mut parts = own.split('/').map(str::trim);
            let mut last = "";
            for name in &names {
                last = parts.next().unwrap_or(last);
                let value = last.strip_prefix('{').and_then(|v| v.strip_suffix('}'));
                let value = value.unwrap_or(last).to_owned();
                scope.set(name.clone(), value, &mut self.work, &list)?;
            }
            if let Some(options) = &options {
                for option in options.split(',') {
                    if let Err(fault) = self.counted(&option.trim(), count, &mut scope) {
                        self.leave_out(fault)?;
                    }
                }
            }
            self.block(&body, &mut scope, depth + 1)?;
            self.import(outer, mark, &list)?;
        }
        Ok(())
    }

    /// `count=\i from 0` and `evaluate=\x as \y using \x*2` of a loop.
    fn counted(&mut self, option: &Bit, count: usize, scope: &mut Scope) -> Result<(), Fault> {
        if option.is_empty() {
            return Ok(());
        }
        let wrong = || Fault::new(option.place(), LOOP);
        let (key, value) = option.cut("=").ok_or_else(wrong)?;
        let value = value.bare();
        let name_of = |bit: &Bit| bit.text().trim().strip_prefix('\\').map(str::to_owned);
        match key.text().trim() {
            "count" => {
                let (name, from) = match value.cut(" from ") {
                    Some((name, from)) => (name, self.number(&from)?),
                    None => (value, 1.0),
                };
                let name = name_of(&name).ok_or_else(wrong)?;
                scope.set(
                    name,
                    calc::written(from + count as f64),
                    &mut self.work,
                    option,
                )?;
            }
            "evaluate" => {
                let (from, rest) = match value.cut(" as ") {
                    Some((from, rest)) => (from, rest),
                    None => (value.clone(), value.clone()),
                };
                let (name, how) = rest.cut(" using ").unwrap_or((rest, from));
                let how = how.filled(&scope.values, &mut self.work)?;
                let number = self.number(&how)?;
                let name = name_of(&name).ok_or_else(wrong)?;
                scope.set(name, calc::written(number), &mut self.work, option)?;
            }
            _ => return Err(wrong()),
        }
        Ok(())
    }

    /// The values of a list, with those that `...` stands for.
    fn values_of(&mut self, list: &Bit) -> Result<Vec<String>, Fault> {
        let parts: Vec<Bit> = list.split(',').iter().map(Bit::trim).collect();
        let mut out: Vec<String> = Vec::new();
        // The value behind the dots comes only if a step leads there.
        let mut dots = false;
        for (at, part) in parts.iter().enumerate() {
            self.work.spend(part.text().len() + 1, || part.place())?;
            if part.text() != "..." && std::mem::take(&mut dots) {
                continue;
            }
            if part.text() != "..." {
                if !(part.is_empty() && parts.len() == 1) {
                    out.push(part.text().to_owned());
                }
                continue;
            }
            dots = true;
            let wrong = || Fault::new(part.place(), LOOP);
            let end = parts.get(at + 1).ok_or_else(wrong)?;
            let last = out.last().ok_or_else(wrong)?;
            let one = |text: &str| {
                let mut letters = text.chars();
                let letter = letters.next().filter(char::is_ascii_alphabetic)?;
                letters.next().is_none().then_some(letter)
            };
            if let (Some(a), Some(b)) = (one(last), one(end.text())) {
                // Two letters before the dots say how large a step is.
                let before = (at >= 2).then(|| one(parts[at - 2].text())).flatten();
                let step = before
                    .map_or(1, |own| u32::from(own).abs_diff(a.into()))
                    .max(1);
                let step = usize::try_from(step).unwrap_or(1);
                let between: Vec<char> = if a < b {
                    (a..=b).step_by(step).skip(1).collect()
                } else {
                    (b..=a).rev().step_by(step).skip(1).collect()
                };
                out.extend(between.into_iter().map(String::from));
                continue;
            }
            let (own, b) = (end.text().to_owned(), self.number(&end.bare())?);
            let read = |text: &str| calc::plain(text).map_err(|_| wrong());
            let a = read(last)?;
            // Two values before the dots say how large a step is.
            let before = (at >= 2 && parts[at - 2].text() != "...").then(|| &out[out.len() - 2]);
            let step = match before {
                Some(before) => a - read(before)?,
                None => (b - a).signum(),
            };
            if a == b {
                continue;
            }
            let count = ((b - a) / step + 1e-6).floor();
            if step == 0.0 || !count.is_finite() {
                return Err(wrong());
            }
            let count = count.max(0.0) as usize;
            self.work.spend(count.saturating_mul(8), || part.place())?;
            let mut more: Vec<_> = (1..=count)
                .map(|n| calc::written(a + step * n as f64))
                .collect();
            if let Some(more) = more.last_mut()
                && calc::plain(more) == Ok(b)
            {
                *more = own;
            }
            out.extend(more);
        }
        Ok(out)
    }
}

/// The text of a path up to its semicolon, which is taken too.
fn statement(walk: &mut Walk) -> Result<Bit, Fault> {
    let (mut depth, mut escaped) = (0_usize, false);
    let place = {
        let at = walk.at;
        walk.bit.place_of(at..at)
    };
    for (at, c) in walk.rest().char_indices() {
        if std::mem::take(&mut escaped) {
            continue;
        }
        match c {
            '\\' => escaped = true,
            '{' => depth += 1,
            '}' if depth == 0 => break,
            '}' => depth -= 1,
            ';' if depth == 0 => {
                let own = walk.bit.part(walk.at..walk.at + at);
                walk.at += at + 1;
                return Ok(own);
            }
            _ => {}
        }
    }
    Err(Fault::ends(place, SEMICOLON))
}

/// The variables, options and values of a loop.
fn head(walk: &mut Walk) -> Result<Head, Fault> {
    let mut names = Vec::new();
    while walk.takes("\\") {
        let name = walk.word().to_owned();
        walk.at += name.len();
        names.push(name);
        if !walk.takes("/") {
            break;
        }
    }
    let options = walk.group('[')?;
    if names.iter().any(String::is_empty) || names.is_empty() || !walk.takes_word("in") {
        let here = walk.here();
        return Err(Fault::ends(here, LOOP));
    }
    let list = if let Some(list) = walk.group('{')? {
        list
    } else {
        // The name of a macro that holds the list.
        let here = walk.here();
        if !walk.rest().starts_with('\\') {
            return Err(Fault::ends(here, LOOP));
        }
        let long = 1 + letters(&walk.rest()[1..]).len();
        walk.at += long;
        walk.bit.part(walk.at - long..walk.at)
    };
    Ok(Head {
        names,
        options,
        list,
    })
}

/// What a loop repeats: a group, another loop or one path.
fn body(walk: &mut Walk, depth: usize) -> Result<Bit, Fault> {
    if depth > DEEPEST {
        let here = walk.here();
        return Err(Fault::ends(here, DEEP));
    }
    if let Some(body) = walk.group('{')? {
        return Ok(body);
    }
    walk.skip();
    let begin = walk.at;
    if walk.takes("\\foreach") {
        head(walk)?;
        body(walk, depth + 1)?;
    } else {
        statement(walk)?;
    }
    Ok(walk.bit.part(begin..walk.at))
}

/// Skips the brackets behind a command.
fn arguments(walk: &mut Walk) -> Result<(), Fault> {
    while walk.group('[')?.is_some() || walk.group('{')?.is_some() {}
    Ok(())
}
