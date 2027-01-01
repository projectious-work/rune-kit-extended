//! Formulas in documents (`document-viewer@v4`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "document-view", feature = "math"))]

use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::{DocumentLimits, DocumentState, DocumentView};

#[path = "support/editor_window.rs"]
mod window;

use window::{nodes, save, says, settle};

struct App {
    document: DocumentState,
    size: (f32, f32),
    dark: bool,
}

fn state(source: &str) -> DocumentState {
    let mut document = DocumentState::new("doc");
    let set = document.set_source(source, &DocumentLimits::default());
    set.unwrap();
    document
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let document = DocumentView::<App>::new().build(&app.document, &kit);
    col()
        .size(app.size.0, app.size.1)
        .fill(kit.c.bg_base)
        .child(document)
}

fn run(document: DocumentState, size: (f32, f32), dark: bool) -> Runtime<App> {
    let app = App {
        document,
        size,
        dark,
    };
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 1.0));
    settle(&mut rt);
    rt
}

const SIZE: (f32, f32) = (800.0, 900.0);

/// What a voice says for the formulas that are set.
fn formulas(source: &str) -> Vec<String> {
    set(&mut run(state(source), SIZE, false))
}

fn set(rt: &mut Runtime<App>) -> Vec<String> {
    let all = nodes(rt).into_iter().filter(|n| n["role"] == "image");
    all.filter_map(|n| n["name"].as_str().map(String::from))
        .collect()
}

const EVERYWHERE: &str = r"# Energy $E = mc^2$

The root \(x_1\) and *the sum* $\sum_{i=1}^n i$ stand in a line, $\{a, b\}$ too.

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$

$$a_1 * b_1 * c$$

- a list with $p_1$

  $$
  q = 1
  $$

> a quote with $r$

| sign | value |
|---|---|
| $\alpha$ | 1 |

```math
\sqrt{2}
```

It costs $5 to $10, `$code$` stays, and \$5\$ too.
";

#[test]
fn doc030_formulas_are_set_wherever_text_stands() {
    let mut rt = run(state(EVERYWHERE), SIZE, false);
    let all = set(&mut rt);
    save(&mut rt, "formulas", "document-light.png", SIZE);
    assert_eq!(all.len(), 11, "{all:?}");
    for words in ["`$code$`", "$5 to $10", "$5$ too"] {
        let words = words.trim_matches('`');
        assert!(says(&mut rt, words), "{words}");
    }
    for source in ["mc^2", "int_0", r"\alpha", r"\sqrt"] {
        assert!(!says(&mut rt, source), "{source}");
    }
    let mut rt = run(state(EVERYWHERE), SIZE, true);
    save(&mut rt, "formulas", "document-dark.png", SIZE);
    let narrow = (360.0, 1200.0);
    let mut rt = run(state(EVERYWHERE), narrow, false);
    save(&mut rt, "formulas", "document-360.png", narrow);
}

#[test]
fn doc030_what_is_no_formula_stays_as_it_is_written() {
    for source in [
        "It costs $5 or $10.",
        "`$x$`",
        r"\$x\$",
        "```rust\nlet a = \"$x$\";\n```",
        r"$\frac{1$ and $\nosuch$",
        "$$\n\\frac{1\n$$",
    ] {
        assert_eq!(formulas(source), Vec::<String>::new(), "{source}");
    }
    let mut rt = run(state(r"The value $\nosuch{1}$ stays."), SIZE, false);
    assert!(says(&mut rt, r"$\nosuch{1}$"));
}

#[test]
fn doc031_a_host_can_leave_the_source() {
    let mut document = state("The value $x^2$.");
    document.set_formulas(false);
    let mut rt = run(document, SIZE, false);
    assert!(set(&mut rt).is_empty());
    assert!(says(&mut rt, "$x^2$"));
}

#[test]
fn doc032_a_search_counts_what_it_can_mark() {
    let mut document = state("The x and $x + x$, x.\n\n$$\nx\n$$\n\n`x`");
    document.set_query("x");
    assert_eq!(document.matches(), 3);
    document.set_formulas(false);
    document.set_query("");
    document.set_query("x");
    assert_eq!(document.matches(), 6);
}

