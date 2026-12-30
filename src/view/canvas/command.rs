//! What the user can do with the drawing beside drawing: by key, by menu or by a button of the host.

use rune::{Key, KeyEvent};

use super::panel::CanvasPanel;
use super::state::{CanvasState, GRID};
use super::tool::CanvasTool;
use crate::model::base::Id;
use crate::model::canvas::{
    Arrangement, Canvas, ClusterBy, Edge, Form, Kind, Object, Order, Side, Stop, align,
    cluster_out, convert, copy_out, distribute, duplicate, flip, frame_around, group, grow, joined,
    lay_out, notes_to_table, paste_in, table_to_notes, ungroup, with_framed,
};

/// How far an arrow key moves elements, and with Shift, in points of the drawing.
const NUDGE: [f32; 2] = [1.0, 5.0];
/// How far an arrow key moves the view, in points.
const PAN: f32 = 60.0;
/// The room between elements that are put in order, in points of the drawing.
const BETWEEN: f32 = 20.0;
/// One step of the scale.
const ZOOM: f32 = 1.2;
/// How far a copy stands beside the original, in points of the drawing.
const BESIDE: f32 = 10.0;

/// Something to do with a drawing. [`CanvasState::run`] does it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CanvasCommand {
    /// Takes the last step back.
    Undo,
    /// Takes the step again that was taken back last.
    Redo,
    /// Chooses everything that is not locked.
    ChooseAll,
    /// Chooses nothing, or ends what is going on.
    Stop,
    /// Chooses the element after the chosen one, in their order.
    Next,
    /// Chooses the element before the chosen one.
    Previous,
    /// Removes what is chosen.
    Remove,
    /// Copies what is chosen, beside it.
    Duplicate,
    /// Joins what is chosen to a group.
    Group,
    /// Takes the chosen groups apart.
    Ungroup,
    /// Moves what is chosen above or below the others.
    Order(Reorder),
    /// Aligns what is chosen.
    Align(Edge),
    /// Puts what is chosen at even distances from left to right.
    SpreadAcross,
    /// Puts what is chosen at even distances from top to bottom.
    SpreadDown,
    /// Mirrors what is chosen, left to right.
    FlipAcross,
    /// Mirrors what is chosen, top to bottom.
    FlipDown,
    /// Makes what is chosen another kind, with its text and its color.
    Turn(Kind),
    /// Makes one table of the chosen notes.
    ToTable,
    /// Makes notes of the chosen table.
    ToNotes,
    /// Puts what is chosen in order.
    Arrange(Arrangement),
    /// Sorts what is chosen into piles by what they have in common.
    Sort(ClusterBy),
    /// Puts a frame around what is chosen.
    FrameAround,
    /// Locks what is chosen, or unlocks it.
    Lock,
    /// Unlocks all.
    UnlockAll,
    /// Writes the text of the chosen element.
    Write,
    /// Draws the shape of the tool that is taken in the middle of the view.
    Set,
    /// Adds a copy of the chosen shape at this side, joined by an arrow.
    Grow(Side),
    /// Moves what is chosen a little, or a little more; without a choice, the view.
    Nudge(Side, bool),
    /// Shows the drawing larger.
    ZoomIn,
    /// Shows the drawing smaller.
    ZoomOut,
    /// Shows the drawing in life size.
    ZoomReset,
    /// Shows the whole drawing.
    ShowAll,
    /// Shows what is chosen.
    ShowChosen,
    /// Shows the grid, or hides it.
    Grid,
    /// Snaps to others, or stops that.
    Snap,
    /// Takes a tool.
    Take(CanvasTool),
    /// Asks for a comment about what is chosen, or takes the tool that puts one on the drawing.
    Comment,
    /// Shows the marks of the comments on the drawing, or hides them.
    ShowComments,
    /// Keeps the tool after it was used, or not.
    KeepTool,
    /// Goes along an arrow to the element at this side.
    Follow(Side),
    /// Opens a panel, or closes it.
    Panel(CanvasPanel),
    /// Looks for a text on the canvas, in the panel with its contents.
    Find,
    /// Shows the small map of the whole drawing, or hides it.
    Map,
    /// Hides the pointers of the others and what they have chosen, or shows them.
    Others,
    /// Calls everyone to the part of the drawing that the user sees.
    Gather,
    /// Shows the list of keys, or hides it.
    Help,
    /// Puts the chosen notes and cards into the nearest list.
    Land,
}

/// A new place in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reorder {
    /// Above all others.
    Front,
    /// One step up.
    Forward,
    /// One step down.
    Backward,
    /// Below all others.
    Back,
}

