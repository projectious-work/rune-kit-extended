//! `PhylogenyState`: a tree of descent with angular branches, or as a circle, whose branches the user
//! can close.

use rune::Key;

use super::parts::{Base, Entry, Extent, Hold, Look, Parts, Sheet, Spot, Step, longest};
use crate::model::base::Id;
use crate::model::biology::{Branches, CladePlaces, Phylogeny};
use crate::model::plot::MarkerShape;
use crate::view::messages::fill;
use crate::view::patterns::ToolItem;
use crate::view::render::{Figure, shortened};

/// The size of the dot of an ancestor, and the width of the triangle of a closed branch.
const DOT: f32 = 7.0;
pub(super) const CLOSED: f32 = 22.0;
/// The most tips of a circle. More would not be told apart, and the drawing has no lines to leave out.
const ROUND: usize = 300;
/// The most places that a search shows.
const FOUND: usize = 1_000;
/// The most ancestors of a line that can be pressed: more lie upon each other.
const SPOTS: usize = 24;
/// The names that stand for a branch without a name.
const NAMES: usize = 3;

/// What a `NotationView` shows of a [`Phylogeny`], which the host stores. A node is told by its place
/// in [`Phylogeny::taxa`].
#[derive(Clone, Debug)]
pub struct PhylogenyState {
    base: Base,
    pub(super) phylogeny: Phylogeny,
    pub(super) places: CladePlaces,
    distances: Vec<f64>,
    pub(super) folded: Vec<bool>,
    branches: Branches,
    round: bool,
    pub(super) selected: Option<usize>,
    found: Vec<usize>,
    /// The longest texts beside the tips, for the room that they take.
    longest: Vec<String>,
}

impl PhylogenyState {
    /// The state of the view with the element key `key`: angular, with branches as long as the tree says
    /// if it does, all open, nothing selected.
    pub fn new(key: impl Into<String>, phylogeny: Phylogeny) -> PhylogenyState {
        let branches = if phylogeny.has_lengths() {
            Branches::Lengths
        } else {
            Branches::Splits
        };
        let folded = vec![false; phylogeny.taxa().len()];
        let mut state = PhylogenyState {
            base: Base::new(key),
            places: phylogeny.places(branches, &folded),
            distances: phylogeny.distances(),
            folded,
            phylogeny,
            branches,
            round: false,
            selected: None,
            found: Vec::new(),
            longest: Vec::new(),
        };
        state.measure();
        state
    }

    /// What the length of a branch says. A tree without lengths shows its splits.
    #[must_use]
    pub fn with_branches(mut self, branches: Branches) -> PhylogenyState {
        if self.phylogeny.has_lengths() {
            self.branches = branches;
            self.arrange();
        }
        self
    }

    /// Shows the tree as a circle; up to 300 open tips have room there.
    #[must_use]
    pub fn with_round(mut self, round: bool) -> PhylogenyState {
        self.round = round;
        self
    }

    /// The tree.
    pub fn phylogeny(&self) -> &Phylogeny {
        &self.phylogeny
    }

    /// Shows another tree, all open and without a selection.
    pub fn set_phylogeny(&mut self, phylogeny: Phylogeny) {
        let mut next = PhylogenyState::new(std::mem::take(&mut self.base.key), phylogeny);
        next.round = self.round;
        let key = std::mem::take(&mut next.base.key);
        next.base = Base {
            key,
            ..self.base.clone()
        };
        next.searched();
        *self = next;
    }

    /// What the length of a branch says.
    pub fn branches(&self) -> Branches {
        self.branches
    }

    /// Whether the tree is a circle now: turned on, and with few enough open tips.
    pub fn is_round(&self) -> bool {
        self.round && self.places.rows().len() <= ROUND
    }

    /// The selected node.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Selects a node, or none, and opens the branches that hide it.
    pub fn select(&mut self, node: Option<usize>) {
        self.selected = node.filter(|n| *n < self.folded.len());
        let mut above = self
            .selected
            .and_then(|n| self.phylogeny.taxa()[n].parent());
        let mut opened = false;
        while let Some(node) = above {
            opened |= std::mem::take(&mut self.folded[node]);
            above = self.phylogeny.taxa()[node].parent();
        }
        if opened {
            self.arrange();
        }
    }

    /// Whether what descends from a node is hidden.
    pub fn is_folded(&self, node: usize) -> bool {
        self.folded.get(node).copied().unwrap_or(false)
    }

