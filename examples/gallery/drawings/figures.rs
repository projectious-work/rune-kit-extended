//! The figures and the diagrams of sets on the page `geometry`, with made-up data. The tests of the
//! view draw them too.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::drawing::{
    Figure, FigureMark as Mark, FigurePoint as Point, FigureTone, SchoolAxes, SetItem, SetRegion,
    Sets,
};

const BLUE: FigureTone = FigureTone::Series(0);
const SECOND: FigureTone = FigureTone::Series(1);
const THIRD: FigureTone = FigureTone::Series(2);

/// A right triangle with its angles and lengths.
pub fn triangle() -> Result<Figure, ModelError> {
    let points = vec![
        Point::at("A", [0.0, 0.0]),
        Point::at("B", [4.0, 0.0]),
        Point::at("C", [0.0, 3.0]),
    ];
    let marks = vec![
        Mark::polygon(&["A", "B", "C"]).filled().tone(BLUE),
        Mark::angle(["B", "A", "C"]),
        Mark::angle(["C", "B", "A"]).filled().tone(SECOND),
        Mark::angle(["A", "C", "B"]).filled().tone(THIRD),
        Mark::length(["A", "B"]),
        Mark::length(["C", "A"]),
        Mark::length(["B", "C"]),
    ];
    let figure = Figure::new(points, marks)?.units([68.0; 2])?;
    Ok(figure.unit_name("cm"))
}

/// The three medians of a triangle, which cross in one point, and one height.
pub fn medians() -> Result<Figure, ModelError> {
    let points = vec![
        Point::at("A", [0.0, 0.0]),
        Point::at("B", [6.0, 0.0]),
        Point::at("C", [2.0, 4.0]),
        Point::between("D", ["A", "B"], 0.5),
        Point::between("E", ["B", "C"], 0.5),
        Point::between("F", ["C", "A"], 0.5),
        Point::crossing("S", ["A", "E"], ["B", "F"]).dot(),
        Point::foot("H", "C", ["A", "B"]),
    ];
    let marks = vec![
        Mark::polygon(&["A", "B", "C"]),
        Mark::segment(["A", "E"]).tone(BLUE),
        Mark::segment(["B", "F"]).tone(BLUE),
        Mark::segment(["C", "D"]).tone(BLUE),
        Mark::segment(["C", "H"])
            .tone(FigureTone::Help)
            .dashed()
            .text("h"),
        Mark::angle(["B", "H", "C"]),
        Mark::equal(["A", "D"], 1),
        Mark::equal(["D", "B"], 1),
        Mark::equal(["B", "E"], 2),
        Mark::equal(["E", "C"], 2),
        Mark::equal(["C", "F"], 3),
        Mark::equal(["F", "A"], 3),
        Mark::brace(["A", "B"], "c = 6"),
    ];
    Figure::new(points, marks)?.units([54.0; 2])
}

/// The first construction of Euclid: two circles give a triangle with three equal sides.
pub fn euclid() -> Result<Figure, ModelError> {
    let points = vec![
        Point::at("A", [0.0, 0.0]),
        Point::at("B", [2.5, 0.0]),
        Point::circles("C", ["A", "B"], ["B", "A"]),
    ];
    let marks = vec![
        Mark::circle("A", "B").tone(FigureTone::Help),
        Mark::circle("B", "A").tone(FigureTone::Help),
        Mark::polygon(&["A", "B", "C"]).filled().tone(BLUE),
        Mark::equal(["A", "B"], 1),
        Mark::equal(["B", "C"], 1),
        Mark::equal(["C", "A"], 1),
    ];
    Figure::new(points, marks)
}

/// Sine and cosine in the unit circle.
pub fn unit_circle() -> Result<Figure, ModelError> {
    let points = vec![
        Point::at("O", [0.0, 0.0]).name(""),
        Point::at("I", [1.0, 0.0]).name(""),
        Point::turned("P", "I", "O", 35.0).dot(),
        Point::foot("Q", "P", ["O", "I"]).name(""),
    ];
    let marks = vec![
        Mark::circle("O", "I"),
        Mark::angle(["I", "O", "P"]).text("α").filled().tone(THIRD),
        Mark::segment(["O", "P"]).text("1"),
        Mark::segment(["O", "Q"])
            .text("cos α")
            .tone(BLUE)
            .other_side(),
        Mark::segment(["Q", "P"])
            .text("sin α")
            .tone(SECOND)
            .other_side(),
    ];
    let axes = SchoolAxes::new([-1.4, 1.4], [-1.2, 1.2]).grid();
    Figure::new(points, marks)?.axes(axes)?.units([140.0; 2])
}

