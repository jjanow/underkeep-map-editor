//! `ukmap`: command-line tools for Underkeep level files.
//!
//! ```text
//! ukmap info  <file.level.rfile>   summary: environment, size, tile and entity counts, links
//! ukmap check [BASE_DIR]           parse and round-trip every level in the game's base folder
//! ukmap defs  [BASE_DIR]           every tile and entity def used across all levels, with counts
//! ukmap links [BASE_DIR]           which level leads to which (the world graph)
//! ```
//!
//! BASE_DIR defaults to `UNDERKEEP_BASE`, then the Linux Steam install.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use uk_level::Level;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = match args.first().map(String::as_str) {
        Some("info") => match args.get(1) {
            Some(p) => info(Path::new(p)),
            None => Err("usage: ukmap info <file.level.rfile>".into()),
        },
        Some("check") => base(args.get(1)).and_then(|b| check(&b)),
        Some("defs") => base(args.get(1)).and_then(|b| defs(&b)),
        Some("links") => base(args.get(1)).and_then(|b| links(&b)),
        _ => Err(
            "usage: ukmap <info FILE | check [BASE_DIR] | defs [BASE_DIR] | links [BASE_DIR]>"
                .into(),
        ),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ukmap: {e}");
            ExitCode::FAILURE
        }
    }
}

type Res = Result<(), String>;

fn base(arg: Option<&String>) -> Result<PathBuf, String> {
    if let Some(a) = arg {
        return Ok(PathBuf::from(a));
    }
    if let Some(p) = std::env::var_os("UNDERKEEP_BASE") {
        return Ok(PathBuf::from(p));
    }
    let home = std::env::var_os("HOME").ok_or("HOME not set; pass BASE_DIR")?;
    let p = PathBuf::from(home).join(".local/share/Steam/steamapps/common/Underkeep/base");
    if p.is_dir() {
        Ok(p)
    } else {
        Err("game install not found; pass BASE_DIR or set UNDERKEEP_BASE".into())
    }
}

fn load(path: &Path) -> Result<(Level, Vec<u8>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let level = Level::parse(&bytes).map_err(|e| format!("{}: {}", path.display(), e.0))?;
    Ok((level, bytes))
}

/// Level files in BASE_DIR as (level name, path), sorted by name.
fn levels(base: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut out = Vec::new();
    let rd = std::fs::read_dir(base).map_err(|e| format!("{}: {e}", base.display()))?;
    for e in rd.flatten() {
        let path = e.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if let Some(stem) = name.strip_suffix(".level.rfile") {
            let stem = stem.strip_prefix("level_").unwrap_or(stem).to_string();
            out.push((stem, path));
        }
    }
    out.sort();
    if out.is_empty() {
        return Err(format!("no level files in {}", base.display()));
    }
    Ok(out)
}

fn info(path: &Path) -> Res {
    let (l, _) = load(path)?;
    let tiles = l.tiles();
    let ents = l.entities();
    println!("env:      {}", l.env().unwrap_or_default());
    if let Some(b) = l.bounds() {
        println!(
            "grid:     {}x{} (x {}..{}, y {}..{})",
            b.width(),
            b.height(),
            b.min_x,
            b.max_x,
            b.min_y,
            b.max_y
        );
    }
    println!("tiles:    {}", tiles.len());
    println!(
        "entities: {} (last static id {})",
        ents.len(),
        l.last_static_entity_id()
            .map_or("-".into(), |v| v.to_string())
    );
    for (to, spawn) in l.links() {
        println!(
            "link:     -> {to} ({})",
            spawn.unwrap_or_else(|| "-".into())
        );
    }
    Ok(())
}

fn check(base: &Path) -> Res {
    let all = levels(base)?;
    let mut bad = 0;
    for (name, path) in &all {
        match load(path) {
            Ok((l, bytes)) if l.to_bytes() == bytes => {}
            Ok(_) => {
                bad += 1;
                println!("{name}: does not round-trip");
            }
            Err(e) => {
                bad += 1;
                println!("{e}");
            }
        }
    }
    println!("{} levels, {} ok, {bad} failed", all.len(), all.len() - bad);
    if bad > 0 {
        Err("some levels failed".into())
    } else {
        Ok(())
    }
}

fn defs(base: &Path) -> Res {
    let mut tiles: BTreeMap<String, usize> = BTreeMap::new();
    let mut ents: BTreeMap<String, usize> = BTreeMap::new();
    for (_, path) in levels(base)? {
        let (l, _) = load(&path)?;
        for t in l.tiles() {
            *tiles.entry(t.def).or_default() += 1;
        }
        for e in l.entities() {
            *ents.entry(e.def).or_default() += 1;
        }
    }
    println!("# tile defs ({})", tiles.len());
    for (d, n) in &tiles {
        println!("{n:6}  {d}");
    }
    println!("# entity defs ({})", ents.len());
    for (d, n) in &ents {
        println!("{n:6}  {d}");
    }
    Ok(())
}

fn links(base: &Path) -> Res {
    for (name, path) in levels(base)? {
        let (l, _) = load(&path)?;
        let mut to: Vec<String> = l.links().into_iter().map(|(t, _)| t).collect();
        to.sort();
        to.dedup();
        println!(
            "{name} -> {}",
            if to.is_empty() {
                "-".into()
            } else {
                to.join(", ")
            }
        );
    }
    Ok(())
}
