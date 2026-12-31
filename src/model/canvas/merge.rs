//! Two changes of the inside of one object, brought together: entries of a list, cells of a table, topics
//! of a mind map. Each works on what was there before the change, what the change made of it, and what is
//! there now.

use std::collections::HashMap;

use super::element::{Element, Form};
use super::mind::{Mind, Topic};
use super::object::Object;
use super::records::Record;
use crate::model::base::Id;

/// What counts where the change and what is there now set the same value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Wins {
    /// The change.
    Change,
    /// The change, and what it changed comes back where it is gone now.
    Back,
    /// What is there now, because the user is just working on it.
    Now,
}

/// The places of a longest ascending run of numbers, all of which differ.
pub(super) fn ascending(numbers: &[usize]) -> Vec<usize> {
    // The last place of the best run of each length, and what comes before each place.
    let mut ends: Vec<usize> = Vec::new();
    let mut before = vec![usize::MAX; numbers.len()];
    for (at, number) in numbers.iter().enumerate() {
        let length = ends.partition_point(|end| numbers[*end] < *number);
        if length > 0 {
            before[at] = ends[length - 1];
        }
        if length == ends.len() {
            ends.push(at);
        } else {
            ends[length] = at;
        }
    }
    let mut out = Vec::with_capacity(ends.len());
    let mut at = ends.last().copied();
    while let Some(place) = at {
        out.push(place);
        at = Some(before[place]).filter(|place| *place != usize::MAX);
    }
    out
}

/// One value of three states.
pub(super) fn value<T: PartialEq + Clone>([was, new, now]: [&T; 3], wins: Wins) -> T {
    let keeps = new == was || (wins == Wins::Now && now != was);
    if keeps { now.clone() } else { new.clone() }
}

/// Where a row of the outcome comes from: its place before the change, after it, and in what is there now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Slot {
    pub(super) was: Option<usize>,
    pub(super) new: Option<usize>,
    pub(super) now: Option<usize>,
}

/// The rows of the outcome. `new` and `now` say where each row went that was there before, for so many rows
/// then. `back` says whether a row comes back that is not there now, by its places before and after.
pub(super) fn slots(
    (new, news): (&[Option<usize>], usize),
    (now, nows): (&[Option<usize>], usize),
    back: impl Fn(usize, usize) -> bool,
) -> Vec<Slot> {
    let from = |to: &[Option<usize>], count: usize| {
        let mut out = vec![None; count];
        for (at, place) in to.iter().enumerate() {
            if let Some(place) = place {
                out[*place] = Some(at);
            }
        }
        out
    };
    let (of_new, of_now) = (from(new, news), from(now, nows));
    // Those that the change left in their order.
    let known: Vec<usize> = of_new.iter().flatten().copied().collect();
    let mut stays = vec![false; new.len()];
    for at in ascending(&known) {
        stays[known[at]] = true;
    }
    let last = (0..news)
        .rev()
        .find(|at| of_new[*at].is_some_and(|was| stays[was]));
    let mut after: HashMap<Option<usize>, Vec<Slot>> = HashMap::new();
    let (mut anchor, mut end) = (None, Vec::new());
    for (at, was) in of_new.iter().enumerate() {
        let here = was.and_then(|was| now[was]);
        if let Some(was) = was {
            if stays[*was] && here.is_some() {
                anchor = Some(*was);
                continue;
            }
            // What others took away does not come back by itself.
            if here.is_none() && !back(*was, at) {
                continue;
            }
        }
        let slot = Slot {
            was: *was,
            new: Some(at),
            now: here,
        };
        if last.is_none_or(|last| at > last) {
            end.push(slot);
        } else {
            after.entry(anchor).or_default().push(slot);
        }
    }
    let mut out = after.remove(&None).unwrap_or_default();
    for (at, was) in of_now.iter().enumerate() {
        let new = was.and_then(|was| new[was]);
        let takes = was.is_none_or(|was| new.is_some() && stays[was]);
        if takes {
            out.push(Slot {
                was: *was,
                new,
                now: Some(at),
            });
        }
        if was.is_some() {
            out.extend(after.remove(was).unwrap_or_default());
        }
    }
    out.extend(end);
    out
}

/// Where each of these rows without names went: those that are the same, and between them one after the
/// other.
pub(super) fn paired<T: PartialEq>(was: &[T], new: &[T]) -> Vec<Option<usize>> {
    let mut out = vec![None; was.len()];
    let same = was.iter().zip(new).take_while(|(a, b)| a == b).count();
    let ends = was[same..].iter().rev().zip(new[same..].iter().rev());
    let end = ends.take_while(|(a, b)| a == b).count();
    let (wide, high) = (was.len() - same - end, new.len() - same - end);
    for (at, place) in out[..same].iter_mut().enumerate() {
        *place = Some(at);
    }
    for at in 0..end {
        out[was.len() - 1 - at] = Some(new.len() - 1 - at);
    }
    let (mut a, mut b) = (0, 0);
    let mut gap = |out: &mut Vec<Option<usize>>, to: [usize; 2]| {
        for (a, b) in (a..to[0]).zip(b..to[1]) {
            out[same + a] = Some(same + b);
        }
        (a, b) = (to[0] + 1, to[1] + 1);
    };
    if wide != high && wide > 0 && high > 0 {
        // The length of the longest common row of what is left from each place on.
        let mut long = vec![0_u32; (wide + 1) * (high + 1)];
        let at = |a: usize, b: usize| a * (high + 1) + b;
        let alike = |a: usize, b: usize| was[same + a] == new[same + b];
        for a in (0..wide).rev() {
            for b in (0..high).rev() {
                long[at(a, b)] = if alike(a, b) {
                    long[at(a + 1, b + 1)] + 1
                } else {
                    long[at(a + 1, b)].max(long[at(a, b + 1)])
                };
            }
        }
        let (mut a, mut b) = (0, 0);
        while a < wide && b < high {
            if alike(a, b) {
                gap(&mut out, [a, b]);
                out[same + a] = Some(same + b);
                (a, b) = (a + 1, b + 1);
            } else if long[at(a + 1, b)] >= long[at(a, b + 1)] {
                a += 1;
            } else {
                b += 1;
            }
        }
    }
    gap(&mut out, [wide, high]);
    out
}