impl From<Reorder> for Order {
    fn from(order: Reorder) -> Order {
        match order {
            Reorder::Front => Order::Front,
            Reorder::Forward => Order::Forward,
            Reorder::Backward => Order::Backward,
            Reorder::Back => Order::Back,
        }
    }
}

fn side(key: &Key) -> Option<Side> {
    Some(match key {
        Key::Left => Side::Left,
        Key::Right => Side::Right,
        Key::Up => Side::Top,
        Key::Down => Side::Bottom,
        _ => return None,
    })
}

/// What a key means while no text is written. Copy, cut and paste need the clipboard and are not here.
pub(super) fn command_of(event: &KeyEvent) -> Option<CanvasCommand> {
    use CanvasCommand as C;
    let mods = event.mods;
    let command = mods.cmd || mods.ctrl;
    if let Some(side) = side(&event.key) {
        return match (command, mods.alt) {
            (true, false) => Some(C::Grow(side)),
            (false, true) => Some(C::Follow(side)),
            (false, false) => Some(C::Nudge(side, mods.shift)),
            _ => None,
        };
    }
    match &event.key {
        Key::Escape => Some(C::Stop),
        Key::Delete | Key::Backspace => Some(C::Remove),
        Key::Enter if mods.alt => Some(C::Land),
        Key::Enter if !command => Some(C::Write),
        Key::PageDown => Some(C::Next),
        Key::PageUp => Some(C::Previous),
        // So a letter with Cmd or Ctrl comes from the window.
        Key::Command(letter) => of_letter(*letter, true, mods.shift, mods.alt),
        Key::Text(text) => {
            let mut letters = text.chars();
            let letter = letters.next()?.to_ascii_lowercase();
            if letters.next().is_some() {
                return None;
            }
            of_letter(letter, command, mods.shift, mods.alt)
        }
        _ => None,
    }
}

fn of_letter(letter: char, command: bool, shift: bool, alt: bool) -> Option<CanvasCommand> {
    use CanvasCommand as C;
    Some(match (letter, command, shift, alt) {
        ('z', true, false, _) => C::Undo,
        ('z', true, true, _) | ('y', true, ..) => C::Redo,
        ('a', true, false, _) => C::ChooseAll,
        ('d', true, ..) => C::Duplicate,
        ('f', true, false, _) => C::Find,
        ('g', true, false, _) => C::Group,
        ('g', true, true, _) => C::Ungroup,
        ('l', true, true, _) => C::Lock,
        (']' | '}', true, true, _) => C::Order(Reorder::Front),
        ('[' | '{', true, true, _) => C::Order(Reorder::Back),
        (']', true, false, _) => C::Order(Reorder::Forward),
        ('[', true, false, _) => C::Order(Reorder::Backward),
        ('+' | '=', true, ..) => C::ZoomIn,
        ('-' | '_', true, ..) => C::ZoomOut,
        ('0', true, ..) => C::ZoomReset,
        ('\'', true, ..) => C::Grid,
        ('1' | '!', false, true, _) => C::ShowAll,
        ('2' | '@' | '"', false, true, _) => C::ShowChosen,
        ('h', false, true, _) => C::FlipAcross,
        ('v', false, true, _) => C::FlipDown,
        ('s', false, _, true) => C::Snap,
        ('?', false, ..) => C::Help,
        ('+', false, ..) => C::Panel(CanvasPanel::Create),
        ('s', false, false, false) => C::Panel(CanvasPanel::Look),
        ('m', false, false, false) => C::Map,
        ('c', false, false, false) => C::Comment,
        ('c', false, true, false) => C::ShowComments,
        ('t', false, true, _) => C::Panel(CanvasPanel::Session),
        ('q', false, false, false) => C::KeepTool,
        ('u', false, false, false) => C::Others,
        (letter, false, false, false) => C::Take(CanvasTool::of_key(letter)?),
        _ => return None,
    })
}

impl CanvasCommand {
    /// Whether it only looks, so that it also works on a drawing that can only be read.
    pub(super) fn looks(self) -> bool {
        matches!(
            self,
            CanvasCommand::Stop
                | CanvasCommand::ZoomIn
                | CanvasCommand::ZoomOut
                | CanvasCommand::ZoomReset
                | CanvasCommand::ShowAll
                | CanvasCommand::Nudge(..)
                | CanvasCommand::Help
                | CanvasCommand::Others
                | CanvasCommand::Gather
                | CanvasCommand::Map
                | CanvasCommand::Find
                | CanvasCommand::Next
                | CanvasCommand::Previous
                | CanvasCommand::Follow(_)
                | CanvasCommand::Panel(
                    CanvasPanel::Contents
                        | CanvasPanel::Slides
                        | CanvasPanel::Remarks
                        | CanvasPanel::Poker
                        | CanvasPanel::Session
                )
                | CanvasCommand::Comment
                | CanvasCommand::ShowComments
                | CanvasCommand::Take(CanvasTool::Hand | CanvasTool::Laser | CanvasTool::Comment)
        )
    }
}

