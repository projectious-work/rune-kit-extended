# Let things fall, walk, drive and hang together in a simulation

## In short

A simulation can have physics in two or three dimensions: bodies fall, rest on each other, bounce and push. They can hang on hinges, ropes and springs, figures walk over stairs, and cars drive. The application asks where they are, what they touch and what a ray hits. It is an option; whoever does not switch it on does not download it.

## What changes

| Topic | Before | After |
|---|---|---|
| Forms | Balls, boxes, capsules | Also hills, meshes, hulls, cylinders and groups of forms |
| Joints | Not offered | Hinges, sliders, ropes, springs and ball joints, with motors, limits and a strength at which they break |
| Figures and cars | Not offered | A figure that climbs stairs and slides along walls; a body on sprung wheels |
| Who touches whom | Everything | Layers, such as bullets that do not hit who shot them |
| Copies | Not offered | A world can be copied, stored and continued, equal in every bit |
| Large worlds | One processor core | Several cores as an option, with the same result |

## What it looks like

A door hangs on its post and closes by itself:

```rust
let closes = Motor::Position { target: 0.0, stiffness: 8.0, damping: 2.0 };
let hinge = Joint::hinge([0.0, 1.0, 0.0])
    .at([0.1, 0.0, 0.0], [-0.5, 0.0, 0.0])
    .limits(-1.5, 1.5)
    .motor(closes);
world.join(&"post", &"door", hinge)?;
```

The page *Playground* of the scene gallery has such a door, a hanging bridge, a wrecking ball and a car.

Physics draws nothing. The playground of the scene gallery shows it.

## What you decide

| Point | What it means |
|---|---|
| Two and three dimensions are separate options | A game in two dimensions does not pay for the third. |
| Good enough to look right | Cars and joints are made for games and training, not for an engineering calculation. |
| Stored worlds only from a trusted source | An altered world can stop the program. Players exchange commands, not worlds. |
| A finished library is used | Rapier, with permissive license. Our interface hides it, so that it can be changed. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that have physics already | Nothing; names and defaults stay. Old recordings with physics name a difference. |
| Applications that want physics | Switch on `physics-2d` or `physics-3d` and call the step of the world within the step of the model. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The same run gives the same places at every step. | `PHY-030` |
| A copied or stored world goes on exactly like the first. | `PHY-032`, `PHY-035` |
| More processor cores never change the result. | `PHY-033` |
| Impossible numbers and forms are refused and do not spread. | `PHY-020`, `PHY-021` |
| Physics is only there if it was switched on. | `PHY-031` |

## The contract in prose

A world has gravity and the same step length as its simulation. The host inserts bodies under its own identities and calls one step within the step of its model. It then reads places and turns, and the list of contacts that began or ended.

A zone reports what enters it and stops nothing. A body that the host moves pushes others and is not pushed. Fast bodies can be told not to pass through thin walls.

Two bodies can be joined. A joint leaves one way free, such as turning about a hinge, and a motor can drive that way. Too much load breaks a joint that has a strength, and the world names it.

A figure is moved by the host: it asks for a way, and the world says how far the figure came and whether it stands. A vehicle is a body on wheels that hang on springs; the host says how much it drives, brakes and steers.
