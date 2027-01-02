//! What can stand at the caret of a source text, and how the usual parts are written.

use std::collections::BTreeSet;

use super::scan::{Within, end_of};
use crate::model::base::aid::{Aid, Entry, Say, hints, short};
use crate::model::base::{SourceHint, SourceOption};
use crate::model::math::aid::offer;

const COMMANDS: [Entry; 30] = [
    (r"\section{…}", "a heading", r"\section{‸}"),
    (r"\subsection{…}", "a smaller heading", r"\subsection{‸}"),
    (
        r"\subsubsection{…}",
        "a still smaller heading",
        r"\subsubsection{‸}",
    ),
    (
        r"\chapter{…}",
        "a chapter of a book or report",
        r"\chapter{‸}",
    ),
    (
        r"\paragraph{…}",
        "a heading within the text",
        r"\paragraph{‸}",
    ),
    (r"\textbf{…}", "bold letters", r"\textbf{‸}"),
    (r"\textit{…}", "slanted letters", r"\textit{‸}"),
    (r"\emph{…}", "words that stand out", r"\emph{‸}"),
    (
        r"\texttt{…}",
        "letters of the same width, as in code",
        r"\texttt{‸}",
    ),
    (r"\underline{…}", "a line under the words", r"\underline{‸}"),
    (
        r"\footnote{…}",
        "a note at the foot of the page",
        r"\footnote{‸}",
    ),
    (r"\item", "an entry of a list", r"\item "),
    (r"\label{…}", "a name that references lead to", r"\label{‸}"),
    (r"\ref{…}", "the number of what has the name", r"\ref{‸}"),
    (
        r"\eqref{…}",
        "the number of a formula in brackets",
        r"\eqref{‸}",
    ),
    (
        r"\pageref{…}",
        "the page of what has the name",
        r"\pageref{‸}",
    ),
    (r"\cite{…}", "a source from the list", r"\cite{‸}"),
    (
        r"\caption{…}",
        "the words below a picture or table",
        r"\caption{‸}",
    ),
    (
        r"\includegraphics{…}",
        "a picture from a file",
        r"\includegraphics[width=\linewidth]{‸}",
    ),
    (r"\input{…}", "the text of another file", r"\input{‸}"),
    (
        r"\include{…}",
        "another file on pages of its own",
        r"\include{‸}",
    ),
    (
        r"\usepackage{…}",
        "more commands from a package",
        r"\usepackage{‸}",
    ),
    (
        r"\documentclass{…}",
        "the kind of document",
        r"\documentclass{‸}",
    ),
    (r"\title{…}", "the title of the document", r"\title{‸}"),
    (r"\author{…}", "who wrote it", r"\author{‸}"),
    (
        r"\maketitle",
        "sets the title, the author and the date",
        r"\maketitle",
    ),
    (
        r"\tableofcontents",
        "the table of contents",
        r"\tableofcontents",
    ),
    (r"\url{…}", "an address on the web", r"\url{‸}"),
    (
        r"\centering",
        "sets what follows in the middle",
        r"\centering",
    ),
    (r"\newpage", "begins a new page", r"\newpage"),
];

/// Environments: their name, what they make and what is in them at first.
const ENVIRONMENTS: [Entry; 18] = [
    ("document", "all that is set", "‸"),
    ("itemize", "a list with points", r"\item ‸"),
    ("enumerate", "a list with numbers", r"\item ‸"),
    (
        "description",
        "a list of words with what they mean",
        r"\item[‸] ",
    ),
    ("equation", "a formula with a number", "‸"),
    (
        "align",
        "formulas below each other, lined up at &",
        r"‸ &= \\",
    ),
    ("gather", "formulas below each other", "‸"),
    (
        "figure",
        "a picture that finds its place by itself",
        "\\centering\n  \\includegraphics[width=\\linewidth]{‸}\n  \\caption{}",
    ),
    (
        "table",
        "a table that finds its place by itself",
        "\\centering\n  \\caption{}\n  ‸",
    ),
    (
        "tabular",
        "a table; c, l and r say how its columns stand",
        "‸ & \\\\",
    ),
    ("tikzpicture", "a drawing", r"\draw (0,0) -- (2,1);‸"),
    ("abstract", "a short form of the text", "‸"),
    ("center", "lines in the middle", "‸"),
    ("quote", "words of someone else", "‸"),
    ("theorem", "something that is proved", "‸"),
    ("proof", "why a theorem holds", "‸"),
    ("verbatim", "text as it is typed", "‸"),
    ("minipage", "a column of its own width", "‸"),
];

/// Commands whose argument is a name from the text, and where such names stand.
const NAMES: [(&str, &str); 9] = [
    ("ref", "\\label{"),
    ("eqref", "\\label{"),
    ("pageref", "\\label{"),
    ("autoref", "\\label{"),
    ("cref", "\\label{"),
    ("Cref", "\\label{"),
    ("cite", "\\bibitem{"),
    ("citep", "\\bibitem{"),
    ("citet", "\\bibitem{"),
];

