//! What a panel offers, and how it gets on a canvas.

use crate::model::base::ModelError;
use crate::model::canvas::{
    CanvasColor, Card, Element, Form, Hue, Layout, Mind, Note, Object, Outline, OutlineGroup,
    Records, Table, Template, TemplateWords, Topic,
};
use crate::view::canvas::{CanvasState, CanvasTool};
use crate::view::messages::CanvasCreateMessages;

/// The room between a template and what is already on the canvas, in points of the drawing.
const BESIDE: f32 = 80.0;

/// One thing that can be put on a canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CreateItem {
    /// A rectangle.
    Rectangle,
    /// A diamond.
    Diamond,
    /// An ellipse.
    Ellipse,
    /// Another shape.
    Outline(Outline),
    /// A sticky note.
    Note,
    /// A card.
    Card,
    /// A table.
    Table,
    /// Records as columns of cards.
    Board,
    /// Records as a time line.
    Timeline,
    /// A mind map.
    Mind,
    /// A drawing to begin with.
    Template(Template),
}

/// A kind of things that a panel offers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CreateKind {
    /// Shapes.
    #[default]
    Shapes,
    /// Notes, tables and other objects.
    Objects,
    /// Templates.
    Templates,
}

impl CreateKind {
    /// All of them, in the order in which they are offered.
    pub const ALL: [CreateKind; 3] = [
        CreateKind::Shapes,
        CreateKind::Objects,
        CreateKind::Templates,
    ];

    pub(super) fn name(self, messages: &CanvasCreateMessages) -> &str {
        match self {
            CreateKind::Shapes => &messages.shapes,
            CreateKind::Objects => &messages.objects,
            CreateKind::Templates => &messages.templates,
        }
    }

    /// What is offered, in groups with their headings; a kind of one group has none.
    pub(super) fn groups(
        self,
        messages: &CanvasCreateMessages,
    ) -> Vec<(Option<&str>, Vec<CreateItem>)> {
        match self {
            CreateKind::Shapes => OutlineGroup::ALL
                .into_iter()
                .map(|group| {
                    let own = Outline::ALL.iter().filter(|o| o.group() == group);
                    let own = own.map(|o| CreateItem::Outline(*o));
                    let first: &[CreateItem] = match group {
                        OutlineGroup::Basic => &[
                            CreateItem::Rectangle,
                            CreateItem::Diamond,
                            CreateItem::Ellipse,
                        ],
                        _ => &[],
                    };
                    let heading = match group {
                        OutlineGroup::Basic => &messages.group_basic,
                        OutlineGroup::Flow => &messages.group_flow,
                        OutlineGroup::Arrows => &messages.group_arrows,
                        OutlineGroup::Remarks => &messages.group_remarks,
                    };
                    (
                        Some(heading.as_str()),
                        first.iter().copied().chain(own).collect(),
                    )
                })
                .collect(),
            CreateKind::Objects => vec![(
                None,
                vec![
                    CreateItem::Note,
                    CreateItem::Card,
                    CreateItem::Table,
                    CreateItem::Board,
                    CreateItem::Timeline,
                    CreateItem::Mind,
                ],
            )],
            CreateKind::Templates => {
                let all = Template::ALL.into_iter().map(CreateItem::Template);
                vec![(None, all.collect())]
            }
        }
    }
}

impl CreateItem {
    /// What it is called.
    pub(super) fn name(self, messages: &CanvasCreateMessages) -> &str {
        match self {
            CreateItem::Rectangle => &messages.rectangle,
            CreateItem::Diamond => &messages.diamond,
            CreateItem::Ellipse => &messages.ellipse,
            CreateItem::Outline(outline) => messages.outline(outline),
            CreateItem::Note => &messages.note,
            CreateItem::Card => &messages.card,
            CreateItem::Table => &messages.table,
            CreateItem::Board => &messages.board,
            CreateItem::Timeline => &messages.timeline,
            CreateItem::Mind => &messages.mind,
            CreateItem::Template(template) => messages.template(template),
        }
    }

    /// The part of the key of its tile.
    pub(super) fn part(self) -> String {
        match self {
            CreateItem::Rectangle => "rectangle".into(),
            CreateItem::Diamond => "diamond".into(),
            CreateItem::Ellipse => "ellipse".into(),
            CreateItem::Outline(outline) => format!("shape-{}", outline.name()),
            CreateItem::Note => "note".into(),
            CreateItem::Card => "card".into(),
            CreateItem::Table => "table".into(),
            CreateItem::Board => "board".into(),
            CreateItem::Timeline => "timeline".into(),
            CreateItem::Mind => "mind".into(),
            CreateItem::Template(template) => format!("template-{}", template.name()),
        }
    }

