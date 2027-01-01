//! Where words are in a text that someone else drew. Rune says which byte is at a point, so the
//! layer asks for points until it knows where the words begin and end.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use rune::{ElementInfo, Tx};

use super::scene::{Area, Writing};

/// The most lines of a text whose words are found, and those whose ends are looked for.
const LINES: usize = 400;
const ENDS: usize = 40;
/// How many points of a line are asked for, first and then around an end.
const COARSE: usize = 24;
const FINE: usize = 12;
/// How often a text may move away before the layer gives up for now.
const TRIES: u8 = 6;
/// About half a letter, in shares of the size of the text.
const HALF_LETTER: f32 = 0.27;

/// Words to look for.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Want {
    pub(super) name: Rc<str>,
    pub(super) path: Rc<str>,
    pub(super) writing: Writing,
    pub(super) range: Range<usize>,
}

/// Where words were found: a box for each line, in points from the corner of their element.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Lines {
    pub(super) writing: Writing,
    pub(super) boxes: Vec<Area>,
}

/// What Rune said for a point of the text.
type Answer = ([f32; 2], Option<usize>);

/// A line with the words.
#[derive(Clone, Debug)]
struct Row {
    at: usize,
    /// The first and the last byte of the words in it.
    ends: [usize; 2],
    answers: Vec<(f32, usize)>,
}

#[derive(Debug)]
enum Step {
    Lines,
    Coarse(Vec<Row>),
    Fine(Vec<Row>),
}

/// The search for some words.
#[derive(Debug)]
pub(super) struct Job {
    want: Want,
    step: Step,
    /// Where the text was in the window.
    corner: [f32; 2],
    tries: u8,
}

/// The mean of the points between which the answers pass `byte`.
fn edge(answers: &[(f32, usize)], byte: usize, half: f32) -> Option<f32> {
    let (first, last) = (answers.first()?, answers.last()?);
    let way = if first.0 <= last.0 { half } else { -half };
    let between = |passed: &dyn Fn(usize) -> bool| {
        let at = answers.iter().position(|(_, byte)| passed(*byte))?;
        let before = at.checked_sub(1).and_then(|n| answers.get(n))?;
        Some((before.0 + answers[at].0) / 2.0)
    };
    match (between(&|b| b >= byte), between(&|b| b > byte)) {
        (Some(from), Some(to)) => Some((from + to) / 2.0),
        (Some(from), None) => Some(from + way),
        (None, Some(to)) => Some(to - way),
        (None, None) => None,
    }
}

/// The points around which the answers pass `byte`.
fn passes(answers: &[(f32, usize)], byte: usize) -> impl Iterator<Item = [f32; 2]> {
    let pair = move |two: &[(f32, usize)]| {
        let [a, b] = [two.first()?, two.get(1)?];
        let passes = (a.1 < byte && b.1 >= byte) || (a.1 <= byte && b.1 > byte);
        passes.then_some([a.0, b.0])
    };
    answers.windows(2).filter_map(pair)
}

impl Row {
    /// Puts new answers to the old ones, in the order of the text.
    fn learn(&mut self, answers: impl Iterator<Item = (f32, usize)>) {
        self.answers.extend(answers);
        self.answers.sort_by(|a, b| a.0.total_cmp(&b.0));
        let ends = self.answers.first().zip(self.answers.last());
        if ends.is_some_and(|(first, last)| first.1 > last.1) {
            // It is written from right to left.
            self.answers.reverse();
        }
    }

    fn area(&self, writing: &Writing) -> Area {
        let half = writing.size * HALF_LETTER;
        let [left, top, wide, _] = writing.room;
        let [from, to] = self.ends.map(|byte| edge(&self.answers, byte, half));
        let (from, to) = (from.unwrap_or(0.0), to.unwrap_or(wide));
        let (low, high) = (from.min(to).max(0.0), from.max(to).min(wide.max(1.0)));
        let y = top + self.at as f32 * writing.line;
        [left + low, y, (high - low).max(1.0), writing.line]
    }
}

impl Job {
    pub(super) fn new(want: Want) -> Job {
        Job {
            want,
            step: Step::Lines,
            corner: [0.0; 2],
            tries: TRIES,
        }
    }

    fn count(&self) -> usize {
        let writing = &self.want.writing;
        let lines = (writing.room[3] / writing.line).round().max(1.0) as usize;
        lines.min(LINES)
    }

    /// The points to ask for, from the corner of the text.
    fn points(&self) -> Vec<[f32; 2]> {
        let writing = &self.want.writing;
        let wide = writing.room[2];
        let y = |line: usize| (line as f32 + 0.5) * writing.line;
        match &self.step {
            Step::Lines => (0..self.count())
                .flat_map(|line| [[-1.0, y(line)], [wide + 1.0, y(line)]])
                .collect(),
            Step::Coarse(rows) => rows
                .iter()
                .flat_map(|row| {
                    let x = move |n| n as f32 / COARSE as f32 * wide;
                    (0..=COARSE).map(move |n| [x(n), y(row.at)])
                })
                .collect(),
            Step::Fine(rows) => rows
                .iter()
                .flat_map(|row| {
                    let ends = row.ends.into_iter();
                    let around = ends.flat_map(|byte| passes(&row.answers, byte));
                    around.flat_map(move |[a, b]| {
                        let x = move |n| a + (b - a) * n as f32 / FINE as f32;
                        (1..FINE).map(move |n| [x(n), y(row.at)])
                    })
                })
                .collect(),
        }
    }

    fn line_of(&self, y: f32) -> usize {
        (y / self.want.writing.line).floor().max(0.0) as usize
    }

