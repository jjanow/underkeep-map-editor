//! Underkeep level files (`base/level_<Name>.level.rfile`).
//!
//! A level is a DfT document (the same format as the game's defs, read and
//! written by the `dft` crate) with this shape:
//!
//! ```text
//! env                     str    environment / tileset name
//! tiles                   table  one entry per grid cell
//!   [i] x, y              int    grid position
//!       def               str    tile def
//!       brush_def         str    (optional) the brush the tile came from
//!       dir               int    facing, 0-3
//! entities_version        int
//! last_static_entity_id   int    highest id handed out to a placed entity
//! entities                table  everything placed on the map
//!   [i] id                int    stable id (saves likely refer to it)
//!       def               str    entity def (door, chest, enemy, stairs, ...)
//!       x, y, dir         int
//!       props             table  per-entity settings (level_name, spawn_location, ...)
//! ```
//!
//! [`Level`] keeps the parsed [`dft::Doc`] and reads through it, so a level
//! that is loaded and saved unchanged is written back byte for byte.

use dft::{Doc, Entry, Key, Value};

pub use dft::Error;

pub type Result<T> = std::result::Result<T, Error>;

/// One grid cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    pub x: i32,
    pub y: i32,
    pub def: String,
    pub brush_def: Option<String>,
    pub dir: i32,
}

/// A property value on an entity.
#[derive(Clone, Debug, PartialEq)]
pub enum Prop {
    Int(i32),
    Float(f32),
    Str(String),
    /// Nested table, kept as `(key, value)` pairs.
    Table(Vec<(String, Prop)>),
}

/// Something placed on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Entity {
    pub id: i32,
    pub def: String,
    pub x: i32,
    pub y: i32,
    pub dir: i32,
    pub props: Vec<(String, Prop)>,
}

impl Entity {
    pub fn prop(&self, name: &str) -> Option<&Prop> {
        self.props.iter().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    pub fn prop_str(&self, name: &str) -> Option<&str> {
        match self.prop(name) {
            Some(Prop::Str(s)) => Some(s),
            _ => None,
        }
    }
}

/// Grid extent of a level's tiles, inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
}

impl Bounds {
    pub fn width(&self) -> i32 {
        self.max_x - self.min_x + 1
    }
    pub fn height(&self) -> i32 {
        self.max_y - self.min_y + 1
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub doc: Doc,
}

impl Level {
    pub fn parse(bytes: &[u8]) -> Result<Level> {
        let doc = Doc::parse(bytes)?;
        let level = Level { doc };
        if level.root("tiles").is_none() && level.root("entities").is_none() {
            return Err(Error("not a level: no `tiles` or `entities` table".into()));
        }
        Ok(level)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.doc.to_bytes()
    }

    fn root(&self, name: &str) -> Option<&Value> {
        field(&self.doc, &self.doc.root, name)
    }

    pub fn env(&self) -> Option<String> {
        match self.root("env") {
            Some(Value::Str(i)) => Some(self.doc.str(*i)),
            _ => None,
        }
    }

    pub fn last_static_entity_id(&self) -> Option<i32> {
        match self.root("last_static_entity_id") {
            Some(Value::Int(v)) => Some(*v),
            _ => None,
        }
    }

    pub fn tiles(&self) -> Vec<Tile> {
        let Some(Value::Table(rows)) = self.root("tiles") else {
            return Vec::new();
        };
        rows.iter()
            .filter_map(|e| match &e.value {
                Value::Table(t) => Some(Tile {
                    x: int(&self.doc, t, "x").unwrap_or(0),
                    y: int(&self.doc, t, "y").unwrap_or(0),
                    def: string(&self.doc, t, "def").unwrap_or_default(),
                    brush_def: string(&self.doc, t, "brush_def"),
                    dir: int(&self.doc, t, "dir").unwrap_or(0),
                }),
                _ => None,
            })
            .collect()
    }

    pub fn entities(&self) -> Vec<Entity> {
        let Some(Value::Table(rows)) = self.root("entities") else {
            return Vec::new();
        };
        rows.iter()
            .filter_map(|e| match &e.value {
                Value::Table(t) => Some(Entity {
                    id: int(&self.doc, t, "id").unwrap_or(0),
                    def: string(&self.doc, t, "def").unwrap_or_default(),
                    x: int(&self.doc, t, "x").unwrap_or(0),
                    y: int(&self.doc, t, "y").unwrap_or(0),
                    dir: int(&self.doc, t, "dir").unwrap_or(0),
                    props: match field(&self.doc, t, "props") {
                        Some(Value::Table(p)) => props(&self.doc, p),
                        _ => Vec::new(),
                    },
                }),
                _ => None,
            })
            .collect()
    }

    pub fn bounds(&self) -> Option<Bounds> {
        let tiles = self.tiles();
        let first = tiles.first()?;
        let mut b = Bounds {
            min_x: first.x,
            min_y: first.y,
            max_x: first.x,
            max_y: first.y,
        };
        for t in &tiles {
            b.min_x = b.min_x.min(t.x);
            b.min_y = b.min_y.min(t.y);
            b.max_x = b.max_x.max(t.x);
            b.max_y = b.max_y.max(t.y);
        }
        Some(b)
    }

