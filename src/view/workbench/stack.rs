//! A dashboard in a narrow width (`narrow-layouts`): its panels one below the other, each to fold.
//!
//! The stored layout stays as it is, so the panels stand beside each other again when there is
//! room.

use crate::view::tokens::Readable;
use rune::{El, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::panels::{Dashboard, Link, attended};
use super::state::DashboardState;
use crate::model::base::Id;
use crate::view::messages::{MobileMessages, fill};
use crate::view::tokens::{Design, WidthClass, measures, text_roles};

impl<S: 'static> Dashboard<'_, S> {
    /// While the dashboard is narrower than the first breakpoint of the design layer, its panels
    /// stand below each other in the order of the layout, each `height` points high, and the
    /// dashboard scrolls. A panel folds to its title there. The layout does not change by that.
    pub fn stacked(mut self, height: f32) -> Self {
        self.stacked = Some(height.max(0.0));
        self
    }

    pub(super) fn stack(&self, kit: &Kit, state: &DashboardState, height: f32) -> El {
        let layout = measures(kit);
        let panels = state.drawn().panels();
        let panels = panels
            .into_iter()
            .map(|id| self.stacked_panel(kit, state, id, height));
        col()
            .key(format!("{}/stack", state.key))
            .w_full()
            .h_full()
            .gap(layout.space.group)
            .scroll(ScrollSpec::default())
            .children(panels.collect::<Vec<_>>())
    }

    fn stacked_panel(&self, kit: &Kit, state: &DashboardState, panel: &Id, height: f32) -> El {
        let (layout, roles) = (measures(kit), text_roles(kit));
        let (space, shape) = (layout.space, layout.shape);
        let title = self.title_of(panel).to_owned();
        let open = !state.folded.contains(panel);
        let key = |part: &str| format!("{}/stack/{}/{part}", state.key, panel.key_part());
        let messages = kit.ext::<MobileMessages>();
        let name = if open {
            &messages.panel_fold
        } else {
            &messages.panel_unfold
        };
        let (link, id) = (self.link.clone(), panel.clone());
        let sign = if open {
            &glyphs::CHEVRON_DOWN
        } else {
            &glyphs::CHEVRON_RIGHT
        };
        let fold = row()
            .key(key("fold"))
            .role("button")
            .selection_enabled(false)
            .label(fill(name, &[("title", &title)]))
            .expanded(open)
            .focusable(true)
            .press_on_return()
            .on_press(move |s: &mut S| {
                let folded = &mut (link.get_mut)(s).folded;
                if !folded.remove(&id) {
                    folded.insert(id.clone());
                }
            })
            .grow(1.0)
            .min_w(0.0)
            .min_h(layout.target)
            .items_center()
            .gap(space.related)
            .child(icon(sign, layout.icon.small).color(kit.c.icon_base))
            .child(
                text(title.clone())
                    .readable(kit)
                    .font(roles.style(roles.h5))
                    .color(kit.c.text_base)
                    .truncate()
                    .grow(1.0)
                    .min_w(0.0),
            );
        let (signs, line, edge, said) = attended(kit, state.presence(), panel);
        let way = self.maximizer(kit, &state.key, panel);
        let header = row()
            .items_center()
            .gap(space.related)
            .px(space.related)
            .py(space.control)
            .fill(kit.c.bg_deep)
            .radius(shape.panel - shape.line)
            .child(fold)
            .children(signs)
            .children(
                state
                    .can_maximize()
                    .then(|| self.maximize_button(kit, &way, false)),
            )
            .child(self.close(kit, &state.key, panel));
        let body = open.then(|| {
            el().h(height)
                .self_stretch()
                .padding(space.panel)
                .clip_soft(0.0)
                .child((self.content)(panel, kit))
        });
        col()
            .key(key("panel"))
            .role("region")
            .label(title)
            .description(said)
            .self_stretch()
            .radius(shape.panel)
            .fill(kit.c.bg_base)
            .border(line, edge)
            // The fill of the header would hide the line at the top.
            .padding(shape.line)
            .child(header)
            .children(body)
    }
}

impl<S: 'static> Link<S> {
    /// Remembers whether the dashboard is narrow, and draws it anew only when that changes.
    pub(super) fn watch_width(
        &self,
        kit: &Kit,
    ) -> impl Fn(&mut S, [f32; 4], &mut Tx) + 'static + use<S> {
        let (link, breakpoint) = (self.clone(), kit.ext::<Design>().breakpoint);
        move |s: &mut S, [_, _, width, _], tx| {
            let narrow = breakpoint.class(width) == WidthClass::Narrow;
            let state = (link.get_mut)(s);
            if std::mem::replace(&mut state.narrow, narrow) == narrow {
                tx.live_only();
            }
        }
    }
}
