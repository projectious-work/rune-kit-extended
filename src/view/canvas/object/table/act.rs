//! What the user does in a table.

use std::ops::RangeInclusive;
use std::rc::Rc;

use rune::{Drag, Key, KeyEvent, KeyPlatform, LiveRegion, Mods, Phase, TextEdit, Tx};

use super::lines::{Lines, fitted, natural};
use crate::model::canvas::{
    CanvasColor, CellRange, Object, TEXT, Table, TableAxis, TableCell, TextAlign, cells_from_text,
    cells_to_text,
};
use crate::view::canvas::object::ObjectLink;
use crate::view::canvas::writing::Fonts;
use crate::view::messages::CanvasTableMessages;

/// How far the pointer goes before a press becomes a drag, in points of the window.
const SLOP: f32 = 4.0;

/// The text of a cell while it is written.
#[derive(Debug)]
pub(super) struct Writing {
    pub(super) at: [usize; 2],
    pub(super) edit: TextEdit,
    /// Whether it began with a letter. Then the arrow keys go on to the next cell.
    quick: bool,
}

/// A drag that goes on.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Pull {
    /// Over cells, to choose them; `again` if the press was on the one that was chosen.
    Cells { again: bool },
    /// The edge after a row or column, whose size was this one.
    Edge(TableAxis, usize, f32),
    /// Rows or columns, with the edge to which they would go.
    Lines(TableAxis, Option<usize>),
    /// A press to add a row or column at the end.
    Add(TableAxis),
}

/// A second line of the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Drawer {
    Fill,
    More,
}

/// What the user does in it, beside its content.
#[derive(Debug, Default)]
pub(in crate::view) struct TableState {
    /// Where the choice began, as row and column.
    from: [usize; 2],
    /// Where it ends; the keys go on from here.
    to: [usize; 2],
    pub(super) writing: Option<Writing>,
    pub(super) pull: Option<Pull>,
    /// The table with what is not taken yet, and its size.
    pub(super) draft: Option<(Table, [f32; 2])>,
    pub(super) drawer: Option<Drawer>,
    /// Whether the table was changed since the user went into it. Then its element is as large as it.
    settled: bool,
}

impl TableState {
    /// What is written and not taken yet, when the user goes elsewhere: the changed object, with a new
    /// size where it needs one.
    pub(in crate::view) fn finish(&mut self, old: &Table) -> Option<(Table, Option<[f32; 2]>)> {
        self.writing.take()?;
        let (table, size) = self.draft.take()?;
        (table != *old).then_some((table, Some(size)))
    }

    /// The chosen cells.
    pub(super) fn range(&self, table: &Table) -> CellRange {
        table.whole(CellRange::new(self.from, self.to))
    }

    fn choose(&mut self, table: &Table, range: CellRange) {
        let last = table.all().to;
        self.from = [0, 1].map(|i| range.from[i].min(last[i]));
        self.to = [0, 1].map(|i| range.to[i].min(last[i]));
    }

    /// The cell from which a choice goes on.
    pub(super) fn first(&self, table: &Table) -> [usize; 2] {
        let last = table.all().to;
        table.owner([0, 1].map(|i| self.from[i].min(last[i]))).from
    }

    /// Whether all of these rows or columns are chosen, and nothing else.
    fn holds(&self, table: &Table, axis: TableAxis, at: usize) -> bool {
        let range = self.range(table);
        range.along(axis).contains(&at) && spans(table, axis, range.along(axis)) == range
    }
}

/// All cells of some rows or columns.
pub(super) fn spans(table: &Table, axis: TableAxis, lines: RangeInclusive<usize>) -> CellRange {
    let mut out = table.all();
    out.from[axis as usize] = *lines.start();
    out.to[axis as usize] = *lines.end();
    out
}

