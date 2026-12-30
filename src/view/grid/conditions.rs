//! The conditions as the user builds them, also those that are not complete yet (`filter-groups`).
//! Nothing here draws.

use std::cell::RefCell;
use std::collections::BTreeMap;

use rune::TextEdit;
use rune_kit::SelectState;

use super::state::DataGridState;
use super::words::Words;
use crate::model::base::Id;
use crate::model::base::effort::brief;
use crate::model::grid::{
    CONDITION_TESTS, CellValue, ColumnSpec, Condition, ConditionGroup, Editor, Filter, FilterSpec,
    Join, Prepared, RowSource,
};
use crate::view::messages::GridTexts;

/// How many values are read at most to count the rows that each condition leaves.
const COUNTED: usize = 1_000_000;
/// How many rows are read at most to learn what a column holds.
const LOOKED_AT: usize = 1_000;

/// A comparison that the user can choose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Op {
    Is,
    IsNot,
    Contains,
    ContainsNot,
    AtLeast,
    AtMost,
    Missing,
    Present,
}

/// What a column without an editor holds, if the rows say it: a text of its values can always be
/// searched, so `None` still has comparisons.
pub(super) type Kind = Option<Editor>;

impl Op {
    /// The comparisons for a column, the usual one first.
    pub(super) fn of(kind: Kind) -> &'static [Op] {
        match kind {
            Some(Editor::Text) => &[
                Op::Contains,
                Op::ContainsNot,
                Op::Is,
                Op::IsNot,
                Op::Missing,
                Op::Present,
            ],
            Some(Editor::Boolean) => &[Op::Is, Op::Missing, Op::Present],
            Some(_) => &[
                Op::AtLeast,
                Op::AtMost,
                Op::Is,
                Op::IsNot,
                Op::Missing,
                Op::Present,
            ],
            None => &[Op::Contains, Op::ContainsNot, Op::Missing, Op::Present],
        }
    }

    pub(super) fn id(self) -> &'static str {
        match self {
            Op::Is => "is",
            Op::IsNot => "is-not",
            Op::Contains => "contains",
            Op::ContainsNot => "contains-not",
            Op::AtLeast => "at-least",
            Op::AtMost => "at-most",
            Op::Missing => "missing",
            Op::Present => "present",
        }
    }

    /// Whether the comparison needs a value.
    pub(super) fn takes_value(self) -> bool {
        !matches!(self, Op::Missing | Op::Present)
    }

    pub(super) fn words(self, kind: Kind, texts: &GridTexts) -> &str {
        match self {
            Op::Is => &texts.op_is,
            Op::IsNot => &texts.op_is_not,
            Op::Contains => &texts.op_contains,
            Op::ContainsNot => &texts.op_contains_not,
            Op::AtLeast if kind == Some(Editor::Date) => &texts.op_from,
            Op::AtMost if kind == Some(Editor::Date) => &texts.op_until,
            Op::AtLeast => &texts.op_at_least,
            Op::AtMost => &texts.op_at_most,
            Op::Missing => &texts.op_missing,
            Op::Present => &texts.op_present,
        }
    }

    fn filter(self, kind: Kind, entry: &str) -> Entry {
        let read = || match kind.unwrap_or(Editor::Text).read(entry) {
            Some(CellValue::Missing) => Err(Entry::Open),
            Some(value) => Ok(value),
            None => Err(Entry::Unread),
        };
        let with = |make: fn(CellValue) -> Filter| match read() {
            Ok(value) => Entry::Whole(make(value)),
            Err(entry) => entry,
        };
        let text = |make: fn(String) -> Filter| match entry {
            "" => Entry::Open,
            text => Entry::Whole(make(text.to_owned())),
        };
        match self {
            Op::Is => with(|v| Filter::Is(vec![v])),
            Op::IsNot => with(|v| Filter::IsNot(vec![v])),
            Op::Contains => text(Filter::Contains),
            Op::ContainsNot => text(Filter::NotContains),
            Op::AtLeast => with(Filter::AtLeast),
            Op::AtMost => with(Filter::AtMost),
            Op::Missing => Entry::Whole(Filter::Missing),
            Op::Present => Entry::Whole(Filter::Present),
        }
    }
}

/// What the entry of a condition is worth.
#[derive(Debug, PartialEq)]
pub(super) enum Entry {
    /// It filters.
    Whole(Filter),
    /// It has no value yet.
    Open,
    /// The column has no such value.
    Unread,
}

