//! Reads every level of a local game install, if there is one. Set
//! `UNDERKEEP_BASE` to the game's `base` folder; without it, the default
//! Linux Steam path is tried and the test passes with a note when nothing is found.
//! The game's files are only read, never copied into the repo.

use std::path::PathBuf;

fn base_dir() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("UNDERKEEP_BASE") {
        return Some(PathBuf::from(p));
    }
    let home = std::env::var_os("HOME")?;
    let p = PathBuf::from(home).join(".local/share/Steam/steamapps/common/Underkeep/base");
    p.is_dir().then_some(p)
}

#[test]
fn every_game_level_parses_and_round_trips() {
    let Some(base) = base_dir() else {
        eprintln!("no game install found; set UNDERKEEP_BASE to test against the real levels");
        return;
    };
    let mut n = 0;
    for e in std::fs::read_dir(&base).unwrap() {
        let path = e.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !name.ends_with(".level.rfile") {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        let level = uk_level::Level::parse(&bytes).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(level.to_bytes(), bytes, "{name} does not round-trip");
        assert!(!level.tiles().is_empty(), "{name} has no tiles");
        n += 1;
    }
    assert!(n > 0, "no level files in {}", base.display());
}
