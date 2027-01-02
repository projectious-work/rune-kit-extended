//! `game-blocks@v1`, without `GBL-040`, which the package of the scenes shows.

use std::time::Duration;

use rune_kit_extended_sim::game::{
    ActionEvent, Clip, Controls, CueList, Input, InputMap, MAX_BINDINGS, MAX_CUES, Repeat,
    SavedGame, SpriteSheet,
};
use rune_kit_extended_sim::{SimError, SimTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Action {
    Walk,
    Jump,
    Choose,
}

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// Walking with two inputs, jumping with one.
fn map() -> InputMap<Action> {
    let mut map = InputMap::default();
    map.bind(Input::key("d"), Action::Walk).unwrap();
    map.bind(Input::Button(1), Action::Walk).unwrap();
    map.bind(Input::key("w"), Action::Jump).unwrap();
    map
}

fn started(event: Option<&ActionEvent<Action>>, action: Action) -> bool {
    matches!(event, Some(ActionEvent::Started(a)) if *a == action)
}

fn ended(event: Option<&ActionEvent<Action>>, action: Action) -> bool {
    matches!(event, Some(ActionEvent::Ended(a)) if *a == action)
}

/// `GBL-001`, J1.1: key and button for one action start it once and end it with the last release.
#[test]
fn gbl001_an_action_lasts_from_the_first_press_to_the_last_release() {
    let mut controls = Controls::new(map());
    assert!(started(
        controls.press(Input::key("d")).as_ref(),
        Action::Walk
    ));
    assert!(controls.press(Input::Button(1)).is_none());
    assert!(controls.release(&Input::key("d")).is_none());
    assert!(controls.is_held(&Action::Walk));
    assert!(ended(
        controls.release(&Input::Button(1)).as_ref(),
        Action::Walk
    ));
    assert!(!controls.is_held(&Action::Walk));
}

/// `GBL-001`: a key that repeats while it is held is still one press.
#[test]
fn gbl001_a_repeated_key_needs_one_release() {
    let mut controls = Controls::new(map());
    assert!(controls.press(Input::key("w")).is_some());
    assert!(controls.press(Input::key("w")).is_none());
    assert!(ended(
        controls.release(&Input::key("w")).as_ref(),
        Action::Jump
    ));
    assert!(controls.press(Input::key("unbound")).is_none());
}

/// `GBL-002`, J2.1: a menu ends the walk and takes all input; after it the keys of the game return.
#[test]
fn gbl002_a_map_on_top_takes_all_input() {
    let mut controls = Controls::new(map());
    controls.press(Input::key("d"));
    controls.press(Input::key("w"));
    let mut menu = InputMap::default();
    menu.bind(Input::key("enter"), Action::Choose).unwrap();
    let events = controls.open(menu);
    assert_eq!(events.len(), 2);
    for action in [Action::Walk, Action::Jump] {
        assert!(events.iter().any(|e| ended(Some(e), action)), "{action:?}");
        assert!(!controls.is_held(&action));
    }
    assert!(controls.release(&Input::key("d")).is_none());
    assert!(controls.press(Input::key("w")).is_none());
    assert!(!controls.is_held(&Action::Jump));
    assert!(started(
        controls.press(Input::key("enter")).as_ref(),
        Action::Choose
    ));
    controls.release(&Input::key("enter"));
    controls.release(&Input::key("w"));
    controls.close();
    assert!(started(
        controls.press(Input::key("w")).as_ref(),
        Action::Jump
    ));
}

/// `GBL-002`: `release_all` ends every held action, also one held by two inputs.
#[test]
fn gbl002_release_all_ends_every_action() {
    let mut controls = Controls::new(map());
    controls.press(Input::key("d"));
    controls.press(Input::Button(1));
    controls.press(Input::key("w"));
    let events = controls.release_all();
    assert_eq!(events.len(), 2);
    for action in [Action::Walk, Action::Jump] {
        assert!(events.iter().any(|e| ended(Some(e), action)), "{action:?}");
        assert!(!controls.is_held(&action));
    }
    assert!(controls.release_all().is_empty());
    assert!(started(
        controls.press(Input::key("d")).as_ref(),
        Action::Walk
    ));
}

/// `GBL-003`, J2.1: the jump goes to the key of the walk; the walk is named and keeps its button.
#[test]
fn gbl003_the_action_that_had_an_input_is_named() {
    let mut map = map();
    assert_eq!(map.bind(Input::key("x"), Action::Jump).unwrap(), None);
    let before = map.bind(Input::key("d"), Action::Jump).unwrap();
    assert_eq!(before, Some(Action::Walk));
    assert_eq!(map.action(&Input::key("d")), Some(&Action::Jump));
    let walk: Vec<_> = map.inputs(&Action::Walk).cloned().collect();
    assert_eq!(walk, [Input::Button(1)]);
    assert_eq!(map.unbind(&Input::key("d")), Some(Action::Jump));
    assert_eq!(map.action(&Input::key("d")), None);
}

/// `GBL-003`, `[limits]`: 1,000 bindings; one more is refused, changing one of them is not.
#[test]
fn gbl003_there_are_at_most_1000_bindings() {
    assert_eq!(MAX_BINDINGS, 1_000);
    let mut map = InputMap::default();
    for button in 0..1_000 {
        map.bind(Input::Button(button), Action::Walk).unwrap();
    }
    let refused = map.bind(Input::Button(1_000), Action::Walk).unwrap_err();
    assert_eq!(refused.code(), "limit_exceeded");
    assert_eq!(map.action(&Input::Button(1_000)), None);
    let before = map.bind(Input::Button(5), Action::Jump).unwrap();
    assert_eq!(before, Some(Action::Walk));
}

/// `GBL-010`: the 8 pictures of 4 columns and 2 rows start at each of the 8 corners once.
///
/// The contract names neither the order of the pictures nor whether the last two fractions are the
/// size or the far corner. The test takes both.
#[test]
fn gbl010_a_sheet_gives_fractions() {
    let sheet = SpriteSheet::new(4, 2).unwrap();
    assert_eq!(sheet.len(), 8);
    assert!(!sheet.is_empty());
    let mut corners = Vec::new();
    for picture in 0..8 {
        let [x, y, right, below] = sheet.region(picture).unwrap();
        let size = [right, below] == [0.25, 0.5];
        let corner = [right, below] == [x + 0.25, y + 0.5];
        assert!(size || corner, "{picture}: {:?}", sheet.region(picture));
        corners.push([(x * 4.0).to_bits(), (y * 2.0).to_bits()]);
    }
    corners.sort_unstable();
    let mut expected: Vec<_> = (0..4_u8)
        .flat_map(|x| (0..2_u8).map(move |y| [f32::from(x).to_bits(), f32::from(y).to_bits()]))
        .collect();
    expected.sort_unstable();
    assert_eq!(corners, expected);
    assert_eq!(sheet.region(8), None);
    assert_eq!(sheet.region(u32::MAX), None);
}

/// `GBL-011`: played once, the last picture stays.
#[test]
fn gbl011_a_clip_played_once_ends_with_its_last_picture() {
    let clip = Clip::new([3, 4, 5], ms(100), Repeat::Once).unwrap();
    assert_eq!(clip.length(), ms(300));
    let pictures = [0, 99, 100, 199, 200, 299, 300, 10_000].map(|t| clip.picture(ms(t)));
    assert_eq!(pictures, [3, 3, 4, 4, 5, 5, 5, 5]);
    assert!(!clip.is_over(ms(299)));
    assert!(clip.is_over(ms(300)));
}

/// `GBL-011`: played again and again, 650 ms are 50 ms of the third round.
#[test]
fn gbl011_a_clip_plays_again_and_again() {
    let clip = Clip::new([3, 4, 5], ms(100), Repeat::Loop).unwrap();
    let pictures = [0, 250, 300, 450, 650, 3_000_250].map(|t| clip.picture(ms(t)));
    // 3,000,250 - 10,000 * 300 = 250.
    assert_eq!(pictures, [3, 5, 3, 4, 3, 5]);
    assert!(!clip.is_over(ms(3_000_250)));
}

/// `GBL-011`: back and forth never leaps over a picture and turns at both ends.
///
/// Whether the picture at an end shows once or twice is not in the contract.
#[test]
fn gbl011_a_clip_plays_back_and_forth() {
    let clip = Clip::new([3, 4, 5], ms(100), Repeat::BackAndForth).unwrap();
    let pictures: Vec<u32> = (0..24).map(|n| clip.picture(ms(n * 100 + 50))).collect();
    assert_eq!(pictures[..3], [3, 4, 5]);
    for two in pictures.windows(2) {
        assert!(two[0].abs_diff(two[1]) <= 1, "{pictures:?}");
    }
    let mut turns = pictures.clone();
    turns.retain(|p| *p != 4);
    turns.dedup();
    assert!(turns.len() >= 7, "{pictures:?}");
    assert!(!clip.is_over(ms(100_000)));
}

/// `GBL-011`: pictures with times of their own.
#[test]
fn gbl011_each_picture_can_have_its_own_time() {
    let clip = Clip::timed([(1, ms(100)), (2, ms(300))], Repeat::Loop).unwrap();
    assert_eq!(clip.length(), ms(400));
    let pictures = [99, 100, 399, 400].map(|t| clip.picture(ms(t)));
    assert_eq!(pictures, [1, 2, 2, 1]);
}

/// `GBL-012`: no pictures or no duration are refused.
///
/// A clip does not know its sheet, so a picture outside of it cannot be tried here.
#[test]
fn gbl012_an_empty_or_timeless_clip_is_refused() {
    for repeat in [Repeat::Once, Repeat::Loop, Repeat::BackAndForth] {
        assert!(Clip::new([], ms(100), repeat).is_err());
        assert!(Clip::new([1, 2], Duration::ZERO, repeat).is_err());
        assert!(Clip::timed([], repeat).is_err());
        assert!(Clip::timed([(1, Duration::ZERO)], repeat).is_err());
        assert!(Clip::new([1], ms(1), repeat).is_ok());
    }
}

/// `GBL-020`, J1.1: a sound after the named step comes once; the louder of two equal ones stays.
#[test]
fn gbl020_since_gives_each_sound_after_a_step_once() {
    let mut cues = CueList::default();
    cues.play(4, "step", 0.3, 0.0);
    cues.play(5, "star", 0.5, 0.0);
    cues.play(5, "star", 0.8, 0.0);
    cues.play(5, "star", 0.2, 0.0);
    cues.play(5, "door", 0.4, -1.0);
    cues.play(6, "star", 0.1, 1.0);
    let after = |tick| {
        let mut all: Vec<_> = cues
            .since(tick)
            .map(|c| (c.tick, c.sound.clone(), c.volume))
            .collect();
        all.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        all
    };
    let (door, loud) = ((5, "door".to_owned(), 0.4), (5, "star".to_owned(), 0.8));
    let quiet = (6, "star".to_owned(), 0.1);
    assert_eq!(after(4), [door, loud, quiet.clone()]);
    assert_eq!(after(5), [quiet]);
    assert!(after(6).is_empty());
    assert_eq!(after(0).len(), 4);
}

/// `GBL-020`, `[limits]`: of 300 sounds the 44 oldest are dropped.
#[test]
fn gbl020_the_list_keeps_the_256_newest_sounds() {
    assert_eq!(MAX_CUES, 256);
    let mut cues = CueList::default();
    for tick in 1..=300 {
        cues.play(tick, "tick", 1.0, 0.0);
    }
    let ticks: Vec<u64> = cues.since(0).map(|c| c.tick).collect();
    assert_eq!(ticks.len(), 256);
    assert_eq!(ticks.iter().min(), Some(&45));
    assert_eq!(ticks.iter().max(), Some(&300));
}

/// `[sound]`: a volume lies in 0 to 1 and a place in -1 to 1, whatever the model gives.
#[test]
fn gbl020_volume_and_place_stay_in_their_ranges() {
    let mut cues = CueList::default();
    cues.play(1, "loud", 7.0, 9.0);
    cues.play(1, "soft", -7.0, -9.0);
    for cue in cues.since(0) {
        assert!((0.0..=1.0).contains(&cue.volume), "{}", cue.volume);
        assert!((-1.0..=1.0).contains(&cue.pan), "{}", cue.pan);
    }
}

fn saved() -> SavedGame<u32> {
    let time = SimTime::after(120, Duration::from_millis(50));
    SavedGame::new("jumper", 3, "before the bridge", (120, time), 42)
}

/// `GBL-030`, J3.1: the own program and version open it. 120 steps of 50 ms are 6 seconds.
#[test]
fn gbl030_a_saved_game_opens_with_its_program_and_version() {
    let game = saved();
    assert_eq!(game.name, "before the bridge");
    assert_eq!((game.tick, game.played_nanos), (120, 6_000_000_000));
    assert_eq!(game.open("jumper", 3).unwrap(), 42);
}

/// `GBL-030`, J3.1: another program is refused, and another version is named.
#[test]
fn gbl030_another_program_or_version_is_refused() {
    assert!(saved().open("racer", 3).is_err());
    for version in [2, 4] {
        let refused = saved().open("jumper", version).unwrap_err();
        assert_eq!(refused.code(), "unsupported_version");
        assert!(matches!(refused, SimError::UnsupportedVersion { found: 3 }));
    }
}
