//! `Breadcrumbs`: the path to the current place.

use crate::view::tokens::Readable;
use rune::{Current, El, Tx, icon, row, text};
use rune_kit::{Button, ButtonVariant, Kit, Link, LinkVariant, glyphs};

use super::Emit;
use crate::model::base::{Id, effort};
use crate::view::messages::Messages;
use crate::view::tokens::measures;

/// The longest path that is shown whole.
const WHOLE: usize = 4;

/// One place on the path.
#[derive(Clone, Debug, PartialEq)]
pub struct Crumb {
    /// Its identity, unique in the path.
    pub id: Id,
    /// Its name.
    pub label: String,
}

impl Crumb {
    /// A part of the path.
    pub fn new(id: Id, label: impl Into<String>) -> Crumb {
        Crumb {
            id,
            label: label.into(),
        }
    }
}

/// What the user did on the path.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum BreadcrumbEvent {
    /// The user chose a place.
    Selected(Id),
    /// The user wants to see the whole path; the host answers with [`Breadcrumbs::expanded`].
    Expanded,
}

/// The path to the current place, which is the last crumb. A long path hides its middle.
#[must_use = "build gives the element"]
pub struct Breadcrumbs<'a> {
    key: String,
    crumbs: &'a [Crumb],
    expanded: bool,
    emit: Option<Emit<BreadcrumbEvent>>,
    #[cfg(feature = "viewers-base")]
    each: Option<Each>,
}

/// Changes the element of a place that can be chosen.
#[cfg(feature = "viewers-base")]
type Each = Box<dyn Fn(El, &Id) -> El>;

impl<'a> Breadcrumbs<'a> {
    /// The path `crumbs`.
    pub fn new(key: impl Into<String>, crumbs: &'a [Crumb]) -> Breadcrumbs<'a> {
        Breadcrumbs {
            key: key.into(),
            crumbs,
            expanded: false,
            emit: None,
            #[cfg(feature = "viewers-base")]
            each: None,
        }
    }

    /// Changes the element of each place that can be chosen, such as to let it take a drop.
    #[cfg(feature = "viewers-base")]
    pub(in crate::view) fn each(mut self, f: impl Fn(El, &Id) -> El + 'static) -> Self {
        self.each = Some(Box::new(f));
        self
    }

    /// Whether a long path is shown whole.
    pub fn expanded(mut self, on: bool) -> Breadcrumbs<'a> {
        self.expanded = on;
        self
    }

    /// Reports what the user does.
    pub fn on_event<S: 'static>(
        mut self,
        f: impl Fn(&mut S, BreadcrumbEvent, &mut Tx) + 'static,
    ) -> Breadcrumbs<'a> {
        self.emit = Some(Emit::new(f));
        self
    }

    /// Enabled controls that report nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> Breadcrumbs<'a> {
        self.emit = Some(Emit::idle());
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let count = self.crumbs.len();
        let hidden = if self.expanded || count <= WHOLE {
            0..0
        } else {
            1..count - 2
        };
        let mut items = Vec::new();
        for (i, crumb) in self.crumbs.iter().enumerate() {
            let place = if i == hidden.start && !hidden.is_empty() {
                self.more(kit, &messages.more_crumbs)
            } else if hidden.contains(&i) {
                continue;
            } else if i + 1 == count {
                self.here(kit, crumb)
            } else {
                self.link(kit, crumb)
            };
            if i > 0 {
                let size = measures(kit).icon.small;
                items.push(icon(&glyphs::CHEVRON_RIGHT, size).color(kit.c.icon_muted));
            }
            items.push(place);
        }
        row()
            .key(self.key)
            .role("navigation")
            .label(messages.breadcrumbs.clone())
            .gap(measures(kit).space.control)
            .items_center()
            .children(items)
    }

    fn link(&self, kit: &Kit, crumb: &Crumb) -> El {
        // Assistive technology still gets the whole name.
        let link = Link::new(&*effort::name(&crumb.label)).variant(LinkVariant::Muted);
        let link = match &self.emit {
            Some(emit) => {
                link.on_press(emit.handler(Some(BreadcrumbEvent::Selected(crumb.id.clone()))))
            }
            None => link.disabled(true),
        };
        let target = measures(kit).target;
        let link = link.build(kit).min_w(target).min_h(target).key(format!(
            "{}/crumb/{}",
            self.key,
            crumb.id.key_part()
        ));
        let link = link.label(crumb.label.clone());
        #[cfg(feature = "viewers-base")]
        if let Some(each) = &self.each {
            return each(link, &crumb.id);
        }
        link
    }

    fn here(&self, kit: &Kit, crumb: &Crumb) -> El {
        text(effort::name(&crumb.label).into_owned())
            .readable(kit)
            .font(kit.ty.ui)
            .color(kit.c.text_base)
            .key(format!("{}/crumb/{}", self.key, crumb.id.key_part()))
            .label(crumb.label.clone())
            .current(Current::Page)
    }

    fn more(&self, kit: &Kit, name: &str) -> El {
        let button = Button::new("…")
            .variant(ButtonVariant::Ghost)
            .help(name)
            .press_on_return(true);
        let button = match &self.emit {
            Some(emit) => button.on_press(emit.handler(Some(BreadcrumbEvent::Expanded))),
            None => button.disabled(true),
        };
        button
            .build(kit)
            .key(format!("{}/more", self.key))
            .label(name.to_owned())
    }
}
