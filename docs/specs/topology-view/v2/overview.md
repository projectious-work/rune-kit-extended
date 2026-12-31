# topology-view: overview (feature, v2)

Non-normative. Requirements (`TPV-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Operators see systems, their groups, connections and states (F-91). In this version an application can also let them
change groups and connections (F-151); `graph-editing@v1` says how.


## Scope and non-goals

1. **Model** (`model.graph`): `Topology` and its arrangement in boxes. Pure Rust.
2. **View** (`view.graph`): `TopologyView` with the drawing, a list of problems and a filter.

**Non-goals:** asking systems for their state, alarms and their confirmation, charts within the cards, own
places for systems, maps.

## Success criteria

- An operator names the failed system and what depends on it within ten seconds.
- Every action works with the keyboard alone.

## Assumptions and dependencies

- The application collects the states and decides when a report is too old and a state unknown.
- The arrangement in layers comes from `network-layouts@v2`.

## Decisions and alternatives

- **Unknown counts as a problem:** a system that says nothing may have failed. It stands behind failures and warnings.
- **One line for several connections between two boxes:** otherwise a closed group would have a bundle of lines over
  each other.
- **The first look goes to the worst problem:** on a phone only a few systems fit, and the operator came for that one.

## Risks

| Risk | Level | Response |
|---|---|---|
| With hundreds of systems the drawing is hard to read | medium | Groups can be closed, and the filter shows problems only |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `node-editor`, which is off by default. An application that does not ask
for it sees no change. It is taken back by a release without it; no stored data depend on it.