/// What can be done with the chosen cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::view) enum TableCommand {
    /// A new row above or a new column to the left.
    Before(TableAxis),
    /// A new row below or a new column to the right.
    After(TableAxis),
    Remove(TableAxis),
    /// One place up or to the left.
    Back(TableAxis),
    /// One place down or to the right.
    Forth(TableAxis),
    /// Higher rows or wider columns.
    More(TableAxis),
    Less(TableAxis),
    /// Names in the first row or column, or no longer.
    Head(TableAxis),
    /// Merges the cells, or takes them apart.
    Merge,
    Bold,
    Align(TextAlign),
    Fill(Option<CanvasColor>),
    Clear,
}

/// By how much a command makes rows and columns larger, in points of the drawing.
const STEP: [f32; 2] = [8.0, 20.0];

impl TableCommand {
    /// Whether it would do something. A step that would only fail says so before.
    pub(in crate::view) fn can(self, table: &Table, state: &TableState) -> bool {
        let range = state.range(table);
        match self {
            TableCommand::Remove(axis) => range.count(axis) < table.count(axis),
            TableCommand::Back(axis) => range.from[axis as usize] > 0,
            TableCommand::Forth(axis) => range.to[axis as usize] + 1 < table.count(axis),
            TableCommand::Merge => range.from != range.to,
            _ => true,
        }
    }

    /// Whether the chosen cells have it already.
    pub(in crate::view) fn is_on(self, table: &Table, state: &TableState) -> bool {
        let range = state.range(table);
        let all = |f: &dyn Fn(&TableCell) -> bool| {
            let own = range.cells().filter(|at| table.owner(*at).from == *at);
            own.filter_map(|at| table.cell(at)).all(f)
        };
        match self {
            TableCommand::Head(axis) => table.has_head(axis),
            TableCommand::Merge => table.merged().iter().any(|m| m.meets(&range)),
            TableCommand::Bold => all(&|cell| cell.bold),
            TableCommand::Align(align) => all(&|cell| cell.align == align),
            TableCommand::Fill(fill) => all(&|cell| cell.fill == fill),
            _ => false,
        }
    }

    /// Changes the table, and what is chosen with it. Gives whether something changed.
    pub(in crate::view) fn run(self, table: &mut Table, state: &mut TableState) -> bool {
        let range = state.range(table);
        let on = self.is_on(table, state);
        let mut moves = |table: &mut Table, axis: TableAxis, to: usize| {
            let count = range.count(axis);
            let Some(at) = table.shift(axis, range.along(axis), to) else {
                return false;
            };
            let mut new = range;
            new.from[axis as usize] = at;
            new.to[axis as usize] = at + count - 1;
            state.choose(table, new);
            true
        };
        match self {
            TableCommand::Before(axis) | TableCommand::After(axis) => {
                let i = axis as usize;
                let at = if matches!(self, TableCommand::Before(_)) {
                    range.from[i]
                } else {
                    range.to[i] + 1
                };
                let done = table.insert(axis, at, range.count(axis));
                if done {
                    let new = at..=at + range.count(axis) - 1;
                    // The same cells in the new rows or columns.
                    let mut cells = range;
                    cells.from[i] = *new.start();
                    cells.to[i] = *new.end();
                    state.choose(table, cells);
                }
                done
            }
            TableCommand::Remove(axis) => {
                let i = axis as usize;
                let done = table.remove(axis, range.from[i], range.count(axis));
                let mut cells = range;
                cells.to[i] = range.from[i];
                state.choose(table, cells);
                done
            }
            TableCommand::Back(axis) => {
                let at = range.from[axis as usize].checked_sub(1);
                // Over the whole of a merged cell.
                let at = at.map(|at| table.whole(spans(table, axis, at..=at)).from[axis as usize]);
                at.is_some_and(|at| moves(table, axis, at))
            }
            TableCommand::Forth(axis) => {
                let at = range.to[axis as usize] + 1;
                at < table.count(axis) && {
                    let to = table.whole(spans(table, axis, at..=at)).to[axis as usize] + 1;
                    moves(table, axis, to)
                }
            }
            TableCommand::More(axis) | TableCommand::Less(axis) => {
                let step = STEP[axis as usize];
                let by = if matches!(self, TableCommand::More(_)) {
                    step
                } else {
                    -step
                };
                let mut done = false;
                for at in range.along(axis) {
                    let size = table.sizes(axis)[at] + by;
                    done |= table.set_size(axis, at, size);
                }
                done
            }
            TableCommand::Head(axis) => {
                table.set_head(axis, !on);
                true
            }
            TableCommand::Merge if on => table.split(range),
            TableCommand::Merge => table.merge(range),
            TableCommand::Bold => table.change(range, |cell| cell.bold = !on),
            TableCommand::Align(align) => table.change(range, |cell| cell.align = align),
            TableCommand::Fill(fill) => table.change(range, |cell| cell.fill = fill),
            TableCommand::Clear => table.change(range, |cell| cell.text.clear()),
        }
    }
}