/// The choices of a condition that open a list.
#[derive(Clone, Copy)]
pub(super) enum Part {
    Column,
    Op,
    Value,
}

/// A condition on one column.
pub(super) struct Test {
    pub(super) id: u64,
    pub(super) column: Id,
    pub(super) kind: Kind,
    pub(super) op: Op,
    pub(super) text: TextEdit,
    /// A filter that these controls cannot build, such as one of the host; it stays as it is.
    pub(super) kept: Option<Filter>,
    /// The filter that was loaded, and the comparison and text that it is shown as. Until one of
    /// them changes, it stays as it is written.
    loaded: Option<(Op, String, Filter)>,
    pub(super) opens: [SelectState; 3],
}

impl Test {
    pub(super) fn entry(&self) -> Entry {
        let same =
            |(op, text, _): &&(Op, String, Filter)| *op == self.op && *text == self.text.text;
        let loaded = self.loaded.as_ref().filter(same).map(|(.., filter)| filter);
        match self.kept.as_ref().or(loaded) {
            Some(filter) => Entry::Whole(filter.clone()),
            None => self.op.filter(self.kind, &self.text.text),
        }
    }

    /// Reads a number as the column holds it, whatever kind of number the loaded filter had.
    pub(super) fn widen(&mut self, kind: Kind) {
        if is_number(self.kind) && is_number(kind) {
            self.kind = kind;
        }
    }

    /// Chooses another column. The comparison and the value stay where the column has them.
    pub(super) fn choose_column(&mut self, column: Id, kind: Kind) {
        self.column = column;
        self.kept = None;
        self.loaded = None;
        self.adopt(kind);
        if matches!(self.entry(), Entry::Unread) {
            self.text = TextEdit::new("");
        }
    }

    /// Takes the comparison that the column has.
    pub(super) fn adopt(&mut self, kind: Kind) {
        self.kind = kind;
        if !Op::of(kind).contains(&self.op) {
            self.op = Op::of(kind)[0];
        }
        if kind == Some(Editor::Boolean) && matches!(self.entry(), Entry::Open | Entry::Unread) {
            self.text = TextEdit::new("true");
        }
    }
}

/// Conditions that belong together.
pub(super) struct Group {
    pub(super) id: u64,
    pub(super) join: Join,
    pub(super) open: SelectState,
    pub(super) parts: Vec<Node>,
}

pub(super) enum Node {
    // Most of its room is the state of its field.
    Test(Box<Test>),
    Group(Group),
}

impl Node {
    pub(super) fn id(&self) -> u64 {
        match self {
            Node::Test(test) => test.id,
            Node::Group(group) => group.id,
        }
    }
}

impl Group {
    fn new(id: u64, join: Join) -> Group {
        Group {
            id,
            join,
            open: SelectState::default(),
            parts: Vec::new(),
        }
    }

    pub(super) fn group_mut(&mut self, id: u64) -> Option<&mut Group> {
        if self.id == id {
            return Some(self);
        }
        self.parts.iter_mut().find_map(|part| match part {
            Node::Group(group) => group.group_mut(id),
            Node::Test(_) => None,
        })
    }

    pub(super) fn test_mut(&mut self, id: u64) -> Option<&mut Test> {
        self.parts.iter_mut().find_map(|part| match part {
            Node::Group(group) => group.test_mut(id),
            Node::Test(test) => (test.id == id).then_some(&mut **test),
        })
    }

    /// Takes a part out, wherever it stands.
    fn remove(&mut self, id: u64) {
        self.parts.retain(|part| part.id() != id);
        for part in &mut self.parts {
            if let Node::Group(group) = part {
                group.remove(id);
            }
        }
    }

    /// How many tests and groups are inside.
    pub(super) fn count(&self) -> usize {
        let parts = self.parts.iter().map(|part| match part {
            Node::Test(_) => 1,
            Node::Group(group) => 1 + group.count(),
        });
        parts.sum()
    }

    /// The conditions that are complete.
    fn written(&self) -> ConditionGroup {
        let parts = self.parts.iter().filter_map(|part| match part {
            Node::Test(test) => match test.entry() {
                Entry::Whole(filter) => Some(Condition::Test(FilterSpec {
                    column: test.column.clone(),
                    filter,
                })),
                Entry::Open | Entry::Unread => None,
            },
            Node::Group(group) => {
                let group = group.written();
                (!group.parts.is_empty()).then_some(Condition::Group(group))
            }
        });
        ConditionGroup {
            join: self.join,
            parts: parts.collect(),
        }
    }
}

