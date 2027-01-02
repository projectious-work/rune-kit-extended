//! Documents, pictures and stored states that want to do harm: each run ends soon, with a reason,
//! and never with a panic.

use rune_kit_extended_tex::{Host, Job, Outcome, Stop, run};
use std::collections::HashMap;
use std::fmt::Write;

#[derive(Default)]
struct Files {
    files: HashMap<String, Vec<u8>>,
    asked: u32,
    /// How often the run may ask whether it may go on.
    patience: Option<u32>,
}

impl Host for Files {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        self.files.get(name).cloned()
    }

    fn write(&mut self, name: &str, content: &[u8]) {
        self.files.insert(name.to_owned(), content.to_vec());
    }

    fn goes_on(&mut self) -> bool {
        self.asked += 1;
        self.patience.is_none_or(|most| self.asked <= most)
    }
}

const BEGIN: &str = "\\catcode`\\{=1 \\catcode`\\}=2 \\catcode`\\$=3 \\catcode`\\&=4 \
    \\catcode`\\#=6 \\pdfoutput=1 \\hsize=200pt \\vsize=300pt \\output={\\shipout\\box255 }";

fn run_small(host: &mut Files, text: &str) -> Outcome {
    let source = format!("{BEGIN}{text} \\end");
    let mut job = Job::new(source.as_bytes());
    job.limits.steps = 3_000_000;
    job.limits.list = 200_000;
    job.limits.output = 1_000_000;
    job.limits.memory = 8_000_000;
    run(host, &job)
}

/// Nested commands need more stack than a test has, as long as the code is not optimized.
fn with_stack(f: fn()) {
    let thread = std::thread::Builder::new().stack_size(64 << 20);
    let done = thread.spawn(f).expect("a thread").join();
    if let Err(panic) = done {
        std::panic::resume_unwind(panic);
    }
}

#[test]
fn greedy_documents_come_to_an_end() {
    with_stack(greedy_documents);
}

fn greedy_documents() {
    let cases = [
        ("\\def\\b{\\b}\\b", "steps"),
        ("\\def\\b{x\\b}\\edef\\a{\\b}", "the length of a list"),
        (
            "\\def\\a{xx}\\def\\b{\\edef\\a{\\a\\a}\\b}\\b",
            "the length of a list",
        ),
        (
            "\\def\\a{xxxxxxxx}\\def\\b{\\edef\\a{\\pdfescapehex{\\a}}\\b}\\b",
            "the length of a list",
        ),
        (
            "\\count1=0 \\def\\b{\\advance\\count1 by1 \
             \\expandafter\\gdef\\csname x\\number\\count1 \\endcsname{}\\b}\\b",
            "memory",
        ),
        (
            "\\def\\a{\\number\\count1 xxxxxxxxxxxxxxxxxxxx}\\edef\\a{\\a\\a\\a\\a\\a\\a\\a\\a}\
             \\edef\\a{\\a\\a\\a\\a\\a\\a\\a\\a}\\edef\\a{\\a\\a\\a\\a\\a\\a\\a\\a}\\count1=0 \
             \\def\\b{\\advance\\count1 by1 \\toks\\count1=\\expandafter{\\a\\relax}\\b}\\b",
            "memory",
        ),
        (
            "\\def\\b{\\message{\\romannumeral 20000000}\\b}\\b",
            "output",
        ),
        (
            "\\immediate\\openout1=x \\def\\b{\\immediate\\write1{aaaaaaaaaaaaaaaaaaaa}\\b}\\b",
            "output",
        ),
        ("\\def\\b{\\begingroup\\b}\\b", "groups in each other"),
        ("\\def\\b{\\ifnum1=1 \\b}\\b", "conditions in each other"),
        ("\\def\\b{\\number\\b}\\b", "expansions in each other"),
        ("\\def\\b{\\count\\b}\\b", "expansions in each other"),
        (
            "\\let\\b=\\count \\def\\a{\\b\\b\\b\\b\\b\\b\\b\\b}\\edef\\a{\\a\\a\\a\\a\\a\\a\\a\\a}\
          \\edef\\a{\\a\\a\\a\\a\\a\\a\\a\\a}\\a",
            "values in each other",
        ),
        ("\\def\\b{\\scantokens{\\b\\b}}\\b", "files in each other"),
        (
            "\\setbox0\\hbox{}\\def\\a{\\setbox0\\hbox{\\copy0\\copy0}\\a}\\a",
            "boxes in each other",
        ),
        (
            "\\setbox0\\hbox{\\vrule}\\count1=0 \\def\\a{\\setbox0\\hbox{\\copy0\\copy0}\
             \\advance\\count1 by1 \\ifnum\\count1<30 \\expandafter\\a\\fi}\\a\\shipout\\box0",
            "steps",
        ),
        (
            "\\shipout\\hbox{\\leaders\\hbox to 1sp{\\vrule}\\hskip 16000pt}",
            "steps",
        ),
        (
            "\\tolerance=10000 \\looseness=99 \\count1=0 \\def\\b{\\vrule width 9pt\\hskip 1pt plus \
             9pt minus 1pt \\advance\\count1 by1 \\ifnum\\count1<9000 \\expandafter\\b\\fi}\\b\\par",
            "steps",
        ),
    ];
    for (text, limit) in cases {
        let outcome = run_small(&mut Files::default(), text);
        assert_eq!(outcome.stop, Stop::Limit(limit), "{text}");
    }
}

