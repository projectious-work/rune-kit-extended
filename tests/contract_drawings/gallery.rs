//! The pages of the gallery that `feynman-diagrams@v1` and `timing-diagrams@v1` name. Their samples are chosen
//! with the keys `<page>/pick/<n>` of `gallery-application@v7`.

use std::collections::BTreeSet;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Env, Key, Runtime};

use crate::app::{Gallery, Page, view};
use crate::pen::{self, Rect};
use crate::support;

fn open(page: Page, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    gallery.set_page(page);
    let mut rt = Runtime::new(gallery, view, size, Env::new(false, 1.0));
    support::settle(&mut rt);
    rt
}

/// The keys of the samples of a page; the contract does not say whether they count from 0 or from 1.
fn picks(rt: &Runtime<Gallery>, page: &str) -> Vec<String> {
    let keys = (0..40).map(|n| format!("{page}/pick/{n}"));
    keys.filter(|key| rt.find(key).is_some()).collect()
}

/// Each drawing in the window: the place of its pane, and its parts with their places.
fn drawings(rt: &Runtime<Gallery>) -> Vec<(Rect, Vec<(String, Rect)>)> {
    let all = rt.elements();
    let keyed: Vec<_> = all
        .iter()
        .filter_map(|e| e.key.as_deref().map(|key| (key.to_owned(), e.rect)))
        .collect();
    let panes = keyed
        .iter()
        .filter_map(|(key, rect)| Some((key.strip_suffix("/pane")?, *rect)));
    panes
        .map(|(key, pane)| {
            let start = format!("{key}/part/");
            let parts = keyed.iter().filter(|(key, _)| key.starts_with(&start));
            (pane, parts.cloned().collect::<Vec<_>>())
        })
        .filter(|(_, parts)| !parts.is_empty())
        .collect()
}

/// The entries of the lists that assistive technology gets.
fn entries(rt: &mut Runtime<Gallery>) -> Vec<String> {
    let nodes = support::nodes(rt).into_iter();
    nodes
        .filter(|n| {
            let role = n["role"].as_str().unwrap_or("").replace(['-', '_'], "");
            role.eq_ignore_ascii_case("listitem")
        })
        .map(|n| n["name"].as_str().unwrap_or("").to_owned())
        .collect()
}

/// `FEY-031`: on a screen of 390 points, every part of every sample lies in the pane of its drawing, and the
/// pane on the screen.
#[test]
fn fey031_every_sample_is_shown_as_a_whole_on_a_phone() {
    let mut rt = open(Page::Feynman, (390.0, 844.0));
    let picks = picks(&rt, "feynman");
    assert!(picks.len() > 1, "only {picks:?}");
    for pick in picks {
        support::click(&mut rt, &pick);
        let shown = drawings(&rt);
        assert!(!shown.is_empty(), "{pick} shows no drawing");
        for (pane, parts) in shown {
            assert!(
                pane[0] >= -0.5 && pen::right(pane) <= 390.5,
                "{pick}: {pane:?}"
            );
            for (part, rect) in parts {
                assert!(
                    pen::encloses(pen::grown(pane, 1.0), rect),
                    "{pick}: {part} at {rect:?} is not in {pane:?}"
                );
            }
        }
    }
}

/// Opens each part of the drawing in turn; true once what is heard about one of them has changed.
fn turns_a_bit(rt: &mut Runtime<Gallery>) -> bool {
    let all = rt.elements();
    let parts: Vec<_> = all
        .iter()
        .filter_map(|e| e.key.as_deref())
        .filter(|key| key.contains("/part/"))
        .map(str::to_owned)
        .collect();
    for part in parts.into_iter().take(40) {
        support::click(rt, &part);
        let before = entries(rt);
        support::press(rt, Key::Enter);
        let after = entries(rt);
        if before.len() == after.len() && before != after {
            return true;
        }
    }
    false
}

/// `TMD-060`, TJ3.1: a bus in four modes, a memory, a text in WaveJSON, a register and a packet are at least
/// five pictures with parts of their own. In one of them, the register, Enter turns a bit.
#[test]
fn tmd060_journey_3_the_page_shows_its_samples() {
    let mut rt = open(Page::Timing, (1_200.0, 900.0));
    let picks = picks(&rt, "timing");
    assert!(picks.len() > 1, "only {picks:?}");
    let mut shown = BTreeSet::new();
    let mut turned = false;
    for pick in picks {
        support::click(&mut rt, &pick);
        for (_, parts) in drawings(&rt) {
            let ids = parts
                .iter()
                .map(|(key, _)| Id::new(key.clone()).to_string());
            shown.insert((ids.collect::<Vec<_>>(), entries(&mut rt)));
        }
        turned = turned || turns_a_bit(&mut rt);
    }
    assert!(shown.len() >= 5, "only {} pictures", shown.len());
    assert!(turned, "no bit of a register is turned");
}
