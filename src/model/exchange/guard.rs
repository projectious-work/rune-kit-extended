//! Looks at a text before the XML parser gets it. Some texts that nobody writes make its work grow
//! with the square of their length: thousands of attributes on one element, or of nested ones.

/// The most attributes of an element, elements inside each other and namespaces of a file.
const ATTRIBUTES: usize = 32;
const DEPTH: usize = 64;
const NAMESPACES: usize = 64;

/// The place in bytes at which a text goes beyond what a file of Project may have.
pub(super) fn refused(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0_usize;
    let mut namespaces = 0;
    let mut at = 0;
    while let Some(next) = text[at..].find('<') {
        let start = at + next;
        let rest = &text[start..];
        let skip = |open: &str, close: &str| {
            let inside = rest.strip_prefix(open)?;
            // Without its end the parser refuses it at once.
            let end = inside
                .find(close)
                .map_or(rest.len(), |e| open.len() + e + close.len());
            Some(start + end)
        };
        if let Some(end) = skip("<!--", "-->")
            .or_else(|| skip("<![CDATA[", "]]>"))
            .or_else(|| skip("<?", "?>"))
        {
            at = end;
            continue;
        }
        // One tag: its end is the first `>` outside quotes.
        let mut quote = None;
        let mut attributes = 0;
        let mut end = start + 1;
        while let Some(&byte) = bytes.get(end) {
            match (quote, byte) {
                (None, b'>') => break,
                (None, b'"' | b'\'') => {
                    quote = Some(byte);
                    attributes += 1;
                }
                (Some(q), b) if q == b => quote = None,
                _ => {}
            }
            end += 1;
        }
        // The end of the text or an ASCII sign, so a border of characters.
        let tag = &text[start..end];
        namespaces += tag.matches("xmlns").count();
        if tag.starts_with("</") {
            depth = depth.saturating_sub(1);
        } else if !tag.ends_with('/') {
            depth += 1;
        }
        if attributes > ATTRIBUTES || depth > DEPTH || namespaces > NAMESPACES {
            return Some(start);
        }
        at = end;
    }
    None
}

/// The line of a place, counted from 1.
pub(super) fn line_of(text: &str, at: usize) -> usize {
    1 + text.as_bytes()[..at]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
}