    /// Whether each word of a search is in its name, or in the words that mean the same.
    pub(super) fn matches(self, query: &str, messages: &CanvasCreateMessages) -> bool {
        let more = match self {
            CreateItem::Rectangle => &messages.rectangle_words,
            CreateItem::Diamond => &messages.diamond_words,
            CreateItem::Ellipse => &messages.ellipse_words,
            CreateItem::Outline(outline) => outline.name(),
            _ => "",
        };
        let own = format!("{} {more}", self.name(messages)).to_lowercase();
        let query = query.to_lowercase();
        query.split_whitespace().all(|word| own.contains(word))
    }

    /// The form and the size of a new shape.
    pub(super) fn shape(self) -> Option<(Form, [f32; 2])> {
        Some(match self {
            CreateItem::Rectangle => (Form::Rectangle, [160.0, 100.0]),
            CreateItem::Diamond => (Form::Diamond, [160.0, 120.0]),
            CreateItem::Ellipse => (Form::Ellipse, [140.0, 100.0]),
            CreateItem::Outline(outline) => (Form::Shape(outline), outline.usual_size()),
            _ => return None,
        })
    }

    /// A new object.
    fn object(self, words: &TemplateWords) -> Option<Object> {
        Some(match self {
            CreateItem::Note => Object::Note(Note::default()),
            CreateItem::Card => Object::Card(Card::default()),
            CreateItem::Table => Object::Table(Table {
                columns: vec![160.0; 3],
                rows: vec![vec![String::new(); 3]; 4],
            }),
            CreateItem::Board | CreateItem::Timeline => {
                let mut list = Records::default();
                list.layout = if self == CreateItem::Board {
                    Layout::Columns
                } else {
                    Layout::Timeline
                };
                Object::Records(list)
            }
            CreateItem::Mind => {
                let [_, topic, ..] = &words.mind_map;
                Object::Mind(Mind {
                    root: Topic {
                        text: topic.clone(),
                        ..Topic::default()
                    },
                })
            }
            _ => return None,
        })
    }
}

impl CanvasState {
    /// Puts a new thing on the canvas, with its middle at a point of the drawing, and chooses it. It is
    /// one step to undo. Without a point a shape or an object comes to the middle of the view, and a
    /// template beside what is already there, which then shows.
    ///
    /// # Errors
    ///
    /// More than the limits of a canvas allow, or a drawing that can only be read.
    pub fn create(
        &mut self,
        item: CreateItem,
        words: &TemplateWords,
        at: Option<[f32; 2]>,
    ) -> Result<(), ModelError> {
        if self.reads {
            return Err(ModelError::InvalidDomain);
        }
        self.stop();
        if let CreateItem::Template(template) = item {
            return self.begin_with(template, words, at);
        }
        if let Some(object) = item.object(words) {
            let note = matches!(object, Object::Note(_));
            let id = self.put_object(object, at)?;
            if note {
                // Paper has a color, also where new shapes have none.
                let fill = self.look.fill.unwrap_or(CanvasColor::Named(Hue::Yellow));
                self.canvas
                    .change(&[id], |element| element.look.fill = Some(fill));
            }
            return Ok(());
        }
        let Some((form, [w, h])) = item.shape() else {
            return Err(ModelError::InvalidDomain);
        };
        let [x, y] = at.unwrap_or_else(|| self.middle());
        let id = self.canvas.free_id("shape");
        let mut element = Element::new(id.clone(), form, [x - w / 2.0, y - h / 2.0, w, h]);
        element.look = self.look;
        self.place(vec![element])?;
        self.choose([id]);
        Ok(())
    }

    fn begin_with(
        &mut self,
        template: Template,
        words: &TemplateWords,
        at: Option<[f32; 2]>,
    ) -> Result<(), ModelError> {
        let drawing = template.canvas(words)?;
        let own = CanvasState::box_of(drawing.elements()).unwrap_or_default();
        let there = CanvasState::box_of(self.canvas.elements());
        let to = match (at, there) {
            (Some([x, y]), _) => [x - own[2] / 2.0, y - own[3] / 2.0],
            (None, Some([x, y, w, _])) => [x + w + BESIDE, y],
            (None, None) => [0.0, 0.0],
        };
        let middle = [to[0] + own[2] / 2.0, to[1] + own[3] / 2.0];
        if !self.put(&drawing, Some(middle)) {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_elements",
            });
        }
        // What is in a frame moves with it.
        let canvas = &self.canvas;
        self.chosen.retain(|id| {
            let element = canvas.get(id);
            element.is_some_and(|e| matches!(e.form, Form::Frame(_)))
        });
        self.show([to[0], to[1], own[2], own[3]]);
        Ok(())
    }

    /// Adds elements in one step.
    fn place(&mut self, elements: Vec<Element>) -> Result<(), ModelError> {
        let before = self.canvas.clone();
        self.canvas.add_all(elements)?;
        self.commit(before);
        self.tool = CanvasTool::Select;
        Ok(())
    }
}
