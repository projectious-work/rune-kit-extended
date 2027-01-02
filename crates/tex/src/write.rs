//! The log, the files that `\write` fills and those that `\read` reads.

use crate::engine::Machine;
use crate::host::{Run, Stop};
use crate::param::at;
use crate::token::Tokens;

/// The most errors before TeX gives up.
const MOST_ERRORS: u32 = 100;

/// A file of `\openin`.
pub(crate) struct InFile {
    pub name: String,
    /// Read with the first `\read`, since most files are only opened to see whether they are there.
    pub content: Option<Vec<u8>>,
    pub at: usize,
}

/// Everything that is read or written by number.
#[derive(Default)]
pub(crate) struct Streams {
    pub log: String,
    pub errors: Vec<String>,
    /// Errors since the last one that counted anew.
    pub count: u32,
    pub written: usize,
    pub output: [Option<(String, Vec<u8>)>; 16],
    pub input: [Option<InFile>; 16],
}

/// Where a text goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Log,
    File(usize),
}

/// A sign as the log shows it: control signs as `^^M`.
pub(crate) fn push_visible(sign: char, out: &mut String) {
    let code = u32::from(sign);
    if code < 32 || code == 127 {
        out.push_str("^^");
        out.extend(char::from_u32(code ^ 64));
    } else {
        out.push(sign);
    }
}

impl Machine<'_> {
    /// One sign for the log, where `\newlinechar` ends the line.
    pub fn push_sign(&self, sign: char, out: &mut String) {
        let newline = self.values.int(at::NEWLINECHAR);
        if i64::from(u32::from(sign)) == i64::from(newline) {
            out.push('\n');
        } else if self.bytes && matches!(sign, '\t' | '\n' | '\u{B}') {
            // pdfTeX takes these three as they are when it runs LaTeX.
            out.push(sign);
        } else {
            push_visible(sign, out);
        }
    }

    /// A text with the signs of control made visible and `\newlinechar` as the end of a line.
    pub fn printed(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            self.push_sign(c, &mut out);
        }
        out
    }

    fn count_output(&mut self, bytes: usize) -> Run<()> {
        self.streams.written += bytes;
        if self.streams.written > self.limits.output {
            return Err(Stop::Limit("output"));
        }
        Ok(())
    }

    /// Writes to the log; the text is as it should look.
    pub fn log(&mut self, text: &str) -> Run<()> {
        self.count_output(text.len())?;
        self.streams.log.push_str(text);
        Ok(())
    }

    /// Writes to the log at the beginning of a line.
    pub fn log_line(&mut self, text: &str) -> Run<()> {
        if !self.streams.log.is_empty() && !self.streams.log.ends_with('\n') {
            self.streams.log.push('\n');
        }
        self.log(text)
    }

    /// `\message`
    pub fn message(&mut self, tokens: &Tokens) -> Run<()> {
        let text = self.printed(&self.list_text(tokens));
        if !self.streams.log.is_empty() && !self.streams.log.ends_with(['\n', ' ', '(']) {
            self.streams.log.push(' ');
        }
        self.log(&text)
    }

    /// Writes a line of `\write`.
    pub fn write_line(&mut self, target: Target, text: &str) -> Run<()> {
        let text = self.printed(text);
        if let Target::File(n) = target {
            self.count_output(text.len() + 1)?;
            if let Some(Some((_, content))) = self.streams.output.get_mut(n) {
                if self.bytes {
                    content.extend(crate::pdf::bytes_of(&text));
                } else {
                    content.extend(text.as_bytes());
                }
                content.push(b'\n');
                return Ok(());
            }
        }
        self.log_line(&text)?;
        self.log("\n")
    }

    /// `\closeout`: hands the file to the program around the engine.
    pub fn close_output(&mut self, n: usize) {
        if let Some((name, content)) = self.streams.output.get_mut(n).and_then(Option::take) {
            self.host.write(&name, &content);
        }
    }

    /// Reports a mistake of the document and goes on.
    pub fn error(&mut self, message: &str) -> Run<()> {
        let number = self.log_message(message)?;
        self.streams.errors.push(format!("{number}: {message}"));
        self.streams.count += 1;
        if self.streams.count >= MOST_ERRORS {
            return Err(Stop::Fatal("more than 100 errors".to_string()));
        }
        Ok(())
    }

    /// Writes a message with the place in the document; gives its line.
    pub fn log_message(&mut self, message: &str) -> Run<i32> {
        let mut text = format!("! {message}.\n");
        let mut number = 0;
        if let Some(file) = self.input.file() {
            number = file.number;
            let (read, rest) = file.line.split_at(file.place.min(file.line.len()));
            let read: String = read.iter().filter(|c| !c.is_control()).collect();
            let rest: String = rest.iter().filter(|c| !c.is_control()).collect();
            let start = format!("l.{number} {read}");
            let indent = " ".repeat(start.chars().count());
            text.push_str(&format!("{start}\n{indent}{rest}\n"));
        }
        self.log_line(&text)?;
        Ok(number)
    }
}