#[test]
fn doc033_a_wide_formula_stays_within_the_page() {
    let long = (0..40).map(|i| format!("x_{{{i}}}")).collect::<Vec<_>>();
    let long = long.join(" + ");
    let source = format!("Words ${long}$ words.\n\n$$\n{long}\n$$\n\n- item ${long}$");
    let mut rt = run(state(&source), (360.0, 500.0), false);
    save(&mut rt, "formulas", "document-wide.png", (360.0, 500.0));
    let all = nodes(&mut rt).into_iter();
    let named = all.filter(|n| {
        n["key"]
            .as_str()
            .is_some_and(|key| key.contains("/formula/"))
    });
    let bounds = |n: serde_json::Value| -> Vec<f64> {
        let bounds = n["bounds"].as_array().unwrap();
        bounds.iter().map(|b| b.as_f64().unwrap()).collect()
    };
    let bounds: Vec<_> = named.map(bounds).collect();
    assert_eq!(bounds.len(), 3);
    for place in bounds {
        assert!(place[0] + place[2] <= 361.0, "{place:?}");
    }
}

#[test]
#[allow(clippy::disallowed_methods, reason = "it measures")]
fn doc034_a_document_full_of_formulas_does_not_stop_the_window() {
    let many = "$a^2$ ".repeat(100_000);
    let deep = format!("${}x{}$", "{".repeat(1_000), "}".repeat(1_000));
    let open = "$".repeat(300_000);
    let pairs = "$$ \\[ \\( ".repeat(50_000);
    let blocks = "$$\nx\n$$\n\n".repeat(20_000);
    let codes = "`a`$b$".repeat(50_000);
    for source in [many, deep, open, pairs, blocks, codes] {
        // What is too much for a document is refused; half of it may be the largest that is not.
        let mut size = source.len();
        let mut document = DocumentState::new("doc");
        let limits = DocumentLimits::default();
        while document.set_source(&source[..size], &limits).is_err() {
            size /= 2;
        }
        let start = std::time::Instant::now();
        document.set_source(&source[..size], &limits).unwrap();
        document.set_query("a");
        let _rt = run(document, SIZE, false);
        let took = start.elapsed();
        println!("{:?} {size} {took:?}", &source[..12]);
        assert!(took.as_secs() < 20, "{} {took:?}", &source[..12]);
    }
}

#[test]
fn doc034_formulas_of_their_own_in_a_list_count_too() {
    let list = |n: usize| "- $$\n  x\n  $$\n".repeat(n);
    let shown = |source: &str| {
        let mut rt = run(state(source), SIZE, false);
        !set(&mut rt).is_empty()
    };
    assert!(shown(&list(100)));
    assert!(!shown(&list(3_000)));
    // Code is none.
    let code = "- ```\n  let a = 1;\n  ```\n".repeat(2_500);
    assert!(shown(&format!("$x$\n\n{code}")));
}

/// A formula among the text of a document is copied with its signs, as the text around it is.
#[test]
fn txc001_a_document_is_copied_with_its_formulas() {
    let mut rt = run(
        state("The root $x_1$ is one.\n\n$$\n\\frac{1}{2}\n$$\n\nAfter."),
        SIZE,
        false,
    );
    let all = rt.elements();
    let words = all.iter().find(|e| {
        let words = e.text.as_deref().unwrap_or_default();
        words.starts_with("The root")
    });
    let [x, y, _, h] = words.unwrap().rect;
    rt.pointer_down(x + 5.0, y + h / 2.0);
    rt.pointer_up(x + 5.0, y + h / 2.0);
    for letter in ['a', 'c'] {
        let mut keys = KeyEvent::from(Key::Command(letter));
        keys.mods.cmd = true;
        rt.key(keys);
        rt.frame(1.0 / 60.0);
    }
    let copy = rt.take_copy_request().unwrap();
    let text = copy.content().text().to_owned();
    assert!(text.contains("$$\n\\frac{1}{2}\n$$"), "{text}");
    assert!(text.contains("The root $x_1$ is one."), "{text}");
}
