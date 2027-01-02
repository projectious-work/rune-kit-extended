//! `co-editing@v2`, people and places: `COE-001` to `COE-004`.

use rune_kit_extended::model::base::{Id, PEOPLE, People, Person, Presence, Spot};

use crate::common::limit;

fn person(id: &str) -> Person {
    Person::new(Id::new(id), format!("Name of {id}"))
}

fn presence(others: &[&str]) -> Presence {
    let all = std::iter::once("me").chain(others.iter().copied());
    let people = People::new(Id::new("me"), all.map(person).collect());
    Presence::new(people.expect("so many people are allowed"))
}

fn at(presence: &Presence, item: &str) -> Vec<String> {
    let item = Id::new(item);
    let all = presence.at(&item);
    all.map(|(person, _)| person.name().to_owned()).collect()
}

/// `COE-001`: the others are where the host says, by the name that the host gives.
#[test]
fn coe001_others_are_where_the_host_says() {
    let mut all = presence(&["ada", "ben"]);
    assert!(all.is_empty());
    assert_eq!(all.people().others().count(), 2);
    assert_eq!(all.people().me(), Some(&Id::new("me")));
    let spot = Spot::at(Id::new("row")).in_part(Id::new("column"));
    assert!(all.set(&Id::new("ada"), Some(spot.clone())).unwrap());
    assert!(
        all.set(&Id::new("ben"), Some(Spot::at(Id::new("row"))))
            .unwrap()
    );
    assert_eq!(at(&all, "row"), ["Name of ada", "Name of ben"]);
    assert!(at(&all, "other").is_empty());
    let (row, column) = (Id::new("row"), Id::new("column"));
    let part: Vec<&str> = all.at_part(&row, &column).map(|(p, _)| p.name()).collect();
    assert_eq!(part, ["Name of ada"]);
    assert!(all.spot(&Id::new("ada")) == Some(&spot));
    assert!(!all.is_empty());
}

/// `COE-002`: a place of the user, of a stranger, or with names above the limit changes nothing. The contract
/// does not say how long a name may be; a million bytes are above any.
#[test]
fn coe002_places_that_do_not_count_change_nothing() {
    let mut all = presence(&["ada"]);
    let ada = Id::new("ada");
    let spot = Spot::at(Id::new("row"));
    assert!(all.set(&ada, Some(spot.clone())).unwrap());
    assert!(
        !all.set(&Id::new("me"), Some(Spot::at(Id::new("mine"))))
            .unwrap()
    );
    assert!(
        !all.set(&Id::new("stranger"), Some(Spot::at(Id::new("there"))))
            .unwrap()
    );
    let long = Id::new("x".repeat(1_000_000));
    limit(all.set(&ada, Some(Spot::at(long.clone()))));
    limit(all.set(&ada, Some(Spot::at(Id::new("row")).in_part(long))));
    assert!(at(&all, "mine").is_empty() && at(&all, "there").is_empty());
    assert!(all.spot(&ada) == Some(&spot));
}

/// The most people of the catalog, exactly and one above.
#[test]
fn coe002_the_number_of_people_has_a_limit() {
    let all = |count: usize| {
        let all = (0..count).map(|n| person(&format!("p{n}"))).collect();
        People::new(Id::new("p0"), all)
    };
    assert_eq!(
        all(PEOPLE).expect("so many are allowed").all().len(),
        PEOPLE
    );
    limit(all(PEOPLE + 1));
}

/// `COE-003`, CEJ3.1: who leaves has no place; when the others are hidden, nobody is anywhere and the list stays.
#[test]
fn coe003_who_leaves_has_no_place() {
    let mut all = presence(&["ada", "ben"]);
    for id in ["ada", "ben"] {
        all.set(&Id::new(id), Some(Spot::at(Id::new("row"))))
            .unwrap();
    }
    assert!(all.set(&Id::new("ben"), None).unwrap());
    assert_eq!(at(&all, "row"), ["Name of ada"]);
    all.set_hidden(true);
    assert!(all.is_hidden() && at(&all, "row").is_empty());
    assert_eq!(all.people().others().count(), 2);
    all.set_hidden(false);
    assert_eq!(at(&all, "row"), ["Name of ada"]);
    let left = People::new(Id::new("me"), vec![person("me"), person("ben")]);
    all.set_people(left.unwrap());
    assert!(at(&all, "row").is_empty() && all.is_empty());
}

/// `COE-004`: the library says whether the own place is another one than the last that the host was told.
#[test]
fn coe004_the_own_place_is_told_only_when_it_is_another() {
    let mut all = presence(&["ada"]);
    let first = Spot::at(Id::new("row"));
    assert!(all.moved(Some(first.clone())));
    assert!(!all.moved(Some(first.clone())));
    assert!(all.moved(Some(first.clone().in_part(Id::new("a")))));
    assert!(all.moved(Some(first.clone().in_text(1, 4))));
    assert!(all.moved(Some(first.in_text(1, 5))));
    assert!(all.moved(None));
    assert!(!all.moved(None));
}

/// A place in a text has its selection in the order of the text, whichever side the caret is on.
#[test]
fn coe001_a_place_in_a_text_has_a_selection() {
    let spot = Spot::at(Id::new("text")).in_text(7, 3);
    assert!(spot.text == Some([7, 3]) && spot.selection() == Some(3..7));
}
