//! What comes out of a speaker that plays into memory.

#![cfg(feature = "sound")]
#![allow(clippy::unwrap_used, clippy::cast_precision_loss)]

use std::time::Duration;

use rune_kit_extended_devices::{GROUPS, MAX_PLAYING, Mix, Sound, Speaker};
use rune_kit_extended_sim::game::{CueList, Ears, Source};

const RATE: u32 = 48_000;

fn tone(hertz: f32, samples: u32) -> Sound {
    let at = |n: u32| (n as f32 / RATE as f32 * hertz * std::f32::consts::TAU).sin() * 0.5;
    Sound::mono(RATE, (0..samples).map(at).collect()).unwrap()
}

/// How loud the left and the right side are on average (root mean square).
fn loud(samples: &[[f32; 2]]) -> [f32; 2] {
    let side = |side: usize| {
        let sum: f32 = samples.iter().map(|s| s[side] * s[side]).sum();
        (sum / samples.len() as f32).sqrt()
    };
    [side(0), side(1)]
}

fn speaker() -> Speaker {
    Speaker::to_memory(RATE).unwrap()
}

#[test]
fn gdv030_a_sound_plays_once_or_again_and_again() {
    let mut speaker = speaker();
    let once = speaker
        .play(&tone(440.0, 4_800), 0, Mix::default())
        .unwrap();
    let [left, right] = loud(&speaker.render(4_000));
    assert!(
        left > 0.15 && (left - right).abs() < 1.0e-3,
        "{left} {right}"
    );
    speaker.render(2_000);
    assert!(loud(&speaker.render(1_000))[0] < 1.0e-4);
    assert!(once.is_over());
    let mix = Mix {
        repeated: true,
        ..Mix::default()
    };
    let mut again = speaker.play(&tone(440.0, 4_800), 0, mix).unwrap();
    speaker.render(48_000);
    assert!(loud(&speaker.render(1_000))[0] > 0.15 && !again.is_over());
    again.stop(Duration::ZERO);
    speaker.render(2_000);
    assert!(again.is_over());
}

#[test]
fn gdv031_a_sound_comes_from_its_side_and_gets_weaker_with_distance() {
    let mix = |x: f32| {
        let ears = Ears::flat([0.0; 2], 2.0);
        Mix::from(ears.hear(&Source::flat([x, 0.0], 3.0, 100.0), f32::INFINITY))
    };
    let heard = |x: f32| {
        let mut speaker = speaker();
        speaker.play(&tone(440.0, 9_600), 0, mix(x)).unwrap();
        loud(&speaker.render(8_000))
    };
    let ([left, right], [far, far_right]) = (heard(-10.0), heard(-50.0));
    assert!(left > right * 3.0, "{left} {right}");
    assert!(far < left / 3.0 && far > far_right, "{far} {left}");
    // While it plays it moves from the left to the right.
    let mut speaker = speaker();
    let repeated = Mix {
        repeated: true,
        ..mix(-10.0)
    };
    let mut moving = speaker.play(&tone(440.0, 9_600), 0, repeated).unwrap();
    speaker.render(1_000);
    moving.set(mix(10.0), Duration::from_millis(20));
    speaker.render(2_000);
    let [left, right] = loud(&speaker.render(4_000));
    assert!(right > left * 3.0, "{left} {right}");
}

#[test]
fn gdv032_a_wall_takes_the_high_tones() {
    let heard = |hertz, muffled| {
        let mut speaker = speaker();
        let mix = Mix {
            muffled: Some(muffled),
            ..Mix::default()
        };
        speaker.play(&tone(hertz, 9_600), 0, mix).unwrap();
        loud(&speaker.render(8_000))[0]
    };
    assert!(heard(4_000.0, 1.0) < heard(4_000.0, 0.0) * 0.1);
    assert!(heard(100.0, 1.0) > heard(100.0, 0.0) * 0.8);
}

#[test]
fn gdv033_groups_have_a_volume_and_can_wait() {
    let mut speaker = speaker();
    let mix = Mix {
        repeated: true,
        ..Mix::default()
    };
    let music = speaker.play(&tone(440.0, 48_000), 1, mix).unwrap();
    speaker.set_volume(1, 0.5, Duration::ZERO);
    speaker.render(2_000);
    let half = loud(&speaker.render(4_000))[0];
    assert!((0.16..0.19).contains(&half), "{half}");
    speaker.pause(1);
    speaker.render(2_000);
    let waits = music.position();
    assert!(loud(&speaker.render(4_000))[0] < 1.0e-4);
    assert_eq!(music.position(), waits);
    speaker.resume(1);
    speaker.render(2_000);
    assert!(loud(&speaker.render(4_000))[0] > 0.15);
    speaker.set_volume(200, 1.0, Duration::ZERO);
    let none = speaker.play(&tone(440.0, 10), GROUPS, mix);
    assert_eq!(none.unwrap_err().code(), "limit_exceeded");
}

#[test]
fn gdv034_each_cue_plays_once() {
    let (hit, mut cues) = (tone(440.0, 400), CueList::default());
    cues.play(3, "hit", 1.0, 0.0);
    cues.play(4, "unknown", 1.0, 0.0);
    let mut speaker = speaker();
    let find = |name: &str| (name == "hit").then_some(&hit);
    let done = speaker.play_cues(&cues, 0, 0, find);
    assert_eq!(done, 4);
    assert!(loud(&speaker.render(400))[0] > 0.1);
    assert_eq!(speaker.play_cues(&cues, done, 0, find), 4);
    speaker.render(400);
    assert!(loud(&speaker.render(400))[0] < 1.0e-4);
}

#[test]
fn gdv035_too_many_sounds_and_odd_numbers_are_harmless() {
    let mut speaker = speaker();
    let sound = tone(440.0, 48_000);
    let odd = Mix {
        volume: f32::NAN,
        pan: f32::INFINITY,
        pitch: f32::NAN,
        muffled: Some(f32::NAN),
        repeated: true,
    };
    speaker.play(&sound, 0, odd).unwrap();
    let mut full = None;
    for _ in 0..MAX_PLAYING + 9 {
        full = speaker.play(&sound, 0, Mix::default()).err();
        speaker.render(64);
    }
    assert_eq!(full.unwrap().code(), "limit_exceeded");
    assert!(speaker.render(512).iter().flatten().all(|n| n.is_finite()));
    assert_eq!(Speaker::to_memory(1).unwrap_err().code(), "unavailable");
}

#[test]
fn gdv035_all_groups_share_the_limit() {
    let mut speaker = speaker();
    let sound = tone(440.0, 48_000);
    let mut playing = Vec::new();
    for muffled in [None, Some(0.5)] {
        for group in (0..GROUPS).cycle().take(MAX_PLAYING) {
            let mix = Mix {
                muffled,
                repeated: true,
                ..Mix::default()
            };
            playing.extend(speaker.play(&sound, group, mix));
        }
    }
    assert_eq!(playing.len(), MAX_PLAYING);
    // Those that stop make room again.
    for own in playing.iter_mut().take(5) {
        own.stop(Duration::ZERO);
    }
    speaker.render(4_096);
    let more = (0..9).filter(|_| speaker.play(&sound, 1, Mix::default()).is_ok());
    assert_eq!(more.count(), 5);
}

#[test]
fn gdv036_a_computer_without_speakers_says_so() {
    if let Err(error) = Speaker::open() {
        assert_eq!(error.code(), "unavailable");
    }
}