fn topic([was, new, now]: [&Topic; 3], wins: Wins) -> Topic {
    let [a, b, c] = [&was.topics, &new.topics, &now.topics];
    let changed = |was: usize, new: usize| wins == Wins::Back && a[was] != b[new];
    let slots = slots((&paired(a, b), b.len()), (&paired(a, c), c.len()), changed);
    let row = |slot: Slot| match (slot.was, slot.new, slot.now) {
        (Some(was), Some(new), Some(now)) => Some(topic([&a[was], &b[new], &c[now]], wins)),
        (_, _, Some(now)) => Some(c[now].clone()),
        (_, Some(new), None) => Some(b[new].clone()),
        _ => None,
    };
    // Without `..`, so that a new field is not forgotten.
    Topic {
        text: value([&was.text, &new.text, &now.text], wins),
        topics: slots.into_iter().filter_map(row).collect(),
        folded: value([&was.folded, &new.folded, &now.folded], wins),
        color: value([&was.color, &new.color, &now.color], wins),
        left: value([&was.left, &new.left, &now.left], wins),
    }
}

/// Whether both hold an object of the same kind whose inside can be brought together.
pub(super) fn alike(a: &Element, b: &Element) -> bool {
    let (Form::Object(a), Form::Object(b)) = (&a.form, &b.form) else {
        return false;
    };
    matches!(
        (&**a, &**b),
        (Object::Records(_), Object::Records(_))
            | (Object::Table(_), Object::Table(_))
            | (Object::Mind(_), Object::Mind(_))
    )
}

/// What is there now with what the change did. `None` where it is another kind of object now, and where the
/// outcome is beyond a limit.
pub(super) fn merged([was, new, now]: [&Element; 3], wins: Wins) -> Option<Form> {
    let [Form::Object(a), Form::Object(b), Form::Object(c)] = [&was.form, &new.form, &now.form]
    else {
        return None;
    };
    if a == c {
        return Some(new.form.clone());
    }
    let object = match (&**a, &**b, &**c) {
        (Object::Records(a), Object::Records(b), Object::Records(c)) => {
            Object::Records(a.merged(b, c, wins)?)
        }
        (Object::Table(a), Object::Table(b), Object::Table(c)) => {
            Object::Table(a.merged_with(b, c, wins)?)
        }
        (Object::Mind(a), Object::Mind(b), Object::Mind(c)) => Object::Mind(Mind {
            root: topic([&a.root, &b.root, &c.root], wins),
            flow: value([&a.flow, &b.flow, &c.flow], wins),
        }),
        _ => return None,
    };
    object.check().ok()?;
    Some(Form::Object(Box::new(object)))
}

/// The entries of the list in an element.
pub(super) fn records(element: &Element) -> &[Record] {
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Records(list) => list.records(),
            _ => &[],
        },
        _ => &[],
    }
}

/// Their names.
pub(super) fn entries(element: &Element) -> impl Iterator<Item = &Id> {
    records(element).iter().map(|record| &record.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(was: &str, new: &str, now: &str) -> String {
        let [a, b, c] = [was, new, now].map(|row| row.chars().collect::<Vec<_>>());
        let slots = slots(
            (&paired(&a, &b), b.len()),
            (&paired(&a, &c), c.len()),
            |_, _| false,
        );
        let one = |slot: Slot| match (slot.was, slot.new, slot.now) {
            (Some(was), Some(new), Some(now)) => value([&a[was], &b[new], &c[now]], Wins::Change),
            (_, _, Some(now)) => c[now],
            (_, new, None) => b[new.unwrap()],
        };
        slots.into_iter().map(one).collect()
    }

    #[test]
    fn cnv300_rows_of_two_people_come_together() {
        for (was, new, now, out) in [
            // Alone, the change does what it did.
            ("abc", "abc", "abc", "abc"),
            ("abc", "axc", "abc", "axc"),
            ("abc", "ac", "abc", "ac"),
            ("abc", "xabcy", "abc", "xabcy"),
            ("", "x", "", "x"),
            // Each does something else.
            ("abc", "abcx", "abcy", "abcyx"),
            ("abc", "xabc", "abyc", "xabyc"),
            ("abc", "axbc", "ab", "axb"),
            ("abc", "bc", "abd", "bd"),
            ("abcd", "abxd", "acd", "axd"),
            ("", "x", "y", "yx"),
            // Both change the same one: the later one counts.
            ("abc", "axc", "ayc", "axc"),
            ("abc", "axc", "ac", "ac"),
        ] {
            assert_eq!(rows(was, new, now), out, "{was} {new} {now}");
        }
    }
}
