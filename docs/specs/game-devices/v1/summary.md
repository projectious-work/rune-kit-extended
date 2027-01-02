# Hear sounds from their place and use gamepads

## In short

Developers play sounds that come from the left, from far away or from behind a wall, and let people play with a gamepad. Both stand in a package of their own, so that programs without them stay small.

## What changes

| Topic | Before | After |
|---|---|---|
| Sounds | The game says what is due, the application plays it | A speaker plays them, with volume, side, pitch and walls |
| Gamepads | Not read | All common ones, with names by place |
| Simulation | Without devices | Still without devices; only numbers pass |

## What it looks like

A hum that comes from its place:

```rust
let ears = Ears::flat([0.0, 0.0], 5.0);
let heard = ears.hear(&Source::flat([6.0, 0.0], 2.0, 20.0), f32::INFINITY);
let mut speaker = Speaker::open()?;
let hum = speaker.play(&hum, 1, Mix { repeated: true, ..Mix::from(heard) })?;
```

It draws nothing. The page Cave of the example, shown in `scene-light`, has it at work.

## What you decide

| Point | What it means |
|---|---|
| Compressed files are left to the application | The common decoder has a license that this project does not take. WAV works without it. |
| Linux needs two system packages to build | `libasound2-dev` and `libudev-dev`. macOS, Windows and browsers need nothing. |
| Gamepads do not rumble | It differs too much between systems for a first version. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers of games | Add `rune-kit-extended-devices` and open the speakers within a click. |
| People who build on Linux | Install the two system packages. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Without speakers or gamepad the program goes on. | `GDV-036`, `GDV-040` |
| A replay never depends on a device. | `GDV-034` |
| A gamepad that leaves releases everything. | `GDV-040` |

## The contract in prose

The simulation knows ears and sources and gives three numbers: how loud, from which side, and how high. The speaker takes them with the sound. Groups, such as music and effects, have their own volume and can wait together.

Gamepads are read once for each frame. Their events are plain data, so a game can record and repeat them, and a test can make them up.
