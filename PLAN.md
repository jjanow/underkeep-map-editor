# PLAN — underkeep-map-editor (index)

What needs to be done next, in order. **This file is the short index: keep it under ~5 KB.** Items with
findings live in `docs/plan/`: [backlog.md](docs/plan/backlog.md) (open sections in full) and
[done.md](docs/plan/done.md) (finished items with evidence). Section numbers never change; a finished item moves
from backlog.md to done.md under its section. Decisions are recorded inline under their item.

**Repo:** public (`jjanow/underkeep-map-editor`, MIT). Sister project: `jjanow/underkeep-qol` (the runtime
that will load custom levels; its `dft` crate reads the format). Only the current Steam build (1.0.7) matters.

## Where we are

§0 done (2026-12-11): the repo, `uk-level` (reads level files, byte-identical round-trip on all 41 levels of
1.0.7) and the `ukmap` CLI (`info`, `check`, `defs`, `links`). No editor window yet.

## Next, in order

1. §1 Format research: tile and entity defs and their props, coordinates and `dir`, `brush_def`, entity ids
   (`last_static_entity_id`), `entities_version`, how the game finds a level by name.
2. §2 Saves: how a save refers to levels and entity ids (shared with underkeep-qol backlog §10 "Saves and new
   defs").
3. §3 Loading custom levels in game through the underkeep-qol runtime: first replace an existing level, then add
   a new one.
4. §4 Editor window: grid view, place, move and delete tiles and entities, edit props, links, checks.
5. §5 Beyond maps: adventures as one folder (levels plus data patches for items, enemies and text).
6. §6 Release.

## Parked branches

None.

## Open questions for the user

- GUI toolkit: eframe/egui, like Underkeeper (proposed), or something else?
- §3: put the custom-level loader in the underkeep-qol runtime (proposed; one install for players) or ship a
  separate loader here?

## Last session

2026-12-11: repo created as the sister project of underkeep-qol, from a players' feature-request thread (map
editor, mod support). §0 built and tested.
