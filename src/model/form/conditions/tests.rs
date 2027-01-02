use super::*;

fn test(number: u32, field: &str, op: TestOp, value: Option<Fact>) -> TestPart {
    TestPart::Test(FieldTest {
        number,
        field: Id::new(field),
        op,
        value,
    })
}

fn text(value: &str) -> Option<Fact> {
    Some(Fact::Text(value.into()))
}

fn whole(value: i64) -> Option<Fact> {
    Some(Fact::Number(Number::whole(value)))
}

fn group(number: u32, join: Join, parts: Vec<TestPart>) -> TestGroup {
    TestGroup {
        number,
        join,
        parts,
    }
}

fn of(join: Join, parts: Vec<TestPart>) -> Conditions {
    Conditions::new(group(0, join, parts)).unwrap()
}

fn order(city: &'static str, total: i64) -> impl Fn(&Id) -> FactAnswer {
    move |id| match id.as_str() {
        "city" if city.is_empty() => FactAnswer::Empty,
        "city" => FactAnswer::Value(Fact::Text(city.into())),
        "total" => FactAnswer::Value(Fact::Number(Number::whole(total))),
        "day" => FactAnswer::Value(Fact::Day("2026-03-01".into())),
        _ => FactAnswer::Unknown,
    }
}

fn fields() -> Vec<FactField> {
    let option = |id: &str| ChoiceOption {
        id: Id::new(id),
        label: id.to_uppercase(),
    };
    vec![
        FactField::new("city", "City", FactKind::Text),
        FactField::new("total", "Total", FactKind::Number),
        FactField::new("day", "Day", FactKind::Day),
        FactField::new("paid", "Paid", FactKind::Flag),
        FactField::new("way", "Way", FactKind::Choice(vec![option("post")])),
    ]
}

#[test]
fn rul002_and_and_or_come_together_as_written() {
    let cities = TestPart::Group(group(
        1,
        Join::Any,
        vec![
            test(2, "city", TestOp::Is, text("Bonn")),
            test(3, "city", TestOp::Contains, text("BER")),
        ],
    ));
    let both = of(
        Join::All,
        vec![cities, test(4, "total", TestOp::AtLeast, whole(100))],
    );
    assert!(
        both.holds(&fields(), order("Bonn", 100)) && both.holds(&fields(), order("Berlin", 200))
    );
    assert!(!both.holds(&fields(), order("Bonn", 99)) && !both.holds(&fields(), order("Ulm", 500)));
    let (holds, told) = both.outcomes(&fields(), order("Bonn", 99));
    assert!(!holds);
    assert_eq!(told, [(2, true), (3, false), (1, true), (4, false)]);
}

#[test]
fn rul003_an_empty_group_has_no_say() {
    let empty = || TestPart::Group(group(1, Join::Any, vec![]));
    assert!(Conditions::default().holds(&fields(), order("", 0)));
    assert!(of(Join::Any, vec![empty()]).holds(&fields(), order("", 0)));
    let no = test(2, "city", TestOp::Is, text("Ulm"));
    assert!(!of(Join::Any, vec![empty(), no]).holds(&fields(), order("Bonn", 0)));
}

#[test]
fn rul004_opposites_are_exact_where_the_field_is_known() {
    let pairs = [
        (TestOp::Is, TestOp::IsNot),
        (TestOp::Contains, TestOp::ContainsNot),
        (TestOp::Missing, TestOp::Present),
    ];
    for (one, other) in pairs {
        for city in ["Bonn", "Ulm", ""] {
            let holds = |op| {
                of(Join::All, vec![test(1, "city", op, text("Bonn"))])
                    .holds(&fields(), order(city, 0))
            };
            assert_ne!(holds(one), holds(other), "{one:?} for {city:?}");
        }
    }
}

#[test]
fn rul005_no_test_of_an_unknown_field_holds() {
    for op in TestOp::ALL {
        let gone = of(Join::All, vec![test(1, "gone", op, text("x"))]);
        assert!(!gone.holds(&fields(), order("Bonn", 1)), "{op:?}");
    }
}

#[test]
fn rul006_a_test_that_is_not_complete_holds_for_nothing() {
    for op in TestOp::ALL.into_iter().filter(|op| op.takes_value()) {
        for value in [None, text("")] {
            let open = of(Join::All, vec![test(1, "city", op, value)]);
            assert!(!open.holds(&fields(), order("Bonn", 1)), "{op:?}");
            assert!(!open.holds(&fields(), order("", 1)), "{op:?}");
        }
    }
    // Neither does a comparison with what is no day, nor one of two kinds.
    for op in [TestOp::IsNot, TestOp::AtLeast] {
        let day = Some(Fact::Day("2026-02-30".into()));
        assert!(!of(Join::All, vec![test(1, "day", op, day)]).holds(&fields(), order("", 1)));
    }
    for op in [TestOp::AtLeast, TestOp::IsNot, TestOp::ContainsNot] {
        let kinds = of(Join::All, vec![test(1, "city", op, whole(1))]);
        assert!(!kinds.holds(&fields(), order("Bonn", 1)), "{op:?}");
    }
}

#[test]
fn rul004_days_are_compared_by_the_calendar() {
    let day = |op, day: &str| {
        of(
            Join::All,
            vec![test(1, "day", op, Some(Fact::Day(day.into())))],
        )
        .holds(&fields(), order("", 0))
    };
    assert!(day(TestOp::AtLeast, "2026-03-01") && day(TestOp::AtLeast, "2026-02-28"));
    assert!(!day(TestOp::AtLeast, "2026-03-02") && day(TestOp::AtMost, "2026-12-31"));
}