    /// Hides what descends from a node, or shows it. A selection inside moves to the node.
    pub fn fold(&mut self, node: usize, folded: bool) {
        let Some(taxon) = self.phylogeny.taxa().get(node) else {
            return;
        };
        if taxon.children().is_empty() || self.folded[node] == folded {
            return;
        }
        self.folded[node] = folded;
        if folded
            && self
                .selected
                .is_some_and(|n| self.phylogeny.below(node).contains(&n))
        {
            self.selected = Some(node);
        }
        self.arrange();
    }

    fn arrange(&mut self) {
        self.places = self.phylogeny.places(self.branches, &self.folded);
        self.measure();
    }

    fn measure(&mut self) {
        let labels = self.places.rows().iter().map(|n| self.label(*n)).collect();
        self.longest = longest(labels);
    }

    fn is_tip(&self, node: usize) -> bool {
        self.phylogeny.taxa()[node].children().is_empty()
    }

    /// The names of the first tips below a node.
    fn names(&self, node: usize) -> String {
        let taxa = self.phylogeny.taxa();
        let mut tips = self.phylogeny.below(node).filter(|n| self.is_tip(*n));
        let named = tips.by_ref().take(NAMES).map(|n| taxa[n].name());
        let mut names = named.collect::<Vec<_>>().join(", ");
        if tips.next().is_some() {
            names.push('…');
        }
        names
    }

    /// What stands beside a tip or a closed branch.
    pub(super) fn label(&self, node: usize) -> String {
        let name = self.phylogeny.taxa()[node].name();
        if self.is_tip(node) {
            return name.to_owned();
        }
        let of = if name.is_empty() {
            self.names(node)
        } else {
            name.to_owned()
        };
        format!("{of} ({})", self.phylogeny.tips(node))
    }

    /// The width of the names beside the tips, at most `room`.
    pub(super) fn names_width(&self, look: &Look, room: f32) -> f32 {
        let wide = self.longest.iter().map(|name| look.wide(name));
        wide.fold(0.0, f32::max).min(room).ceil() + 1.0
    }

    /// Whether a node lies on the way from the root to the selection.
    pub(super) fn leads(&self, node: usize) -> bool {
        self.selected
            .is_some_and(|n| self.phylogeny.below(node).contains(&n))
    }

    /// The width and color of a branch: strong on the way from the root to the selection.
    pub(super) fn stroke(&self, look: &Look, node: usize) -> (f32, rune::Color) {
        if self.leads(node) {
            (look.tokens.strong_width, look.chosen())
        } else {
            (look.tokens.outline_width, look.ink())
        }
    }

    /// The dot of an ancestor and what can be pressed there.
    pub(super) fn dot(
        &self,
        sheet: &mut Sheet<usize>,
        look: &Look,
        node: usize,
        at: [f32; 2],
        room: f32,
    ) {
        let chosen = self.selected == Some(node);
        let size = if chosen {
            DOT + 2.0 * look.tokens.strong_width
        } else {
            DOT
        };
        let color = if chosen { look.chosen() } else { look.ink() };
        sheet
            .figures
            .push(Figure::Sign(at, size, MarkerShape::Circle, color));
        let half = room / 2.0;
        sheet
            .spots
            .push(self.spot(look, node, [at[0] - half, at[1] - half, room, room]));
    }

    pub(super) fn spot(&self, look: &Look, node: usize, at: [f32; 4]) -> Spot<usize> {
        Spot {
            at,
            item: node,
            part: node.to_string(),
            name: self.say(&node, look),
            selected: self.selected == Some(node),
            cell: 0.0,
        }
    }

    /// The name of a tip or a closed branch, light behind the selection.
    pub(super) fn tip(
        &self,
        sheet: &mut Sheet<usize>,
        look: &Look,
        node: usize,
        at: [f32; 4],
        hold: Hold,
    ) {
        let label = shortened(&look.kit, &self.label(node), at[2]);
        let wide = look.wide(&label);
        if self.selected == Some(node) {
            let left = if hold == Hold::Right {
                at[0] + at[2] - wide
            } else {
                at[0]
            };
            let area = [left - 3.0, at[1], wide + 6.0, at[3]];
            sheet.rect(area, look.chosen().alpha(look.tokens.area_share));
        }
        if self.found.contains(&node) {
            let left = if hold == Hold::Right {
                at[0] + at[2] - wide
            } else {
                at[0]
            };
            let y = at[1] + at[3] - look.tokens.outline_width;
            sheet.line(
                vec![[left, y], [left + wide, y]],
                look.tokens.outline_width,
                look.chosen(),
            );
        }
        sheet.text(look, label, at, hold, look.ink());
    }