impl CanvasState {
    /// Whether a command has something to act on now.
    pub fn can(&self, command: CanvasCommand) -> bool {
        use CanvasCommand as C;
        let count = self.chosen.len();
        let free = !self.picked().iter().any(|e| e.locked);
        let known = !self.picked().iter().any(|e| self.hides(e));
        if self.reads && !command.looks() {
            return false;
        }
        match command {
            C::Undo => self.can_undo(),
            C::Redo => self.can_redo(),
            C::Comment | C::Take(CanvasTool::Comment) => self.talks(),
            C::ShowComments | C::Panel(CanvasPanel::Remarks) => self.hears(),
            C::Remove | C::Order(_) | C::FlipAcross | C::FlipDown => count > 0 && free,
            C::Duplicate | C::ShowChosen | C::Lock => count > 0,
            C::Group | C::Align(_) => count > 1 && free,
            C::SpreadAcross | C::SpreadDown => count > 2 && free,
            C::Turn(to) => {
                let other = |kind: Option<Kind>| kind.is_some_and(|kind| kind != to);
                free && known && self.picked().iter().any(|e| other(Kind::of(e)))
            }
            C::Arrange(_) | C::Sort(_) => count > 1 && free,
            C::FrameAround => count > 0 && self.frames_around(),
            C::ToTable => free && known && self.holds(|object| matches!(object, Object::Note(_))),
            C::ToNotes => {
                count == 1 && free && self.holds(|object| matches!(object, Object::Table(_)))
            }
            C::Ungroup => free && self.picked().iter().any(|e| !e.groups.is_empty()),
            C::Write | C::Grow(_) => count == 1 && free && known,
            C::Follow(_) => count == 1 && known,
            C::Land => self.can_land(),
            C::UnlockAll => self.canvas.elements().any(|e| e.locked),
            C::ChooseAll | C::Next | C::Previous => !self.canvas.is_empty(),
            C::Others | C::Gather => self.people().others().next().is_some(),
            _ => true,
        }
    }

    /// Does something with the drawing. Gives whether there was something to do.
    pub fn run(&mut self, command: CanvasCommand) -> bool {
        use CanvasCommand as C;
        if self.reads && !command.looks() {
            return false;
        }
        match command {
            C::Stop => return self.step_back(),
            C::Undo => return self.undo(),
            C::Redo => return self.redo(),
            _ => {}
        }
        self.stop();
        match command {
            C::Comment => return self.remark_chosen(),
            C::ShowComments | C::Take(CanvasTool::Comment) if !self.can(command) => return false,
            C::ShowComments => self.talk.hidden = !self.talk.hidden,
            C::ChooseAll => {
                let free = self.canvas.elements().filter(|e| !e.locked);
                self.chosen = free.map(|e| e.id.clone()).collect();
                self.tool = CanvasTool::Select;
            }
            C::Land => return self.land(),
            C::Next => return self.walk(false),
            C::Previous => return self.walk(true),
            C::Write => {
                let only = match self.chosen.as_slice() {
                    [only] => Some(only.clone()),
                    _ => None,
                };
                let entered = only.is_some_and(|id| self.enter(&id));
                return entered || self.write_chosen() || self.set_down();
            }
            C::Set => return self.set_down(),
            C::Nudge(side, far) => self.nudge(side, far),
            C::ZoomIn => self.zoom(ZOOM),
            C::ZoomOut => self.zoom(1.0 / ZOOM),
            C::ZoomReset => self.zoom(1.0 / self.scale()),
            C::ShowAll => self.show_all(),
            C::ShowChosen => match self.around() {
                Some(_) => {
                    let area = CanvasState::box_of(self.picked()).unwrap_or_default();
                    self.show(area);
                }
                None => return false,
            },
            C::Grid => self.grid = !self.grid,
            C::Snap => self.snaps = !self.snaps,
            C::Take(tool) => self.set_tool(tool),
            C::KeepTool => self.keeps = !self.keeps,
            C::Others if self.can(command) => self.hide_others(!self.others_are_hidden()),
            C::Gather => return self.gather(),
            C::Help => self.help = !self.help,
            C::Find => self.set_panel(CanvasPanel::Contents, true),
            C::Map => self.panels.map = !self.panels.map,
            C::Panel(panel) => self.set_panel(panel, !self.panel_is_open(panel)),
            C::Follow(side) => return self.follow_arrow(side),
            _ if !self.can(command) => return false,
            _ => return self.change(command),
        }
        true
    }

