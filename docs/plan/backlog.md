# Backlog — open sections

Started 2026-12-11. The request came from players in the comments on the developers' "Over a Month in
Underkeep!" announcement (map editor: Ahura, Ivo, Sneed; mod support: Shoikan, Sneed; more content: several), filed
in underkeep-qol's backlog §10. The developers wrote in that announcement that mods are a good way for players to
get changes that don't fit the developers' plans for the game.

Rules: never commit game files or anything extracted from them; read them from the player's install at run time.
Saves and game files are never changed; custom levels load in memory.

## 1. Format research

Known (2026-12-11, game 1.0.7, `uk-level`): a level is a DfT document with `env`, `tiles` (`x`, `y`, `def`,
optional `brush_def`, `dir`), `entities_version`, `last_static_entity_id` and `entities` (`id`, `def`, `x`, `y`,
`dir`, `props`). 41 level files, 158 tile defs and 1132 entity defs in use (`ukmap defs`). Coordinates can be
negative (Caerlin_Woods spans x -16..39, y -53..-12). Links are entities with a `level_name` prop and a
`spawn_location` naming the arrival point on the far side.

- [ ] Where tile and entity defs are defined (which `def/*.txt` files), and what each entity def's props mean.
      1132 entity defs is a lot: check whether many are per-instance variants and how they inherit.
- [ ] `dir` values and the facing convention; the y axis direction.
- [ ] `brush_def`: what it records (the developers' editor brush?) and whether the game reads it.
- [ ] `entities_version`, `last_static_entity_id` and the id rules for new entities.
- [ ] `spawn_location`: which entity names an arrival point.
- [ ] How the game finds a level: list of level names in a def, or a file lookup by name. Decides whether a new
      level name works without a code hook.
- [ ] Scripting: how quests, dialogue, triggers and pressure plates are wired (entity props, defs, code).
- [ ] RE tools: the retrore Ghidra project of the current build (`~/snap/ghidra/common/uk5`) and rea.

## 2. Saves

- [ ] How a save refers to the current level, visited levels and changed entities (opened chests, dead enemies,
      pulled levers), likely by level name and entity id. Shared with underkeep-qol backlog §10 "Saves and new
      defs".
- [ ] What happens when a save names a level or entity that no longer exists (mod removed): design a safe
      fallback before any custom level can be saved in.

## 3. Loading custom levels in game

- [ ] Replace an existing level: the underkeep-qol runtime already sees every level load in its data-patch hook
      (`level/<Name>.level` reaches DefTable_Parse); serve the edited bytes there.
- [ ] Add a new level: depends on §1 (how levels are found) and §2.
- [ ] Mod folder format: levels plus a manifest, loaded by the runtime.

## 4. Editor window

- [ ] Toolkit choice (open question in PLAN.md).
- [ ] Grid view of tiles and entities, coloured by kind; later the game's own sprites read from the install.
- [ ] Place, move, rotate and delete tiles and entities; edit props; new ids.
- [ ] Links between levels (pick the target level and spawn point); the world graph (`ukmap links`).
- [ ] Checks before saving: links resolve, spawn points exist, ids unique.

## 5. Beyond maps

- [ ] An adventure as one folder: levels plus data patches (items, placed enemies' stats, text), loaded together.
      Ties in with underkeep-qol backlog §10 `new-equipment`, `new-races`, `new-classes`.
- [ ] How players share adventures (no game files inside).

## 6. Release

- [ ] Builds for Windows and Linux, release notes, user guide.