    fn row(&self, look: &Look) -> f32 {
        // One finger hits one name of a tree that has few.
        (look.line() * 1.5).max(look.layout.target).ceil()
    }

    fn has_scale(&self) -> bool {
        self.places.span().is_some_and(|span| span > 0.0)
    }

    /// The left edge and the width of the branches of the angular tree.
    fn across(&self, look: &Look) -> [f32; 2] {
        let wide = look.room[0].max(1.0);
        let names = self.names_width(look, wide * 0.55);
        let left = DOT;
        [
            left,
            (wide - left - names - look.layout.space.related).max(1.0),
        ]
    }

    /// The part of the tree that lies in the row of one tip.
    fn slice(&self, look: &Look, line: usize) -> Sheet<usize> {
        let mut sheet = Sheet::default();
        let high = self.row(look);
        let [left, wide] = self.across(look);
        let place = |node: usize| {
            let [x, row] = self.places.at(node)?;
            Some([left + x * wide, (row - line as f32 + 0.5) * high])
        };
        let taxa = self.phylogeny.taxa();
        let tip = self.places.rows()[line];
        let Some([tip_x, tip_y]) = place(tip) else {
            return sheet;
        };
        let within = |y: f32| (0.0..=high).contains(&y);
        let mut nodes = vec![tip];
        nodes.extend(std::iter::successors(taxa[tip].parent(), |n| {
            taxa[*n].parent()
        }));
        let mut dots = 0;
        // From the root, so that what is selected lies above.
        for &node in nodes.iter().rev() {
            let Some([x, y]) = place(node) else { continue };
            let from = taxa[node].parent().and_then(place).map_or(0.0, |p| p[0]);
            if within(y) {
                let (width, color) = self.stroke(look, node);
                sheet.line(vec![[from, y], [x, y]], width, color);
            }
            if node == tip {
                continue;
            }
            // The line that joins its branches, as far as it lies in this row.
            let (first, last) = (taxa[node].children()[0], taxa[node].children().last());
            let ends = [Some(first), last.copied()].map(|n| n.and_then(place).map_or(y, |p| p[1]));
            let mut join = |ends: [f32; 2], width: f32, color| {
                let ends = ends.map(|y| y.clamp(0.0, high));
                if ends[1] > ends[0] {
                    sheet.line(vec![[x, ends[0]], [x, ends[1]]], width, color);
                }
            };
            join(
                [
                    ends[0] - look.tokens.outline_width / 2.0,
                    ends[1] + look.tokens.outline_width / 2.0,
                ],
                look.tokens.outline_width,
                look.ink(),
            );
            let way = taxa[node].children().iter().copied();
            let mut way = way.filter(|c| {
                self.selected
                    .is_some_and(|n| self.phylogeny.below(*c).contains(&n))
            });
            if let Some([_, to]) = way.next().and_then(place) {
                let half = look.tokens.strong_width / 2.0;
                join(
                    [y.min(to) - half, y.max(to) + half],
                    look.tokens.strong_width,
                    look.chosen(),
                );
            }
        }
        for &node in nodes[1..].iter() {
            let Some([x, y]) = place(node).filter(|p| within(p[1]) && dots < SPOTS) else {
                continue;
            };
            dots += 1;
            self.dot(&mut sheet, look, node, [x, y], high.min(28.0));
            self.support(&mut sheet, look, node, [x, y], wide);
        }
        let mut names = tip_x + look.layout.space.related;
        if !self.is_tip(tip) {
            let to = tip_x + CLOSED;
            let corners = vec![
                [tip_x, tip_y],
                [to, tip_y - high * 0.32],
                [to, tip_y + high * 0.32],
            ];
            let (_, color) = self.stroke(look, tip);
            sheet.figures.push(Figure::Triangles(corners, color));
            names += CLOSED;
        }
        let room = (look.room[0] - names).max(1.0);
        self.tip(&mut sheet, look, tip, [names, 0.0, room, high], Hold::Left);
        let press = [tip_x, 0.0, (look.room[0] - tip_x).max(1.0), high];
        sheet.spots.insert(0, self.spot(look, tip, press));
        sheet
    }

