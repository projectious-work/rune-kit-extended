//! What helps to write a formula: commands, structures and environments at the caret (`notation-source`).

use super::{Formula, MathError};
use crate::model::base::aid::{Aid, Entry, Say, hints};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

const STRUCTURES: [Entry; 20] = [
    (r"\frac{a}{b}", "a fraction", r"\frac{‸}{}"),
    (r"\sqrt{x}", "a square root", r"\sqrt{‸}"),
    (r"\sqrt[n]{x}", "another root", r"\sqrt[‸]{}"),
    (r"\sum_{i=1}^{n}", "a sum with its limits", r"\sum_{‸}^{}"),
    (
        r"\prod_{i=1}^{n}",
        "a product with its limits",
        r"\prod_{‸}^{}",
    ),
    (
        r"\int_{a}^{b}",
        "an integral with its limits",
        r"\int_{‸}^{}",
    ),
    (r"\lim_{x \to 0}", "a limit", r"\lim_{‸}"),
    (
        r"\left( x \right)",
        "brackets as high as what they hold",
        r"\left( ‸ \right)",
    ),
    (r"\binom{n}{k}", "n over k", r"\binom{‸}{}"),
    (r"\vec{v}", "an arrow above", r"\vec{‸}"),
    (r"\hat{x}", "a hat above", r"\hat{‸}"),
    (r"\bar{x}", "a line above", r"\bar{‸}"),
    (r"\overline{x}", "a long line above", r"\overline{‸}"),
    (r"\text{Text}", "words in upright letters", r"\text{‸}"),
    (r"\mathbb{R}", "letters with a double line", r"\mathbb{‸}"),
    (r"\mathbf{x}", "bold letters", r"\mathbf{‸}"),
    (r"\sin", "a function", r"\sin "),
    (r"\cos", "a function", r"\cos "),
    (r"\log", "a function", r"\log "),
    (r"\ln", "a function", r"\ln "),
];
const ENVIRONMENTS: [Entry; 6] = [
    (
        r"\begin{pmatrix}",
        "a matrix in round brackets",
        "\\begin{pmatrix} ‸ & \\\\ & \\end{pmatrix}",
    ),
    (
        r"\begin{bmatrix}",
        "a matrix in square brackets",
        "\\begin{bmatrix} ‸ & \\\\ & \\end{bmatrix}",
    ),
    (
        r"\begin{vmatrix}",
        "a determinant",
        "\\begin{vmatrix} ‸ & \\\\ & \\end{vmatrix}",
    ),
    (
        r"\begin{cases}",
        "one of several cases",
        "\\begin{cases} ‸ & \\\\ & \\end{cases}",
    ),
    (
        r"\begin{aligned}",
        "lines that stand below each other at &",
        "\\begin{aligned} ‸ &= \\\\ &= \\end{aligned}",
    ),
    (
        r"\begin{array}{cc}",
        "a table; c, l and r say how its columns stand",
        "\\begin{array}{cc} ‸ & \\\\ & \\end{array}",
    ),
];
/// Commands with the signs that they make.
const SIGNS: [(&str, &str); 82] = [
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("epsilon", "ϵ"),
    ("varepsilon", "ε"),
    ("zeta", "ζ"),
    ("eta", "η"),
    ("theta", "θ"),
    ("iota", "ι"),
    ("kappa", "κ"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("nu", "ν"),
    ("xi", "ξ"),
    ("pi", "π"),
    ("rho", "ρ"),
    ("sigma", "σ"),
    ("tau", "τ"),
    ("upsilon", "υ"),
    ("phi", "ϕ"),
    ("varphi", "φ"),
    ("chi", "χ"),
    ("psi", "ψ"),
    ("omega", "ω"),
    ("Gamma", "Γ"),
    ("Delta", "Δ"),
    ("Theta", "Θ"),
    ("Lambda", "Λ"),
    ("Xi", "Ξ"),
    ("Pi", "Π"),
    ("Sigma", "Σ"),
    ("Phi", "Φ"),
    ("Psi", "Ψ"),
    ("Omega", "Ω"),
    ("pm", "±"),
    ("cdot", "⋅"),
    ("times", "×"),
    ("div", "÷"),
    ("leq", "≤"),
    ("geq", "≥"),
    ("neq", "≠"),
    ("approx", "≈"),
    ("equiv", "≡"),
    ("sim", "∼"),
    ("propto", "∝"),
    ("infty", "∞"),
    ("partial", "∂"),
    ("nabla", "∇"),
    ("in", "∈"),
    ("notin", "∉"),
    ("subset", "⊂"),
    ("subseteq", "⊆"),
    ("cup", "∪"),
    ("cap", "∩"),
    ("emptyset", "∅"),
    ("setminus", "∖"),
    ("to", "→"),
    ("gets", "←"),
    ("leftrightarrow", "↔"),
    ("uparrow", "↑"),
    ("downarrow", "↓"),
    ("mapsto", "↦"),
    ("Rightarrow", "⇒"),
    ("Leftarrow", "⇐"),
    ("Leftrightarrow", "⇔"),
    ("forall", "∀"),
    ("exists", "∃"),
    ("neg", "¬"),
    ("land", "∧"),
    ("lor", "∨"),
    ("ldots", "…"),
    ("cdots", "⋯"),
    ("vdots", "⋮"),
    ("ddots", "⋱"),
    ("angle", "∠"),
    ("perp", "⊥"),
    ("parallel", "∥"),
    ("circ", "∘"),
    ("oplus", "⊕"),
    ("otimes", "⊗"),
    ("hbar", "ℏ"),
];

/// Offers what can stand at the caret of `aid`, where `inner` is what the formula has before it.
pub(crate) fn offer(aid: &mut Aid<'_>, inner: &str) {
    let here = aid.here();
    if let Some((_, name)) = inner
        .rsplit_once(r"\begin{")
        .filter(|(_, n)| !n.contains('}'))
    {
        let typed = here.end - name.len() - r"\begin{".len()..here.end;
        aid.all(&typed, &ENVIRONMENTS);
        return;
    }
    let typed = aid.word(|c| c.is_ascii_alphabetic());
    let word = &aid.before[typed.clone()];
    if inner[..inner.len() - word.len()].ends_with('\\') {
        let typed = typed.start - 1..typed.end;
        close(aid, inner, &typed);
        aid.all(&typed, &STRUCTURES);
        aid.all(&typed, &ENVIRONMENTS);
        for (name, sign) in SIGNS {
            let command = format!("\\{name}");
            aid.add_said(&typed, &command, sign.to_owned(), &format!("{command} "));
        }
        return;
    }
    close(aid, inner, &here);
    let base = inner.chars().next_back();
    if base.is_some_and(|c| c.is_alphanumeric() || matches!(c, '}' | ')')) {
        aid.add(&here, "^{2}", "an exponent", "^{‸}");
        aid.add(&here, "_{1}", "an index", "_{‸}");
    }
    if word.is_empty() {
        aid.all(&here, &STRUCTURES);
        aid.all(&here, &ENVIRONMENTS);
    }
}

/// Offers the end of what is open: an environment, a high bracket or a brace.
fn close(aid: &mut Aid<'_>, inner: &str, typed: &std::ops::Range<usize>) {
    let mut open: Vec<String> = Vec::new();
    let mut rest = inner;
    while let Some(at) = rest.find(['\\', '{', '}']) {
        rest = &rest[at..];
        let own = |start: &str| {
            let name = rest.strip_prefix(start)?.split_once('}')?.0;
            Some(name.to_owned())
        };
        if let Some(name) = own(r"\begin{") {
            rest = &rest[r"\begin{}".len() + name.len()..];
            open.push(format!("\\end{{{name}}}"));
        } else if let Some(name) = own(r"\end{") {
            rest = &rest[r"\end{}".len() + name.len()..];
            open.pop();
        } else if rest.starts_with(r"\left") && !rest[5..].starts_with(char::is_alphabetic) {
            rest = &rest[5..];
            open.push(r"\right)".into());
        } else if rest.starts_with(r"\right") && !rest[6..].starts_with(char::is_alphabetic) {
            rest = &rest[6..];
            open.pop();
        } else if rest.starts_with('{') {
            rest = &rest[1..];
            open.push("}".into());
        } else if rest.starts_with('}') {
            rest = &rest[1..];
            open.pop();
        } else {
            let mut letters = rest.chars();
            letters.next();
            letters.next();
            rest = letters.as_str();
        }
    }
    if let Some(end) = open.pop() {
        aid.add(typed, &end, "ends what is open", &end);
    }
}

impl Formula {
    /// What can stand at the byte `caret` of a formula, which may have mistakes: the end of what is open,
    /// structures, environments and signs. `say` gives the details in the language of the user, such as
    /// [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(tex: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(tex, caret, say) else {
            return Vec::new();
        };
        let before = aid.before;
        offer(&mut aid, before);
        aid.done()
    }

    /// How a formula is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 9] = [
            ("x^{2}", "an exponent"),
            ("x_{1}", "an index"),
            (r"\frac{a}{b}", "a fraction"),
            (r"\sqrt{x}", "a square root"),
            (r"\sum_{i=1}^{n} i", "a sum with its limits"),
            (r"\alpha, \beta, \Omega", "Greek letters"),
            (r"a \leq b \neq c", "signs between two sides"),
            (
                r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
                "a matrix: & parts columns, \\\\ parts rows",
            ),
            (r"\text{if } x > 0", "words in upright letters"),
        ];
        hints(&LINES, say)
    }
}