/// What the user built.
pub(super) struct Conditions {
    pub(super) root: Group,
    made: u64,
    /// The condition that the arrangement got from here, to notice one that came from elsewhere.
    written: ConditionGroup,
    /// What each column holds, and how many rows each condition leaves, as of a plan.
    kinds: RefCell<(u64, BTreeMap<Id, Kind>)>,
    counts: RefCell<(u64, BTreeMap<u64, usize>)>,
    /// Stands in for what a handler of a removed condition still points to.
    spare: (TextEdit, SelectState),
}

impl Default for Conditions {
    fn default() -> Conditions {
        Conditions {
            root: Group::new(0, Join::All),
            made: 0,
            written: ConditionGroup::default(),
            kinds: RefCell::default(),
            counts: RefCell::default(),
            spare: (TextEdit::new(""), SelectState::default()),
        }
    }
}

impl Conditions {
    fn next(&mut self) -> u64 {
        self.made += 1;
        self.made
    }

    /// Shows a condition that did not come from here, such as the one of a saved view.
    pub(super) fn sync(&mut self, condition: &ConditionGroup, columns: &[ColumnSpec]) {
        if *condition != self.written {
            self.root.join = condition.join;
            self.root.parts = self.loaded(condition, columns);
            self.written = condition.clone();
        }
    }

    fn loaded(&mut self, group: &ConditionGroup, columns: &[ColumnSpec]) -> Vec<Node> {
        let mut parts = Vec::with_capacity(group.parts.len());
        for part in &group.parts {
            let id = self.next();
            parts.push(match part {
                Condition::Test(test) => Node::Test(Box::new(loaded_test(id, test, columns))),
                Condition::Group(inner) => {
                    let mut node = Group::new(id, inner.join);
                    node.parts = self.loaded(inner, columns);
                    Node::Group(node)
                }
            });
        }
        parts
    }

    /// Adds a condition on this column at the end of a group, and gives its number.
    pub(super) fn add(&mut self, group: u64, column: Id, kind: Kind) -> Option<u64> {
        let id = self.next();
        let mut test = Test {
            id,
            column,
            kind: None,
            op: Op::of(kind)[0],
            text: TextEdit::new(""),
            kept: None,
            loaded: None,
            opens: Default::default(),
        };
        test.adopt(kind);
        self.push(group, Node::Test(Box::new(test)))
    }

    /// Adds a group, which joins the other way than the one around it: that is what it is for.
    pub(super) fn add_group(&mut self, group: u64) -> Option<u64> {
        let id = self.next();
        let join = match self.root.group_mut(group)?.join {
            Join::All => Join::Any,
            Join::Any => Join::All,
        };
        self.push(group, Node::Group(Group::new(id, join)))
    }

    fn push(&mut self, group: u64, node: Node) -> Option<u64> {
        if self.is_full() {
            return None;
        }
        let id = node.id();
        self.root.group_mut(group)?.parts.push(node);
        Some(id)
    }

    pub(super) fn is_full(&self) -> bool {
        self.root.count() >= CONDITION_TESTS
    }

    pub(super) fn remove(&mut self, id: u64) {
        self.root.remove(id);
    }

    pub(super) fn clear(&mut self) {
        self.root = Group::new(0, Join::All);
    }

    /// The condition for the arrangement.
    pub(super) fn write(&mut self) -> ConditionGroup {
        self.written = self.root.written();
        self.written.clone()
    }

    pub(super) fn text_mut(&mut self, id: u64) -> &mut TextEdit {
        match self.root.test_mut(id) {
            Some(test) => &mut test.text,
            None => &mut self.spare.0,
        }
    }

    pub(super) fn open_mut(&mut self, id: u64, part: Part) -> &mut SelectState {
        match self.root.test_mut(id) {
            Some(test) => &mut test.opens[part as usize],
            None => &mut self.spare.1,
        }
    }

    pub(super) fn join_mut(&mut self, id: u64) -> &mut SelectState {
        match self.root.group_mut(id) {
            Some(group) => &mut group.open,
            None => &mut self.spare.1,
        }
    }
}

