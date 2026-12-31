//! What both views share: how they reach the state of the host, select and report.

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Cx, LiveRegion, RenderTier, RendererKind, Tx};
use rune_kit::Kit;
use rune_kit_extended::model::base::Id;

use super::messages::{SceneMessages, fill};
use super::state::Shared;
use crate::stage::Stage;
use crate::tone::Tone;
use crate::tools::Measurement;

/// What people did in a scene. `N` is 2 or 3, the number of coordinates.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SceneEvent<const N: usize> {
    /// The selection changed to these objects. The view shows it already.
    Selected(BTreeSet<Id>),
    /// Someone opened an object with a double click or with Enter.
    Opened(Id),
    /// Someone wants to move an object. The view shows it at its old place until the host moves it.
    Moved {
        /// The object.
        id: Id,
        /// Where it is.
        from: [f32; N],
        /// Where it should be.
        to: [f32; N],
    },
    /// Someone pressed on an object at a place.
    Pressed {
        /// The object.
        id: Id,
        /// The place in the scene.
        at: [f32; N],
        /// Which triangle or which of the points of a 3D object it was; 0 in 2D.
        part: usize,
    },
    /// Someone measured between two places.
    Measured(Measurement),
}

/// Where the host's state has what a view needs, and whom it tells.
pub(super) struct Base<S, const N: usize> {
    pub(super) name: String,
    pub(super) stage: Stage,
    pub(super) shared: Rc<dyn Fn(&S) -> &Shared>,
    pub(super) shared_mut: Rc<dyn Fn(&mut S) -> &mut Shared>,
    /// An object by its place in the scene.
    pub(super) row: Rows<S>,
    /// The place of an object in the scene.
    pub(super) place: Places<S>,
    /// What Enter on an object does instead of opening it, if a tool wants that.
    pub(super) enter: Enter<S, N>,
    pub(super) emit: Option<Emit<S, N>>,
}

type Rows<S> = Rc<dyn Fn(&S, usize) -> Option<Row>>;
type Places<S> = Rc<dyn Fn(&S, &Id) -> Option<usize>>;
/// Nothing where Enter opens the object, else the event of the tool, if there is one yet.
type Enter<S, const N: usize> = Rc<dyn Fn(&mut S, &Id) -> Option<Option<SceneEvent<N>>>>;
pub(super) type Emit<S, const N: usize> = Rc<dyn Fn(&mut S, SceneEvent<N>, &mut Tx)>;

impl<S, const N: usize> Clone for Base<S, N> {
    fn clone(&self) -> Self {
        Base {
            name: self.name.clone(),
            stage: self.stage.clone(),
            shared: Rc::clone(&self.shared),
            shared_mut: Rc::clone(&self.shared_mut),
            row: Rc::clone(&self.row),
            place: Rc::clone(&self.place),
            enter: Rc::clone(&self.enter),
            emit: self.emit.clone(),
        }
    }
}

/// An object as the list shows it.
pub(super) struct Row {
    pub(super) id: Id,
    pub(super) name: String,
    /// What the list shows instead of the name, which assistive technology still gets.
    pub(super) short: Option<String>,
    pub(super) state: String,
    pub(super) tone: Tone,
}

impl<S: 'static, const N: usize> Base<S, N> {
    pub(super) fn send(&self, s: &mut S, event: SceneEvent<N>, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Enter on an object: opens it, or gives it to the tool.
    pub(super) fn enter(&self, s: &mut S, id: Id, tx: &mut Tx) {
        match (self.enter)(s, &id) {
            None => self.send(s, SceneEvent::Opened(id), tx),
            Some(event) => {
                if let Some(event) = event {
                    self.send(s, event, tx);
                }
                tx.instant();
            }
        }
    }

    /// Selects one object, or none, and says and reports it. With `more` it is added or removed.
    pub(super) fn choose(
        &self,
        s: &mut S,
        chosen: Option<(Id, String)>,
        more: bool,
        messages: &SceneMessages,
        tx: &mut Tx,
    ) {
        let shared = (self.shared_mut)(s);
        let mut ids = if more {
            shared.selection.clone()
        } else {
            BTreeSet::new()
        };
        let name = chosen.as_ref().map(|(_, name)| name.clone());
        if let Some((id, _)) = chosen {
            if !(more && ids.remove(&id)) {
                ids.insert(id.clone());
            }
            shared.current = Some(id);
        }
        if !shared.select(ids.clone()) {
            return;
        }
        let count = ids.len().to_string();
        let said = match (ids.len(), name) {
            (0, _) => messages.nothing.clone(),
            (1, Some(name)) if !more => fill(&messages.selected, &[("name", &name)]),
            _ => fill(&messages.selected_count, &[("count", &count)]),
        };
        tx.announce(said, LiveRegion::Polite);
        self.send(s, SceneEvent::Selected(ids), tx);
    }
}

/// Whether Rune can draw a scene here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ready {
    Yes,
    /// The GPU is on its way.
    Soon,
    NoGpu,
    NoPainter,
}

/// Whether Rune can draw a scene that needs a GPU, or one that does not.
pub(super) fn ready<S>(stage: &Stage, cx: &Cx<S>, needs_gpu: bool) -> Ready {
    match (cx.renderer_kind(), cx.render_tier()) {
        _ if !stage.is_installed() => Ready::NoPainter,
        (RendererKind::Cpu, Some(RenderTier::SoftwareCpu)) if needs_gpu => Ready::NoGpu,
        (RendererKind::Cpu, _) if needs_gpu => Ready::Soon,
        _ => Ready::Yes,
    }
}

/// The texts of `kit`.
pub(super) fn messages(kit: &Kit) -> SceneMessages {
    kit.ext::<SceneMessages>().into_owned()
}
