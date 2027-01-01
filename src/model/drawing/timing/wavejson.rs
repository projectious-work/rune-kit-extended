//! From WaveJSON to a [`TimingDiagram`].

use super::super::loose::{Loose, WaveError, WaveFault, read};
use super::super::sketch::Tone;
use super::{
    Lead, Level, MOST_PIECES, MOST_ROWS, TimingDiagram, TimingLink, TimingRow, TimingSignal,
};
use crate::model::base::{Id, ModelError};

/// The names of the marks are the letters, so they are told apart by themselves.
type Marks = std::collections::BTreeSet<char>;

pub(super) fn diagram(text: &str) -> Result<TimingDiagram, WaveError> {
    let root = read(text)?;
    let signals = root.get("signal").and_then(Loose::list);
    let signals = signals.ok_or(WaveFault::Missing("signal"))?;
    let mut lanes = Lanes::default();
    lanes.add(signals)?;
    let mut links = Vec::new();
    for edge in root.get("edge").and_then(Loose::list).unwrap_or_default() {
        if let Loose::Text(edge) = edge
            && let Some(link) = link(edge, links.len() + 1, &lanes.marks)
        {
            links.push(link);
        }
    }
    let mut diagram = TimingDiagram::new(lanes.rows, links)?;
    let part = |part: &str, name: &str| root.get(part).and_then(|p| p.get(name));
    let words = |at: &str| part(at, "text").map(Loose::words).unwrap_or_default();
    diagram = diagram.title(words("head")).note(words("foot"));
    let number = |at: &str, name: &str| part(at, name).and_then(Loose::number);
    let first = |name: &str| number("head", name).or_else(|| number("foot", name));
    // The numbers of both notations count steps; below the diagram they mean the same as above it.
    if let Some(n) = first("tick") {
        diagram = diagram.numbered(n as i32);
    } else if let Some(n) = first("tock") {
        diagram = diagram.counted(n as i32);
    }
    if let Some(wide) = number("config", "hscale") {
        diagram.wide = wide.clamp(1.0, 4.0) as f32;
    }
    if let Some(long) = number("config", "step") {
        let unit = part("config", "unit").map(Loose::words);
        diagram = diagram.step(long, unit.unwrap_or_default());
    }
    for guide in root.get("guides").and_then(Loose::list).unwrap_or_default() {
        let own = guide.list().unwrap_or(std::slice::from_ref(guide));
        if let Some(at) = own.first().and_then(Loose::number) {
            let words = own.get(1).map(Loose::words).unwrap_or_default();
            diagram = diagram.guide(at as f32, words);
        }
    }
    Ok(diagram)
}

#[derive(Default)]
struct Lanes {
    rows: Vec<TimingRow>,
    marks: Marks,
    signals: usize,
}

impl Lanes {
    /// Adds the signals of a list. The reader has limited how deep lists lie in each other.
    fn add(&mut self, all: &[Loose]) -> Result<(), WaveError> {
        for one in all {
            if self.rows.len() > MOST_ROWS {
                return Err(ModelError::LimitExceeded { limit: "rows" }.into());
            }
            match one {
                Loose::List(own) => {
                    let named = matches!(own.first(), Some(Loose::Text(_) | Loose::List(_)));
                    // A list that begins with a list has a name with a look, or no name.
                    let name = own.first().filter(|_| named).map(Loose::words);
                    let name = name.unwrap_or_default();
                    self.rows.push(TimingRow::Group(name));
                    self.add(&own[usize::from(named)..])?;
                    self.rows.push(TimingRow::End);
                }
                Loose::Object(keys) if keys.is_empty() => self.rows.push(TimingRow::Space),
                Loose::Object(_) => {
                    self.signals += 1;
                    let signal = self.signal(one)?;
                    self.rows.push(signal.into());
                }
                // Such as a comma too many, which stands for nothing.
                _ => {}
            }
        }
        Ok(())
    }

