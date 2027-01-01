//! The rules of the cave: walking by hand or along a way that is found, ghosts that follow whom
//! they see, and crystals to collect. Everything here runs without a window.

use std::collections::BTreeSet;
use std::sync::Arc;

use rune_kit_extended_sim::game::CueList;
use rune_kit_extended_sim::navigation::{Cell, DistanceField, PathGrid, PlaneMesh, Query, Steps};
use rune_kit_extended_sim::tiles::{Tile, TileKind, TileLayer, TileSet, edges};
use rune_kit_extended_sim::{Digest, Model, SimError, Step};

/// The cave. A cell is one unit wide.
const MAP: [&str; 18] = [
    "##############################",
    "#........###......####.......#",
    "#.@......###..*....##..*.....#",
    "#.....T...##.......##........#",
    "#..........#...##......##....#",
    "####...#.......##......##.T..#",
    "####...###..........####.....#",
    "#......###...####...####..####",
    "#..*....##...####....##....###",
    "#........#....##......g......#",
    "##..##..............##.......#",
    "##..##....##..T.....##...*...#",
    "#.......#####......####......#",
    "#..g....#####..*...######..###",
    "#.......####.......#####....##",
    "#..*..T..##....##......T..*..#",
    "#..............##............#",
    "##############################",
];
pub const SIZE: [u32; 2] = [30, 18];
/// Pictures of the sheet: four of the floor, then walls by the sides where the rock goes on.
pub const FLOORS: u32 = 4;
pub const WALL: u32 = FLOORS;

const SPEED: f32 = 4.2;
const GHOST_SPEED: f32 = 2.9;
/// How far the middle of the player stays away from walls.
pub const RADIUS: f32 = 0.3;
/// How far ghosts see.
const SIGHT: f32 = 7.0;
/// For how many steps a ghost remembers whom it saw.
const MEMORY: u32 = 150;
/// How many steps lie between two sounds of the feet.
const STRIDE: u32 = 18;

/// The cave as it is built once.
pub struct Cave {
    pub layer: TileLayer,
    pub tiles: TileSet,
    pub grid: PathGrid,
    pub ways: PlaneMesh,
    pub start: [f32; 2],
    pub torches: Vec<[f32; 2]>,
    pub crystals: Vec<[f32; 2]>,
    ghosts: Vec<[f32; 2]>,
}

fn cell_of([x, y]: [f32; 2]) -> Cell {
    [x.max(0.0) as u32, y.max(0.0) as u32]
}

fn middle([x, y]: Cell) -> [f32; 2] {
    [x as f32 + 0.5, y as f32 + 0.5]
}

fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Cave {
    pub fn new() -> Result<Cave, SimError> {
        let [wide, high] = SIZE;
        let sign = |[x, y]: [i32; 2]| {
            let row = usize::try_from(y).ok().and_then(|y| MAP.get(y));
            let own = usize::try_from(x).ok().and_then(|x| row?.as_bytes().get(x));
            own.copied().unwrap_or(b'#')
        };
        let mut layer = TileLayer::new("Cave", wide, high)?;
        let mut places = [b'@', b'T', b'*', b'g'].map(|own| (own, Vec::new()));
        for y in 0..high {
            for x in 0..wide {
                let at = [x as i32, y as i32];
                let own = sign(at);
                let picture = if own == b'#' {
                    let rock = |[dx, dy]: [i32; 2]| sign([at[0] + dx, at[1] + dy]) == b'#';
                    WALL + u32::from(edges(rock))
                } else {
                    // Mostly plain, and a crack or a pebble here and there.
                    match super::look::chance(x + 3, y * 5) % 16 {
                        0 => 2,
                        1 | 2 => 3,
                        own => own % 2,
                    }
                };
                layer.set([x, y], Some(Tile::new(picture)));
                if let Some((_, found)) = places.iter_mut().find(|(sign, _)| *sign == own) {
                    found.push(middle([x, y]));
                }
            }
        }
        let mut tiles = TileSet::default();
        let rock = TileKind {
            solid: true,
            opaque: true,
            cost: 0,
        };
        for picture in WALL..WALL + 16 {
            tiles.set(picture, rock)?;
        }
        let grid = PathGrid::from_costs(wide, high, layer.costs(&tiles, 0))?;
        let walls = layer.boxes(|tile| tiles.kind(tile).solid);
        let walls = walls.into_iter().map(|own| {
            let [x, y, wide, high] = own.map(|n| n as f32);
            vec![[x, y], [x + wide, y], [x + wide, y + high], [x, y + high]]
        });
        let walls: Vec<_> = walls.collect();
        // A little more room than the player needs, so that a way never touches a wall.
        let ways = PlaneMesh::new([0.0; 2], SIZE.map(|n| n as f32), &walls, RADIUS + 0.06)?;
        let [start, torches, crystals, ghosts] = places.map(|(_, found)| found);
        Ok(Cave {
            layer,
            tiles,
            grid,
            ways,
            start: start.first().copied().unwrap_or([1.5; 2]),
            torches,
            crystals,
            ghosts,
        })
    }

    /// Whether the player fits there.
    fn fits(&self, [x, y]: [f32; 2]) -> bool {
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .iter()
            .all(|[dx, dy]| {
                let corner = [x + dx * RADIUS, y + dy * RADIUS];
                self.grid.cost(cell_of(corner)) > 0
            })
    }

    /// Whether nothing stands between two places.
    pub fn sees(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        self.grid.sees(cell_of(a), cell_of(b))
    }
}

/// What the cave hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Walk this way, each part from -127 to 127; zeros stop.
    Walk([i8; 2]),
    /// Find a way to this place and walk it.
    Go([f32; 2]),
}

#[derive(Clone, Debug, PartialEq)]
struct Ghost {
    at: [f32; 2],
    home: [f32; 2],
    /// For how many steps it still follows.
    awake: u32,
}

pub struct Rules {
    cave: Arc<Cave>,
    at: [f32; 2],
    walk: [i8; 2],
    /// The corners of the way that are still ahead, the next one last.
    way: Vec<[f32; 2]>,
    left: BTreeSet<usize>,
    ghosts: Vec<Ghost>,
    /// The way to the player from everywhere, and for which cell it was made.
    follow: Option<(Cell, DistanceField)>,
    strides: u32,
    caught: u32,
    cues: CueList,
}

/// What the view needs of a moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub player: [f32; 2],
    pub walks: bool,
    pub way: Vec<[f32; 2]>,
    /// Where each ghost is and whether it follows.
    pub ghosts: Vec<([f32; 2], bool)>,
    pub left: BTreeSet<usize>,
    pub caught: u32,
    pub cues: CueList,
}

/// One step from `at` towards `to`, and whether it arrived.
fn towards(at: [f32; 2], to: [f32; 2], long: f32) -> ([f32; 2], bool) {
    let way = far(at, to);
    if way <= long {
        return (to, true);
    }
    let part = long / way;
    let next = [
        at[0] + (to[0] - at[0]) * part,
        at[1] + (to[1] - at[1]) * part,
    ];
    (next, false)
}

impl Rules {
    pub fn new(cave: Arc<Cave>) -> Rules {
        let ghosts = cave.ghosts.iter().map(|at| Ghost {
            at: *at,
            home: *at,
            awake: 0,
        });
        Rules {
            at: cave.start,
            walk: [0; 2],
            way: Vec::new(),
            left: (0..cave.crystals.len()).collect(),
            ghosts: ghosts.collect(),
            follow: None,
            strides: 0,
            caught: 0,
            cues: CueList::default(),
            cave,
        }
    }