    /// The support of a branch beside its ancestor, where nothing else is.
    fn support(&self, sheet: &mut Sheet<usize>, look: &Look, node: usize, at: [f32; 2], wide: f32) {
        let taxa = self.phylogeny.taxa();
        let Some(support) = taxa[node].support() else {
            return;
        };
        let text = look.number(support, 2);
        let room = look.wide(&text) + 2.0 * DOT;
        let [x, row] = self.places.at(node).unwrap_or_default();
        let children = taxa[node].children().iter();
        let free = children
            .filter_map(|c| self.places.at(*c))
            .all(|[to, other]| {
                let beside = (other - row).abs() * self.row(look) > look.line() * 0.55;
                beside && (to - x) * wide > room || (other - row).abs() > 1.5
            });
        if free {
            let line = look.line();
            let place = [at[0] + DOT + 3.0, at[1] - line / 2.0, room, line];
            sheet.text(look, text, place, Hold::Left, look.quiet());
        }
    }

    /// A bar with the length that it stands for.
    pub(super) fn scale(&self, sheet: &mut Sheet<usize>, look: &Look, at: [f32; 2], wide: f32) {
        let Some(span) = self.places.span().filter(|span| *span > 0.0) else {
            return;
        };
        // The largest of 1, 2 and 5 times a power of ten that is at most a quarter of the tree.
        let most = span / 4.0;
        let ten = 10f64.powf(most.log10().floor());
        let step = [5.0, 2.0, 1.0]
            .into_iter()
            .find(|n| n * ten <= most)
            .unwrap_or(1.0);
        let length = step * ten;
        if !length.is_finite() || length <= 0.0 {
            return;
        }
        let long = (length / span) as f32 * wide;
        let [x, y] = at;
        let bar = vec![[x, y - 3.0], [x, y], [x + long, y], [x + long, y - 3.0]];
        sheet.line(bar, look.tokens.axis_width, look.quiet());
        let places = (-ten.log10().floor()).clamp(0.0, 9.0) as usize;
        let text = look.number(length, places);
        let line = look.line();
        let beside = [
            x + long + look.layout.space.related,
            y - line * 0.6,
            200.0,
            line,
        ];
        sheet.text(look, text, beside, Hold::Left, look.quiet());
    }

    /// The next node in the direction of a key.
    fn step(&self, key: &Key, now: usize) -> Option<usize> {
        let taxa = self.phylogeny.taxa();
        let rows = self.places.rows();
        let at = rows.iter().position(|n| *n == now);
        let beside = |back: bool| {
            if let Some(at) = at {
                let next = if back { at.checked_sub(1)? } else { at + 1 };
                return rows.get(next).copied();
            }
            // The branch beside this one, or beside the nearest ancestor that has one.
            let mut node = now;
            loop {
                let parent = taxa[node].parent()?;
                let all = taxa[parent].children();
                let place = all.iter().position(|n| *n == node)?;
                let next = if back {
                    place.checked_sub(1)
                } else {
                    Some(place + 1)
                };
                if let Some(next) = next.and_then(|n| all.get(n)) {
                    return Some(*next);
                }
                node = parent;
            }
        };
        match key {
            Key::Left => taxa[now].parent(),
            Key::Right if self.folded[now] => None,
            Key::Right => taxa[now].children().first().copied(),
            Key::Up => beside(true),
            Key::Down => beside(false),
            Key::Home => rows.first().copied(),
            _ => rows.last().copied(),
        }
    }
}

impl Parts for PhylogenyState {
    type Item = usize;

    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn chosen(&self) -> Option<usize> {
        self.selected
    }

    fn choose(&mut self, item: Option<usize>) {
        self.select(item);
    }

    fn tools(&self, look: &Look) -> Vec<ToolItem> {
        let words = &look.words;
        let lengths = self.branches == Branches::Lengths;
        let few = self.places.rows().len() <= ROUND;
        vec![
            ToolItem::switch(Id::new("round"), &words.round, self.is_round()).disabled(!few),
            ToolItem::switch(Id::new("lengths"), &words.branch_lengths, lengths)
                .disabled(!self.phylogeny.has_lengths()),
            ToolItem::action(Id::new("unfold"), &words.unfold)
                .disabled(!self.folded.contains(&true)),
        ]
    }