#[test]
fn the_host_can_end_a_run() {
    let mut host = Files {
        patience: Some(3),
        ..Files::default()
    };
    let outcome = run_small(&mut host, "\\def\\b{\\b}\\b");
    assert_eq!(outcome.stop, Stop::Host);
    assert_eq!(host.asked, 4);
}

fn stream(head: &str, content: &str) -> String {
    let length = content.len();
    format!("<<{head}/Length {length}>>stream\n{content}\nendstream")
}

/// A file with one page, whose content is `content`; `more` are the objects from 5 on.
fn pdf(content: &str, resources: &str, more: &[String]) -> Vec<u8> {
    let mut objects = vec![
        "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
        "<</Type/Pages/Kids[3 0 R]/Count 1>>".to_owned(),
        format!(
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 500 500]/Contents 4 0 R/Resources<<{resources}>>>>"
        ),
        stream("", content),
    ];
    objects.extend_from_slice(more);
    let mut out = String::from("%PDF-1.5\n");
    let mut places = String::new();
    for (i, object) in objects.iter().enumerate() {
        let _ = writeln!(places, "{:010} 00000 n ", out.len());
        let _ = write!(out, "{} 0 obj\n{object}\nendobj\n", i + 1);
    }
    let (size, at) = (objects.len() + 1, out.len());
    let _ = write!(
        out,
        "xref\n0 {size}\n0000000000 65535 f \n{places}trailer<</Size {size}/Root 1 0 R>>\nstartxref\n{at}\n%%EOF"
    );
    out.into_bytes()
}

fn run_picture(content: Vec<u8>) -> Outcome {
    let mut host = Files::default();
    host.files.insert("a.pdf".to_owned(), content);
    let text = "\\pdfximage{a.pdf}\\shipout\\hbox{\\pdfrefximage\\pdflastximage}";
    run_small(&mut host, text)
}

const FORM: &str = "/Type/XObject/Subtype/Form/BBox[0 0 500 500]";

fn pictures() -> Vec<Vec<u8>> {
    let itself = "/Resources<</XObject<</A 5 0 R>>>>";
    let pattern = "/PatternType 1/PaintType 1/TilingType 1";
    vec![
        // Each form draws itself twice.
        pdf(
            "/A Do",
            "/XObject<</A 5 0 R>>",
            &[stream(
                &format!("{FORM}{itself}"),
                "0 0 9 9 re f /A Do /A Do",
            )],
        ),
        pdf(
            "/Pattern cs /P scn 0 0 500 500 re f",
            "/Pattern<</P 5 0 R>>",
            &[stream(
                &format!(
                    "{pattern}/BBox[0 0 500 500]/XStep 9/YStep 9/Resources<</Pattern<</P 5 0 R>>>>"
                ),
                "/Pattern cs /P scn 0 0 500 500 re f",
            )],
        ),
        pdf(
            "/S sh",
            "/Shading<</S 5 0 R>>",
            &[
                "<</ShadingType 1/ColorSpace/DeviceRGB/Domain[0 1e9 0 1e9]/Function 6 0 R>>"
                    .to_owned(),
                stream(
                    "/FunctionType 4/Domain[0 1e9 0 1e9]/Range[0 1 0 1 0 1]",
                    &format!("{{{}0}}", "dup mul ".repeat(40_000)),
                ),
            ],
        ),
    ]
}

#[test]
fn greedy_pictures_come_to_an_end() {
    for picture in pictures() {
        let outcome = run_picture(picture);
        assert_eq!(outcome.stop, Stop::Limit("drawings"));
    }
    let harmless = [
        (
            "/Pattern cs /P scn 0 0 500 500 re f",
            "/Pattern<</P 5 0 R>>",
            stream(
                "/PatternType 1/PaintType 1/TilingType 1/BBox[0 0 1 1]/XStep 1e-9/YStep 1e-9/Resources<<>>",
                "0 0 1 1 re f",
            ),
        ),
        (
            "500 0 0 500 0 0 cm /I Do",
            "/XObject<</I 5 0 R>>",
            stream(
                "/Type/XObject/Subtype/Image/Width 2000000000/Height 2000000000/BitsPerComponent 8/ColorSpace/DeviceRGB",
                "aaa",
            ),
        ),
        ("[1e-9 1e-9] 0 d 0 0 m 500 500 l S", "", String::new()),
    ];
    for (content, resources, object) in harmless {
        let outcome = run_picture(pdf(content, resources, &[object]));
        assert_eq!(outcome.stop, Stop::End, "{content}");
    }
}

/// Numbers that look random and are the same in each run.
struct Random(u64);

