//! Tests of what a [`DrawingState`] keeps between two builds.

use super::*;
use crate::model::drawing::Automaton;

/// `DRW-012`: another text of the host shows at once, also in the same language.
#[test]
fn drw_012_a_new_text_makes_the_drawing_anew() {
    let state = DrawingState::new("one", Automaton::new(Vec::new(), &[]).unwrap());
    let kit = Kit::neutral(false);
    let said = state.drawing(&kit).summary().to_owned();
    assert_eq!(said, "States: 0, transitions: 0");
    assert!(Rc::ptr_eq(&state.drawing(&kit), &state.drawing(&kit)));
    let words = "States: {states}, transitions: {transitions}";
    let own = DrawingMessages::english().with(words, "{states} of them");
    let drawing = state.drawing(&kit.with_ext(own));
    assert_eq!(drawing.summary(), "0 of them");
}

#[test]
fn every_text_of_the_notations_is_german_too() {
    use crate::model::drawing::{Circuit, FeynmanDiagram, Figure, Logic, QuantumCircuit, Sets};

    let german = crate::view::messages::DrawingMessages::german();
    let mut all = Circuit::said();
    all.extend(Logic::said());
    all.extend(FeynmanDiagram::said());
    all.extend(QuantumCircuit::said());
    all.extend(Figure::said());
    all.extend(Sets::said());
    assert!(all.len() > 300, "{}", all.len());
    all.retain(|text| german.say(text) == *text);
    assert!(all.is_empty(), "Without a German text: {all:#?}");
}

/// What the page says for code of TikZ: options at the caret, help, what is left out and mistakes.
#[test]
fn every_text_about_tikz_is_german_too() {
    use crate::model::drawing::Tikz;

    let same = str::to_owned;
    let mut all: Vec<String> = Vec::new();
    for text in [
        "",
        r"\draw (0,0) ",
        r"\draw[",
        r"\draw[fill=",
        r"\node (a) {A}; \draw (",
    ] {
        let options = Tikz::suggest(text, text.len(), &same);
        assert!(!options.is_empty(), "{text}");
        all.extend(options.into_iter().map(|o| o.detail));
    }
    all.extend(Tikz::hints(&same).into_iter().map(|h| h.means));
    for part in [
        r"\draw (0,0) -- (1,1)",
        r"\draw (0,0",
        r"\end{scope}",
        r"\begin{scope}",
        r"\node {$x};",
        r"\node {\foo};",
        r#"\draw (0,0) to["a] (1,1);"#,
        r"\def\f#1{x}",
        r"\clip (0,0);",
        r"\begin{axis} \end{axis}",
        r"\draw (1,2,3) -- (1,1);",
        r"\tikzset{a/.style args={#1}{x}}",
        r"\node[sloped] {a};",
        r"\draw[step=0] (0,0) grid (1,1);",
        r"\draw (b) -- (1,1);",
        r"\node (a) {A}; \draw (a.nowhere) -- (1,1);",
        r"\tikzset{a/.style={a}} \draw[a] (0,0) -- (1,1);",
        r"stray",
        r"\foreach \x in {1,...,2000} \draw (0,0) -- (1,1);",
        r"\draw[red!x] (0,0) -- (1,1);",
        r"\draw[wobbly] (0,0) -- (1,1);",
        r"\draw (0,0) plot (\x,{ln(-1)});",
        r"\draw (foo(1),0) -- (1,1);",
        r"\draw (pow(1),0) -- (1,1);",
        r"\draw (0,0) sin (1,1);",
        r"\node[star] {a};",
        r"\draw (canvas cs:x=1) -- (1,1);",
        r"\foreach x in {1} {}",
        r"\draw (1+,0) -- (1,1);",
        "",
        r"\draw (0,0) -- 1;",
        r"\draw ($(0,0)!0.5$) -- (1,1);",
        r"\draw (0,0) .. (1,1);",
        r"\draw (0,0) .. controls (1,1) (2,2);",
        r"\draw (0,0) arc (1:2);",
        r"\draw[domain=1] (0,0) -- (1,1);",
        r"\node (a);",
        r"\node[rotate=90] {a};",
        r"\draw (10^300,0) -- (1,1);",
        &format!(r"\node[{}] {{a}};", "label=a,".repeat(21)),
        r"\node {\'q};",
        r"\draw (0,0) -- (1,0) [rounded corners] -- (1,1);",
        r"\begin{pgfonlayer}{top} \draw (0,0) -- (1,1); \end{pgfonlayer}",
        r"\def\a{\a} \draw (\a,0) -- (1,1);",
        r"\tikzset{every node/.style={label=a}} \node {b};",
        r"\begin{tikzpicture} \draw (0,0) -- (1,1); \end{tikzpicture} \draw (0,0);",
    ] {
        match Tikz::parse(part) {
            Ok(tikz) => all.extend(tikz.left_out().iter().map(|e| e.words.to_owned())),
            Err(error) => all.push(error.words.to_owned()),
        }
    }
    all.sort();
    all.dedup();
    assert!(all.len() > 82, "{}: {all:#?}", all.len());
    let german = crate::view::messages::DrawingMessages::german();
    all.retain(|text| german.say(text) == *text);
    assert!(all.is_empty(), "Without a German text: {all:#?}");
}

/// `DRP-053`: the keys lead an entry from each region to each other one.
#[test]
fn every_region_is_reached_by_keys() {
    use std::collections::BTreeSet;

    use crate::model::drawing::{SetItem, SetRegion, Sets};

    let names = ["A", "B", "C", "D"];
    for count in 1..=4 {
        let kit = Kit::neutral(false);
        let next = |mask: usize| {
            let inside = (0..count).filter(|at| mask & (1 << at) != 0);
            let inside: Vec<&str> = inside.map(|at| names[at]).collect();
            let items = names[..count].iter().map(|name| SetItem::new(*name, *name));
            let regions = vec![SetRegion::new(&inside).entries(&["x"])];
            let sets = Sets::new(items.collect(), regions).unwrap().around("All");
            let drawing = DrawingState::new("sets", sets).drawing(&kit);
            let ways = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];
            let onto = ways.map(|way| grab::beyond(&drawing, &Id::new("entry/x"), way));
            let number = |id: Id| id.as_str()["region/".len()..].parse::<usize>().unwrap();
            onto.into_iter().flatten().map(number).collect::<Vec<_>>()
        };
        let steps: Vec<_> = (0..1 << count).map(next).collect();
        for from in 0..1 << count {
            let (mut seen, mut open) = (BTreeSet::from([from]), vec![from]);
            while let Some(at) = open.pop() {
                open.extend(steps[at].iter().copied().filter(|to| seen.insert(*to)));
            }
            assert_eq!(
                seen.len(),
                1 << count,
                "{count} sets, from {from}: {steps:?}"
            );
        }
    }
}
