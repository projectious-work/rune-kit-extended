//! The gallery pages of the editors, without a window. The pictures go to `target/gallery/editors/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![allow(dead_code, reason = "the gallery has more than this test uses")]
#![cfg(feature = "editors")]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/editor_window.rs"]
mod window;

use app::{Appearance, Gallery};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Mods, Runtime};
use window::{COMMAND, chord, click, focused, press, save, says, settle, write};

const SIZES: [((f32, f32), &str); 3] = [
    ((1200.0, 800.0), ""),
    ((800.0, 700.0), "-narrow"),
    ((390.0, 844.0), "-phone"),
];

fn open(dark: bool, size: (f32, f32), address: &str) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    rt.state.open_address(address);
    settle(&mut rt);
    rt
}

/// Pictures of a page in both appearances and all sizes.
fn pictures(address: &str, prepare: impl Fn(&mut Runtime<Gallery>)) {
    for dark in [false, true] {
        for (size, name) in SIZES {
            let mut rt = open(dark, size, address);
            prepare(&mut rt);
            let shade = if dark { "dark" } else { "light" };
            save(
                &mut rt,
                "editors",
                &format!("{address}-{shade}{name}.png"),
                size,
            );
        }
    }
}

#[test]
fn the_page_of_the_markdown_editor() {
    pictures("markdown-editor", |_| {});
    let mut rt = open(false, (1200.0, 800.0), "markdown-editor");
    click(&mut rt, "markdown/source");
    write(&mut rt, "New: ");
    assert!(says(&mut rt, "Not saved yet"));
    click(&mut rt, "markdown/save");
    assert!(says(&mut rt, "in memory."));
    click(&mut rt, "markdown/tools/image");
    assert!(says(&mut rt, "The plan of the new office"));
    save(
        &mut rt,
        "editors",
        "markdown-editor-picture.png",
        (1200.0, 800.0),
    );
    click(&mut rt, "markdown/tools/link");
    write(&mut rt, "javascript:x");
    press(&mut rt, Key::Enter);
    save(
        &mut rt,
        "editors",
        "markdown-editor-link.png",
        (1200.0, 800.0),
    );
    press(&mut rt, Key::Escape);
    click(&mut rt, "markdown/tools/headings");
    save(
        &mut rt,
        "editors",
        "markdown-editor-headings.png",
        (1200.0, 800.0),
    );
}

#[test]
fn the_page_of_the_block_editor() {
    let picture = |rt: &mut Runtime<Gallery>, name: &str| {
        let file = format!("block-editor-{name}.png");
        save(rt, "editors", &file, (1200.0, 800.0));
    };
    pictures("block-editor", |_| {});
    let mut rt = open(false, (1200.0, 800.0), "block-editor");
    click(&mut rt, "blocks/text/2");
    press(&mut rt, Key::End);
    write(&mut rt, " @");
    write(&mut rt, "be");
    assert!(says(&mut rt, "Ben Okafor"));
    picture(&mut rt, "mention");
    press(&mut rt, Key::Enter);
    assert!(says(&mut rt, "@Ben Okafor"));
    press(&mut rt, Key::Enter);
    write(&mut rt, "/");
    picture(&mut rt, "commands");
    write(&mut rt, "im");
    press(&mut rt, Key::Enter);
    click(&mut rt, "blocks/save");
    assert!(says(&mut rt, "of Markdown in memory."));
    picture(&mut rt, "image");
    click(&mut rt, "blocks/tools/block");
    picture(&mut rt, "menu");
}

#[test]
fn the_page_of_the_comments() {
    // High enough for the new conversations, which stand at the end of the list.
    let size = (1200.0, 1000.0);
    let picture = |rt: &mut Runtime<Gallery>, name: &str| {
        let file = format!("comments-{name}.png");
        save(rt, "editors", &file, size);
    };
    pictures("comments", |rt| click(rt, "comments/thread/c1/open"));
    let mut rt = open(false, size, "comments");
    click(&mut rt, "comments/thread/c1/open");
    click(&mut rt, "comments/thread/c1/reply");
    write(&mut rt, "Thank you.");
    click(&mut rt, "comments/thread/c1/reply/send");
    assert!(says(&mut rt, "Thank you."));
    click(&mut rt, "notes/text/3");
    press(&mut rt, Key::Home);
    for _ in 0..5 {
        chord(&mut rt, Key::Right, SHIFT);
    }
    click(&mut rt, "notes/tools/comment");
    write(&mut rt, "Are they strong enough?");
    assert!(says(&mut rt, "What we need"), "the text stays");
    picture(&mut rt, "new");
    click(&mut rt, "comments/new/send");
    assert!(says(&mut rt, "Are they strong enough?"));
    assert_eq!(focused(&mut rt), "Comments", "not the document");
    click(&mut rt, "comments/record");
    write(&mut rt, "Who has the key?");
    click(&mut rt, "comments/new/send");
    assert!(says(&mut rt, "Who has the key?"));
    picture(&mut rt, "record");
    click(&mut rt, "comments/thread/c1/resolve");
    assert!(!says(&mut rt, "Thank you."));
}

const SHIFT: Mods = Mods {
    shift: true,
    cmd: false,
    ..COMMAND
};
