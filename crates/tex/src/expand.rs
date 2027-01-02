//! Replaces macros and commands such as `\the` by the tokens they stand for.

use crate::engine::Machine;
use crate::host::{Run, Stop};
use crate::input::{LongState, Status};
use crate::meaning::{Macro, Meaning};
use crate::param::at;
use crate::pdf;
use crate::prim::{Prim, find_prim};
use crate::regex::Regex;
use crate::show::text_tokens;
use crate::token::{Cs, Name, Token, Tokens, cat, frozen};
use std::rc::Rc;

/// One argument of a macro that is being read.
enum Argument {
    Done(Tokens),
    /// The call is over: a mistake was reported.
    Broken,
}

impl Machine<'_> {
    /// Expands the token that was read last.
    pub fn expand(&mut self) -> Run<()> {
        if self.nested >= self.limits.nested {
            return Err(Stop::Limit("expansions in each other"));
        }
        self.nested += 1;
        let about = self.about;
        let result = self.expand_now();
        self.about = about;
        self.nested -= 1;
        result
    }

    fn expand_now(&mut self) -> Run<()> {
        if self.values.int(at::TRACINGCOMMANDS) > 1 && !matches!(self.now, Meaning::Macro(_)) {
            self.trace_command()?;
        }
        match self.now.clone() {
            Meaning::Macro(m) => self.call(&m),
            Meaning::Prim(p) if p.is_condition() => self.condition(p, false),
            Meaning::Prim(p) => self.expand_prim(p),
            Meaning::EndTemplate => self.back(Token::control(frozen::END_CELL)),
            _ => self.error("Undefined control sequence"),
        }
    }

    fn expand_prim(&mut self, prim: Prim) -> Run<()> {
        match prim {
            Prim::ExpandAfter => {
                self.next()?;
                let first = self.tok;
                self.next()?;
                if self.now.is_expandable() {
                    self.expand()?;
                } else {
                    self.back_input()?;
                }
                self.tok = first;
                self.back_input()
            }
            Prim::NoExpand => {
                let status = std::mem::replace(&mut self.status, Status::Normal);
                self.next()?;
                self.status = status;
                if self.tok.as_control().is_some() {
                    return self.back_blocked(self.tok);
                }
                self.back_input()
            }
            Prim::CsName => {
                let Some(name) = self.scan_name()? else {
                    return Ok(());
                };
                let cs = self.names.word(&name);
                if self.values.cs(cs) == Meaning::Undefined {
                    self.values.set_cs(cs, Meaning::Prim(Prim::Relax), false);
                }
                self.back(Token::control(cs))
            }
            Prim::Fi | Prim::Else | Prim::Or => self.end_part(prim),
            Prim::Unless => {
                self.next()?;
                if let Meaning::Prim(p) = self.now
                    && p.is_condition()
                    && p != Prim::IfCase
                {
                    return self.condition(p, true);
                }
                let escape = self.escape();
                let what = self.meaning_text(&self.now, false);
                self.error(&format!("You can't use `{escape}unless' before `{what}'"))?;
                self.back_input()
            }
            Prim::The | Prim::Unexpanded | Prim::Detokenize => {
                let tokens = self.the_tokens(prim)?;
                self.push_list(tokens)
            }
            Prim::Expanded => {
                let tokens = self.scan_text(true)?;
                self.push_list(tokens)
            }
            Prim::PdfPrimitive => {
                let status = std::mem::replace(&mut self.status, Status::Normal);
                self.next()?;
                self.status = status;
                match self.named_prim() {
                    Some(own) => {
                        let cs = self.names.frozen(own.name());
                        self.values.set_cs(cs, Meaning::Prim(own), true);
                        self.back(Token::control(cs))
                    }
                    None => self.back_input(),
                }
            }
            Prim::Input => self.input_file(),
            Prim::EndInput => {
                if let Some(file) = self.input.file_mut() {
                    file.ends = true;
                }
                Ok(())
            }
            Prim::ScanTokens => self.read_again(),
            Prim::TopMark
            | Prim::FirstMark
            | Prim::BotMark
            | Prim::SplitFirstMark
            | Prim::SplitBotMark => self.push_mark(prim, 0),
            Prim::TopMarks
            | Prim::FirstMarks
            | Prim::BotMarks
            | Prim::SplitFirstMarks
            | Prim::SplitBotMarks => {
                let class = self.scan_register()?;
                self.push_mark(prim, class)
            }
            _ => {
                let text = self.converted(prim)?;
                self.check_length(text.len())?;
                self.push_list(text_tokens(&text))
            }
        }
    }

    /// `\scantokens`: reads a text as if it stood in a file.
    fn read_again(&mut self) -> Run<()> {
        let tokens = self.scan_text(false)?;
        let text = self.list_text(&tokens);
        let newline = self.sign_at(crate::param::at::NEWLINECHAR);
        let mut content = Vec::with_capacity(text.len());
        for (i, line) in text.split(|c| Some(c) == newline).enumerate() {
            if i > 0 {
                content.push(crate::input::LINE_END);
            }
            content.extend_from_slice(line.as_bytes());
        }
        self.push_file(content, false, false)
    }

    fn push_mark(&mut self, prim: Prim, class: u32) -> Run<()> {
        match self.mark(prim, class) {
            Some(tokens) => self.push_list(tokens),
            None => Ok(()),
        }
    }

    /// `\number`, `\string` and the others that give a text.
    fn converted(&mut self, prim: Prim) -> Run<String> {
        Ok(match prim {
            Prim::Number => self.scan_int()?.to_string(),
            Prim::RomanNumeral => roman(self.scan_int()?),
            Prim::StringOf | Prim::MeaningOf => {
                let status = std::mem::replace(&mut self.status, Status::Normal);
                self.next()?;
                self.status = status;
                if prim == Prim::MeaningOf {
                    self.meaning_text(&self.now, false)
                } else {
                    match (self.tok.as_control(), self.tok.as_sign()) {
                        (Some(cs), _) => self.cs_text(cs),
                        (_, Some((_, c))) => c.to_string(),
                        _ => String::new(),
                    }
                }
            }
            Prim::JobName => self.job.clone(),
            Prim::FontName => {
                let font = self.scan_font()?;
                self.font(font).full_name()
            }
            Prim::ETexRevision => ".6".to_string(),
            Prim::StrCmp => {
                let left = self.scan_text(true)?;
                let left = self.list_text(&left);
                let right = self.scan_text(true)?;
                let right = self.list_text(&right);
                (left.as_bytes().cmp(right.as_bytes()) as i8).to_string()
            }
            Prim::FileSize => {
                let name = self.scan_text(true)?;
                let name = self.list_text(&name);
                let size = self.host.size(&name);
                size.map_or_else(String::new, |n| n.to_string())
            }
            Prim::PdfRevision => "25".to_string(),
            p if p.is_pdf_text() => self.pdf_text(p)?,
            Prim::CreationDate => {
                let c = self.clock;
                format!(
                    "D:{:04}{:02}{:02}{:02}{:02}00Z",
                    c.year,
                    c.month,
                    c.day,
                    c.minutes / 60,
                    c.minutes % 60
                )
            }
            _ => String::new(),
        })
    }

    /// The command that the name read last had at the beginning.
    pub fn named_prim(&self) -> Option<Prim> {
        match self.names.get(self.tok.as_control()?)? {
            Name::Word(w) => find_prim(w),
            _ => None,
        }
    }

    /// `\pdfmatch`: 1 if the pattern is found, 0 if not, -1 if it is none.
    fn pdf_match(&mut self) -> Run<i32> {
        let any_case = self.keyword("icase")?;
        let mut count = 10;
        if self.keyword("subcount")? {
            count = usize::try_from(self.scan_int()?).unwrap_or(count);
        }
        let pattern = pdf::bytes_of(&self.scan_string()?);
        let text = pdf::bytes_of(&self.scan_string()?);
        let Some(regex) = Regex::new(&pattern, any_case) else {
            self.log("\npdfTeX warning: \\pdfmatch: this is no pattern\n")?;
            return Ok(-1);
        };
        let found = regex.find(&text);
        let is_found = found.is_some();
        self.pdf.matches = found
            .unwrap_or_default()
            .into_iter()
            .take(count)
            .map(|place| {
                place.map(|(from, to)| {
                    (
                        from,
                        text[from..to].iter().map(|b| char::from(*b)).collect(),
                    )
                })
            })
            .collect();
        Ok(i32::from(is_found))
    }

    /// The commands of pdfTeX that give a text.
    fn pdf_text(&mut self, prim: Prim) -> Run<String> {
        Ok(match prim {
            Prim::PdfTexBanner => {
                "This is pdfTeX, Version 3.141592653-2.6-1.40.25 (rune-kit-extended)".to_string()
            }
            Prim::PdfEscapeString => pdf::escape_string(&self.scan_string()?),
            Prim::PdfEscapeName => pdf::escape_name(&self.scan_string()?),
            Prim::PdfEscapeHex => pdf::hex(&pdf::bytes_of(&self.scan_string()?)),
            Prim::PdfUnescapeHex => pdf::from_hex(&self.scan_string()?),
            Prim::PdfMdFiveSum => {
                let file = self.keyword("file")?;
                let text = self.scan_string()?;
                if !file {
                    return Ok(pdf::hex(&pdf::md5(&pdf::bytes_of(&text))));
                }
                let content = self.host.read(&text);
                content.map_or_else(String::new, |c| pdf::hex(&pdf::md5(&c)))
            }
            Prim::PdfMatch => self.pdf_match()?.to_string(),
            Prim::PdfLastMatch => {
                let n = self.scan_int()?;
                if n < 0 {
                    self.error(&format!("Bad match number ({n})"))?;
                }
                let n = usize::try_from(n).unwrap_or(0);
                match self.pdf.matches.get(n) {
                    Some(Some((place, text))) => format!("{place}->{text}"),
                    _ => "-1->".to_string(),
                }
            }
            Prim::PdfFileDump => {
                let mut part = [0, 0];
                for (place, word) in [(0, "offset"), (1, "length")] {
                    if self.keyword(word)? {
                        part[place] = usize::try_from(self.scan_int()?).unwrap_or(0);
                    }
                }
                let name = self.scan_string()?;
                let content = self.host.read(&name).unwrap_or_default();
                let end = part[0].saturating_add(part[1]).min(content.len());
                content.get(part[0]..end).map_or_else(String::new, pdf::hex)
            }
            Prim::PdfFileModDate => {
                let name = self.scan_string()?;
                if self.host.size(&name).is_none() {
                    return Ok(String::new());
                }
                // The program around the engine does not tell when a file was changed.
                self.converted(Prim::CreationDate)?
            }
            Prim::PdfUniformDeviate => {
                let n = self.scan_int()?;
                self.uniform_deviate(n).to_string()
            }
            Prim::PdfNormalDeviate => self.normal_deviate().to_string(),
            Prim::PdfFontName | Prim::PdfFontObjNum => self.scan_font()?.to_string(),
            Prim::PdfFontSize => {
                let font = self.scan_font()?;
                format!("{}pt", crate::arith::scaled_text(self.font(font).size))
            }
            Prim::PdfInsertHt => {
                let class = self.scan_register()?;
                let height = self.values.get_box(class).map_or(0, |b| b.height);
                format!("{}pt", crate::arith::scaled_text(height))
            }
            Prim::PdfPageRef | Prim::PdfXFormName => self.scan_int()?.to_string(),
            Prim::PdfXImageBBox => {
                self.scan_int()?;
                self.scan_int()?;
                "0.0pt".to_string()
            }
            Prim::PdfColorStackInit => self.new_color_stack()?.to_string(),
            Prim::LeftMarginKern | Prim::RightMarginKern => {
                let n = self.scan_register()?;
                let b = self.values.get_box(n).filter(|b| !b.vertical);
                let Some(b) = b else {
                    self.error("pdfTeX error (marginkern): a non-empty hbox expected")?;
                    return Ok("0pt".to_string());
                };
                let size = self.margin_kern(&b, prim == Prim::LeftMarginKern);
                size.map_or("0pt".to_string(), |s| {
                    format!("{}pt", crate::arith::scaled_text(s))
                })
            }
            _ => String::new(),
        })
    }

    /// The text up to `\endcsname`; nothing if a file ended before.
    pub fn scan_name(&mut self) -> Run<Option<String>> {
        let mut name = String::new();
        self.names_open += 1;
        loop {
            self.next_expanded()?;
            match self.tok.as_sign() {
                Some((_, c)) => name.push(c),
                None => break,
            }
            if name.len() > self.limits.list {
                return Err(Stop::Limit("the length of a name"));
            }
        }
        self.names_open -= 1;
        if !self.now.is(Prim::EndCsName) {
            let escape = self.escape();
            self.error(&format!("Missing {escape}endcsname inserted"))?;
            self.back_input()?;
        }
        Ok(Some(name))
    }

    /// Reads the next token that cannot be expanded.
    pub fn next_expanded(&mut self) -> Run<()> {
        loop {
            self.next()?;
            if !self.now.is_expandable() {
                return Ok(());
            }
            self.expand()?;
        }
    }

    /// What a cell begins with: the first token that is no space. Protected macros stay as they
    /// are, because the formula of the cell has not begun yet.
    pub fn next_of_cell(&mut self) -> Run<()> {
        loop {
            self.next()?;
            let is_protected = matches!(&self.now, Meaning::Macro(m) if m.protected);
            if self.now.is_expandable() && !is_protected {
                self.expand()?;
            } else if !self.now.is_sign(cat::SPACE) {
                return Ok(());
            }
        }
    }

    pub fn next_not_space(&mut self) -> Run<()> {
        loop {
            self.next_expanded()?;
            if !self.now.is_sign(cat::SPACE) {
                return Ok(());
            }
        }
    }

    pub fn next_not_space_or_relax(&mut self) -> Run<()> {
        loop {
            self.next_expanded()?;
            if !self.now.is_sign(cat::SPACE) && (self.blocked || !self.now.is(Prim::Relax)) {
                return Ok(());
            }
        }
    }

    /// The name of a file after `\input`, `\openin` or `\openout`.
    pub fn scan_file_name(&mut self) -> Run<String> {
        self.next_not_space_or_relax()?;
        if self.now.is_sign(cat::BEGIN) {
            self.back_input()?;
            let tokens = self.scan_text(true)?;
            return Ok(self.list_text(&tokens).trim().to_string());
        }
        let mut name = String::new();
        let mut quoted = false;
        loop {
            match self.now {
                Meaning::Sign(_, '"') => quoted = !quoted,
                Meaning::Sign(cat::SPACE, _) if !quoted => break,
                Meaning::Sign(_, c) if self.tok.as_control().is_none() => name.push(c),
                _ => {
                    self.back_input()?;
                    break;
                }
            }
            self.next_expanded()?;
        }
        Ok(name)
    }

    fn input_file(&mut self) -> Run<()> {
        let name = self.scan_file_name()?;
        let found = self.find_file(&name);
        let Some((name, content)) = found else {
            self.missing(&name);
            self.error(&format!("I can't find file `{name}'"))?;
            return Err(Stop::Fatal(format!("the file {name} is missing")));
        };
        if !self.streams.log.is_empty() && !self.streams.log.ends_with(['\n', ' ']) {
            self.log(" ")?;
        }
        self.log(&format!("({name}"))?;
        self.push_file(content, true, false)
    }

    /// Looks for a file, first with `.tex` at its end.
    pub fn find_file(&mut self, name: &str) -> Option<(String, Vec<u8>)> {
        let long = format!("{name}.tex");
        if let Some(content) = self.host.read(&long) {
            return Some((long, content));
        }
        Some((name.to_string(), self.host.read(name)?))
    }

    /// Replaces a macro by its text.
    fn call(&mut self, m: &Rc<Macro>) -> Run<()> {
        let tracing = self.values.int(at::TRACINGMACROS) > 0;
        if tracing {
            let text = self.list_text(&[self.tok]) + &self.macro_text(m);
            let text = self.printed(&text);
            self.log_line(&format!("\n{text}\n"))?;
        }
        let arguments = if m.pattern.is_empty() {
            None
        } else {
            let status = std::mem::replace(&mut self.status, Status::Matching);
            self.long = if m.long {
                LongState::Long
            } else {
                LongState::Call
            };
            let name = self.tok.as_control().unwrap_or(frozen::NULL);
            self.about = name;
            let found = self.arguments(m, name)?;
            self.status = status;
            match found {
                Some(arguments) => {
                    if tracing {
                        for (n, argument) in arguments.iter().enumerate() {
                            let text = self.printed(&self.list_text(argument));
                            self.log_line(&format!("#{}<-{text}\n", n + 1))?;
                        }
                    }
                    Some(arguments)
                }
                None => return Ok(()),
            }
        };
        self.push_call(m.body.clone(), arguments)
    }

    fn arguments(&mut self, m: &Macro, name: Cs) -> Run<Option<Rc<[Tokens]>>> {
        let mut parts = m.pattern.split(|t| t.has_cat(cat::MATCH));
        for want in parts.next().unwrap_or(&[]) {
            self.next()?;
            if self.tok != *want {
                let name = self.cs_text(name);
                self.error(&format!("Use of {name} doesn't match its definition"))?;
                return Ok(None);
            }
            if want.has_cat(cat::BEGIN) {
                // The macro gives the brace back.
                self.braces = self.braces.wrapping_sub(1);
            }
        }
        let mut arguments: [Option<Tokens>; 9] = Default::default();
        let mut count = 0;
        for (end, place) in parts.zip(&mut arguments) {
            let argument = if end.is_empty() {
                self.plain_argument(name)?
            } else {
                self.argument_before(end, name)?
            };
            match argument {
                Argument::Done(tokens) => *place = Some(tokens),
                Argument::Broken => return Ok(None),
            }
            count += 1;
        }
        let take = |i: usize| arguments[i].take().unwrap_or_default();
        Ok(Some((0..count).map(take).collect()))
    }

    /// Whether the token is `\par` in an argument that must not hold it; reports it.
    fn ends_early(&mut self, name: Cs) -> Run<bool> {
        if self.tok != Token::control(frozen::PAR) || self.long == LongState::Long {
            return Ok(false);
        }
        if self.long == LongState::Call {
            self.back_input()?;
            let name = self.cs_text(name);
            self.error(&format!("Paragraph ended before {name} was complete"))?;
        }
        Ok(true)
    }

    /// A `}` where an argument should be: the argument ends with the paragraph.
    fn extra_end(&mut self, name: Cs) -> Run<()> {
        self.back_input()?;
        self.braces = self.braces.wrapping_add(1);
        self.back(Token::control(frozen::PAR))?;
        self.long = LongState::Call;
        let name = self.cs_text(name);
        self.error(&format!("Argument of {name} has an extra }}"))
    }

    /// Reads the rest of a group into `out`, with its `}`. False if it broke off.
    fn rest_of_group(&mut self, name: Cs, out: &mut Vec<Token>) -> Run<bool> {
        let mut depth = 1;
        while depth > 0 {
            self.run_through(|token, _| {
                if token.has_cat(cat::BEGIN) {
                    depth += 1;
                } else if token.has_cat(cat::END) {
                    if depth == 1 {
                        return false;
                    }
                    depth -= 1;
                }
                out.push(token);
                true
            });
            self.check_length(out.len())?;
            self.next()?;
            if self.ends_early(name)? {
                self.braces = self.braces.wrapping_sub(depth);
                return Ok(false);
            }
            if self.tok.has_cat(cat::BEGIN) {
                depth += 1;
            } else if self.tok.has_cat(cat::END) {
                depth -= 1;
            }
            out.push(self.tok);
            self.check_length(out.len())?;
        }
        Ok(true)
    }

    pub fn check_length(&self, length: usize) -> Run<()> {
        if length > self.limits.list {
            return Err(Stop::Limit("the length of a list"));
        }
        Ok(())
    }

    fn plain_argument(&mut self, name: Cs) -> Run<Argument> {
        loop {
            self.next()?;
            if self.ends_early(name)? {
                return Ok(Argument::Broken);
            }
            if self.tok.has_cat(cat::BEGIN) {
                let mut out = std::mem::take(&mut self.argument);
                out.clear();
                if !self.rest_of_group(name, &mut out)? {
                    return Ok(Argument::Broken);
                }
                out.pop();
                let tokens = Tokens::from(&out[..]);
                self.argument = out;
                return Ok(Argument::Done(tokens));
            }
            if self.tok.has_cat(cat::END) {
                self.extra_end(name)?;
            } else if !self.tok.has_cat(cat::SPACE) {
                return Ok(Argument::Done(Tokens::from([self.tok])));
            }
        }
    }

    fn argument_before(&mut self, end: &[Token], name: Cs) -> Run<Argument> {
        let mut out = std::mem::take(&mut self.argument);
        out.clear();
        // The end cannot begin within a group.
        let mut since = 0;
        let mut groups = 0_u32;
        loop {
            self.run_through(|token, _| {
                let plain = Some(&token) != end.last()
                    && !token.has_cat(cat::BEGIN)
                    && !token.has_cat(cat::END);
                if plain {
                    out.push(token);
                }
                plain
            });
            self.next()?;
            let token = self.tok;
            if Some(&token) == end.last() {
                let rest = &end[..end.len() - 1];
                if out[since..].ends_with(rest) {
                    if token.has_cat(cat::BEGIN) {
                        self.braces = self.braces.wrapping_sub(1);
                    }
                    out.truncate(out.len() - rest.len());
                    let whole = groups == 1 && since == out.len() && out[0].has_cat(cat::BEGIN);
                    if whole && self.is_one_group(&out) {
                        out.pop();
                        out.remove(0);
                    }
                    let tokens = Tokens::from(&out[..]);
                    self.argument = out;
                    return Ok(Argument::Done(tokens));
                }
            }
            if self.ends_early(name)? {
                return Ok(Argument::Broken);
            }
            if token.has_cat(cat::END) {
                self.extra_end(name)?;
                continue;
            }
            out.push(token);
            self.check_length(out.len())?;
            if token.has_cat(cat::BEGIN) {
                if !self.rest_of_group(name, &mut out)? {
                    return Ok(Argument::Broken);
                }
                since = out.len();
                groups += 1;
            }
        }
    }

    /// Whether the first brace belongs to the last one.
    fn is_one_group(&self, tokens: &[Token]) -> bool {
        let mut depth = 0_i32;
        for (i, t) in tokens.iter().enumerate() {
            if t.has_cat(cat::BEGIN) {
                depth += 1;
            } else if t.has_cat(cat::END) {
                depth -= 1;
            }
            if depth == 0 {
                return i + 1 == tokens.len();
            }
        }
        false
    }

    /// The tokens of `\the`, `\unexpanded` or `\detokenize`, which are not expanded again.
    pub fn the_tokens(&mut self, prim: Prim) -> Run<Tokens> {
        if prim == Prim::The {
            return self.the();
        }
        let tokens = self.scan_text(false)?;
        if prim == Prim::Detokenize {
            return Ok(text_tokens(&self.list_text(&tokens)));
        }
        Ok(tokens)
    }

    /// The line of the file that is read, as `\inputlineno` gives it.
    pub fn line_number(&self) -> i32 {
        self.input.file().map_or(0, |f| f.number)
    }
}

/// A number in Roman numerals; nothing for zero and below.
fn roman(mut n: i32) -> String {
    const PARTS: [(i32, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut out = String::new();
    for (value, text) in PARTS {
        while n >= value && out.len() < 100_000 {
            out.push_str(text);
            n -= value;
        }
    }
    out
}