    fn signal(&mut self, one: &Loose) -> Result<TimingSignal, WaveError> {
        let name = one.get("name").map(Loose::words).unwrap_or_default();
        let mut signal = TimingSignal::new(format!("signal-{}", self.signals), name);
        signal.active_low = one.get("activeLow").is_some_and(Loose::is_on);
        let number = |name: &str| one.get(name).and_then(Loose::number);
        let period = number("period").unwrap_or(1.0) as f32;
        let mut data = match one.get("data") {
            Some(Loose::List(all)) => all.iter().map(Loose::words).collect(),
            Some(Loose::Text(all)) => all.split_whitespace().map(str::to_owned).collect(),
            _ => Vec::new(),
        }
        .into_iter();
        let wave = match one.get("wave") {
            Some(Loose::Text(wave)) => wave.as_str(),
            Some(Loose::Number(_) | Loose::Whole(..)) => {
                return Err(WaveFault::Missing("wave").into());
            }
            _ => "",
        };
        let mut before = 'x';
        for (at, sign) in wave.chars().enumerate() {
            if at >= MOST_PIECES {
                return Err(ModelError::LimitExceeded { limit: "pieces" }.into());
            }
            let goes_on = matches!(sign, '.' | '|');
            if !goes_on {
                before = sign;
            }
            match before {
                'p' | 'P' | 'n' | 'N' => {
                    let arrow = before.is_uppercase();
                    let [first, last] = if before.eq_ignore_ascii_case(&'p') {
                        [Level::High, Level::Low]
                    } else {
                        [Level::Low, Level::High]
                    };
                    signal.push(first, period / 2.0, true, arrow);
                    signal.push(last, period / 2.0, true, false);
                }
                // What goes on makes the last piece longer.
                _ if goes_on && signal.pieces.last().is_some() => signal.stretch(period),
                'h' | 'H' => signal.push(Level::High, period, true, before == 'H'),
                'l' | 'L' => signal.push(Level::Low, period, true, before == 'L'),
                _ => {
                    let level = match before {
                        '1' => Level::High,
                        '0' => Level::Low,
                        'z' => Level::Floating,
                        'u' => Level::PulledUp,
                        'd' => Level::PulledDown,
                        '=' | '2' => Level::Value(data.next().unwrap_or_default(), None),
                        '3'..='9' => {
                            let tone = before as usize - '3' as usize;
                            let tone = Tone::Series(tone);
                            Level::Value(data.next().unwrap_or_default(), Some(tone))
                        }
                        // WaveDrom shows a sign that it does not know as unknown, too.
                        _ => Level::Unknown,
                    };
                    signal.push(level, period, false, false);
                }
            }
            if sign == '|' {
                signal.gaps.push(signal.now - period / 2.0);
            }
        }
        if let Some(Loose::Text(nodes)) = one.get("node") {
            for (at, name) in nodes.chars().enumerate().take(MOST_PIECES) {
                // A mark that occurs twice stays where it was first.
                if name != '.' && !name.is_whitespace() && self.marks.insert(name) {
                    signal.marks.push((name.to_string(), at as f32 * period));
                }
            }
        }
        Ok(signal.delay(-number("phase").unwrap_or(0.0) as f32))
    }
}

impl TimingSignal {
    /// Makes the last piece longer.
    fn stretch(&mut self, steps: f32) {
        let now = self.now;
        let count = self.pieces.len();
        self.push(Level::Unknown, steps, false, false);
        self.pieces.truncate(count);
        if self.now > now
            && let Some(last) = self.pieces.last_mut()
        {
            last.to = self.now;
        }
    }
}

/// An edge such as `a~>b words`.
fn link(edge: &str, number: usize, marks: &Marks) -> Option<TimingLink> {
    let edge = edge.trim_start();
    let (way, words) = edge.split_once(char::is_whitespace).unwrap_or((edge, ""));
    let mut signs = way.chars();
    let (from, to) = (signs.next()?, signs.next_back()?);
    if !marks.contains(&from) || !marks.contains(&to) {
        return None;
    }
    let way = signs.as_str();
    let heads = [way.starts_with('<'), way.ends_with('>')];
    let line = way.trim_start_matches('<').trim_end_matches('>');
    let lead = if line == "+" || (heads == [true; 2] && line == "-") {
        Lead::Measure
    } else if line.contains('~') {
        Lead::Curve
    } else {
        match line {
            "-|-" => Lead::Steps(50),
            "-|" => Lead::Steps(100),
            "|-" => Lead::Steps(0),
            _ => Lead::Straight,
        }
    };
    Some(TimingLink {
        id: Id::new(format!("link-{number}")),
        ends: [from.to_string(), to.to_string()],
        words: words.trim().to_owned(),
        lead,
        heads,
    })
}
