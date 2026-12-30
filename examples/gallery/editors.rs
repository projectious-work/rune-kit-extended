//! The pages of the editors: a made-up document in Markdown and as blocks. The gallery is the host: it keeps the saved
//! text in memory and chooses a picture for the user.

use std::cell::Cell;

use rune::El;
use rune::image::{Image, ImageCache};
use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::editor::{
    BlockEditor, BlockEditorEvent, BlockEditorState, MarkdownEditor, MarkdownEditorEvent,
    MarkdownEditorState, MentionChoice,
};

#[path = "comments.rs"]
pub mod comments;
#[path = "together.rs"]
pub mod together;

use super::{Gallery, layout, phone, space};

const MARKDOWN: &str = "\
# Move to the new office

We move on **19 June**. The lift is ours *until noon*.

## Before the move

- [x] Order two vans
- [x] Tell the post office
- [ ] Label the boxes by room
  - Blue for the workshop
  - Green for the kitchen

## Who does what

| Task | Person | Until |
| --- | --- | --- |
| Pack the books | Ben | 12 June |
| Carry the plants | Ada | 18 June |
| Hand over the keys | Chris | 20 June |

> The door code changes on the day of the move. Ask Ada for it.

Turn the heating on the evening before:

```
heating --room all --from 18:00
```