/// The kind of the values that a value is compared with.
fn kind_of(value: &CellValue) -> Kind {
    match value {
        CellValue::Missing | CellValue::Instant(_) => None,
        CellValue::Text(_) => Some(Editor::Text),
        CellValue::Boolean(_) => Some(Editor::Boolean),
        CellValue::Integer(_) => Some(Editor::Integer),
        CellValue::Decimal(_) => Some(Editor::Decimal),
        CellValue::Float(_) => Some(Editor::Float),
        CellValue::Date(_) => Some(Editor::Date),
    }
}

fn is_number(kind: Kind) -> bool {
    matches!(
        kind,
        Some(Editor::Integer | Editor::Decimal | Editor::Float)
    )
}

fn loaded_test(id: u64, spec: &FilterSpec, columns: &[ColumnSpec]) -> Test {
    let column = columns.iter().find(|c| c.id == spec.column);
    let editor = column.and_then(|c| c.editor);
    let (op, kind, text) = match &spec.filter {
        Filter::Is(all) | Filter::IsNot(all) if all.len() == 1 => {
            let is = matches!(spec.filter, Filter::Is(_));
            let op = if is { Op::Is } else { Op::IsNot };
            (op, kind_of(&all[0]), all[0].to_string())
        }
        Filter::Contains(text) => (Op::Contains, editor, text.clone()),
        Filter::NotContains(text) => (Op::ContainsNot, editor, text.clone()),
        Filter::AtLeast(value) => (Op::AtLeast, kind_of(value), value.to_string()),
        Filter::AtMost(value) => (Op::AtMost, kind_of(value), value.to_string()),
        Filter::Missing => (Op::Missing, editor, String::new()),
        Filter::Present => (Op::Present, editor, String::new()),
        Filter::Is(_) | Filter::IsNot(_) | Filter::Custom(..) => (Op::Is, editor, String::new()),
    };
    let mut test = Test {
        id,
        column: spec.column.clone(),
        kind,
        op,
        text: TextEdit::new(text),
        kept: None,
        loaded: None,
        opens: Default::default(),
    };
    // What these controls would write in another way stays as it is.
    let read = test.entry() == Entry::Whole(spec.filter.clone());
    test.widen(editor);
    // The editor of the column may read the same number as one of another kind, or not at all.
    let whole = read && matches!(test.entry(), Entry::Whole(_));
    if whole && Op::of(kind).contains(&op) {
        test.loaded = Some((op, test.text.text.clone(), spec.filter.clone()));
    } else {
        test.kept = Some(spec.filter.clone());
        test.text = TextEdit::new("");
    }
    test
}

impl DataGridState {
    /// What a column holds: what its editor says, or else the first value that is there.
    pub(super) fn kind(&self, source: &impl RowSource, id: &Id) -> Kind {
        let spec = self.column_spec(id)?;
        if spec.editor.is_some() {
            return spec.editor;
        }
        let mut kinds = self.conditions.kinds.borrow_mut();
        if kinds.0 != self.revision {
            *kinds = (self.revision, BTreeMap::new());
        }
        let look = || {
            let mut rows = (0..source.len().min(LOOKED_AT)).filter(|row| source.is_loaded(*row));
            rows.find_map(|row| kind_of(&source.value(row, id)))
        };
        *kinds.1.entry(id.clone()).or_insert_with(look)
    }

    /// How many rows a condition leaves by itself. `None` where the grid does not know every row, or
    /// where so many rows and conditions would hold up a frame.
    pub(super) fn left_by(&self, source: &impl RowSource, test: &Test) -> Option<usize> {
        let effort = source.len().checked_mul(self.conditions.root.count())?;
        if self.provided || effort > COUNTED {
            return None;
        }
        let Entry::Whole(filter) = test.entry() else {
            return None;
        };
        let mut counts = self.conditions.counts.borrow_mut();
        if counts.0 != self.revision {
            *counts = (self.revision, BTreeMap::new());
        }
        let count = || {
            let rows = 0..source.len();
            let filter = Prepared::new(&filter);
            rows.filter(|row| filter.accepts(&source.value(*row, &test.column)))
                .count()
        };
        Some(*counts.1.entry(test.id).or_insert_with(count))
    }

    /// The condition of the arrangement in words, or nothing without one.
    pub(super) fn condition_words(&self, texts: &GridTexts, way: &Words) -> Option<String> {
        let condition = &self.config().condition;
        (!condition.is_empty()).then(|| brief(self.group_words(condition, texts, way)))
    }