#[test]
fn rul007_conditions_have_limits() {
    let many = |n: u32| {
        let parts = (1..=n).map(|i| test(i, "city", TestOp::Present, None));
        Conditions::new(group(0, Join::All, parts.collect()))
    };
    assert!(many(100).is_ok());
    assert_eq!(many(101).unwrap_err().code(), "limit_exceeded");
    let nested = |depth: u32| {
        let inner = group(depth - 1, Join::All, vec![]);
        let all = (0..depth - 1).rev().fold(inner, |inner, number| {
            group(number, Join::All, vec![TestPart::Group(inner)])
        });
        Conditions::new(all)
    };
    assert!(nested(5).is_ok());
    assert_eq!(nested(6).unwrap_err().code(), "limit_exceeded");
    let long = test(1, "city", TestOp::Is, Some(Fact::Text("x".repeat(10_001))));
    let long = Conditions::new(group(0, Join::All, vec![long]));
    assert_eq!(long.unwrap_err().code(), "limit_exceeded");
    let twin = || test(1, "city", TestOp::Present, None);
    let twins = Conditions::new(group(0, Join::All, vec![twin(), twin()]));
    assert_eq!(twins.unwrap_err().code(), "duplicate_id");
}

#[test]
fn rul008_problems_stand_at_their_place() {
    let way = |id: &str| Some(Fact::Choice(Id::new(id)));
    let conditions = of(
        Join::All,
        vec![
            test(1, "gone", TestOp::Is, text("x")),
            test(2, "paid", TestOp::AtLeast, whole(1)),
            test(3, "city", TestOp::Is, None),
            test(4, "way", TestOp::Is, way("train")),
            test(5, "way", TestOp::Is, way("post")),
            test(6, "city", TestOp::Missing, None),
        ],
    );
    let found = conditions.problems(&fields());
    let found: Vec<_> = found.into_iter().map(|p| (p.number, p.fault)).collect();
    assert_eq!(
        found,
        [
            (1, TestFault::UnknownField),
            (2, TestFault::UnfitOp),
            (3, TestFault::NoValue),
            (4, TestFault::UnfitValue),
        ]
    );
}

#[test]
fn rul012_another_field_keeps_what_it_has() {
    let fields = fields();
    let mut test = FieldTest {
        number: 1,
        field: Id::new("total"),
        op: TestOp::IsNot,
        value: whole(3),
    };
    test.choose(&fields[2]);
    assert_eq!((test.op, test.value.clone()), (TestOp::IsNot, None));
    test.choose(&fields[3]);
    assert_eq!((test.op, test.value), (TestOp::Is, Some(Fact::Flag(true))));
}

#[test]
fn a_free_number_is_free() {
    assert_eq!(free(&BTreeSet::from([0])), 1);
    assert_eq!(free(&BTreeSet::from([0, 7])), 8);
    assert_eq!(free(&BTreeSet::from([0, 1, u32::MAX])), 2);
}

#[cfg(feature = "serde")]
#[test]
fn rul009_stored_conditions_come_back_the_same() {
    let price = Some(Fact::Number(Number::parse("0.10").unwrap()));
    let inner = vec![
        test(
            3,
            "day",
            TestOp::AtMost,
            Some(Fact::Day("2026-01-31".into())),
        ),
        test(9, "way", TestOp::IsNot, Some(Fact::Choice(Id::new("post")))),
        test(5, "paid", TestOp::Is, Some(Fact::Flag(false))),
        test(6, "city", TestOp::Is, None),
    ];
    let all = of(
        Join::All,
        vec![
            test(1, "total", TestOp::AtLeast, price),
            TestPart::Group(group(2, Join::Any, inner)),
        ],
    );
    let stored = serde_json::to_string(&all).unwrap();
    assert!(stored.contains(r#""value":{"number":"0.10"}"#), "{stored}");
    assert_eq!(serde_json::from_str::<Conditions>(&stored).unwrap(), all);
    // What this release does not know is refused, never left out.
    for (from, to) in [
        ("at_least", "near"),
        (r#""schema_version":1"#, r#""schema_version":2"#),
        (r#""number":2"#, r#""number":1"#),
        (r#"{"flag":false}"#, r#"{"color":"red"}"#),
        (r#""number":"0.10""#, r#""number":"ten""#),
    ] {
        let other = stored.replacen(from, to, 1);
        assert_ne!(other, stored);
        assert!(serde_json::from_str::<Conditions>(&other).is_err(), "{to}");
    }
}

#[test]
fn rul006_a_test_of_what_its_field_does_not_take_holds_for_nothing() {
    let option = |id: &str| Some(Fact::Choice(Id::new(id)));
    let post = |_: &Id| FactAnswer::Value(Fact::Choice(Id::new("post")));
    for (op, value, holds) in [
        (TestOp::Is, option("post"), true),
        (TestOp::Is, option("train"), false),
        (TestOp::IsNot, option("train"), false),
        (TestOp::Contains, text("post"), false),
        (TestOp::Present, None, true),
    ] {
        let way = of(Join::All, vec![test(1, "way", op, value)]);
        assert_eq!(way.holds(&fields(), post), holds, "{op:?}");
        assert_eq!(way.problems(&fields()).is_empty(), holds, "{op:?}");
    }
}
