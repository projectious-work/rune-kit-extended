//! Addresses of people, as a user types or pastes them.

use std::fmt;

use crate::model::base::unseen::is_unseen;

/// The most bytes of one address.
pub const MAX_ADDRESS: usize = 320;

/// Someone who writes or gets a message: an address, mostly with a name.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct MailAddress {
    name: String,
    address: String,
}

impl MailAddress {
    /// An address without a name. It is kept as it is, also where it is none; see
    /// [`MailAddress::is_valid`].
    pub fn new(address: impl Into<String>) -> MailAddress {
        MailAddress {
            name: String::new(),
            address: address.into(),
        }
    }

    /// The name that goes with it. The writer of a message chooses it, so it proves nothing.
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> MailAddress {
        self.name = name.into();
        self
    }

    /// The name; empty if there is none.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The address.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// Whether a message could be sent to it; see [`is_address`].
    pub fn is_valid(&self) -> bool {
        is_address(&self.address)
    }

    /// The name, or the address where there is none.
    pub fn short(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.address
        } else {
            &self.name
        }
    }

    /// Whether the name looks like another address than the one it goes with. Such a name could make
    /// a user trust the wrong person.
    pub fn is_misleading(&self) -> bool {
        self.name.contains(['@', '＠', '﹫']) && !same(self.name.trim(), &self.address)
    }
}

impl fmt::Debug for MailAddress {
    /// Without the person, who may be confidential.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "MailAddress({} bytes)",
            self.name.len() + self.address.len()
        )
    }
}

/// The name with the address in angle brackets, as [`read_addresses`] reads it.
impl fmt::Display for MailAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.name.trim().is_empty() {
            return f.write_str(&self.address);
        }
        if self.name.contains(['"', '\\', ',', ';', '<', '>', '@']) {
            let name = self.name.replace('\\', "\\\\").replace('"', "\\\"");
            return write!(f, "\"{name}\" <{}>", self.address);
        }
        write!(f, "{} <{}>", self.name, self.address)
    }
}

/// Whether two addresses lead to the same box. Hardly any server tells upper from lower case.
pub(crate) fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Whether a text has the shape of an address: something before one `@` and the name of a computer
/// behind it. Whether the box exists only its server knows.
///
/// ```
/// # use rune_kit_extended::model::mailbox::is_address;
/// assert!(is_address("mira.vale@bakery.example"));
/// assert!(!is_address("mira.vale"));
/// assert!(!is_address("mira@vale@bakery.example"));
/// ```
pub fn is_address(text: &str) -> bool {
    let Some((own, place)) = text.split_once('@') else {
        return false;
    };
    let wrong = |c: char| {
        c.is_whitespace() || is_unseen(c) || matches!(c, '<' | '>' | '(' | ')' | ',' | ';' | '"')
    };
    let part = |label: &str| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_alphanumeric() || c == '-')
    };
    let own_fits = !own.is_empty()
        && !own.starts_with('.')
        && !own.ends_with('.')
        && !own.contains("..")
        && !own.contains(wrong);
    text.len() <= MAX_ADDRESS && own_fits && place.split('.').all(part)
}

/// Reads addresses that a user typed or pasted, separated by commas, semicolons or lines:
/// `mira@bakery.example`, `Mira Vale <mira@bakery.example>` and `"Vale, Mira" <mira@bakery.example>`.
/// What is no address comes back too, so that the user sees and corrects it.
///
/// ```
/// # use rune_kit_extended::model::mailbox::read_addresses;
/// let all = read_addresses("\"Vale, Mira\" <mira@bakery.example>; jonas@bakery.example");
/// assert_eq!(all[0].name(), "Vale, Mira");
/// assert_eq!(all[1].address(), "jonas@bakery.example");
/// ```
pub fn read_addresses(text: &str) -> Vec<MailAddress> {
    let parts = parts(text, true);
    // A quote without an end would otherwise swallow all that follows.
    let parts = parts.unwrap_or_else(|| self::parts(text, false).unwrap_or_default());
    parts.iter().filter_map(|part| read_one(part)).collect()
}

/// The text of each address. `None` if `quotes` count and one of them has no end.
fn parts(text: &str, quotes: bool) -> Option<Vec<&str>> {
    let (mut out, mut start, mut quoted, mut escaped) = (Vec::new(), 0, false, false);
    for (at, c) in text.char_indices() {
        if std::mem::take(&mut escaped) {
            continue;
        }
        match c {
            '\\' if quoted => escaped = true,
            '"' if quotes => quoted = !quoted,
            ',' | ';' | '\n' | '\r' if !quoted => {
                out.push(&text[start..at]);
                start = at + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&text[start..]);
    (!quoted).then_some(out)
}

fn read_one(part: &str) -> Option<MailAddress> {
    let part = part.trim();
    if part.is_empty() {
        return None;
    }
    let named = part
        .strip_suffix('>')
        .and_then(|rest| rest.rsplit_once('<'));
    let Some((name, address)) = named else {
        let bare = part.strip_prefix("mailto:").unwrap_or(part);
        return Some(MailAddress::new(bare));
    };
    Some(MailAddress::new(address.trim()).named(unquoted(name.trim())))
}

/// A name without its quotes.
fn unquoted(name: &str) -> String {
    let inner = name.strip_prefix('"').and_then(|n| n.strip_suffix('"'));
    let Some(inner) = inner else {
        return name.to_owned();
    };
    let (mut out, mut escaped) = (String::with_capacity(inner.len()), false);
    for c in inner.chars() {
        if c == '\\' && !escaped {
            escaped = true;
        } else {
            out.push(c);
            escaped = false;
        }
    }
    out
}