    /// The commands that change the drawing.
    fn change(&mut self, command: CanvasCommand) -> bool {
        use CanvasCommand as C;
        let before = self.canvas.clone();
        let ids = self.chosen.clone();
        let canvas = &mut self.canvas;
        match command {
            C::Remove => {
                canvas.remove(&ids);
                canvas.drop_unused_images();
                let mut deck = std::mem::take(&mut canvas.deck);
                deck.tidy(canvas);
                canvas.deck = deck;
                self.chosen.clear();
            }
            C::Duplicate => {
                let ids = self.readable_ids(&ids);
                if ids.is_empty() {
                    return false;
                }
                self.chosen = duplicate(&mut self.canvas, &ids, [BESIDE; 2]);
            }
            C::Group => {
                group(canvas, &ids);
            }
            C::Ungroup => ungroup(canvas, &ids),
            C::Order(order) => canvas.reorder(&ids, order.into()),
            C::Align(edge) => align(canvas, &ids, edge),
            C::SpreadAcross => distribute(canvas, &ids, false),
            C::SpreadDown => distribute(canvas, &ids, true),
            C::FlipAcross => flip(canvas, &ids, false),
            C::FlipDown => flip(canvas, &ids, true),
            C::Turn(to) => {
                if convert(canvas, &ids, to).is_empty() {
                    return false;
                }
                self.fresh = true;
            }
            C::ToTable => match notes_to_table(canvas, &ids) {
                Some(id) => {
                    self.chosen = vec![id];
                    self.fresh = true;
                }
                None => return false,
            },
            C::ToNotes => {
                let notes = table_to_notes(canvas, &ids[0]);
                if notes.is_empty() {
                    return false;
                }
                self.chosen = notes;
            }
            C::Arrange(arrangement) => lay_out(canvas, &ids, arrangement, BETWEEN),
            C::Sort(by) => {
                cluster_out(canvas, &ids, by, Arrangement::Grid, BETWEEN);
            }
            C::FrameAround => match frame_around(canvas, &ids, "") {
                Some(id) => self.chosen = vec![id],
                None => return false,
            },
            C::Lock => {
                let lock = !self.picked().iter().all(|e| e.locked);
                self.canvas.change(&ids, |element| element.locked = lock);
                if lock {
                    self.chosen.clear();
                }
            }
            C::UnlockAll => {
                let all: Vec<Id> = canvas.elements().map(|e| e.id.clone()).collect();
                canvas.change(&all, |element| element.locked = false);
            }
            C::Grow(side) => match grow(canvas, &ids[0], side) {
                Ok(id) => {
                    self.reveal(&id);
                    self.chosen = vec![id];
                }
                Err(_) => return false,
            },
            _ => return false,
        }
        let ids = self.chosen.clone();
        crate::model::canvas::settle(&mut self.canvas, &ids);
        self.commit(before)
    }

    /// Whether the chosen elements are objects of this kind, all of them.
    fn holds(&self, kind: fn(&Object) -> bool) -> bool {
        let picked = self.picked();
        !picked.is_empty()
            && picked
                .iter()
                .all(|e| matches!(&e.form, Form::Object(object) if kind(object)))
    }

    /// Whether something else than frames is chosen.
    fn frames_around(&self) -> bool {
        let picked = self.picked();
        picked.iter().any(|e| !matches!(e.form, Form::Frame(_)))
    }

    /// One step out of what the user is in: a menu, a gesture, a text, a group, the choice, a tool.
    fn step_back(&mut self) -> bool {
        if self.menu.take().is_some() || std::mem::take(&mut self.help) {
            return true;
        }
        if matches!(self.doing, Some(super::gesture::Doing::Line { .. })) {
            self.end_line(true);
            return true;
        }
        if self.cancel() || self.finish_writing() || self.leave() {
            return true;
        }
        if self.inside.take().is_some() || self.stop_following() {
            return true;
        }
        if !self.chosen.is_empty() {
            self.chosen.clear();
            return true;
        }
        let was = std::mem::take(&mut self.tool);
        if self.reads {
            self.tool = CanvasTool::Hand;
        }
        was != self.tool
    }

