# underkeep-map-editor

A map editor for **Underkeep**, so players can build their own dungeons and adventures.

**Questions, ideas, or just retro RPG talk?** Join the Discord server
[Disassemble Your Party](https://discord.gg/EWZm3q2znf).

**Status: early groundwork.** There is no editor window yet. What exists today:

- `uk-level`, a Rust library that reads the game's level files and writes them back unchanged, byte for byte (all
  41 levels of game 1.0.7 are tested).
- `ukmap`, a command-line tool to look inside levels.

The plan is in [PLAN.md](PLAN.md).

Sister project: [underkeep-qol](https://github.com/jjanow/underkeep-qol), the quality-of-life mods and the
runtime that loads them. Custom levels will reach the game through that runtime, and this project uses its
`dft` crate for the game's data format.

## What it's for

A level in Underkeep is a grid of tiles plus a list of placed things: walls, doors, chests, enemies, stairs, traps,
switches. The editor will let you change an existing level or draw a new one, and save it as a mod that the
underkeep-qol runtime loads into the game, in memory. Your game files and saves are never changed.

Combined with the runtime's data patches (new items, enemies from existing types, text), that is enough for new
dungeons and side adventures that players make and share. Some things depend on research that is still open:

- **How a new level is reached**: a new entrance from an existing map, or replacing one.
- **Scripting**: how quests, dialogue and triggers are defined.
- **Saves**: how a save remembers levels and placed things, so a save made with a custom level stays safe when
  the mod is removed.

New art, music and enemy types with new behaviour are beyond a map editor.

## `ukmap`

```text
ukmap info  <file.level.rfile>   environment, grid size, tile and entity counts, links to other levels
ukmap check [BASE_DIR]           parse and round-trip every level in the game's base folder
ukmap defs  [BASE_DIR]           every tile and entity type used across all levels, with counts
ukmap links [BASE_DIR]           which level leads to which
```

`BASE_DIR` is the game's `base` folder. It defaults to `UNDERKEEP_BASE`, then the Linux Steam install
(`~/.local/share/Steam/steamapps/common/Underkeep/base`).

Build with `cargo build --release`. `cargo test` also checks every level of your own install when it finds one.

## Game files

The tools read the game files from your own install. This repository never contains game files, assets or
anything extracted from them, and maps shared with the editor should hold only your own work.

## License

MIT. Underkeep is made by Rake in Grass; this project is not affiliated with them.
