//! Tokens, the names of control sequences, and lists of tokens.

use std::collections::HashMap;
use std::rc::Rc;

/// The kinds of signs (category codes), as `\catcode` counts them.
pub(crate) mod cat {
    pub const ESCAPE: u8 = 0;
    pub const BEGIN: u8 = 1;
    pub const END: u8 = 2;
    pub const MATH: u8 = 3;
    pub const TAB: u8 = 4;
    /// The end of a line; in the text of a macro, the place of an argument.
    pub const LINE_END: u8 = 5;
    pub const OUT_PARAM: u8 = 5;
    pub const PARAM: u8 = 6;
    pub const SUP: u8 = 7;
    pub const SUB: u8 = 8;
    pub const IGNORE: u8 = 9;
    pub const SPACE: u8 = 10;
    pub const LETTER: u8 = 11;
    pub const OTHER: u8 = 12;
    /// An active sign; in the pattern of a macro, an argument.
    pub const ACTIVE: u8 = 13;
    pub const MATCH: u8 = 13;
    pub const COMMENT: u8 = 14;
    /// In the pattern of a macro, its end.
    pub const INVALID: u8 = 15;
}

/// One token: a sign with its kind, or a control sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Token(u32);

const CONTROL: u32 = 0x8000_0000;

impl Token {
    pub const SPACE: Token = Token::sign(cat::SPACE, ' ');

    pub const fn sign(cat: u8, sign: char) -> Token {
        Token((cat as u32) << 24 | sign as u32)
    }

    /// The place of argument `n` in the text of a macro.
    pub const fn param(n: u8) -> Token {
        Token((cat::OUT_PARAM as u32) << 24 | n as u32)
    }

    pub const fn control(id: Cs) -> Token {
        Token(CONTROL | id.0)
    }

    pub fn as_control(self) -> Option<Cs> {
        (self.0 & CONTROL != 0).then_some(Cs(self.0 & !CONTROL))
    }

    /// The kind and the sign, if it is no control sequence.
    pub fn as_sign(self) -> Option<(u8, char)> {
        if self.0 & CONTROL != 0 {
            return None;
        }
        let kind = u8::try_from(self.0 >> 24).ok()?;
        Some((kind, char::from_u32(self.0 & 0x00FF_FFFF)?))
    }

    pub fn is_other(self, sign: char) -> bool {
        self == Token::sign(cat::OTHER, sign)
    }

    pub fn has_cat(self, kind: u8) -> bool {
        self.as_sign().is_some_and(|(k, _)| k == kind)
    }
}

/// A list of tokens that several places may share.
pub(crate) type Tokens = Rc<[Token]>;

/// The number of a control sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Cs(pub u32);

/// The control sequences that the engine puts into the text itself. No document can change them.
pub(crate) mod frozen {
    use super::Cs;
    pub const NULL: Cs = Cs(0);
    pub const RELAX: Cs = Cs(1);
    pub const DONT_EXPAND: Cs = Cs(2);
    pub const PAR: Cs = Cs(3);
    pub const INACCESSIBLE: Cs = Cs(4);
    pub const FI: Cs = Cs(5);
    pub const END_WRITE: Cs = Cs(6);
    pub const END_GROUP: Cs = Cs(7);
    pub const CR: Cs = Cs(8);
    pub const END_TEMPLATE: Cs = Cs(9);
    pub const END_CELL: Cs = Cs(10);
    pub const RIGHT: Cs = Cs(11);
    pub const COUNT: u32 = 12;
}

/// What a control sequence is called.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Name {
    Active(char),
    Word(Rc<str>),
    Frozen(u32),
    /// The name that the engine gives a font, which no document can write.
    Font(Rc<str>),
}

/// All names that were ever used.
pub(crate) struct Names {
    pub list: Vec<Name>,
    pub numbers: HashMap<Name, Cs>,
}

impl Names {
    pub fn new() -> Names {
        let mut names = Names {
            list: Vec::new(),
            numbers: HashMap::new(),
        };
        for n in 0..frozen::COUNT {
            names.list.push(Name::Frozen(n));
        }
        // The name without letters and `\par` are names that a document can write.
        for (cs, word) in [(frozen::NULL, ""), (frozen::PAR, "par")] {
            let name = Name::Word(Rc::from(word));
            names.list[cs.0 as usize] = name.clone();
            names.numbers.insert(name, cs);
        }
        names
    }

    /// The names of a stored state; nothing if they cannot be right.
    pub fn from_list(list: Vec<Name>) -> Option<Names> {
        let fixed = Names::new().list;
        if list.len() >= CONTROL as usize || !list.starts_with(&fixed) {
            return None;
        }
        let mut numbers = HashMap::with_capacity(list.len());
        for (n, name) in (0..).zip(&list) {
            if matches!(name, Name::Word(_) | Name::Active(_)) {
                numbers.insert(name.clone(), Cs(n));
            }
        }
        Some(Names { list, numbers })
    }

    fn number(&mut self, name: Name) -> Cs {
        if let Some(cs) = self.numbers.get(&name) {
            return *cs;
        }
        let cs = Cs(u32::try_from(self.list.len()).unwrap_or(u32::MAX >> 1));
        self.list.push(name.clone());
        self.numbers.insert(name, cs);
        cs
    }

    pub fn active(&mut self, sign: char) -> Cs {
        self.number(Name::Active(sign))
    }

    pub fn word(&mut self, word: &str) -> Cs {
        self.number(Name::Word(Rc::from(word)))
    }

    /// A new name for a font.
    pub fn frozen(&mut self, word: &str) -> Cs {
        let cs = Cs(u32::try_from(self.list.len()).unwrap_or(u32::MAX >> 1));
        self.list.push(Name::Font(Rc::from(word)));
        cs
    }

    /// The number of a word that was used before.
    pub fn find(&self, word: &str) -> Option<Cs> {
        self.numbers.get(&Name::Word(Rc::from(word))).copied()
    }

    pub fn get(&self, cs: Cs) -> Option<&Name> {
        self.list.get(cs.0 as usize)
    }
}

impl Name {
    /// The sign of an active one, or of a word of one letter.
    pub fn single(&self) -> Option<char> {
        match self {
            Name::Active(c) => Some(*c),
            Name::Word(w) => {
                let mut signs = w.chars();
                signs.next().filter(|_| signs.next().is_none())
            }
            Name::Frozen(_) | Name::Font(_) => None,
        }
    }
}