impl Random {
    fn below(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 20).unwrap_or(0) % most
    }

    fn harm(&mut self, content: &mut [u8]) {
        for _ in 0..=self.below(8) {
            let at = self.below(content.len());
            content[at] = match self.below(4) {
                0 => b"0199-/<>[]()"[self.below(12)],
                1 => content[at] ^ (1 << self.below(8)),
                2 => 255,
                _ => content[self.below(content.len())],
            };
        }
    }
}

#[test]
fn damaged_pictures_do_no_harm() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    for round in 0..40 {
        for mut picture in pictures() {
            random.harm(&mut picture);
            let _ = (round, run_picture(picture));
        }
    }
}

#[test]
fn random_commands_do_no_harm() {
    with_stack(random_commands);
}

fn random_commands() {
    const WORDS: &[&str] = &[
        "{",
        "}",
        "{",
        "}",
        "$",
        "&",
        "#1",
        "^",
        "_",
        "=",
        "-",
        "1",
        "0",
        "255",
        "32768",
        "2147483647",
        "-2147483648",
        "16383pt",
        "-3pt",
        "1fil",
        "plus 1filll",
        "minus",
        "to",
        "spread",
        "`a",
        "a",
        "b",
        "\n\n",
        "\\hbox{",
        "\\vbox{",
        "\\vtop{",
        "\\halign{#\\cr ",
        "\\valign{#\\cr ",
        "\\def\\a#1{",
        "\\insert3{",
        "\\discretionary{",
        "\\left(",
        "\\right)",
        "\\pdfliteral{",
        "\\setbox3\\hbox{",
        "\\parshape 3 1pt",
        "\\box3 ",
        "\\copy3 ",
        "\\a ",
        "\\unhbox3 ",
        "\\vsplit3 to",
        "\\hskip",
        "\\vskip",
        "\\kern",
        "\\penalty",
        "\\vrule",
        "\\hrule",
        "\\leaders",
        "\\cr",
        "\\noalign{",
        "\\omit",
        "\\span",
        "\\advance",
        "\\multiply",
        "\\divide",
        "\\count1",
        "\\dimen1",
        "\\skip1",
        "\\muskip1",
        "\\toks1",
        "\\the",
        "\\number",
        "\\romannumeral",
        "\\numexpr",
        "\\dimexpr",
        "\\glueexpr",
        "\\relax",
        "\\csname",
        "\\endcsname",
        "\\expandafter",
        "\\noexpand",
        "\\unexpanded{",
        "\\detokenize{",
        "\\ifnum",
        "\\ifdim",
        "\\ifx",
        "\\ifcase",
        "\\or",
        "\\else",
        "\\fi",
        "\\mark{",
        "\\topmark",
        "\\vadjust{",
        "\\accent",
        "\\char",
        "\\mathchar",
        "\\mathaccent",
        "\\radical",
        "\\over",
        "\\atop",
        "\\mathchoice{",
        "\\eqno",
        "\\hangindent",
        "\\prevdepth",
        "\\prevgraf",
        "\\lastbox",
        "\\unskip",
        "\\unpenalty",
        "\\afterassignment",
        "\\aftergroup",
        "\\global",
        "\\begingroup",
        "\\endgroup",
        "\\pdfsave",
        "\\pdfrestore",
        "\\pdfsetmatrix{",
        "\\pdfxform3 ",
        "\\pdfrefxform",
        "\\pdfcolorstack",
        "\\pdfdest",
        "\\pdfstartlink",
        "\\pdfendlink",
        "\\pdfoutline",
        "\\showbox3 ",
        "\\showlists",
        "\\fontdimen",
        "\\hyphenchar",
        "\\pdfstrcmp{",
        "\\pdfmatch{",
        "\\scantokens{",
        "\\shipout",
        "\\interlinepenalties",
        "\\widowpenalties",
        "\\lastnodetype",
        "\\currentgrouptype",
        "\\parshapelength",
    ];
    let mut random = Random(77);
    for _ in 0..400 {
        let mut text = String::new();
        for i in 0..200 {
            text.push_str(WORDS[random.below(WORDS.len())]);
            text.push_str(if i % 12 == 11 { "}}$}\n\n" } else { " " });
        }
        let _ = run_small(&mut Files::default(), &text);
    }
}

#[test]
fn damaged_states_are_refused() {
    let source = format!("{BEGIN}\\def\\a{{\\vrule width 9pt}}\\dump");
    let format = run(&mut Files::default(), &Job::new(source.as_bytes())).format;
    let format = format.expect("a state");
    let start = |format: &[u8]| {
        let mut job = Job::new(b"\\shipout\\hbox{\\a}\\end");
        job.format = Some(format);
        run(&mut Files::default(), &job)
    };
    assert_eq!(start(&format).drawing.pages.len(), 1);
    let mut random = Random(5);
    for _ in 0..100 {
        let mut other = format.clone();
        random.harm(&mut other);
        if other != format {
            assert_eq!(start(&other).stop, Stop::Format);
        }
        assert_eq!(
            start(&format[..random.below(format.len())]).stop,
            Stop::Format
        );
    }
}