    /// The next element in the order in which one reads the drawing. Those that are locked are read, too,
    /// where the drawing is only looked at.
    fn walk(&mut self, back: bool) -> bool {
        let way = self.panels.overview.way(&self.canvas, &self.canvas.deck);
        let mut now = self.chosen.last().cloned();
        for _ in way.stops() {
            let stop: Option<&Stop> = if back {
                way.before(now.as_ref())
            } else {
                way.after(now.as_ref())
            };
            let Some(stop) = stop else {
                return false;
            };
            now = stop.ids.first().cloned();
            let locked = |id: &Id| self.canvas.get(id).is_none_or(|e| e.locked);
            if self.reads || !stop.ids.iter().any(locked) {
                self.go(stop);
                return true;
            }
        }
        false
    }

    fn follow_arrow(&mut self, side: Side) -> bool {
        let next = match self.chosen.as_slice() {
            [only] => joined(&self.canvas, only, side),
            _ => None,
        };
        let Some(next) = next else {
            return false;
        };
        self.reveal(&next);
        self.chosen = vec![next];
        true
    }

    fn zoom(&mut self, factor: f32) {
        let middle = self.view.get().map(|v| v / 2.0);
        self.camera_mut().zoom(factor, middle);
    }

    fn nudge(&mut self, side: Side, far: bool) {
        let [x, y] = match side {
            Side::Left => [-1.0, 0.0],
            Side::Right => [1.0, 0.0],
            Side::Top => [0.0, -1.0],
            Side::Bottom => [0.0, 1.0],
        };
        if self.chosen.is_empty() || self.reads {
            self.camera_mut().pan([-x * PAN, -y * PAN]);
            return;
        }
        if self.picked().iter().any(|e| e.locked) {
            return;
        }
        let step = if self.grid {
            GRID
        } else {
            NUDGE[usize::from(far)]
        };
        let before = self.canvas.clone();
        let ids = with_framed(&self.canvas, &self.chosen);
        self.shift_by(&ids, [x * step, y * step]);
        self.commit(before);
        let id = self.chosen[0].clone();
        self.reveal(&id);
    }

    /// Sets down what the tool draws in the middle of the view, for those who draw without a pointer.
    fn set_down(&mut self) -> bool {
        let at = self.middle();
        let pointer = super::gesture::Pointer {
            at,
            reach: 1.0,
            clicks: 1,
            ..super::gesture::Pointer::default()
        };
        match self.tool {
            CanvasTool::Rectangle
            | CanvasTool::Diamond
            | CanvasTool::Ellipse
            | CanvasTool::Frame => {
                self.press(pointer, [0.0; 2]);
                self.release(pointer);
            }
            CanvasTool::Arrow | CanvasTool::Line => {
                let to = [at[0] + 80.0, at[1]];
                let from = [at[0] - 80.0, at[1]];
                self.press(
                    super::gesture::Pointer {
                        at: from,
                        ..pointer
                    },
                    [0.0; 2],
                );
                let id = match &self.doing {
                    Some(super::gesture::Doing::Line { id, .. }) => id.clone(),
                    _ => return false,
                };
                self.canvas
                    .change(&[id], |element| element.set_points(&[from, to]));
                self.end_line(false);
            }
            CanvasTool::Text | CanvasTool::Comment => {
                self.press(pointer, [0.0; 2]);
            }
            _ => return false,
        }
        true
    }

    /// What is chosen, as a drawing of its own to copy.
    pub fn copied(&self) -> Option<Canvas> {
        let ids = self.readable_ids(&self.chosen);
        let copy = copy_out(&self.canvas, &ids);
        (!copy.is_empty()).then_some(copy)
    }

    /// Puts another drawing on this one, with its middle at `at` or in the middle of the view, and
    /// chooses it. Gives whether there was room for it.
    pub fn put(&mut self, drawing: &Canvas, at: Option<[f32; 2]>) -> bool {
        let Some([x, y, w, h]) = CanvasState::box_of(drawing.elements()) else {
            return false;
        };
        self.stop();
        let [ax, ay] = at.unwrap_or_else(|| self.middle());
        let before = self.canvas.clone();
        let by = [ax - x - w / 2.0, ay - y - h / 2.0];
        let ids = paste_in(&mut self.canvas, drawing, by);
        if ids.is_empty() {
            self.canvas = before;
            return false;
        }
        self.chosen = ids;
        self.tool = CanvasTool::Select;
        self.fresh = true;
        self.commit(before)
    }
}
