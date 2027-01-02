//! Names for scripts and agents (`outside-control@v1`): every control of every page of the gallery
//! can be told apart from all others by its key and the keys around it.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "../examples/gallery/native.rs"]
#[allow(dead_code)] // The recording has tests of its own.
mod native;
#[path = "support/window.rs"]
mod window;

use std::collections::HashMap;

use app::{Gallery, PAGES};
use rune::{Env, Runtime};
use window::settle;

/// The pages with Rune's own examples, which stay as Rune shows them.
const OF_RUNE: &str = "rune-";

/// The key that a part of a path stands for; `None` for an element without a key.
fn key(part: &str) -> Option<String> {
    let Some(coded) = part.strip_prefix("#!") else {
        return (!part.starts_with('#')).then(|| part.to_owned());
    };
    let mut bytes = Vec::new();
    let mut rest = coded.as_bytes();
    while let [first, tail @ ..] = rest {
        match (first, tail) {
            (b'%', [high, low, after @ ..]) => {
                let pair = [*high, *low];
                let code = std::str::from_utf8(&pair).unwrap();
                bytes.push(u8::from_str_radix(code, 16).unwrap());
                rest = after;
            }
            _ => {
                bytes.push(*first);
                rest = tail;
            }
        }
    }
    Some(String::from_utf8(bytes).unwrap())
}

/// The keys from the window down to this element.
fn keys(path: &str) -> Vec<String> {
    path.split('/').filter_map(key).collect()
}

/// The controls of a page that no script can name, one line each.
fn nameless(rt: &Runtime<Gallery>) -> Vec<String> {
    let all: Vec<_> = rt
        .elements()
        .iter()
        .map(|e| (e.clone(), keys(&e.path)))
        .collect();
    // How many elements each end of a path of keys names.
    let mut ends: HashMap<String, usize> = HashMap::new();
    for (_, keys) in all.iter().filter(|(e, _)| e.key.is_some()) {
        for from in 0..keys.len() {
            *ends.entry(keys[from..].join("/")).or_default() += 1;
        }
    }
    let controls = all.iter().filter(|(e, _)| e.focusable);
    let wrong = controls.filter(|(e, keys)| {
        e.key.is_none() || (0..keys.len()).all(|from| ends[&keys[from..].join("/")] > 1)
    });
    let unsaid = all.iter().filter(|(e, _)| e.focusable);
    let unsaid = unsaid.filter(|(e, _)| e.label.is_none() && e.text.is_none());
    wrong
        .chain(unsaid)
        .map(|(e, keys)| format!("{:?} {:?} in {}", e.role, e.label, keys.join(" > ")))
        .collect()
}

fn pages(share: usize) {
    let mut wrong = Vec::new();
    for (at, page) in PAGES.into_iter().enumerate() {
        if at % 4 != share || page.id().starts_with(OF_RUNE) {
            continue;
        }
        let mut gallery = Gallery::new();
        gallery.set_page(page);
        let mut rt = Runtime::new(gallery, app::view, (1200.0, 2400.0), Env::new(false, 1.0));
        rt.poll = Some(app::poll);
        settle(&mut rt);
        wrong.extend(
            nameless(&rt)
                .into_iter()
                .map(|w| format!("{}: {w}", page.id())),
        );
    }
    assert!(
        wrong.is_empty(),
        "{} controls:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn ouc_001_every_control_has_a_name_of_its_own_1() {
    pages(0);
}

#[test]
fn ouc_001_every_control_has_a_name_of_its_own_2() {
    pages(1);
}

#[test]
fn ouc_001_every_control_has_a_name_of_its_own_3() {
    pages(2);
}

#[test]
fn ouc_001_every_control_has_a_name_of_its_own_4() {
    pages(3);
}

fn options(all: &[&str]) -> Result<Option<native::Options>, String> {
    native::parse(all.iter().map(|o| (*o).to_owned()))
}

#[test]
fn ouc_010_the_access_is_open_only_with_the_option() {
    let closed = options(&[]).unwrap().unwrap();
    assert!(closed.for_rune().is_empty());
    let open = options(&["--control", "/tmp/a.sock"]).unwrap().unwrap();
    assert_eq!(open.for_rune(), ["--inspect-socket", "/tmp/a.sock"]);
}

#[test]
fn ouc_011_a_wrong_option_is_refused() {
    assert!(options(&["--control"]).is_err());
    assert!(options(&["--control", "--record"]).is_err());
    assert!(options(&["--control", "a", "--control", "b"]).is_err());
}