/// What lies under the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Spot {
    Cell([usize; 2]),
    /// The edge after a row or column.
    Edge(TableAxis, usize),
    /// The strip beside a row or above a column.
    Grip(TableAxis, usize),
    /// The strip behind the last row or column.
    Add(TableAxis),
    Nothing,
}

/// The sizes of what surrounds the table, in points of the drawing.
#[derive(Clone, Copy, Debug)]
pub(super) struct Around {
    /// The breadth of the strips on all sides.
    pub(super) strip: f32,
    /// How near an edge is still hit.
    pub(super) reach: f32,
}

impl Around {
    /// What is at a place of the table. A finger hits edges in the strips only, because it could not
    /// hit a small cell between them otherwise.
    pub(super) fn spot(&self, lines: &Lines, table: &Table, at: [f32; 2], finger: bool) -> Spot {
        use TableAxis::{Columns, Rows};
        let [wide, high] = lines.size();
        let [x, y] = at;
        let inside = [(0.0..high).contains(&y), (0.0..wide).contains(&x)];
        let reach = if finger { 2.5 * self.reach } else { self.reach };
        for (axis, own, other) in [(Columns, x, y), (Rows, y, x)] {
            let i = axis as usize;
            let over = (-self.strip..0.0).contains(&other);
            let along = own > -reach && own < lines.size()[1 - i] + reach;
            if !(over || !finger && inside[1 - i]) || !along {
                continue;
            }
            let (edge, far) = lines.near(axis, own);
            // Not where a merged cell goes over the edge.
            let cell = [lines.line(Rows, y), lines.line(Columns, x)];
            let cut = !over && {
                let own = table.owner(cell);
                own.from[i] < edge && edge <= own.to[i]
            };
            if edge > 0 && far <= reach && !cut {
                return Spot::Edge(axis, edge - 1);
            }
            if over && inside[i] {
                return Spot::Grip(axis, lines.line(axis, own));
            }
        }
        let behind = |v: f32, end: f32| v >= end && v < end + self.strip;
        match inside {
            [true, true] => Spot::Cell([lines.line(Rows, y), lines.line(Columns, x)]),
            [true, false] if behind(x, wide) => Spot::Add(Columns),
            [false, true] if behind(y, high) => Spot::Add(Rows),
            _ => Spot::Nothing,
        }
    }
}

/// How the handlers of a table reach it.
pub(super) struct Act<S> {
    pub(super) link: ObjectLink<S>,
    pub(super) key: Rc<str>,
    pub(super) fonts: Fonts,
    /// The size of its element.
    pub(super) size: [f32; 2],
    pub(super) around: Around,
    pub(super) messages: Rc<CanvasTableMessages>,
}

impl<S> Clone for Act<S> {
    fn clone(&self) -> Act<S> {
        Act {
            link: self.link.clone(),
            key: Rc::clone(&self.key),
            messages: Rc::clone(&self.messages),
            ..*self
        }
    }
}