    fn command(&mut self, command: Command) {
        match command {
            Command::Walk(way) => {
                self.walk = way;
                self.way.clear();
            }
            Command::Go(to) => {
                let to = self.cave.ways.nearest(to, 1.5);
                let way = to.and_then(|to| {
                    let way = self.cave.ways.find(self.at, to, &Query::new(0.8));
                    way.ok()
                });
                // The start stands where the player is already.
                self.way = way.unwrap_or_default();
                self.way.reverse();
                self.way.pop();
            }
        }
    }

    fn walk(&mut self, long: f32) -> bool {
        let before = self.at;
        if let Some(next) = self.way.last() {
            let (at, arrived) = towards(self.at, *next, long);
            self.at = at;
            if arrived {
                self.way.pop();
            }
        } else if self.walk != [0; 2] {
            let [x, y] = self.walk.map(|n| f32::from(n) / 127.0);
            let long = long / x.hypot(y).max(1.0);
            // One axis after the other, so that walls do not hold whoever walks along them.
            for next in [[x * long, 0.0], [0.0, y * long]] {
                let next = [self.at[0] + next[0], self.at[1] + next[1]];
                if self.cave.fits(next) {
                    self.at = next;
                }
            }
        }
        before != self.at
    }

    fn haunt(&mut self, long: f32) {
        let cell = cell_of(self.at);
        if self.follow.as_ref().is_none_or(|(own, _)| *own != cell) {
            let field = DistanceField::new(&self.cave.grid, [cell], Steps::Diagonal);
            self.follow = Some((cell, field));
        }
        let Some((_, field)) = &self.follow else {
            return;
        };
        for ghost in &mut self.ghosts {
            let sees = far(ghost.at, self.at) < SIGHT && self.cave.sees(ghost.at, self.at);
            ghost.awake = if sees {
                MEMORY
            } else {
                ghost.awake.saturating_sub(1)
            };
            if ghost.awake > 0 {
                let next = field.next(cell_of(ghost.at)).filter(|next| *next != cell);
                let next = next.map_or(self.at, middle);
                ghost.at = towards(ghost.at, next, long).0;
            }
        }
    }
}

impl Model for Rules {
    type Command = Command;
    type State = Moment;

    fn step(&mut self, step: &mut Step<'_, Command>) {
        for command in step.commands {
            self.command(*command);
        }
        let seconds = step.seconds as f32;
        if self.walk(SPEED * seconds) {
            self.strides += 1;
            if self.strides.is_multiple_of(STRIDE) {
                self.cues.play(step.tick, "step", 0.35, 0.0);
            }
        }
        let at = self.at;
        let found = |own: &usize| {
            let crystal = self.cave.crystals.get(*own);
            crystal.is_some_and(|crystal| far(*crystal, at) < 0.7)
        };
        if let Some(own) = self.left.iter().copied().find(|own| found(own)) {
            self.left.remove(&own);
            self.cues.play(step.tick, "crystal", 0.8, 0.0);
        }
        self.haunt(GHOST_SPEED * seconds);
        if self.ghosts.iter().any(|ghost| far(ghost.at, at) < 0.6) {
            self.caught += 1;
            self.cues.play(step.tick, "caught", 0.9, 0.0);
            self.at = self.cave.start;
            self.way.clear();
            for ghost in &mut self.ghosts {
                (ghost.at, ghost.awake) = (ghost.home, 0);
            }
        }
    }

    fn state(&self) -> Moment {
        Moment {
            player: self.at,
            walks: self.walk != [0; 2] || !self.way.is_empty(),
            way: self.way.clone(),
            ghosts: self.ghosts.iter().map(|g| (g.at, g.awake > 0)).collect(),
            left: self.left.clone(),
            caught: self.caught,
            cues: self.cues.clone(),
        }
    }

    fn digest(&self, digest: &mut Digest) {
        let ghosts = self.ghosts.iter().map(|ghost| ghost.at);
        for [x, y] in ghosts.chain([self.at]) {
            digest.f64(f64::from(x));
            digest.f64(f64::from(y));
        }
        digest.u64(self.left.len() as u64);
    }
}
