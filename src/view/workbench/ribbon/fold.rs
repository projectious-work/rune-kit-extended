//! Which group gets smaller when room is short.

/// How a group is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stage {
    /// Every command with its text.
    Full,
    /// The large commands small, the small ones without text.
    Small,
    /// One button that opens the commands in a menu.
    Button,
}

impl Stage {
    fn next(self) -> Option<Stage> {
        match self {
            Stage::Full => Some(Stage::Small),
            Stage::Small => Some(Stage::Button),
            Stage::Button => None,
        }
    }
}

/// The stage of each group so that all fit into `room` with `between` from one to the next. The
/// group with the lowest rank gets smaller first, step by step, and of equal ones the last.
///
/// `width` knows how wide a group is in a stage once it was measured. Where it does not, the answer
/// is what is known to be too wide so far.
pub(super) fn stages(
    ranks: &[u8],
    room: Option<f32>,
    between: f32,
    width: impl Fn(usize, Stage) -> Option<f32>,
) -> Vec<Stage> {
    let mut stages = vec![Stage::Full; ranks.len()];
    let Some(room) = room else { return stages };
    let mut order: Vec<usize> = (0..ranks.len()).collect();
    order.sort_by_key(|&at| (ranks[at], std::cmp::Reverse(at)));
    // All of one rank get a little smaller before one of them gets very small.
    let mut steps = Vec::with_capacity(2 * order.len());
    let mut rest = order.as_slice();
    while let Some(&first) = rest.first() {
        let same = rest.iter().take_while(|&&at| ranks[at] == ranks[first]);
        let (now, later) = rest.split_at(same.count());
        steps.extend_from_slice(now);
        steps.extend_from_slice(now);
        rest = later;
    }
    // The stage that each group tried. It is not taken if it makes the group no narrower.
    let mut tried = stages.clone();
    let gaps = between * ranks.len().saturating_sub(1) as f32;
    for at in std::iter::once(None).chain(steps.into_iter().map(Some)) {
        if let Some(at) = at {
            tried[at] = tried[at].next().unwrap_or(Stage::Button);
            let wider = width(at, tried[at])
                .zip(width(at, stages[at]))
                .is_some_and(|(new, old)| new >= old);
            if !wider {
                stages[at] = tried[at];
            }
        }
        let known = stages.iter().enumerate();
        let known = known.map(|(at, stage)| width(at, *stage));
        let Some(widths) = known.collect::<Option<Vec<f32>>>() else {
            return stages;
        };
        // Rounding must not fold what fits exactly.
        if widths.iter().sum::<f32>() + gaps <= room + 0.5 {
            break;
        }
    }
    stages
}

#[cfg(test)]
mod tests {
    use super::Stage::{Button, Full, Small};
    use super::{Stage, stages};

    fn width(_: usize, stage: Stage) -> Option<f32> {
        Some(match stage {
            Full => 200.0,
            Small => 100.0,
            Button => 50.0,
        })
    }

    #[test]
    fn rib005_the_lowest_rank_gets_smaller_first_and_of_equal_ones_the_last() {
        let at = |room| stages(&[1, 0, 0], Some(room), 10.0, width);
        assert_eq!(at(620.0), [Full; 3]);
        assert_eq!(at(619.0), [Full, Full, Small]);
        assert_eq!(at(519.0), [Full, Small, Small]);
        assert_eq!(at(419.0), [Full, Small, Button]);
        assert_eq!(at(369.0), [Full, Button, Button]);
        assert_eq!(at(319.0), [Small, Button, Button]);
        assert_eq!(at(10.0), [Button; 3]);
        assert_eq!(stages(&[], Some(0.0), 10.0, width), []);
    }

    #[test]
    fn rib005_a_stage_that_is_not_narrower_is_left_out() {
        let odd = |at, stage| match (at, stage) {
            (0, Button) | (1, Small) => Some(300.0),
            _ => width(at, stage),
        };
        assert_eq!(stages(&[0, 1], Some(10.0), 0.0, odd), [Small, Button]);
    }

    #[test]
    fn rib005_an_unknown_width_ends_the_search() {
        let known = |at, stage| (stage == Full).then(|| width(at, stage)).flatten();
        assert_eq!(stages(&[0, 0], Some(300.0), 0.0, known), [Full, Small]);
        assert_eq!(stages(&[0, 0], Some(400.0), 0.0, known), [Full, Full]);
        assert_eq!(stages(&[0, 0], None, 0.0, known), [Full, Full]);
        assert_eq!(stages(&[0], Some(1.0), 0.0, |_, _| None), [Full]);
    }
}