impl<S: 'static> Act<S> {
    pub(super) fn grid(&self) -> String {
        format!("{}/grid", self.key)
    }

    pub(super) fn field(&self) -> String {
        format!("{}/write", self.key)
    }

    pub(super) fn state<'s>(&self, s: &'s mut S) -> &'s mut TableState {
        &mut (self.link.state_mut)(s).table
    }

    /// The table as it shows now, with the sizes that its element gives it.
    fn table(&self, s: &mut S) -> Option<(Table, Lines)> {
        if let Some((table, size)) = &self.state(s).draft {
            let table = table.clone();
            let lines = Lines::new(&table, *size, &self.fonts);
            return Some((table, lines));
        }
        let Object::Table(mut table) = (self.link.object)(s)? else {
            return None;
        };
        // The element may have another size since these handlers were made.
        let size = if self.state(s).settled {
            natural(&table, &self.fonts)
        } else {
            self.size
        };
        let lines = Lines::new(&table, size, &self.fonts);
        lines.settle(&mut table);
        Some((table, lines))
    }

    /// Changes the table as one step.
    pub(super) fn edit(
        &self,
        s: &mut S,
        tx: &mut Tx,
        f: impl FnOnce(&mut Table, &mut TableState) -> bool,
    ) -> bool {
        self.finish(s, tx);
        let Some((mut table, _)) = self.table(s) else {
            return false;
        };
        let done = f(&mut table, self.state(s));
        if done {
            self.take(s, table, tx);
        }
        done
    }

    fn take(&self, s: &mut S, table: Table, tx: &mut Tx) {
        let size = natural(&table, &self.fonts);
        let state = self.state(s);
        state.draft = None;
        state.settled = true;
        (self.link.change)(s, Object::Table(table), Some(size), tx);
    }

    pub(super) fn run(&self, s: &mut S, command: TableCommand, tx: &mut Tx) -> bool {
        let done = self.edit(s, tx, |table, state| command.run(table, state));
        if !done && matches!(command, TableCommand::Before(_) | TableCommand::After(_)) {
            tx.announce(self.messages.full.clone(), LiveRegion::Polite);
        }
        tx.focus(self.grid(), false);
        done
    }

    /// Begins to write a cell; with a letter, its text is replaced.
    fn write(&self, s: &mut S, letter: Option<&str>, tx: &mut Tx) {
        self.finish(s, tx);
        let Some((table, _)) = self.table(s) else {
            return;
        };
        let state = self.state(s);
        let at = state.first(&table);
        let old = table.cell(at).map_or("", |cell| cell.text.as_str());
        let mut edit = TextEdit::new(old);
        edit.set_max_len(Some(TEXT));
        if let Some(letter) = letter {
            edit.set_selection(0, edit.text.len());
            edit.insert(letter);
        } else {
            edit.set_caret(edit.text.len());
        }
        state.choose(&table, CellRange::one(at));
        state.writing = Some(Writing {
            at,
            edit,
            quick: letter.is_some(),
        });
        if letter.is_some() {
            self.typed(s);
        }
        tx.focus(self.field(), true);
    }

    /// Shows what was typed, and makes room for it.
    pub(super) fn typed(&self, s: &mut S) {
        let Some((mut table, _)) = self.table(s) else {
            return;
        };
        let state = self.state(s);
        let Some(writing) = &state.writing else {
            return;
        };
        table.write(writing.at, &writing.edit.text);
        let size = natural(&table, &self.fonts);
        self.state(s).draft = Some((table, size));
    }

    /// Takes what was written. Gives whether something was being written.
    pub(super) fn finish(&self, s: &mut S, tx: &mut Tx) -> bool {
        if self.state(s).writing.is_none() {
            return false;
        }
        if let Some(Object::Table(old)) = (self.link.object)(s)
            && let Some((new, _)) = self.state(s).finish(&old)
        {
            self.take(s, new, tx);
        }
        let state = self.state(s);
        state.writing = None;
        state.draft = None;
        true
    }

    /// Goes to a cell beside the one where the keys are. With `keeps`,
    /// the choice grows to there.
    fn walk(&self, s: &mut S, axis: TableAxis, back: bool, keeps: bool, tx: &mut Tx) {
        self.finish(s, tx);
        let Some((table, _)) = self.table(s) else {
            return;
        };
        let state = self.state(s);
        let i = axis as usize;
        let own = table.owner(if keeps { state.to } else { state.first(&table) });
        let mut to = if keeps { state.to } else { own.from };
        to[i] = if back {
            own.from[i].saturating_sub(1)
        } else {
            (own.to[i] + 1).min(table.count(axis) - 1)
        };
        if keeps {
            state.to = to;
        } else {
            state.choose(&table, CellRange::one(table.owner(to).from));
        }
    }

    /// Goes to the next cell in the order in which one reads. After the last one, a new row begins.
    fn next(&self, s: &mut S, back: bool, tx: &mut Tx) {
        self.finish(s, tx);
        let Some((table, _)) = self.table(s) else {
            return;
        };
        let now = self.state(s).first(&table);
        let mut own = table
            .all()
            .cells()
            .filter(|at| table.owner(*at).from == *at);
        let next = if back {
            own.take_while(|at| *at != now).last()
        } else {
            own.by_ref().find(|at| *at == now);
            own.next()
        };
        if let Some(next) = next {
            self.state(s).choose(&table, CellRange::one(next));
        } else if !back {
            self.edit(s, tx, |table, state| {
                let rows = table.count(TableAxis::Rows);
                let done = table.insert(TableAxis::Rows, rows, 1);
                state.choose(table, CellRange::one(if done { [rows, 0] } else { now }));
                done
            });
        }
    }

    fn copy(&self, s: &mut S, tx: &mut Tx) {
        if let Some((table, _)) = self.table(s) {
            let range = self.state(s).range(&table);
            tx.copy(cells_to_text(&table.texts(range)));
        }
    }

    /// Puts in what the clipboard holds. A single text fills all chosen cells.
    pub(super) fn put(&self, s: &mut S, text: &str, tx: &mut Tx) -> bool {
        if text.is_empty() {
            return false;
        }
        let Ok(cells) = cells_from_text(text) else {
            tx.announce(self.messages.full.clone(), LiveRegion::Assertive);
            return false;
        };
        let mut fits = true;
        let done = self.edit(s, tx, |table, state| {
            let range = state.range(table);
            if let [row] = cells.as_slice()
                && let [text] = row.as_slice()
            {
                return table.change(range, |cell| cell.text.clone_from(text));
            }
            match table.paste(range.from, &cells) {
                Ok(range) => {
                    state.choose(table, range);
                    true
                }
                Err(_) => {
                    fits = false;
                    false
                }
            }
        });
        if !fits {
            tx.announce(self.messages.full.clone(), LiveRegion::Assertive);
        }
        done
    }

    /// The keys while no cell is written.
    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let before = (self.state(s).from, self.state(s).to);
        let done = self.key_chosen(s, event, tx);
        if before != (self.state(s).from, self.state(s).to) {
            self.show(s);
        }
        done
    }

    /// Brings the cell into the view at which the choice ends.
    fn show(&self, s: &mut S) {
        if let Some((table, lines)) = self.table(s) {
            let last = table.all().to;
            let to = self.state(s).to;
            let to = table.owner([0, 1].map(|i| to[i].min(last[i])));
            (self.link.show)(s, lines.place(to));
        }
    }

    fn key_chosen(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        use TableAxis::{Columns, Rows};
        let mods = event.mods;
        if event.is_command('c') || event.is_command('x') {
            self.copy(s, tx);
            if event.is_command('x') {
                self.run(s, TableCommand::Clear, tx);
            }
            return true;
        }
        if event.is_command('v') {
            let act = self.clone();
            tx.read_clipboard(move |s: &mut S, content, tx| {
                act.put(s, content.text(), tx);
            });
            return true;
        }
        if event.is_command('b') {
            self.run(s, TableCommand::Bold, tx);
            return true;
        }
        let Some((table, _)) = self.table(s) else {
            return false;
        };
        if event.is_command('a') {
            self.state(s).choose(&table, table.all());
            return true;
        }
        let way = match event.key {
            Key::Up => Some((Rows, true)),
            Key::Down => Some((Rows, false)),
            Key::Left => Some((Columns, true)),
            Key::Right => Some((Columns, false)),
            _ => None,
        };
        if let Some((axis, back)) = way {
            if mods.alt {
                let command = if back {
                    TableCommand::Back(axis)
                } else {
                    TableCommand::Forth(axis)
                };
                self.run(s, command, tx);
            } else if mods.cmd || mods.ctrl {
                let state = self.state(s);
                let end = if back { 0 } else { table.count(axis) - 1 };
                state.to[axis as usize] = end;
                if !mods.shift {
                    state.from = state.to;
                }
            } else {
                self.walk(s, axis, back, mods.shift, tx);
            }
            return true;
        }
        match &event.key {
            Key::Home | Key::End => {
                let state = self.state(s);
                let all = table.all();
                let end = if event.key == Key::Home {
                    all.from
                } else {
                    all.to
                };
                state.to[1] = end[1];
                if mods.cmd || mods.ctrl {
                    state.to[0] = end[0];
                }
                if !mods.shift {
                    state.from = state.to;
                }
            }
            Key::Tab => self.next(s, mods.shift, tx),
            Key::Enter | Key::Function(2) => self.write(s, None, tx),
            Key::Delete | Key::Backspace => {
                self.run(s, TableCommand::Clear, tx);
            }
            Key::Text(text) if !commands(mods) && !text.is_empty() => {
                self.write(s, Some(text), tx);
            }
            _ => return false,
        }
        true
    }

    /// The keys that end the writing of a cell, before the field gets them.
    pub(super) fn key_writing(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        use TableAxis::{Columns, Rows};
        let mods = event.mods;
        let state = self.state(s);
        let Some(writing) = &state.writing else {
            return false;
        };
        let quick = writing.quick && !mods.shift && !mods.alt && !mods.cmd && !mods.ctrl;
        match event.key {
            Key::Escape => drop(self.finish(s, tx)),
            Key::Enter if !mods.shift && !mods.alt => {
                self.walk(s, Rows, false, false, tx);
            }
            Key::Tab => self.next(s, mods.shift, tx),
            Key::Up | Key::Down if quick => {
                self.walk(s, Rows, event.key == Key::Up, false, tx);
            }
            Key::Left | Key::Right if quick => {
                self.walk(s, Columns, event.key == Key::Left, false, tx);
            }
            _ => return false,
        }
        self.show(s);
        tx.focus(self.grid(), true);
        true
    }

    /// The pointer over the table and the strips around it. `off` is where the table begins in the
    /// element that takes the drag.
    pub(super) fn drag(&self, s: &mut S, drag: &Drag, off: f32, tx: &mut Tx) {
        let at = [drag.x - off, drag.y - off];
        if drag.cancelled() {
            let state = self.state(s);
            state.pull = None;
            if state.writing.is_none() {
                state.draft = None;
            }
            return;
        }
        match drag.phase {
            Phase::Down => self.press(s, drag, at, tx),
            Phase::Move => self.pull(s, drag, at, [drag.start_x - off, drag.start_y - off]),
            Phase::Up => self.release(s, drag, at, tx),
        }
    }

    fn press(&self, s: &mut S, drag: &Drag, at: [f32; 2], tx: &mut Tx) {
        self.finish(s, tx);
        tx.focus(self.grid(), false);
        let Some((table, lines)) = self.table(s) else {
            return;
        };
        let keeps = tx.mods().shift;
        let state = self.state(s);
        state.pull = match self.around.spot(&lines, &table, at, drag.touch()) {
            Spot::Cell(cell) => {
                let one = CellRange::one(cell);
                let own = table.owner(cell);
                let again = !keeps && state.range(&table) == own;
                if keeps {
                    state.to = cell;
                } else if !again {
                    state.choose(&table, one);
                }
                Some(Pull::Cells {
                    again: again || drag.clicks == 2,
                })
            }
            Spot::Edge(axis, line) => Some(Pull::Edge(axis, line, table.sizes(axis)[line])),
            Spot::Grip(axis, line) => {
                if keeps {
                    let from = state.from[axis as usize];
                    let lines = from.min(line)..=from.max(line);
                    state.choose(&table, spans(&table, axis, lines));
                } else if !state.holds(&table, axis, line) {
                    state.choose(&table, spans(&table, axis, line..=line));
                }
                Some(Pull::Lines(axis, None))
            }
            Spot::Add(axis) => Some(Pull::Add(axis)),
            Spot::Nothing => None,
        };
    }

    fn pull(&self, s: &mut S, drag: &Drag, at: [f32; 2], start: [f32; 2]) {
        if drag.dx.hypot(drag.dy) < SLOP && self.state(s).draft.is_none() {
            return;
        }
        let Some(pull) = self.state(s).pull.clone() else {
            return;
        };
        let Some((mut table, lines)) = self.table(s) else {
            return;
        };
        let along = |axis: TableAxis| at[1 - axis as usize];
        let state = self.state(s);
        match pull {
            Pull::Cells { .. } => {
                let cell = [TableAxis::Rows, TableAxis::Columns].map(|a| lines.line(a, along(a)));
                state.to = cell;
                // Back on the first cell it is a choice all the same, and not a press.
                state.pull = Some(Pull::Cells { again: false });
            }
            Pull::Edge(axis, line, old) => {
                let by = along(axis) - start[1 - axis as usize];
                table.set_size(axis, line, old + by);
                let size = natural(&table, &self.fonts);
                state.draft = Some((table, size));
            }
            Pull::Lines(axis, _) => {
                let (edge, _) = lines.near(axis, along(axis));
                state.pull = Some(Pull::Lines(axis, Some(edge)));
            }
            Pull::Add(_) => {}
        }
    }

    fn release(&self, s: &mut S, drag: &Drag, at: [f32; 2], tx: &mut Tx) {
        let state = self.state(s);
        match state.pull.take() {
            Some(Pull::Cells { again: true }) => self.write(s, None, tx),
            Some(Pull::Edge(axis, line, _)) => {
                if let Some((table, _)) = state.draft.take() {
                    self.take(s, table, tx);
                } else if drag.clicks == 2 {
                    // As in a spreadsheet: as low as the texts let it.
                    self.edit(s, tx, |table, _| {
                        axis == TableAxis::Rows && table.set_size(axis, line, 0.0)
                    });
                }
            }
            Some(Pull::Lines(axis, Some(edge))) => {
                self.edit(s, tx, |table, state| {
                    let range = state.range(table);
                    let Some(at) = table.shift(axis, range.along(axis), edge) else {
                        return false;
                    };
                    let lines = at..=at + range.count(axis) - 1;
                    state.choose(table, spans(table, axis, lines));
                    true
                });
            }
            Some(Pull::Add(axis)) => {
                let Some((table, lines)) = self.table(s) else {
                    return;
                };
                if self.around.spot(&lines, &table, at, drag.touch()) == Spot::Add(axis) {
                    let done = self.edit(s, tx, |table, _| {
                        let end = table.count(axis);
                        table.insert(axis, end, 1)
                    });
                    if !done {
                        tx.announce(self.messages.full.clone(), LiveRegion::Polite);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The table with its size after its element was given another one, or `None` if it stays as it is.
pub(in crate::view) fn roomy(
    table: &Table,
    size: [f32; 2],
    fonts: &Fonts,
) -> Option<(Table, [f32; 2])> {
    let (new, room) = fitted(table, size, fonts);
    (new != *table || room != size).then_some((new, room))
}

/// Whether text typed with these keys held is a command and no writing: with the main key for shortcuts or Control, and
/// off macOS with Alt. Control and Alt together are AltGr there, which writes; Option writes on macOS.
fn commands(mods: Mods) -> bool {
    let shortcut = mods.cmd || mods.ctrl;
    if matches!(KeyPlatform::current(), KeyPlatform::Mac) {
        shortcut
    } else {
        shortcut != mods.alt
    }
}