/// Three functions on the axes of a school book.
pub fn curves() -> Result<Figure, ModelError> {
    let points = vec![
        Point::at("S", [1.0, -1.0]).dot(),
        Point::at("N", [1.0 + 2f64.sqrt(), 0.0]).name("").dot(),
        Point::at("M", [1.0 - 2f64.sqrt(), 0.0]).name("").dot(),
    ];
    let marks = vec![
        Mark::function([-3.0, 5.0], |x| 0.5 * (x - 1.0).powi(2) - 1.0)
            .text("f")
            .tone(BLUE),
        Mark::function([-3.0, 5.0], |x| 1.0 / x)
            .text("g")
            .tone(SECOND),
        Mark::function([-3.0, 5.0], |x| 0.5 * x + 1.0)
            .text("h")
            .tone(THIRD)
            .dashed(),
    ];
    let axes = SchoolAxes::new([-3.0, 5.0], [-2.5, 4.0]).grid();
    Figure::new(points, marks)?.axes(axes)
}

/// The sum of two vectors.
pub fn vectors() -> Result<Figure, ModelError> {
    let points = vec![
        Point::at("O", [0.0, 0.0]),
        Point::at("A", [3.0, 1.0]).name(""),
        Point::at("B", [1.0, 2.5]).name(""),
        Point::at("C", [4.0, 3.5]).name(""),
    ];
    let marks = vec![
        Mark::arrow(["O", "A"]).text("a").tone(BLUE),
        Mark::arrow(["O", "B"]).text("b").tone(SECOND),
        Mark::arrow(["O", "C"]).text("a + b").tone(THIRD),
        Mark::segment(["A", "C"]).tone(FigureTone::Help).dashed(),
        Mark::segment(["B", "C"]).tone(FigureTone::Help).dashed(),
        Mark::angle(["A", "O", "B"]),
    ];
    Figure::new(points, marks)?.units([68.0; 2])
}

fn items(names: &[&str]) -> Vec<SetItem> {
    names.iter().map(|n| SetItem::new(*n, *n)).collect()
}

/// Two sets with what is in them.
pub fn animals() -> Result<Sets, ModelError> {
    let regions = vec![
        SetRegion::new(&["Mammals"]).entries(&["Horse", "Fox", "Mouse"]),
        SetRegion::new(&["Swimmers"]).entries(&["Trout", "Shark"]),
        SetRegion::new(&["Mammals", "Swimmers"]).entries(&["Dolphin", "Whale"]),
        SetRegion::new(&[]).entries(&["Eagle"]),
    ];
    Ok(Sets::new(items(&["Mammals", "Swimmers"]), regions)?.around("Animals"))
}

/// Three sets of ideas, counted.
pub fn ideas() -> Result<Sets, ModelError> {
    let sets = ["Useful", "Possible", "Affordable"];
    let [u, p, a] = sets;
    let regions = vec![
        SetRegion::new(&[u]).value(12.0),
        SetRegion::new(&[p]).value(9.0),
        SetRegion::new(&[a]).value(7.0),
        SetRegion::new(&[u, p]).value(5.0),
        SetRegion::new(&[u, a]).value(3.0),
        SetRegion::new(&[p, a]).value(4.0),
        SetRegion::new(&[u, p, a])
            .value(2.0)
            .entries(&["Build these now"]),
    ];
    Sets::new(items(&sets), regions)
}

/// What four people can do, for each combination of them.
pub fn skills() -> Result<Sets, ModelError> {
    let sets = ["Ada", "Ben", "Cleo", "Dan"];
    let counts = [6, 5, 3, 4, 2, 4, 1, 7, 3, 2, 1, 5, 2, 1, 2];
    let region = |(at, count): (usize, i32)| {
        let mask = at + 1;
        let inside = (0..sets.len()).filter(|n| mask & (1 << n) != 0);
        let inside: Vec<&str> = inside.map(|n| sets[n]).collect();
        SetRegion::new(&inside).value(f64::from(count))
    };
    let regions = counts.into_iter().enumerate().map(region).collect();
    Sets::new(items(&sets), regions)
}

/// Two sets with areas as large as their numbers.
pub fn readers() -> Result<Sets, ModelError> {
    let (letter, shop) = ("Newsletter", "Customers");
    let regions = vec![
        SetRegion::new(&[letter]).value(1200.0),
        SetRegion::new(&[shop]).value(340.0),
        SetRegion::new(&[letter, shop]).value(160.0),
    ];
    Sets::in_proportion(items(&[letter, shop]), regions)
}

/// What is in the first set and in at least one of the others.
pub fn result() -> Result<Sets, ModelError> {
    let regions = vec![
        SetRegion::new(&["A", "B"]).marked(),
        SetRegion::new(&["A", "C"]).marked(),
        SetRegion::new(&["A", "B", "C"]).marked(),
    ];
    Sets::new(items(&["A", "B", "C"]), regions)
}