    /// Goes on with the answers. `Some` when the words are found, or nothing can be found.
    fn learn(&mut self, answers: &[Answer]) -> Option<Option<Vec<Area>>> {
        let known: Option<Vec<([f32; 2], usize)>> = answers
            .iter()
            .map(|(at, byte)| Some((*at, (*byte)?)))
            .collect();
        let Some(known) = known else {
            return Some(None);
        };
        match std::mem::replace(&mut self.step, Step::Lines) {
            Step::Lines => {
                let mut lines: Vec<Option<[usize; 2]>> = vec![None; self.count()];
                for (at, byte) in &known {
                    if let Some(line) = lines.get_mut(self.line_of(at[1])) {
                        let [from, to] = line.unwrap_or([*byte; 2]);
                        *line = Some([from.min(*byte), to.max(*byte)]);
                    }
                }
                let Range { start, end } = self.want.range.clone();
                let rows = lines.iter().enumerate().filter_map(|(at, line)| {
                    let [from, to] = (*line)?;
                    let ends = [from.max(start), to.min(end)];
                    (ends[0] < ends[1]).then(|| Row {
                        at,
                        ends,
                        answers: Vec::new(),
                    })
                });
                let rows: Vec<Row> = rows.collect();
                if rows.is_empty() {
                    return Some(None);
                }
                if rows.len() > ENDS {
                    let writing = &self.want.writing;
                    return Some(Some(rows.iter().map(|row| row.area(writing)).collect()));
                }
                self.step = Step::Coarse(rows);
                None
            }
            Step::Coarse(rows) => {
                self.step = Step::Fine(self.taught(rows, &known)?);
                None
            }
            Step::Fine(rows) => {
                let rows = self.taught(rows, &known)?;
                let writing = &self.want.writing;
                Some(Some(rows.iter().map(|row| row.area(writing)).collect()))
            }
        }
    }

    /// The rows with what was learned. `None` begins again, after the text moved.
    fn taught(&self, mut rows: Vec<Row>, known: &[([f32; 2], usize)]) -> Option<Vec<Row>> {
        for row in &mut rows {
            let line = row.at;
            let own = known.iter().filter(|(at, _)| self.line_of(at[1]) == line);
            row.learn(own.map(|(at, byte)| (at[0], *byte)));
            if row.answers.is_empty() {
                return None;
            }
        }
        Some(rows)
    }
}

/// What the words of the jobs are, with an empty list for those that were not found.
pub(super) type Done<S> = Rc<dyn Fn(&mut S, Vec<(Want, Vec<Area>)>, &mut Tx)>;

/// Looks for all words. It takes some frames, and `done` runs once.
pub(super) fn measure<S: 'static>(wants: Vec<Want>, tx: &mut Tx, done: Done<S>) {
    let jobs = wants.into_iter().map(Job::new).collect();
    // The first step needs to know where the texts are.
    tx.read_elements(move |_: &mut S, all, tx| {
        tx.live_only();
        ask(jobs, Vec::new(), all, tx, done);
    });
}

fn corner_of(all: &[ElementInfo], want: &Want) -> Option<[f32; 2]> {
    let found = all.iter().find(|e| *e.path == *want.path)?;
    let [left, top, ..] = want.writing.room;
    Some([found.rect[0] + left, found.rect[1] + top])
}

fn ask<S: 'static>(
    mut jobs: Vec<Job>,
    mut found: Vec<(Want, Vec<Area>)>,
    all: &[ElementInfo],
    tx: &mut Tx,
    done: Done<S>,
) {
    jobs.retain_mut(|job| {
        let corner = corner_of(all, &job.want);
        job.corner = corner.unwrap_or_default();
        job.tries = job.tries.saturating_sub(1);
        let goes = corner.is_some() && job.tries > 0;
        if !goes {
            found.push((job.want.clone(), Vec::new()));
        }
        goes
    });
    let asked: Vec<Vec<[f32; 2]>> = jobs.iter().map(Job::points).collect();
    let answers: Vec<Vec<Option<usize>>> = asked.iter().map(|all| vec![None; all.len()]).collect();
    let answers = Rc::new(RefCell::new(answers));
    for (n, (job, points)) in jobs.iter().zip(&asked).enumerate() {
        for (at, [x, y]) in points.iter().enumerate() {
            let answers = Rc::clone(&answers);
            let [left, top] = job.corner;
            let path = job.want.path.to_string();
            tx.text_offset_at(path, left + x, top + y, move |_: &mut S, byte, tx| {
                tx.live_only();
                let mut all = answers.borrow_mut();
                if let Some(slot) = all.get_mut(n).and_then(|own| own.get_mut(at)) {
                    *slot = byte;
                }
            });
        }
    }
    // It reads the same frame as the questions before it, so it knows where the texts were then.
    tx.read_elements(move |s: &mut S, all, tx| {
        let answers = answers.take();
        let mut rest = Vec::new();
        for ((mut job, points), bytes) in jobs.into_iter().zip(asked).zip(answers) {
            let now = corner_of(all, &job.want).unwrap_or(job.corner);
            let moved = [job.corner[0] - now[0], job.corner[1] - now[1]];
            let points = points.iter().map(|[x, y]| [x + moved[0], y + moved[1]]);
            let answers: Vec<Answer> = points.zip(bytes).collect();
            match job.learn(&answers) {
                Some(boxes) => found.push((job.want, boxes.unwrap_or_default())),
                None => rest.push(job),
            }
        }
        if rest.is_empty() {
            done(s, found, tx);
        } else {
            tx.live_only();
            ask(rest, found, all, tx, done);
        }
    });
}
