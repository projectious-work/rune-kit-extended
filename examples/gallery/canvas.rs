//! The page `canvas`: a drawing of how an order is handled, to go on with.

use rune::{El, Tx};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::canvas::{
    Attachment, Canvas, CanvasColor, Course, Element, Form, Hand, Hatch, Head, Hue, Look, Slot,
    TextAlign, Words,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasEvent, CanvasState, CanvasView};

use super::{Gallery, export, layout};

/// The state of the page.
pub struct Sketch {
    state: CanvasState,
}

fn shape(id: &str, form: Form, area: [f32; 4], words: &str, color: Hue) -> Element {
    let mut element = Element::new(Id::new(id), form, area);
    element.look = Look {
        ink: CanvasColor::Named(color),
        fill: Some(CanvasColor::Named(color)),
        hatch: Hatch::Lines,
        ..Look::default()
    };
    element.label = Some(Words::new(words));
    element
}

fn written(id: &str, at: [f32; 2], size: f32, words: &str) -> Element {
    let words = Words {
        size,
        align: TextAlign::Left,
        ..Words::new(words)
    };
    let lines = words.text.lines().count() as f32;
    let wide = words.text.lines().map(|l| l.chars().count()).max();
    let area = [
        at[0],
        at[1],
        wide.unwrap_or_default() as f32 * size * 0.6,
        lines * size * 1.25,
    ];
    Element::new(Id::new(id), Form::Text(words), area)
}

fn arrow(id: &str, points: &[[f32; 2]], ends: [&str; 2], words: Option<&str>) -> Element {
    let mut element = Element::line(Id::new(id), points, [Head::None, Head::Arrow]);
    if let Form::Line(line) = &mut element.form {
        line.course = Course::Curved;
        line.ends = ends.map(|to| {
            Some(Attachment {
                to: Id::new(to),
                at: [0.5, 0.5],
                gap: 6.0,
            })
        });
    }
    element.label = words.map(|words| Words {
        size: 16.0,
        ..Words::new(words)
    });
    element
}

fn drawing() -> Result<Canvas, ModelError> {
    let mut canvas = Canvas::new();
    let frame = Element::new(
        Id::new("frame"),
        Form::Frame("From order to parcel".into()),
        [-40.0, -110.0, 900.0, 560.0],
    );
    let mut line = Element::line(
        Id::new("underline"),
        &[[0.0, -36.0], [90.0, -30.0], [230.0, -38.0], [330.0, -33.0]],
        [Head::None; 2],
    );
    line.look.ink = CanvasColor::Named(Hue::Red);
    line.look.width = 4.0;
    line.look.hand = Hand::Quick;
    if let Form::Line(line) = &mut line.form {
        line.course = Course::Curved;
    }
    let mut plain = written(
        "remark",
        [20.0, 380.0],
        16.0,
        "Ask the warehouse:\nwho packs on Saturday?",
    );
    plain.look.ink = CanvasColor::Named(Hue::Gray);
    canvas.add_all([
        frame,
        written("title", [0.0, -82.0], 32.0, "How an order leaves us"),
        line,
        shape(
            "order",
            Form::Ellipse,
            [0.0, 40.0, 180.0, 100.0],
            "Order arrives",
            Hue::Green,
        ),
        shape(
            "check",
            Form::Diamond,
            [290.0, 10.0, 200.0, 160.0],
            "In stock?",
            Hue::Yellow,
        ),
        shape(
            "pack",
            Form::Rectangle,
            [610.0, 45.0, 190.0, 90.0],
            "Pack the parcel",
            Hue::Blue,
        ),
        shape(
            "buy",
            Form::Rectangle,
            [295.0, 290.0, 190.0, 90.0],
            "Order from the supplier",
            Hue::Red,
        ),
        shape(
            "send",
            Form::Rectangle,
            [610.0, 290.0, 190.0, 90.0],
            "Send it",
            Hue::Violet,
        ),
        arrow(
            "a1",
            &[[186.0, 90.0], [284.0, 90.0]],
            ["order", "check"],
            None,
        ),
        arrow(
            "a2",
            &[[496.0, 90.0], [604.0, 90.0]],
            ["check", "pack"],
            Some("yes"),
        ),
        arrow(
            "a3",
            &[[390.0, 176.0], [390.0, 284.0]],
            ["check", "buy"],
            Some("no"),
        ),
        arrow(
            "a4",
            &[[705.0, 141.0], [705.0, 284.0]],
            ["pack", "send"],
            None,
        ),
        arrow(
            "a5",
            &[[491.0, 320.0], [560.0, 240.0], [640.0, 141.0]],
            ["buy", "pack"],
            None,
        ),
        plain,
    ])?;
    Ok(canvas)
}

impl Sketch {
    /// The page as it is first shown.
    pub fn new() -> Sketch {
        Sketch {
            state: CanvasState::new(drawing().unwrap_or_default()),
        }
    }

    fn event(&mut self, event: CanvasEvent) {
        // An application saves here, opens a picture, or follows a link.
        let _ = (self, event);
    }
}

/// A view of the application on the canvas.
fn slot(_: &Gallery, slot: &Slot, size: [f32; 2], k: &Kit) -> El {
    layout::status(k, &format!("canvas/slot/{}", slot.kind), &slot.name).size(size[0], size[1])
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let view = CanvasView::new(
        "canvas",
        "How an order leaves us",
        |s: &Gallery| &s.sketch.state,
        |s: &mut Gallery| &mut s.sketch.state,
    )
    .on_event(|s: &mut Gallery, event, _: &mut Tx| s.sketch.event(event))
    .slots(slot);
    let view = view.build_in(state, k, &mut state.standard.layers.borrow_mut());
    let view = export::on(state, k, "canvas", |g| &g.sketch.state, view);
    layout::work(k, None, layout::panel(k, view), None)
}