    /// Levels this one links to (entities with a `level_name` prop), with the
    /// spawn location named on the far side.
    pub fn links(&self) -> Vec<(String, Option<String>)> {
        self.entities()
            .iter()
            .filter_map(|e| {
                let to = e.prop_str("level_name")?.to_string();
                Some((to, e.prop_str("spawn_location").map(str::to_string)))
            })
            .collect()
    }
}

fn field<'a>(doc: &Doc, t: &'a [Entry], name: &str) -> Option<&'a Value> {
    let k = doc.find_str(name)?;
    t.iter().find(|e| e.key == Key::Name(k)).map(|e| &e.value)
}

fn int(doc: &Doc, t: &[Entry], name: &str) -> Option<i32> {
    match field(doc, t, name) {
        Some(Value::Int(v)) => Some(*v),
        _ => None,
    }
}

fn string(doc: &Doc, t: &[Entry], name: &str) -> Option<String> {
    match field(doc, t, name) {
        Some(Value::Str(i)) => Some(doc.str(*i)),
        _ => None,
    }
}

fn props(doc: &Doc, t: &[Entry]) -> Vec<(String, Prop)> {
    t.iter()
        .map(|e| {
            let v = match &e.value {
                Value::Int(v) => Prop::Int(*v),
                Value::Float(bits) => Prop::Float(f32::from_bits(*bits)),
                Value::Str(i) => Prop::Str(doc.str(*i)),
                Value::Table(sub) => Prop::Table(props(doc, sub)),
            };
            (doc.key_name(e.key), v)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(doc: &mut Doc, v: &str) -> Value {
        Value::Str(doc.intern(v))
    }

    fn named(doc: &mut Doc, k: &str, v: Value) -> Entry {
        Entry::new(Key::Name(doc.intern(k)), v)
    }

    /// A tiny two-tile level with one stairs entity, built in memory.
    fn sample() -> Level {
        let mut doc = Doc {
            version: 1,
            strings: Vec::new(),
            len_widths: Vec::new(),
            root: Vec::new(),
        };
        let mut tiles = Vec::new();
        for (i, (x, y)) in [(0, 0), (3, 2)].into_iter().enumerate() {
            let def = s(&mut doc, "floor_a");
            let row = vec![
                named(&mut doc, "x", Value::Int(x)),
                named(&mut doc, "y", Value::Int(y)),
                named(&mut doc, "def", def),
                named(&mut doc, "dir", Value::Int(1)),
            ];
            tiles.push(Entry::new(Key::Index(i as u32), Value::Table(row)));
        }
        let to = s(&mut doc, "Other_Level");
        let spawn = s(&mut doc, "from_here");
        let props = vec![
            named(&mut doc, "level_name", to),
            named(&mut doc, "spawn_location", spawn),
        ];
        let def = s(&mut doc, "stairs_down");
        let ent = vec![
            named(&mut doc, "id", Value::Int(7)),
            named(&mut doc, "def", def),
            named(&mut doc, "x", Value::Int(3)),
            named(&mut doc, "y", Value::Int(2)),
            named(&mut doc, "dir", Value::Int(0)),
            named(&mut doc, "props", Value::Table(props)),
        ];
        let env = s(&mut doc, "dungeon");
        doc.root = vec![
            named(&mut doc, "env", env),
            named(&mut doc, "tiles", Value::Table(tiles)),
            named(&mut doc, "last_static_entity_id", Value::Int(7)),
            named(
                &mut doc,
                "entities",
                Value::Table(vec![Entry::new(Key::Index(0), Value::Table(ent))]),
            ),
        ];
        Level { doc }
    }

    #[test]
    fn reads_fields() {
        let l = sample();
        assert_eq!(l.env().as_deref(), Some("dungeon"));
        assert_eq!(l.tiles().len(), 2);
        assert_eq!(l.tiles()[1].def, "floor_a");
        assert_eq!(l.tiles()[1].brush_def, None);
        let b = l.bounds().unwrap();
        assert_eq!((b.width(), b.height()), (4, 3));
        let e = &l.entities()[0];
        assert_eq!((e.id, e.def.as_str(), e.x, e.y), (7, "stairs_down", 3, 2));
        assert_eq!(l.last_static_entity_id(), Some(7));
        assert_eq!(
            l.links(),
            vec![("Other_Level".to_string(), Some("from_here".to_string()))]
        );
    }

    #[test]
    fn round_trips() {
        let l = sample();
        let bytes = l.to_bytes();
        assert_eq!(Level::parse(&bytes).unwrap().to_bytes(), bytes);
    }

    #[test]
    fn rejects_non_levels() {
        let mut doc = Doc {
            version: 1,
            strings: Vec::new(),
            len_widths: Vec::new(),
            root: Vec::new(),
        };
        let v = s(&mut doc, "y");
        doc.root = vec![named(&mut doc, "x", v)];
        assert!(Level::parse(&doc.to_bytes()).is_err());
    }
}
