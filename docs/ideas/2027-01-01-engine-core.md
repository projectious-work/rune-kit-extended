---
title: Engine core for games and simulations
status: adopted
roadmap: E14
recorded: 2027-01-01
source: The owner's request on 2027-01-01, after an agent session compared the packages with Godot 4.8, Bevy 0.20 and other open engines; no code was taken over
---

# Engine core for games and simulations

## Problem or opportunity

The owner wants a fast engine for 2D and 3D games and simulations, like Godot without its front ends. Today the packages show simple
scenes and move simple bodies.

## Proposal

The phase E14 of `roadmap.yaml`, in four steps, each with a playable example and a measurement at its end:

1. **Simulation core (F-155):** scene tree, joints and more shapes, collision layers, character, vehicle, return to an earlier moment, physics
   on several cores. Rapier has most of the physics already.
2. **Renderer (F-156):** first leave out hidden objects and simplify distant ones, then textures, lights and shadows, then skeletal animation
   and free cameras.
3. **Building blocks (F-157):** path finding, sound, gamepads, particles, tile maps.
4. **Large worlds (F-158):** parts that load on demand, distant objects as coarse blocks, soft bodies, several players.

Findings behind the order:

- In a trial on four cores with Rapier 0.36.1, a step with 5,000 bodies took about 4.6 instead of 8.5 milliseconds and ended in the same
  places to the bit. With 1,000 bodies there was no gain. Not measured on the reference desktop or in a browser.
- The application's time for a frame grows with every object. Carried on in a straight line, about 40,000 objects fill a frame at 60 Hz.
- RASM (MIT, C++) is the best model for drawing that the GPU controls. Chlorophyll Engine is not open source; only its described technique
  can serve as a model.

## Open questions

- Which release brings which step?
- Is an entity library needed for simulations with very many kinds of objects?