/// The most bytes of a name.
const LONG: usize = 1_000;

/// The names that stand in a text after a command.
fn names(text: &str, after: &str) -> BTreeSet<String> {
    let all = text.match_indices(after).filter_map(|(at, _)| {
        let rest = &text[at + after.len()..];
        // A name is not that long, and a text with many that stay open is read at once.
        let rest = &rest[..rest.floor_char_boundary(LONG)];
        let name = &rest[..rest.find(['}', '\n'])?];
        (!name.trim().is_empty()).then(|| short(name))
    });
    all.take(5_000).collect()
}

/// The environment that a new one is put in as.
fn whole(name: &str, inner: &str) -> String {
    let more = match name {
        "tabular" => "{cc}",
        "minipage" => "{0.5\\linewidth}",
        _ => "",
    };
    format!("\\begin{{{name}}}{more}\n  {inner}\n\\end{{{name}}}")
}

/// What can stand at the byte `caret` of a source text: commands, environments, names of labels and
/// entries, and within a formula what can stand there. `say` gives the details in the language of the
/// user, such as [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
pub fn suggest_latex(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
    let Some(mut aid) = Aid::at(text, caret, say) else {
        return Vec::new();
    };
    let (within, open) = end_of(aid.before);
    match within {
        Within::Comment => return Vec::new(),
        Within::Formula(from) => {
            let inner = &aid.before[from.min(caret)..];
            offer(&mut aid, inner);
            return aid.done();
        }
        Within::Text => {}
    }
    let typed = aid.word(|c| !matches!(c, '{' | '}' | ',' | '\\' | '\n' | ' '));
    let lead = aid.before[..typed.start].trim_end_matches([',', ' ']);
    // Within the braces of a command, whose other names may stand before this one.
    let lead = lead.rfind('{').filter(|at| !lead[*at..].contains('}'));
    let of = lead.and_then(|at| {
        let before = &aid.before[..at];
        let start = before.rfind('\\')? + 1;
        Some(before[start..].split(['[', '*']).next().unwrap_or_default())
    });
    match of {
        Some("end") => {
            if let Some(name) = open.last() {
                aid.add(&typed, name, "ends what is open", &format!("{name}}}"));
            }
            return aid.done();
        }
        Some("begin") => {
            for (name, means, inner) in &ENVIRONMENTS {
                let all = whole(name, inner);
                let after = all.strip_prefix("\\begin{").unwrap_or(&all);
                aid.add(&typed, name, means, after);
            }
            return aid.done();
        }
        Some(command) => {
            if let Some((_, place)) = NAMES.iter().find(|(own, _)| *own == command) {
                for name in names(text, place) {
                    aid.add_said(&typed, &name, String::new(), &name);
                }
                return aid.done();
            }
        }
        None => {}
    }
    let typed = aid.word(|c| c.is_ascii_alphabetic());
    let slash = aid.before[..typed.start].ends_with('\\');
    let typed = if slash {
        typed.start - 1..typed.end
    } else {
        // Words are no commands.
        aid.here()
    };
    if let Some(name) = open.last() {
        let end = format!("\\end{{{name}}}");
        aid.add(&typed, &end, "ends what is open", &end);
    }
    aid.all(&typed, &COMMANDS);
    for (name, means, inner) in &ENVIRONMENTS {
        aid.add(
            &typed,
            &format!("\\begin{{{name}}}"),
            means,
            &whole(name, inner),
        );
    }
    aid.done()
}

/// How the usual parts of a document are written, for the help beside it.
pub fn latex_hints(say: Say<'_>) -> Vec<SourceHint> {
    const LINES: [(&str, &str); 12] = [
        (r"\section{Results}", "a heading"),
        (
            r"\textbf{bold} \emph{important}",
            "bold letters, and words that stand out",
        ),
        (
            "\\begin{itemize}\n  \\item One\n  \\item Two\n\\end{itemize}",
            "a list with points",
        ),
        (r"$a^2 + b^2 = c^2$", "a formula within a line"),
        (
            r"\[ \int_0^1 x^2 \, dx \]",
            "a formula on a line of its own",
        ),
        (
            "\\begin{equation}\n  E = mc^2 \\label{eq:energy}\n\\end{equation}",
            "a formula with a number and a name",
        ),
        (r"see \eqref{eq:energy}", "a reference to that formula"),
        (r"\cite{knuth}", "a source from the list"),
        (
            "\\begin{tabular}{lr}\n  Name & Sum \\\\\n  Ada & 12 \\\\\n\\end{tabular}",
            "a table: & parts columns, \\\\ parts rows",
        ),
        (
            "\\begin{tikzpicture}\n  \\draw (0,0) -- (2,1);\n\\end{tikzpicture}",
            "a drawing",
        ),
        (
            r"\footnote{More about it.}",
            "a note at the foot of the page",
        ),
        ("% a remark", "words that are not set"),
    ];
    hints(&LINES, say)
}