    fn group_words(&self, group: &ConditionGroup, texts: &GridTexts, way: &Words) -> String {
        let word = match group.join {
            Join::All => &texts.word_and,
            Join::Any => &texts.word_or,
        };
        let parts = group.parts.iter().filter_map(|part| match part {
            Condition::Test(test) => Some(self.test_words(test, texts, way)),
            Condition::Group(inner) if inner.is_empty() => None,
            // A single condition needs no brackets.
            Condition::Group(inner) if inner.parts.len() == 1 || group.parts.len() == 1 => {
                Some(self.group_words(inner, texts, way))
            }
            Condition::Group(inner) => Some(format!("({})", self.group_words(inner, texts, way))),
        });
        parts.collect::<Vec<_>>().join(word)
    }

    pub(super) fn test_words(&self, test: &FilterSpec, texts: &GridTexts, way: &Words) -> String {
        let title = self.title_of(&test.column);
        let one = |op: Op, value: &CellValue| {
            let words = op.words(kind_of(value), texts);
            format!("{title} {words} {}", way.value(value))
        };
        let list = |op: Op, all: &[CellValue]| {
            let all: Vec<String> = all.iter().map(|v| way.value(v)).collect();
            let words = op.words(None, texts);
            format!("{title} {words} {}", brief(all.join(", ")))
        };
        let plain = |op: Op| format!("{title} {}", op.words(None, texts));
        let text = |op: Op, value: &str| format!("{} {}", plain(op), brief(value.to_owned()));
        match &test.filter {
            Filter::Is(all) => list(Op::Is, all),
            Filter::IsNot(all) => list(Op::IsNot, all),
            Filter::Contains(value) => text(Op::Contains, value),
            Filter::NotContains(value) => text(Op::ContainsNot, value),
            Filter::AtLeast(value) => one(Op::AtLeast, value),
            Filter::AtMost(value) => one(Op::AtMost, value),
            Filter::Missing => plain(Op::Missing),
            Filter::Present => plain(Op::Present),
            Filter::Custom(name, _) => format!("{title}: {name}"),
        }
    }

