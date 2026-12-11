# Done — finished items with evidence

## 0. Groundwork

- [x] Repo `jjanow/underkeep-map-editor` (public, MIT), sister of underkeep-qol (2026-12-11).
- [x] `uk-level`: a typed view over a level's DfT document (`env`, `tiles`, `entities`, `bounds`, `links`),
      built on underkeep-qol's `dft` crate (git dependency). It reads through the parsed document, so an
      unchanged level is written back byte for byte.
  - Evidence: `cargo test` builds a level in memory (fields, round-trip, rejects non-levels) and, when an install
    is found, parses and round-trips all 41 levels of game 1.0.7 (`tests/game_levels.rs`).
- [x] `ukmap` CLI: `info`, `check`, `defs`, `links`. `ukmap check` on 1.0.7: 41 levels, 41 ok.