impl MathError {
    /// The place of the error for a [`SourceMistake`] with the words of
    /// [`MathMessages::fault`](crate::view::messages::MathMessages::fault).
    pub fn mistake(&self, words: impl Into<String>) -> SourceMistake {
        match self.at() {
            Some(at) => SourceMistake::new(at, words),
            None => SourceMistake::anywhere(words),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::math::MathStyle;

    #[test]
    fn every_command_that_is_offered_can_be_set() {
        for (label, ..) in STRUCTURES {
            assert!(Formula::parse(label, MathStyle::Display).is_ok(), "{label}");
        }
        for (label, _, insert) in ENVIRONMENTS {
            let formula = insert.replace('‸', "x");
            assert!(
                Formula::parse(&formula, MathStyle::Display).is_ok(),
                "{label}"
            );
        }
        for (name, sign) in SIGNS {
            assert!(
                Formula::parse(&format!("\\{name}"), MathStyle::Text).is_ok(),
                "{name}"
            );
            assert_eq!(sign.chars().count(), 1);
        }
    }

    #[test]
    fn what_is_open_ends_first() {
        let say = |text: &str| text.to_owned();
        let first = |tex: &str| Formula::suggest(tex, tex.len(), &say).remove(0).label;
        assert_eq!(first(r"\begin{cases} x"), r"\end{cases}");
        assert_eq!(first(r"\left( \frac{a}{b} "), r"\right)");
        assert_eq!(first(r"\frac{a"), "}");
        assert_eq!(first(r"\{ x \} \frac{a}{b} \"), r"\frac{a}{b}");
        let options = Formula::suggest(r"\begin{pm", 9, &say);
        assert!(options.iter().all(|o| o.replace == (0..9)));
        for tex in [r"\", "é\\", r"\begin{", "}}}", r"\left"] {
            Formula::suggest(tex, tex.len(), &say);
        }
    }
}
