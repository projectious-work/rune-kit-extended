# game-devices: acceptance journeys (feature, v1)

## J1 Hear a crystal

1. Switch the sound on: crystals hum on the side where they are, and louder when they are near
   (`GDV-010`, `GDV-011`, `GDV-030`, `GDV-031`).
2. Step behind a wall: the hum gets dull (`GDV-032`). Collect it: a chime is heard once (`GDV-034`).

## J2 Use a gamepad

1. Plug one in while the game runs and walk with the stick and with the cross (`GDV-001`, `GDV-040`, `GDV-041`).
2. Pull it out while walking: the figure stops (`GDV-040`).

## J3 Play without devices

1. Start without speakers and without a gamepad: the page says that no speaker was found, and everything else works
   (`GDV-036`, `GDV-040`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GDV-001`, `GDV-002`, `GDV-010`, `GDV-011`, `GDV-012` | test | Unit tests of the module `game` |
| `GDV-020`, `GDV-021`, `GDV-040`, `GDV-041` | test | Unit tests of `rune-kit-extended-devices` |
| `GDV-030`, `GDV-031`, `GDV-032`, `GDV-033`, `GDV-034`, `GDV-035`, `GDV-036`, `GDV-037` | test | `crates/devices/tests/speaker.rs`, into memory |
| `GDV-031`, `GDV-040` | demonstration | The page Cave of `scene-gallery` on a computer with speakers and a gamepad |
