//! What the stories of the special charts show.

use rune::{El, col, text};
use rune_kit::Kit;

use super::chart::picture;
use super::state::SpecialState;
use crate::model::base::{Id, ModelError};
use crate::model::chart::{
    BoxGroup, Detail, Distribution, Dumbbell, Dumbbells, Gauge, Goal, GoalBand, Pie, PieRest,
    PieSlice, Polar, PolarMark, PolarSeries, Quality, Record, Records, Shade, SpecialSpec, Tally,
    TallyGroup, TallyTone, Variable, Xy, XySeries,
};

/// The size of a story, and of its drawing within.
const CHART: [f32; 2] = [388.0, 340.0];
const DRAWING: [f32; 2] = [378.0, 220.0];

fn gauge() -> Result<SpecialSpec, ModelError> {
    let bands = vec![
        GoalBand::new("Low", 50.0, Quality::Poor),
        GoalBand::new("Fair", 80.0, Quality::Fair),
        GoalBand::new("Good", 100.0, Quality::Good),
    ];
    let goal = Goal::new("load", "Use of the hall", Some(72.0), [0.0, 100.0]);
    let gauge = Gauge::new(goal.target(85.0).bands(bands))?;
    Ok(SpecialSpec::new("Use of the hall", gauge).unit("%"))
}

fn violins() -> Result<SpecialSpec, ModelError> {
    let values = |middle: f64| -> Vec<Option<f64>> {
        let at = |i: i32| Some(middle + f64::from((i * 7) % 13 - 6) * f64::from(i % 5) * 0.4);
        (0..60).map(at).collect()
    };
    let group = |id: &str, title: &str, middle| BoxGroup {
        id: Id::new(id),
        title: title.into(),
        values: values(middle).into(),
    };
    let groups = vec![group("a", "Line A", 20.0), group("b", "Line B", 26.0)];
    let spec = SpecialSpec::new("Cycle time", Distribution::new(groups)?);
    Ok(spec.axes("Seconds", "").unit("s"))
}

fn matrix() -> Result<SpecialSpec, ModelError> {
    let record = |i: i32| {
        let x = f64::from(i);
        let values = [x, 40.0 - x + f64::from(i % 5), f64::from((i * i) % 17)];
        Record::new(
            i.to_string(),
            format!("Part {i}"),
            values.map(Some).to_vec(),
        )
        .group((i % 2) as usize)
    };
    let variables = ["Speed", "Force", "Wear"].map(Variable::new).to_vec();
    let groups = vec!["Steel".into(), "Brass".into()];
    let records = Records::new(variables, groups, (0..30).map(record).collect())?;
    Ok(SpecialSpec::new("Tool trials", records))
}

fn polar() -> Result<SpecialSpec, ModelError> {
    let points = (0..12).map(|i| {
        let angle = f64::from(i) * 30.0;
        (angle, Some(6.0 + 4.0 * angle.to_radians().cos()))
    });
    let wind = PolarSeries::new("wind", "Wind", PolarMark::Sectors, points.collect());
    Ok(SpecialSpec::new("Hours of wind", Polar::new(vec![wind])?).unit("h"))
}

/// A circle with its small parts beside it.
fn rent() -> Result<SpecialSpec, ModelError> {
    let titles = ["Rent", "Food", "Travel", "Books", "Gifts"];
    let slices = titles.map(|t| PieSlice::new(t, t)).to_vec();
    let values = [900.0, 500.0, 260.0, 60.0, 40.0].map(Some).to_vec();
    let pie = Pie::new(slices, values)?.rest(3, PieRest::Bar)?;
    Ok(SpecialSpec::new("Budget", pie).unit("€"))
}

/// A chart of each group, for the stories: `gauge`, `violin`, `matrix` or `polar`.
fn ranges() -> Result<SpecialSpec, ModelError> {
    let rows = vec![
        Dumbbell::new("search", "Search", Some(200.0), Some(1_800.0)),
        Dumbbell::new("prices", "Price list", Some(400.0), Some(600.0)),
        Dumbbell::new("new", "New page", Some(300.0), None),
    ];
    let names = ["Half are faster", "95 of 100 are faster"].map(String::from);
    Ok(SpecialSpec::new("Slow requests", Dumbbells::new(rows, names)?).unit("ms"))
}

fn function() -> Result<SpecialSpec, ModelError> {
    let series = XySeries::function("pole", "1/x", |x| 1.0 / x);
    let made = Xy::new(vec![series])?.through_zero();
    Ok(SpecialSpec::new("Hyperbola", made).axes("x", "y"))
}

fn vote() -> Result<SpecialSpec, ModelError> {
    let groups = vec![
        TallyGroup::new("yes", "In favor", 14).tone(TallyTone::Good),
        TallyGroup::new("no", "Against", 5).tone(TallyTone::Bad),
        TallyGroup::new("veto", "Veto", 0).tone(TallyTone::Worst),
        TallyGroup::new("none", "No vote", 6).tone(TallyTone::Open),
    ];
    let made = Tally::new(groups)?.of("members");
    Ok(SpecialSpec::new("Vote of the board", made))
}

fn fading() -> Result<SpecialSpec, ModelError> {
    let wave = XySeries::function("wave", "Wave", |x| (-x / 4.0).exp() * (3.0 * x).cos());
    let wave = wave.within(0.0, 20.0).shaded(Shade::height());
    let detail = Detail::new([8.0, 16.0], [-0.15, 0.15])?.title("Later");
    let spec = SpecialSpec::new("Fading wave", Xy::new(vec![wave])?);
    spec.axes("Seconds", "Height").detail(detail)
}

pub(in crate::view) fn story_special(which: &str, kit: &Kit) -> El {
    let spec = match which {
        "gauge" => gauge(),
        "violin" => violins(),
        "matrix" => matrix(),
        "ranges" => ranges(),
        "functions" => function(),
        "tally" => vote(),
        "lens" => fading(),
        "pie" => rent(),
        _ => polar(),
    };
    spec.map_or_else(
        |error| text(error.to_string()),
        |spec| {
            let mut state = SpecialState::new(which, spec);
            // A story has no input, which would tell the chart its size.
            state.resize(DRAWING);
            state.plot_box = DRAWING;
            col().size(CHART[0], CHART[1]).child(picture(&state, kit))
        },
    )
}
