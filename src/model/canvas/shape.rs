//! More shapes: those of flow charts, arrows, bubbles, braces and other signs.

mod draw;
#[cfg(test)]
mod tests;

/// Where a shape stands among the others when a user looks for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OutlineGroup {
    /// The usual shapes.
    Basic,
    /// The shapes of a flow chart.
    Flow,
    /// Block arrows.
    Arrows,
    /// Bubbles, braces and brackets that say something about another thing.
    Remarks,
}

impl OutlineGroup {
    /// All of them, in the order in which they are offered.
    pub const ALL: [OutlineGroup; 4] = [
        OutlineGroup::Basic,
        OutlineGroup::Flow,
        OutlineGroup::Arrows,
        OutlineGroup::Remarks,
    ];
}

/// Makes [`Outline`] from a table, so that a shape has its description, group, name in files and usual
/// size in one place.
macro_rules! outlines {
    ($($(#[$doc:meta])+ $kind:ident: $group:ident, $name:literal, [$wide:literal, $high:literal];)+) => {
        /// A shape with an outline of its own. Labels, fills and arrows work as with a rectangle.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Outline {
            $($(#[$doc])+ $kind,)+
        }

        impl Outline {
            /// All of them, by group, in the order in which they are offered.
            pub const ALL: &[Outline] = &[$(Outline::$kind,)+];

            /// Where it stands among the others.
            pub fn group(self) -> OutlineGroup {
                match self {
                    $(Outline::$kind => OutlineGroup::$group,)+
                }
            }

            /// Its name in files. It never changes.
            pub fn name(self) -> &'static str {
                match self {
                    $(Outline::$kind => $name,)+
                }
            }

            /// The shape with this name in files.
            pub fn named(name: &str) -> Option<Outline> {
                match name {
                    $($name => Some(Outline::$kind),)+
                    _ => None,
                }
            }

            /// The size that a new one has, in points of the drawing.
            pub fn usual_size(self) -> [f32; 2] {
                match self {
                    $(Outline::$kind => [$wide, $high],)+
                }
            }
        }
    };
}

outlines! {
    /// A triangle that points up.
    Triangle: Basic, "triangle", [140.0, 120.0];
    /// A triangle with a right angle at the left of its base.
    RightTriangle: Basic, "right-triangle", [140.0, 120.0];
    /// A box with slanted sides: input or output.
    #[default]
    Parallelogram: Basic, "parallelogram", [160.0, 100.0];
    /// A box that is wider at its base.
    Trapezoid: Basic, "trapezoid", [160.0, 100.0];
    /// Five even sides.
    Pentagon: Basic, "pentagon", [120.0, 120.0];
    /// Six corners: a preparation.
    Hexagon: Basic, "hexagon", [160.0, 100.0];
    /// Eight sides.
    Octagon: Basic, "octagon", [120.0, 120.0];
    /// A star with five points.
    Star: Basic, "star", [120.0, 120.0];
    /// A cross with even arms.
    Cross: Basic, "cross", [120.0, 120.0];
    /// A cloud.
    Cloud: Basic, "cloud", [180.0, 120.0];
    /// A cube.
    Cube: Basic, "cube", [120.0, 120.0];
    /// The head and shoulders of a person.
    Person: Basic, "person", [100.0, 120.0];
    /// The start or the end.
    Terminator: Flow, "terminator", [160.0, 60.0];
    /// A step that is described elsewhere.
    Subprocess: Flow, "subprocess", [160.0, 80.0];
    /// A document.
    Document: Flow, "document", [160.0, 100.0];
    /// Several documents.
    Documents: Flow, "documents", [160.0, 110.0];
    /// A database.
    Cylinder: Flow, "cylinder", [120.0, 120.0];
    /// Data that can be read at any place, as on a disk.
    DirectData: Flow, "direct-data", [160.0, 80.0];
    /// Data that is kept.
    StoredData: Flow, "stored-data", [160.0, 80.0];
    /// Data in the memory of the machine.
    InternalStorage: Flow, "internal-storage", [120.0, 120.0];
    /// Data on a strip of paper.
    PaperTape: Flow, "paper-tape", [160.0, 100.0];
    /// A card with a corner cut off.
    PunchedCard: Flow, "punched-card", [160.0, 100.0];
    /// Something that a person types in.
    ManualInput: Flow, "manual-input", [160.0, 80.0];
    /// Something that a person does by hand.
    ManualOperation: Flow, "manual-operation", [160.0, 80.0];
    /// Something that is shown.
    Display: Flow, "display", [160.0, 80.0];
    /// A time to wait.
    Delay: Flow, "delay", [160.0, 80.0];
    /// The limit of a loop.
    LoopLimit: Flow, "loop-limit", [160.0, 80.0];
    /// Goes on at another page.
    OffPage: Flow, "off-page", [80.0, 80.0];
    /// Several ways become one.
    Merge: Flow, "merge", [100.0, 80.0];
    /// All of the ways that meet are taken.
    Junction: Flow, "junction", [60.0, 60.0];
    /// One of the ways that meet is taken.
    Or: Flow, "or", [60.0, 60.0];
    /// Things are put in order next to each other.
    Collate: Flow, "collate", [80.0, 100.0];
    /// Things are sorted.
    Sort: Flow, "sort", [100.0, 100.0];
    /// An arrow to the right.
    ArrowRight: Arrows, "arrow-right", [160.0, 80.0];
    /// An arrow to the left.
    ArrowLeft: Arrows, "arrow-left", [160.0, 80.0];
    /// An arrow up.
    ArrowUp: Arrows, "arrow-up", [80.0, 160.0];
    /// An arrow down.
    ArrowDown: Arrows, "arrow-down", [80.0, 160.0];
    /// An arrow to the left and to the right.
    ArrowBoth: Arrows, "arrow-both", [180.0, 80.0];
    /// One step of several that follow each other to the right.
    Chevron: Arrows, "chevron", [180.0, 80.0];
    /// The first of these steps, with a straight start.
    ChevronStart: Arrows, "chevron-start", [180.0, 80.0];
    /// A box that says something, with its tip at the left below.
    SpeechBox: Remarks, "speech-box", [180.0, 120.0];
    /// The same, round.
    SpeechOval: Remarks, "speech-oval", [180.0, 120.0];
    /// Paper with a folded corner.
    FoldedPaper: Remarks, "folded-paper", [140.0, 120.0];
    /// A curly brace at the left of its text.
    BraceLeft: Remarks, "brace-left", [160.0, 120.0];
    /// A curly brace at the right of its text.
    BraceRight: Remarks, "brace-right", [160.0, 120.0];
    /// A bracket at the left of its text, as at a remark in a flow chart.
    BracketLeft: Remarks, "bracket-left", [160.0, 100.0];
    /// A bracket at the right of its text.
    BracketRight: Remarks, "bracket-right", [160.0, 100.0];
}

impl Outline {
    /// Whether its edge goes all the way around, so that it can be filled. Braces and brackets are open.
    pub fn is_closed(self) -> bool {
        !matches!(
            self,
            Outline::BraceLeft | Outline::BraceRight | Outline::BracketLeft | Outline::BracketRight
        )
    }

    /// Its edge in a box of this size, with the clock, from the left top corner of the box, and whether
    /// it is closed. The first point is not repeated at the end. Curves come as short straight parts
    /// that turn by less than 30 degrees each; what turns more is a corner.
    pub fn edge(self, size: [f32; 2]) -> (Vec<[f32; 2]>, bool) {
        (draw::edge(self, size), self.is_closed())
    }

    /// The lines within the shape, such as the rim of a cylinder, in the ink of the element.
    pub fn details(self, size: [f32; 2]) -> Vec<Vec<[f32; 2]>> {
        draw::details(self, size)
    }

    /// Where the label has its place in a box of this size: left, top, width and height.
    pub fn room(self, size: [f32; 2]) -> [f32; 4] {
        draw::room(self, size)
    }
}
