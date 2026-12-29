# Let things fall, slide and collide in a simulation

## In short

A simulation can have physics in two or three dimensions: bodies fall, rest on each other, bounce and push. The application asks where they are, what they touch and what a ray hits. It is an option; whoever does not switch it on does not download it.

## What changes

| Topic | Before | After |
|---|---|---|
| Moving bodies | Not offered | Bodies that stand, are moved by the application or move by themselves |
| What touches what | Not offered | A list of begun and ended contacts after each step |
| Search in space | Not offered | What a ray hits, and what lies in a shape |

## What it looks like

A ball falls three meters and rests on the floor:

```rust
let mut world = World::new([0.0, -9.81, 0.0], step)?;
world.insert("floor", Body::fixed(Shape::Box { half: [10.0, 0.5, 10.0] }).at([0.0, -0.5, 0.0]))?;
world.insert("ball", Body::dynamic(Shape::Ball { radius: 0.5 }).at([0.0, 3.0, 0.0]))?;
for _ in 0..600 {
    world.step();
}
let rests = world.placement(&"ball");
```

The bin of the digital twin and the player of the game use it.

Physics draws nothing. The bin of the digital twin and the game show it.

## What you decide

| Point | What it means |
|---|---|
| Two and three dimensions are separate options | A game in two dimensions does not pay for the third. |
| Simple shapes only | Balls, boxes and capsules; no meshes, no joints, no cloth. |
| A finished library is used | Rapier, with permissive license. Our interface hides it, so that it can be changed. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want physics | Switch on `physics-2d` or `physics-3d` and call the step of the world within the step of the model. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The same run gives the same places at every step. | `PHY-030` |
| Impossible numbers are refused and do not spread. | `PHY-020` |
| Physics is only there if it was switched on. | `PHY-031` |

## The contract in prose

A world has gravity and the same step length as its simulation. The host inserts bodies under its own identities and calls one step within the step of its model. It then reads places and turns, and the list of contacts that began or ended.

A zone reports what enters it and stops nothing. A body that the host moves pushes others and is not pushed. Fast bodies can be told not to pass through thin walls.