    /// The title of a column, or nothing for one that the grid does not have.
    pub(super) fn title_of(&self, id: &Id) -> &str {
        self.column_spec(id).map_or("", |c| c.title.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn columns() -> Vec<ColumnSpec> {
        let column = |id: &str, editor| ColumnSpec {
            id: Id::new(id),
            title: id.to_uppercase(),
            width: 100.0,
            editor: Some(editor),
            aggregate: None,
        };
        vec![
            column("name", Editor::Text),
            column("amount", Editor::Decimal),
            column("day", Editor::Date),
            column("done", Editor::Boolean),
        ]
    }

    fn test(column: &str, filter: Filter) -> Condition {
        Condition::Test(FilterSpec {
            column: Id::new(column),
            filter,
        })
    }

    fn date(text: &str) -> CellValue {
        Editor::Date.read(text).unwrap()
    }

    #[test]
    fn flg010_a_condition_from_elsewhere_comes_back_as_it_was() {
        let text = |t: &str| CellValue::Text(t.into());
        let custom = Filter::Custom("odd".into(), std::sync::Arc::new(|_| true));
        let group = ConditionGroup::any([
            test("name", Filter::Is(vec![text("Bonn")])),
            test("name", Filter::Is(vec![text("Bonn"), text("Ulm")])),
            test("name", Filter::IsNot(vec![CellValue::Missing])),
            test("name", custom),
            test("done", Filter::IsNot(vec![CellValue::Boolean(true)])),
            Condition::Group(ConditionGroup::all([
                test("amount", Filter::AtLeast(CellValue::Integer(3))),
                test("day", Filter::AtMost(date("2026-01-05"))),
                test("day", Filter::Missing),
                test("name", Filter::NotContains("x".into())),
            ])),
        ]);
        let mut conditions = Conditions::default();
        conditions.sync(&group, &columns());
        assert_eq!(conditions.write(), group);
        let kept = |node: &Node| matches!(node, Node::Test(t) if t.kept.is_some());
        let kept: Vec<bool> = conditions.root.parts.iter().map(kept).collect();
        assert_eq!(kept, [false, true, true, true, true, false]);
    }

    #[test]
    fn flg011_an_incomplete_condition_has_no_effect() {
        let mut conditions = Conditions::default();
        let id = conditions.add(0, Id::new("amount"), Some(Editor::Decimal));
        let id = id.unwrap();
        assert!(conditions.write().is_empty());
        *conditions.text_mut(id) = TextEdit::new("ten");
        assert_eq!(conditions.root.test_mut(id).unwrap().entry(), Entry::Unread);
        assert!(conditions.write().is_empty());
        *conditions.text_mut(id) = TextEdit::new("10");
        assert_eq!(conditions.write().tests().len(), 1);
        // Text can be searched for the same entry, a date cannot be it.
        let test = conditions.root.test_mut(id).unwrap();
        test.choose_column(Id::new("name"), Some(Editor::Text));
        assert_eq!((test.op, test.text.text.as_str()), (Op::Contains, "10"));
        test.choose_column(Id::new("day"), Some(Editor::Date));
        assert_eq!((test.op, test.text.text.as_str()), (Op::AtLeast, ""));
        test.choose_column(Id::new("done"), Some(Editor::Boolean));
        assert_eq!(
            test.entry(),
            Entry::Whole(Filter::Is(vec![CellValue::Boolean(true)]))
        );
    }

    #[test]
    fn flg012_there_are_no_more_conditions_than_an_arrangement_takes() {
        let mut conditions = Conditions::default();
        for _ in 0..CONDITION_TESTS {
            assert!(
                conditions
                    .add(0, Id::new("done"), Some(Editor::Boolean))
                    .is_some()
            );
        }
        assert!(conditions.is_full() && conditions.add_group(0).is_none());
        assert!(conditions.write().check().is_ok());
        // Handlers of a condition that is gone find something to write to.
        conditions.clear();
        conditions.open_mut(1, Part::Op).open();
        conditions.join_mut(7).open();
        *conditions.text_mut(1) = TextEdit::new("x");
        assert!(conditions.write().is_empty());
    }

    #[test]
    fn flg013_a_condition_reads_as_a_sentence() {
        let mut state = DataGridState::new("grid", columns());
        let mut config = state.config().clone();
        let place = ConditionGroup::any([
            test("name", Filter::Contains("on".into())),
            test("day", Filter::AtLeast(date("2026-01-05"))),
        ]);
        let ten = Filter::AtMost(CellValue::Integer(10));
        config.condition =
            ConditionGroup::all([test("amount", ten), Condition::Group(place.clone())]);
        state.set_config(config.clone()).unwrap();
        let texts = GridTexts::default();
        let way = Words::of(&rune_kit::Kit::neutral(false));
        assert_eq!(
            state.condition_words(&texts, &way).unwrap(),
            "AMOUNT is at most 10 and (NAME contains on or DAY is on or after 5 Jan 2026)"
        );
        config.condition = ConditionGroup::all([Condition::Group(place)]);
        state.set_config(config.clone()).unwrap();
        let words = state.condition_words(&texts, &way).unwrap();
        assert!(words.starts_with("NAME contains"), "no brackets: {words}");
        config.condition = ConditionGroup::default();
        state.set_config(config).unwrap();
        assert_eq!(state.condition_words(&texts, &way), None);
    }

    /// `DGR-044`: numbers stand at the end without an editor too, other values do not.
    #[test]
    fn dgr044_numbers_are_found_without_an_editor() {
        let mut state = DataGridState::new("grid", columns());
        for column in &mut state.columns {
            column.editor = None;
        }
        struct One(Id);
        impl RowSource for One {
            fn len(&self) -> usize {
                1
            }
            fn id(&self, _: usize) -> &Id {
                &self.0
            }
            fn value(&self, _: usize, column: &Id) -> CellValue {
                match column.as_str() {
                    "amount" => CellValue::Integer(15),
                    "name" => CellValue::Text("5".into()),
                    _ => CellValue::Missing,
                }
            }
        }
        state.refresh(&One(Id::new("a"))).unwrap();
        assert!(state.numeric.iter().eq([&Id::new("amount")]));
    }

    /// A number of another kind than the column's stays as it is written until it is edited.
    #[test]
    fn flg014_a_loaded_number_is_read_as_the_column_holds_it() {
        let five = ConditionGroup::all([test("amount", Filter::AtLeast(CellValue::Integer(5)))]);
        let mut conditions = Conditions::default();
        conditions.sync(&five, &columns());
        assert_eq!(conditions.write(), five);
        let id = conditions.root.parts[0].id();
        *conditions.text_mut(id) = TextEdit::new("5.5");
        let limit = CellValue::Decimal(crate::model::grid::Decimal::parse("5.5").unwrap());
        let more = ConditionGroup::all([test("amount", Filter::AtLeast(limit))]);
        assert_eq!(conditions.write(), more);
    }
}
