//! The engine against the original: `cases/*.expected` holds what pdfTeX 1.40.25 (TeX Live 2023)
//! wrote to its log for `cases/*.tex`, run with `-ini -etex -interaction=nonstopmode` and
//! `max_print_line=10000`. Kept are the lines that the cases write (`R:`), mistakes (`!`) and what
//! `\show` and `\showbox` give. `ligtest.tfm` is a font of our own with every kind of ligature, made from
//! `ligtest.pl`; the others are the original files of Computer Modern.

use rune_kit_extended_tex::{Clock, Host, Job, Limits, Outcome, Stop, run};
use std::collections::HashMap;

struct Files(HashMap<String, Vec<u8>>);

impl Host for Files {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        self.0.get(name).cloned()
    }

    fn write(&mut self, name: &str, content: &[u8]) {
        self.0.insert(name.to_string(), content.to_vec());
    }
}

const CLOCK: Clock = Clock {
    year: 2027,
    month: 1,
    day: 2,
    minutes: 720,
};

fn start(source: &str, job: &str, limits: Limits) -> Outcome {
    let all: [(&str, &[u8]); 14] = [
        ("cases-sub.tex", include_bytes!("cases/cases-sub.tex")),
        ("cmr10.tfm", include_bytes!("cases/cmr10.tfm")),
        ("cmti10.tfm", include_bytes!("cases/cmti10.tfm")),
        (
            "formula-setup.tex",
            include_bytes!("cases/formula-setup.tex"),
        ),
        ("cmr7.tfm", include_bytes!("cases/cmr7.tfm")),
        ("cmr5.tfm", include_bytes!("cases/cmr5.tfm")),
        ("cmmi10.tfm", include_bytes!("cases/cmmi10.tfm")),
        ("cmmi7.tfm", include_bytes!("cases/cmmi7.tfm")),
        ("cmmi5.tfm", include_bytes!("cases/cmmi5.tfm")),
        ("cmsy10.tfm", include_bytes!("cases/cmsy10.tfm")),
        ("cmsy7.tfm", include_bytes!("cases/cmsy7.tfm")),
        ("cmsy5.tfm", include_bytes!("cases/cmsy5.tfm")),
        ("cmex10.tfm", include_bytes!("cases/cmex10.tfm")),
        ("ligtest.tfm", include_bytes!("cases/ligtest.tfm")),
    ];
    let files = all.map(|(name, content)| (name.to_string(), content.to_vec()));
    let mut files = Files(HashMap::from(files));
    let job = Job {
        source: source.as_bytes(),
        name: job,
        clock: CLOCK,
        limits,
        bytes: false,
        format: None,
    };
    run(&mut files, &job)
}

/// How the lines begin that are compared.
const BEGINNINGS: [&str; 17] = [
    "R:",
    "!",
    ">",
    "|",
    "\\",
    "###",
    "Overfull",
    "Underfull",
    "Loose",
    "Tight",
    "prevdepth",
    "spacefactor",
    "Missing character",
    "%",
    "Completed",
    "total height",
    " goal height",
];

/// The lines of a log that are compared.
fn chosen(log: &str) -> String {
    let mut out = String::new();
    let mut shown = false;
    for line in log.lines() {
        let show = line.starts_with('>');
        let content = line.trim_start_matches('.');
        if BEGINNINGS.iter().any(|b| line.starts_with(b))
            || (content.len() < line.len() && content.starts_with('\\'))
            || (shown && line.contains("->"))
        {
            out.push_str(line.trim_end());
            out.push('\n');
        }
        shown = show;
    }
    out
}

macro_rules! cases {
    ($($name:ident)*) => {$(
        #[test]
        fn $name() {
            let source = include_str!(concat!("cases/", stringify!($name), ".tex"));
            let expected = include_str!(concat!("cases/", stringify!($name), ".expected"));
            let outcome = start(source, stringify!($name), Limits::default());
            assert_eq!(chosen(&outcome.log), expected);
        }
    )*};
}

cases!(macros conditions numbers etex errors lexer files boxes ligatures paragraphs pages tables formulas);

#[test]
fn broken_tables() {
    let outcome = start(
        include_str!("cases/broken-tables.tex"),
        "broken",
        Limits::default(),
    );
    assert_eq!(
        chosen(&outcome.log),
        include_str!("cases/broken-tables.expected")
    );
}

#[test]
fn broken_formulas() {
    let outcome = start(
        include_str!("cases/broken-formulas.tex"),
        "broken",
        Limits::default(),
    );
    assert_eq!(
        chosen(&outcome.log),
        include_str!("cases/broken-formulas.expected")
    );
}

