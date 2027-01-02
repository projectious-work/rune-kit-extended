//! What a link of a document may point to (`RKA-057`).

use super::unseen::is_unseen;

/// The schemes that are allowed unless the host names others.
pub const LINK_SCHEMES: [&str; 3] = ["https", "http", "mailto"];

/// Where a link points to. The view only reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LinkTarget {
    /// An address whose scheme is allowed.
    Address(String),
    /// A place relative to the document, which only the host can resolve.
    Relative(String),
    /// A place in the document, without the `#`.
    Anchor(String),
}

/// Characters that make a target look like another one, or that programs drop before they open it.
fn deceives(c: char) -> bool {
    c.is_whitespace() || c.is_control() || is_unseen(c)
}

impl LinkTarget {
    /// Whether a target is an address that every host allows, not a place in or beside a document.
    #[cfg(feature = "free-canvas")]
    pub(crate) fn is_address(target: &str) -> bool {
        let schemes = LINK_SCHEMES.map(String::from);
        matches!(
            LinkTarget::read(target, &schemes),
            Some(LinkTarget::Address(_))
        )
    }

    /// The kind of a target; `None` for one that is not allowed.
    pub(crate) fn read(target: &str, schemes: &[String]) -> Option<LinkTarget> {
        if target.is_empty() || target.contains(deceives) {
            return None;
        }
        if let Some(anchor) = target.strip_prefix('#') {
            return Some(LinkTarget::Anchor(anchor.into()));
        }
        // `//host/path` is an address of another host. Browsers read `\` as `/`.
        let slash = |c: char| c == '/' || c == '\\';
        if target.starts_with(slash) && target[1..].starts_with(slash) {
            return None;
        }
        // A colon before any `/`, `?` or `#` ends a scheme.
        let end = target.find(|c: char| slash(c) || matches!(c, ':' | '?' | '#'));
        match end.map(|end| target.split_at(end)) {
            Some((scheme, rest)) if rest.starts_with(':') => {
                let allowed = schemes.iter().any(|s| s.eq_ignore_ascii_case(scheme));
                allowed.then(|| LinkTarget::Address(target.into()))
            }
            _ => Some(LinkTarget::Relative(target.into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LINK_SCHEMES, LinkTarget};

    #[test]
    fn doc020_and_doc021_only_allowed_targets_have_a_kind() {
        let schemes = LINK_SCHEMES.map(String::from);
        let read = |target: &str| LinkTarget::read(target, &schemes);
        for target in [
            "https://a.example/x?y=1:2#z",
            "HTTP://a.example",
            "mailto:a@b.example",
        ] {
            assert_eq!(read(target), Some(LinkTarget::Address(target.into())));
        }
        for target in ["guide.md", "../a/b.md#c", "/root", "?q=a:b", "a/b:c"] {
            assert_eq!(read(target), Some(LinkTarget::Relative(target.into())));
        }
        assert_eq!(read("#part-2"), Some(LinkTarget::Anchor("part-2".into())));
        for target in [
            "",
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            "https://a.example/\u{3164}",
            "https://a\u{34f}.example",
            "https://a.example/\u{e0041}",
            "java\nscript:alert(1)",
            " https://a.example",
            "file:///etc/passwd",
            "data:text/html,x",
            "//evil.example",
            "/\\evil.example",
            "\\\\server\\share",
            "https://a.example/\u{202E}gpj.exe",
            "https://a.example/\u{061C}x",
            "https://a.exa\u{00AD}mple",
            "https://a.example\u{180E}.evil",
            ":",
        ] {
            assert_eq!(read(target), None, "{target:?}");
        }
    }
}
