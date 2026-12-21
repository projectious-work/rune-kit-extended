---
architecture:
  catalogue: 3.4.0
  reviewed: 2026-12-20
  budget:
    team: low
    operations: low
    horizon: high
    scale: low
    risk: default
  characteristics: [evolvability, performance, testability]
  style: modular-monolith
  add_ons: []
---

# 0001. Modular monolith as architecture style

- **Status:** Accepted
- **Date:** 2026-12-20
- **Deciders:** owner, in the working session of 2026-12-20

## Context

The product is a library that runs inside the host's process. Its quality goals are modifiability,
performance efficiency and testability (`RKA-001`), which map to evolvability (weight 3), performance (2)
and testability (1).

Budget, with assumptions the owner confirmed: one team (3) + no shared platform (0) + a life of more
than three years (5) + steady load (0), times default risk (1.0) = **8 points**.

| Style | Cost | Fit | Fit per point | Budget of 8 |
|---|---|---|---|---|
| Layered | 2 | 3×1 + 2×3 + 1×2 = 11 | 5.5 | 6 under |
| **Modular monolith** | 3 | 3×4 + 2×3 + 1×3 = 21 | 7.0 | 5 under |
| Pipeline | 3 | 3×3 + 2×3 + 1×4 = 19 | 6.3 | 5 under |
| Microkernel | 5 | 3×3 + 2×3 + 1×3 = 18 | 3.6 | 3 under |
| Simulation core | 5 | 3×3 + 2×5 + 1×4 = 23 | 4.6 | 3 under |
| Service-based | 8 | 3×4 + 2×3 + 1×4 = 22 | 2.8 | 0 under |

Two styles score higher but do not fit a library. A simulation core needs its own fixed-step loop, and
here Rune owns the frame loop. Service-based needs separate services, and a library is one unit inside
another program.

## Decision

Use a modular monolith: domain modules (grid, charts, planning, documents) with explicit, acyclic
dependencies. Inside charts and planning, a short pipeline (`RKA-028`) takes over what the pipeline style
is good at.

## Consequences

- A feature such as planning can be built, tested and compiled alone.
- Shared parts (time, plot engine) need stable interfaces early, because two domains use them.
- Module boundaries need checks, or they erode.

## Governance

Fitness functions `module-dependencies` and `feature-matrix` in the fast gate. Review this record when the
team grows beyond one team or a quality goal changes.