/// Formulas in each other use the stack of the program.
#[test]
fn deep_formulas_stop_or_fit() {
    for (before, after) in [
        ("{x\\over ", "}"),
        ("\\left(x\\over", "\\right)"),
        ("\\radical\"270370{", "}"),
        ("\\hbox{$", "$}"),
        ("\\displaystyle\\mathop{", "}\\limits^{a}"),
    ] {
        for deep in [50, 1_000] {
            let (before, after) = (before.repeat(deep), after.repeat(deep));
            let text = format!("\\input formula-setup \\setbox1=\\hbox{{${before}x{after}$}}\\end");
            let outcome = start(&text, "deep", Limits::default());
            assert_eq!(matches!(outcome.stop, Stop::Limit(_)), deep > 50);
        }
    }
}

const BRACES: &str = "\\catcode`\\{=1 \\catcode`\\}=2 \\catcode`\\#=6 ";

fn small() -> Limits {
    Limits {
        steps: 200_000,
        depth: 1_000,
        list: 10_000,
        output: 10_000,
    }
}

#[test]
fn endless_documents_stop() {
    for text in [
        "\\def\\a{\\a}\\a",
        "\\def\\a{\\a b}\\a",
        "\\def\\a{b\\a}\\edef\\b{\\a}",
        "\\def\\a{\\a\\a}\\a",
        "\\def\\a{\\iftrue\\a}\\a",
        "\\def\\a{\\number\\a}\\a",
        "\\def\\a{\\csname\\a}\\a",
        "\\def\\a{\\expandafter\\a\\number1 }\\a",
        "\\def\\a{\\the\\numexpr(\\a}\\a",
        "\\def\\a{{\\a}}\\a",
        "\\def\\a{\\message{xxxxxxxxxxxxxxxx}\\a}\\a",
        "\\def\\a{\\scantokens{\\a}}\\a",
        "\\def\\a#1{\\a{#1#1}}\\a x",
        "\\def\\a{\\undefined\\a}\\a",
        "\\def\\a{\\ifnum1<\\a}\\a",
    ] {
        let outcome = start(&format!("{BRACES}{text}"), "loop", small());
        assert!(
            matches!(outcome.stop, Stop::Limit(_) | Stop::Fatal(_)),
            "{text}: {:?}",
            outcome.stop
        );
    }
}

#[test]
fn broken_text_does_not_stop_the_program() {
    let source = include_str!("cases/numbers.tex");
    // Every beginning of a document, also within a command.
    for end in (0..source.len()).step_by(37) {
        start(&source[..end], "cut", small());
    }
    start("^^", "hats", small());
    start("\\", "slash", small());
    run(
        &mut Files(HashMap::new()),
        &Job {
            source: &[b'\\', 0xFF, 0xC3, b'\n', 0x80],
            name: "bytes",
            clock: CLOCK,
            limits: small(),
            bytes: false,
            format: None,
        },
    );
}

fn start_with(source: &str, format: Option<&[u8]>) -> Outcome {
    let mut files = Files(HashMap::from([(
        "cmr10.tfm".to_string(),
        include_bytes!("cases/cmr10.tfm").to_vec(),
    )]));
    let job = Job {
        source: source.as_bytes(),
        name: "stored",
        clock: CLOCK,
        limits: small(),
        bytes: false,
        format,
    };
    run(&mut files, &job)
}

const STORED: &str = r"\catcode`\{=1 \catcode`\}=2 \catcode`\#=6
\def\w#1{\immediate\write16{R:#1}}\let\v=\w \font\r=cmr10 \r
\patterns{a1b}\count5=7 \dimen300=3pt \skip2=1pt plus 1fil \toks0={x#y}
\setbox3=\hbox{fi a\hskip 0pt plus 1fil\kern1pt\vrule}\lccode`a=`a \lccode`b=`b
\parshape 1 2pt 30pt \everyjob{\w{begin}}\dump";

const USES: &str = r"\v{\the\count5,\the\dimen300,\the\skip2,\the\toks0,\fontname\r,\the\wd3,\the\parshape}
\showboxdepth=9 \showboxbreadth=99 \showbox3
\w{\meaning\v,\the\year}\end";

#[test]
fn a_stored_state_goes_on_where_it_was() {
    let format = start_with(STORED, None).format.unwrap();
    let whole = STORED.replace("\\dump", "\\w{begin}") + "\n" + USES;
    let (once, twice) = (start_with(&whole, None), start_with(USES, Some(&format)));
    assert_eq!(twice.stop, Stop::End);
    assert!(twice.log.contains("R:begin") && twice.log.contains("R:7,3.0pt"));
    assert_eq!(chosen(&once.log), chosen(&twice.log));
    assert_eq!(start_with(STORED, None).format, Some(format));
}

#[test]
fn a_damaged_state_is_refused() {
    let format = start_with(STORED, None).format.unwrap();
    for i in (0..format.len()).step_by(7) {
        let mut damaged = format.clone();
        damaged[i] ^= 4;
        assert_eq!(start_with(USES, Some(&damaged)).stop, Stop::Format);
        assert_eq!(start_with(USES, Some(&format[..i])).stop, Stop::Format);
    }
}