    fn turn(&mut self, tool: &str) -> bool {
        match tool {
            "round" => self.round = !self.is_round(),
            "lengths" if self.phylogeny.has_lengths() => {
                self.branches = match self.branches {
                    Branches::Lengths => Branches::Splits,
                    _ => Branches::Lengths,
                };
                self.arrange();
            }
            "unfold" if self.folded.contains(&true) => {
                self.folded.fill(false);
                self.arrange();
            }
            _ => return false,
        }
        true
    }

    fn key(&mut self, key: &Key, _: &Look) -> Option<Step<usize>> {
        match key {
            Key::Left | Key::Right | Key::Up | Key::Down | Key::Home | Key::End => {
                let Some(now) = self.selected else {
                    return self.places.rows().first().map(|n| Step::To(*n));
                };
                Some(Step::To(self.step(key, now).unwrap_or(now)))
            }
            Key::Enter => self.toggle(),
            Key::Text(text) if text == " " => self.toggle(),
            _ => None,
        }
    }

    fn extent(&self, look: &Look) -> Extent {
        if self.is_round() {
            return Extent::Whole(self.round_size(look));
        }
        let lines = self.places.rows().len() + usize::from(self.has_scale());
        Extent::Lines(lines, self.row(look))
    }

    fn sheet(&self, look: &Look, line: usize) -> Sheet<usize> {
        if self.is_round() {
            return self.round_sheet(look);
        }
        if line < self.places.rows().len() {
            return self.slice(look, line);
        }
        let mut sheet = Sheet::default();
        let [left, wide] = self.across(look);
        self.scale(&mut sheet, look, [left, self.row(look) * 0.6], wide);
        sheet
    }

    fn line_of(&self, item: &usize, _: &Look) -> usize {
        let row = self.places.at(*item).map_or(0.0, |at| at[1]);
        (row.round() as usize).min(self.places.rows().len() - 1)
    }

    fn part(&self, item: &usize, _: &Look) -> String {
        item.to_string()
    }

    fn say(&self, item: &usize, look: &Look) -> String {
        let (words, taxon) = (&look.words, &self.phylogeny.taxa()[*item]);
        let count = look.written.number(&self.phylogeny.tips(*item).to_string());
        let mut said = vec![if self.is_tip(*item) {
            taxon.name().to_owned()
        } else if taxon.name().is_empty() {
            fill(
                &words.clade,
                &[("count", &count), ("names", &self.names(*item))],
            )
        } else {
            fill(
                &words.clade_named,
                &[("name", taxon.name()), ("count", &count)],
            )
        }];
        if self.folded[*item] {
            said.push(words.clade_closed.clone());
        }
        if self.phylogeny.has_lengths() && taxon.parent().is_some() {
            let length = look.number(self.distances[*item], 4);
            said.push(fill(&words.from_root, &[("length", &length)]));
        }
        if let Some(support) = taxon.support() {
            said.push(fill(
                &words.support,
                &[("support", &look.number(support, 2))],
            ));
        }
        said.join(" · ")
    }

    fn summary(&self, look: &Look) -> String {
        let count = look.written.number(&self.phylogeny.tips(0).to_string());
        fill(&look.words.phylogeny_summary, &[("count", &count)])
    }

    fn legend(&self, _: &Look) -> Vec<Entry> {
        Vec::new()
    }

    fn search<'a>(&self, look: &'a Look) -> Option<&'a str> {
        Some(&look.words.find_name)
    }

    fn found(&self) -> Vec<usize> {
        self.found.clone()
    }

    fn searched(&mut self) {
        let wanted = self.base.query.text.trim().to_lowercase();
        let taxa = self.phylogeny.taxa().iter().enumerate();
        let hits = taxa.filter(|(_, taxon)| taxon.name().to_lowercase().contains(&wanted));
        let most = if wanted.is_empty() { 0 } else { FOUND };
        self.found = hits.map(|(at, _)| at).take(most).collect();
    }
}

impl PhylogenyState {
    fn toggle(&mut self) -> Option<Step<usize>> {
        let node = self.selected.filter(|n| !self.is_tip(*n))?;
        self.fold(node, !self.folded[node]);
        Some(Step::Changed)
    }

    /// Guides are drawn with this color.
    pub(super) fn guide(look: &Look) -> (f32, rune::Color) {
        (look.tokens.guide_width, look.tokens.axis)
    }
}