More about the building is on [its page](https://office.example/building).
";

const BLOCKS: &str = "\
# Open day in the workshop

We show our work on **5 September**, from ten to four. Type / for a new block, or @ for a name.

## Before the day

- [x] Ask the neighbours for their parking places
- [ ] Print the plan of the rooms
  - One for the gate
  - One for each floor
- [ ] Try the sound in the hall

## Stations

| Station | Person | Seats |
| --- | --- | ---: |
| Wood turning | Ada | 12 |
| Repairs | Ben | 8 |
| Bicycle course | Chris | 20 |

A station with $s$ seats and $g$ groups in an hour has room for this many guests until four:

$$
G = \\underbrace{(16 - 10)}_{\\text{hours}} \\cdot g \\cdot s
$$

> Children only with their parents at the lathe.

![The plan of the ground floor](plan.png)
";

/// The state of the pages.
pub struct Editors {
    markdown: MarkdownEditorState,
    blocks: BlockEditorState,
    pub(super) talk: comments::Talk,
    pub(super) both: together::Both,
    /// What the host says below the editor.
    said: String,
    picture: Image,
    /// The width beside the navigation, as the last view had it.
    pub(super) room: Cell<f32>,
}

/// The address of the picture that the gallery chooses.
const PICTURE: &str = "plan.png";

/// A plan of two rooms, drawn here so that nothing has to be loaded.
fn plan() -> Image {
    let (wide, high) = (320_u32, 160_u32);
    let mut pixels = Vec::new();
    for y in 0..high {
        for x in 0..wide {
            let edge = x < 4 || y < 4 || x >= wide - 4 || y >= high - 4;
            let wall = (x > 190 && x < 195) && !(60..100).contains(&y);
            let color = if edge || wall {
                [90, 104, 128, 255]
            } else if x <= 190 {
                [214, 228, 246, 255]
            } else {
                [222, 240, 226, 255]
            };
            pixels.extend(color);
        }
    }
    ImageCache::new(std::sync::Arc::new(|| {})).rgba(wide, high, pixels)
}

impl Editors {
    pub fn new() -> Editors {
        let mut markdown = MarkdownEditorState::new("markdown");
        let _ = markdown.open(MARKDOWN);
        let mut blocks = BlockEditorState::new("blocks");
        let _ = blocks.open_markdown(BLOCKS);
        Editors {
            markdown,
            blocks,
            talk: comments::Talk::new(),
            both: together::Both::new(),
            said: String::from("Nothing saved in this session."),
            picture: plan(),
            room: Cell::new(f32::MAX),
        }
    }

    fn event(&mut self, event: MarkdownEditorEvent) {
        match event {
            MarkdownEditorEvent::Save { request, text } => {
                self.said = format!("Saved {} bytes in memory.", text.len());
                let _ = self.markdown.saved(request);
            }
            MarkdownEditorEvent::ImageWanted(request) => {
                let words = "The plan of the new office";
                let _ = self.markdown.insert_image(request, words, PICTURE);
            }
            MarkdownEditorEvent::Link(_) => {
                self.said = String::from("The host decides whether to open this link.");
            }
            _ => {}
        }
    }

    fn block_event(&mut self, event: BlockEditorEvent) {
        match event {
            BlockEditorEvent::Save { request, document } => {
                let bytes = document.to_markdown().len();
                self.said = format!("Saved {bytes} bytes of Markdown in memory.");
                let _ = self.blocks.saved(request);
            }
            BlockEditorEvent::ImageWanted(request) => {
                let words = "The plan of the ground floor";
                let _ = self.blocks.insert_image(request, words, PICTURE);
            }
            BlockEditorEvent::MentionsWanted { request, query } => {
                let query = query.to_lowercase();
                let found = PEOPLE.iter().enumerate();
                let found = found.filter(|(_, (name, _))| name.to_lowercase().contains(&query));
                let found = found.map(|(at, (name, detail))| MentionChoice {
                    id: Id::new(format!("person-{at}")),
                    name: (*name).into(),
                    detail: (*detail).into(),
                });
                let _ = self
                    .blocks
                    .mentions(request, Loadable::Ready(found.collect()));
            }
            BlockEditorEvent::Link(_) => {
                self.said = String::from("The host decides whether to open this link.");
            }
            _ => {}
        }
    }
}

/// Whom a document can name.
const PEOPLE: [(&str, &str); 4] = [
    ("Ada Lind", "Workshop"),
    ("Ben Okafor", "Repairs"),
    ("Chris Vega", "Courses"),
    ("Dana Moreau", "Reception"),
];

/// The page `markdown-editor`; the boxes of its toolbar go to `layer`.
fn markdown(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    let editors = &state.editors;
    let picture = editors.picture.clone();
    let editor = MarkdownEditor::new(
        |s: &Gallery| &s.editors.markdown,
        |s: &mut Gallery| &mut s.editors.markdown,
    )
    .stacked(phone::compact(k).on || editors.room.get() < space::NARROW)
    .image_button(true)
    .images(move |address| (address == PICTURE).then(|| picture.clone()))
    .on_event(|s, event, _| s.editors.event(event))
    .build(state, k, layer);
    framed(k, editor, layout::status(k, "markdown/said", &editors.said))
}

/// The page `block-editor`; its menus go to `layer`.
fn blocks(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    let editors = &state.editors;
    let picture = editors.picture.clone();
    let editor = BlockEditor::new(
        |s: &Gallery| &s.editors.blocks,
        |s: &mut Gallery| &mut s.editors.blocks,
    )
    .stacked(phone::compact(k).on || editors.room.get() < space::NARROW)
    .image_button(true)
    .mentions(true)
    .images(move |address| (address == PICTURE).then(|| picture.clone()))
    .on_event(|s, event, _| s.editors.block_event(event))
    .build(state, k, layer);
    framed(k, editor, layout::status(k, "blocks/said", &editors.said))
}

/// An editor that fills the page, with the words of the host above it.
fn framed(k: &Kit, editor: El, said: El) -> El {
    layout::told(k, None, said, layout::card(k, editor), None)
}

/// The page that is open.
pub fn page(state: &Gallery, k: &Kit) -> El {
    if state.page() == super::Page::BlockEditor {
        blocks(state, k, &mut Vec::new())
    } else {
        markdown(state, k, &mut Vec::new())
    }
}

/// The menus and boxes of the open page, over the whole window.
pub fn layers(state: &Gallery, k: &Kit) -> Vec<El> {
    let mut layer = Vec::new();
    match state.page() {
        super::Page::MarkdownEditor => drop(markdown(state, k, &mut layer)),
        super::Page::BlockEditor => drop(blocks(state, k, &mut layer)),
        super::Page::Comments => drop(comments::page(state, k, &mut layer)),
        super::Page::Together => drop(together::page(state, k, &mut layer)),
        _ => {}
    }
    layer
}
