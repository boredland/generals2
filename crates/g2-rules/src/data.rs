//! The rules as data: the TOML files under `crates/g2-rules/data`, embedded in the binary and
//! parsed once at startup into the `Rules` the sim reads (`docs/RULES.md` describes them).
//! `G2_RULES_DIR` may name a folder of edited copies, read instead of the embedded ones.
//!
//! Nothing here reaches the sim as a float: a decimal such as `3.5` is read as the exact ratio
//! of two integers and converted the way the sim's own constants are (`Fx::from_ratio`, ticks
//! rounded down), so a value gives the same bits on every machine.

use std::collections::HashMap;
use std::fmt;
use std::ops::Range;
use std::path::Path;

use g2_sim::defs::{
    Ability, AbilityKind, Act, Arc, Armour, Aura, Blast, BuildingRole, Cargo, Class, Clip, CollectorSpec, Cost, Crew,
    DamageKind, Def, DefId, Deploy, Door, Effect, Faction, Field, Fitting, Gains, Garrison, General, GeneralId, Guard,
    HP_SCALE, Hangar, Horde, Jet, MAX_ABILITIES, Momentum, Origin, Outer, Plan, Power, PowerKind, Residue, Resists,
    Rules, Science, ScienceId, Shell, Spares, Spin, StatusEffect, StatusKind, StrikesBack, Taps, Targets, Teams,
    Turret, Unasked, Upgrade, UpgradeId, Veterancy, Weapon,
};
use g2_sim::{Angle, Fx, TICKS_PER_SECOND};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

/// Every rules file with its embedded text, in the order they are read.
pub const FILES: [(&str, &str); 9] = [
    ("armour.toml", include_str!("../data/armour.toml")),
    ("weapons.toml", include_str!("../data/weapons.toml")),
    ("abilities.toml", include_str!("../data/abilities.toml")),
    ("buildings.toml", include_str!("../data/buildings.toml")),
    ("units.toml", include_str!("../data/units.toml")),
    ("powers.toml", include_str!("../data/powers.toml")),
    ("upgrades.toml", include_str!("../data/upgrades.toml")),
    ("generals.toml", include_str!("../data/generals.toml")),
    ("opponent.toml", include_str!("../data/opponent.toml")),
];

/// What is wrong with a rules file, and where: `units.toml:212: eu_ranger.hp: expected a
/// number`. `line` is 0 for a problem with no one place (an id missing from every file).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadError {
    pub file: String,
    pub line: usize,
    pub field: String,
    pub message: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: ", self.file, self.line)?;
        if !self.field.is_empty() {
            write!(f, "{}: ", self.field)?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for LoadError {}

type Res<T> = Result<T, LoadError>;

/// The embedded files, or, for each one `dir` holds, its copy there.
pub fn load(dir: Option<&Path>) -> Res<Rules> {
    parse(from_dir(FILES, dir)?)
}

type Files = [(&'static str, &'static str); 9];

/// `files`, each one `dir` holds replaced by its copy there.
fn from_dir(mut files: Files, dir: Option<&Path>) -> Res<Files> {
    if let Some(dir) = dir {
        for (name, text) in &mut files {
            let path = dir.join(*name);
            match std::fs::read_to_string(&path) {
                // Leaked: the rules live as long as the program and borrow their names from it.
                Ok(s) => {
                    *name = Box::leak(path.display().to_string().into_boxed_str());
                    *text = Box::leak(s.into_boxed_str());
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(LoadError {
                        file: path.display().to_string(),
                        line: 0,
                        field: String::new(),
                        message: e.to_string(),
                    });
                }
            }
        }
    }
    Ok(files)
}

/// The rules from `files`, named and ordered as `FILES`.
pub fn parse(files: Files) -> Res<Rules> {
    let files = files.map(|(name, text)| File { name, text });
    let mut docs = Vec::with_capacity(files.len());
    for f in files {
        docs.push(f.parse()?);
    }
    let [armour, weapons, abilities, buildings, units, powers, upgrades, generals, opponent] = files;
    let [d_armour, d_weapons, d_abilities, d_buildings, d_units, d_powers, d_upgrades, d_generals, d_opponent] =
        &docs[..]
    else {
        unreachable!("nine files")
    };

    // Ids first, so an entry may name one defined after it, in any file.
    let mut def_list = keyed(list(buildings, d_buildings, "building", &[])?)?;
    let first_unit = def_list.len();
    def_list.extend(keyed(list(units, d_units, "unit", &["ranks"])?)?);
    let def_list = ordered(def_list, crate::ids::KEYS, "buildings.toml, units.toml")?;
    let upgrade_list =
        ordered(keyed(list(upgrades, d_upgrades, "upgrade", &[])?)?, crate::upgrades::KEYS, upgrades.name)?;
    let general_list =
        ordered(keyed(list(generals, d_generals, "general", &[])?)?, crate::generals::KEYS, generals.name)?;
    let mut ids = Ids {
        defs: index(&def_list, DefId),
        upgrades: index(&upgrade_list, UpgradeId),
        weapons: HashMap::new(),
        abilities: HashMap::new(),
        resists: armour_tables(armour, d_armour)?,
        gains: ranks(units, d_units)?,
        sciences: HashMap::new(),
        generals: index(&general_list, GeneralId),
    };
    for (key, v) in named(weapons, d_weapons) {
        let w = weapon_table(v.table()?, &ids)?;
        ids.weapons.insert(key, w);
    }
    for (key, v) in named(abilities, d_abilities) {
        ids.abilities.insert(key, ability(v.table()?, &ids)?);
    }

    let science_list =
        ordered(keyed(list(powers, d_powers, "science", &["support", "ranks"])?)?, &NO_KEYS, powers.name)?;
    ids.sciences = index(&science_list, ScienceId);
    let match_ranks = match d_powers.get("ranks") {
        Some(v) => {
            let list = Val { file: powers, path: "ranks".to_owned(), v }.array()?;
            list.iter().map(|r| r.ints().map(|[skill, points]| (skill, points))).collect::<Res<Vec<(u32, u32)>>>()?
        }
        None => Vec::new(),
    };

    let mut def_list = def_list;
    // Those fitted out from another (`like`) have what that has, but for what they say themselves.
    let whole: HashMap<_, _> = def_list.iter().map(|o| (o.id, (o.pos >= first_unit, o.entry.fields.clone()))).collect();
    let mut likes = Vec::with_capacity(def_list.len());
    for o in &mut def_list {
        let Some(v) = o.entry.take("like") else {
            likes.push(None);
            continue;
        };
        let base = v.str()?;
        let (unit, fields) = whole.get(base).ok_or_else(|| v.err(format!("no unit or building {base:?}")))?;
        if *unit != (o.pos >= first_unit) || fields.iter().any(|(k, _)| *k == "like") {
            return Err(v.err("must be of the same kind, and not like another itself"));
        }
        o.entry.fill(fields)?;
        likes.push(Some(ids.defs[base]));
    }
    let mut defs = Vec::with_capacity(def_list.len());
    let mut bases = Vec::with_capacity(def_list.len());
    for (o, like) in def_list.into_iter().zip(likes) {
        bases.push((o.id, o.pos >= first_unit, o.entry.fields.clone()));
        defs.push(Def { like, ..def(o.entry, &ids, o.pos >= first_unit)? });
    }
    let upgrades = upgrade_list.into_iter().map(|o| upgrade(o.entry, &ids)).collect::<Res<Vec<_>>>()?;
    // Their own versions of their side's defs come after all of those, so a def keeps its id
    // whatever a general does.
    let generals =
        general_list.into_iter().map(|o| general(o.entry, &ids, &bases, &mut defs)).collect::<Res<Vec<_>>>()?;
    let sciences = science_list.into_iter().map(|o| science(o.entry, &ids)).collect::<Res<Vec<_>>>()?;
    let support = list(powers, d_powers, "support", &["science", "ranks"])?
        .into_iter()
        .map(|mut e| Ok((e.need("faction", Val::faction)?, power(e, &ids)?)))
        .collect::<Res<Vec<_>>>()?;

    let easy = list(opponent, d_opponent, "easy", &[])?
        .into_iter()
        .map(|e| easy_teams(e, &ids, &defs, &generals))
        .collect::<Res<Vec<_>>>()?;

    Ok(Rules {
        defs: leak(defs),
        generals: leak(generals),
        upgrades: leak(upgrades),
        support: leak(support),
        sciences: leak(sciences),
        ranks: leak(match_ranks),
        easy: leak(easy),
        missions: &crate::missions::MISSIONS,
    })
}

/// What every unit's ranks bring.
fn ranks(file: File, doc: &DeTable<'static>) -> Res<Gains> {
    let v = doc.get("ranks").ok_or_else(|| file.err(&(0..0), "ranks", "missing"))?;
    let mut t = Val { file, path: "ranks".to_owned(), v }.table()?;
    let gains = Gains {
        health: t.need("health", |v| v.ints())?,
        damage: t.need("damage", |v| v.ints())?,
        rate: t.need("rate", |v| v.ints())?,
        heal: t.need("heal", Val::points)?,
    };
    t.done()?;
    Ok(gains)
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    if v.is_empty() { &[] } else { Box::leak(v.into_boxed_slice()) }
}

#[derive(Clone, Copy)]
struct File {
    name: &'static str,
    text: &'static str,
}

/// How many of a file's units of distance make one of the sim's: a Zero Hour rifle reaches 100 and
/// its tanks are 30 long, where this game's units are drawn for 25 and 7.
const PER_UNIT: i64 = 4;

impl File {
    fn err(&self, span: &Range<usize>, field: &str, message: impl Into<String>) -> LoadError {
        let line = self.text.get(..span.start).map_or(0, |s| s.matches('\n').count() + 1);
        LoadError { file: self.name.to_owned(), line, field: field.to_owned(), message: message.into() }
    }

    fn parse(self) -> Res<DeTable<'static>> {
        DeTable::parse(self.text)
            .map(Spanned::into_inner)
            .map_err(|e| self.err(&e.span().unwrap_or(0..0), "", e.message()))
    }
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() { key.to_owned() } else { format!("{path}.{key}") }
}

/// One value of a file, with where it came from for errors.
struct Val<'a> {
    file: File,
    path: String,
    v: &'a Spanned<DeValue<'static>>,
}

impl<'a> Val<'a> {
    fn err(&self, message: impl Into<String>) -> LoadError {
        self.file.err(&self.v.span(), &self.path, message)
    }

    fn int<T: TryFrom<i64>>(&self) -> Res<T> {
        match self.v.get_ref() {
            DeValue::Integer(i) => i64::from_str_radix(i.as_str(), i.radix())
                .ok()
                .and_then(|n| T::try_from(n).ok())
                .ok_or_else(|| self.err(format!("{} is out of range here", i.as_str()))),
            _ => Err(self.err("expected a whole number")),
        }
    }

    fn ints<T: TryFrom<i64> + Copy + Default, const N: usize>(&self) -> Res<[T; N]> {
        let items = self.array()?;
        if items.len() != N {
            return Err(self.err(format!("expected {N} numbers")));
        }
        let mut out = [T::default(); N];
        for (o, v) in out.iter_mut().zip(&items) {
            *o = v.int()?;
        }
        Ok(out)
    }

    fn bool(&self) -> Res<bool> {
        match self.v.get_ref() {
            DeValue::Boolean(b) => Ok(*b),
            _ => Err(self.err("expected true or false")),
        }
    }

    fn str(&self) -> Res<&'static str> {
        match self.v.get_ref() {
            DeValue::String(std::borrow::Cow::Borrowed(s)) => Ok(s),
            DeValue::String(std::borrow::Cow::Owned(s)) => Ok(Box::leak(s.clone().into_boxed_str())),
            _ => Err(self.err("expected a string")),
        }
    }

    /// A whole number or a plain decimal (`3`, `3.5`), as the exact ratio `(n, d)`.
    fn ratio(&self) -> Res<(i64, i64)> {
        let bad = || self.err("expected a number such as 3 or 3.5");
        match self.v.get_ref() {
            DeValue::Integer(_) => Ok((self.int()?, 1)),
            DeValue::Float(f) => decimal(f.as_str()).ok_or_else(bad),
            _ => Err(bad()),
        }
    }

    /// Hit points or damage, in the sim's points (`HP_SCALE`).
    fn points(&self) -> Res<i32> {
        let (n, d) = self.ratio()?;
        let n = n.checked_mul(HP_SCALE as i64).ok_or_else(|| self.err("too large"))?;
        if n % d != 0 {
            return Err(self.err("finer than a hundredth"));
        }
        i32::try_from(n / d).map_err(|_| self.err("too large"))
    }

    /// World units.
    fn dist(&self) -> Res<Fx> {
        let (n, d) = self.ratio()?;
        if n.unsigned_abs() >= 1 << 40 {
            return Err(self.err("too large"));
        }
        Ok(Fx::from_ratio(n, d * PER_UNIT))
    }

    /// World units per second, stored per tick.
    fn speed(&self) -> Res<Fx> {
        let (n, d) = self.ratio()?;
        if n.unsigned_abs() >= 1 << 40 {
            return Err(self.err("too large"));
        }
        Ok(Fx::from_ratio(n, d * PER_UNIT * TICKS_PER_SECOND as i64))
    }

    /// How much a second its speed changes, stored per tick a tick.
    fn gain(&self) -> Res<Fx> {
        let ticks = TICKS_PER_SECOND as i64;
        let (n, d) = self.ratio()?;
        if n.unsigned_abs() >= 1 << 40 {
            return Err(self.err("too large"));
        }
        Ok(Fx::from_ratio(n, d * PER_UNIT * ticks * ticks))
    }

    /// Seconds (`2`, `6.27`, rounded up to a whole tick), or ticks as `"1 tick"`, `"4 ticks"`.
    fn time(&self) -> Res<u32> {
        if let DeValue::String(s) = self.v.get_ref() {
            return s
                .strip_suffix(" ticks")
                .or_else(|| s.strip_suffix(" tick"))
                .and_then(|n| n.parse().ok())
                .ok_or_else(|| self.err("expected seconds, or a count of ticks such as \"4 ticks\""));
        }
        let (n, d) = self.ratio()?;
        n.checked_mul(TICKS_PER_SECOND as i64)
            .and_then(|t| u32::try_from((t + d - 1) / d).ok())
            .ok_or_else(|| self.err("out of range"))
    }

    fn array(&self) -> Res<Vec<Val<'a>>> {
        match self.v.get_ref() {
            DeValue::Array(a) => Ok(a
                .iter()
                .enumerate()
                .map(|(i, v)| Val { file: self.file, path: format!("{}[{i}]", self.path), v })
                .collect()),
            _ => Err(self.err("expected a list")),
        }
    }

    fn table(&self) -> Res<Entry<'a>> {
        match self.v.get_ref() {
            DeValue::Table(t) => Ok(Entry::new(self.file, self.path.clone(), self.v.span(), t)),
            _ => Err(self.err("expected a table")),
        }
    }

    fn pick<T: Copy>(&self, options: &[(&str, T)]) -> Res<T> {
        let s = self.str()?;
        options.iter().find(|(k, _)| *k == s).map(|&(_, t)| t).ok_or_else(|| {
            let names: Vec<_> = options.iter().map(|(k, _)| *k).collect();
            self.err(format!("unknown {s:?}; expected one of {}", names.join(", ")))
        })
    }

    fn faction(&self) -> Res<Faction> {
        self.pick(&[("eu", Faction::Eu), ("apa", Faction::Apa), ("gla", Faction::Gla), ("aoc", Faction::Aoc)])
    }

    fn armour(&self) -> Res<Armour> {
        self.pick(&[
            ("infantry", Armour::Infantry),
            ("light", Armour::Light),
            ("heavy", Armour::Heavy),
            ("structure", Armour::Structure),
        ])
    }

    fn kind(&self) -> Res<DamageKind> {
        self.pick(&KINDS)
    }

    fn status(&self) -> Res<StatusKind> {
        self.pick(&[("damage", StatusKind::Damage), ("stun", StatusKind::Stun), ("marked", StatusKind::Marked)])
    }

    fn lookup<T: Copy>(&self, map: &HashMap<&str, T>, what: &str) -> Res<T> {
        let s = self.str()?;
        map.get(s).copied().ok_or_else(|| self.err(format!("no {what} {s:?}")))
    }

    fn def(&self, ids: &Ids) -> Res<DefId> {
        self.lookup(&ids.defs, "unit or building")
    }

    fn science(&self, ids: &Ids) -> Res<ScienceId> {
        self.lookup(&ids.sciences, "science")
    }

    fn generals(&self, ids: &Ids) -> Res<&'static [GeneralId]> {
        Ok(leak(self.array()?.iter().map(|v| v.lookup(&ids.generals, "general")).collect::<Res<_>>()?))
    }

    fn upgrade(&self, ids: &Ids) -> Res<UpgradeId> {
        self.lookup(&ids.upgrades, "upgrade")
    }

    fn defs(&self, ids: &Ids) -> Res<&'static [DefId]> {
        Ok(leak(self.array()?.iter().map(|v| v.def(ids)).collect::<Res<_>>()?))
    }
}

/// `-?digits(.digits)?` as `(n, 10^k)`; `None` for anything else (exponents, inf, nan).
fn decimal(s: &str) -> Option<(i64, i64)> {
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    if !digits(int) || !(frac.is_empty() || digits(frac)) || frac.len() > 9 {
        return None;
    }
    let den = 10_i64.pow(frac.len() as u32);
    let n = int.parse::<i64>().ok()?.checked_mul(den)?.checked_add(if frac.is_empty() {
        0
    } else {
        frac.parse().ok()?
    })?;
    Some((if neg { -n } else { n }, den))
}

/// A table's fields; each read takes one, and `done` rejects any left (a misspelt field).
struct Entry<'a> {
    file: File,
    path: String,
    span: Range<usize>,
    fields: Vec<(&'a str, &'a Spanned<DeValue<'static>>)>,
}

impl<'a> Entry<'a> {
    fn new(file: File, path: String, span: Range<usize>, t: &'a DeTable<'static>) -> Self {
        Entry { file, path, span, fields: t.iter().map(|(k, v)| (k.get_ref().as_ref(), v)).collect() }
    }

    fn take(&mut self, key: &str) -> Option<Val<'a>> {
        let i = self.fields.iter().position(|(k, _)| *k == key)?;
        let (_, v) = self.fields.remove(i);
        Some(Val { file: self.file, path: join(&self.path, key), v })
    }

    fn get<T>(&mut self, key: &str, read: impl FnOnce(&Val<'a>) -> Res<T>) -> Res<Option<T>> {
        self.take(key).map(|v| read(&v)).transpose()
    }

    fn need<T>(&mut self, key: &str, read: impl FnOnce(&Val<'a>) -> Res<T>) -> Res<T> {
        match self.take(key) {
            Some(v) => read(&v),
            None => Err(self.file.err(&self.span, &join(&self.path, key), "missing")),
        }
    }

    fn or<T>(&mut self, key: &str, default: T, read: impl FnOnce(&Val<'a>) -> Res<T>) -> Res<T> {
        Ok(self.get(key, read)?.unwrap_or(default))
    }

    /// Adds those of `base` that this one neither has itself nor names in its `drop`.
    fn fill(&mut self, base: &Fields<'a>) -> Res<()> {
        let dropped = self.or("drop", Vec::new(), |v| v.array()?.iter().map(Val::str).collect())?;
        for (name, value) in base {
            if !dropped.contains(name) && !self.fields.iter().any(|(k, _)| k == name) {
                self.fields.push((name, value));
            }
        }
        Ok(())
    }

    fn err(&self, message: impl Into<String>) -> LoadError {
        self.file.err(&self.span, &self.path, message)
    }

    fn done(self) -> Res<()> {
        match self.fields.first() {
            Some((k, v)) => Err(self.file.err(&v.span(), &join(&self.path, k), "unknown field")),
            None => Ok(()),
        }
    }
}

/// The `[[array]]` entries of a file; any other top-level key but `extra` is refused.
fn list<'a>(file: File, doc: &'a DeTable<'static>, array: &str, extra: &[&str]) -> Res<Vec<Entry<'a>>> {
    let mut out = Vec::new();
    for (k, v) in doc.iter() {
        let key: &str = k.get_ref();
        let val = Val { file, path: key.to_owned(), v };
        if key == array {
            for (i, item) in val.array()?.iter().enumerate() {
                let mut e = item.table()?;
                e.path = format!("{array}[{i}]");
                out.push(e);
            }
        } else if !extra.contains(&key) {
            return Err(val.err(format!("unknown section; this file holds [[{array}]] entries")));
        }
    }
    Ok(out)
}

/// Each entry with its `id`, which then names it in errors.
fn keyed(list: Vec<Entry>) -> Res<Vec<(&'static str, Entry)>> {
    list.into_iter()
        .map(|mut e| {
            let id = e.need("id", Val::str)?;
            e.path = id.to_owned();
            Ok((id, e))
        })
        .collect()
}

/// The tables of a file keyed by name (`[rifles]`).
fn named<'a>(file: File, doc: &'a DeTable<'static>) -> impl Iterator<Item = (&'static str, Val<'a>)> {
    doc.iter().map(move |(k, v)| {
        let key: &'static str = match k.get_ref() {
            std::borrow::Cow::Borrowed(s) => s,
            std::borrow::Cow::Owned(s) => Box::leak(s.clone().into_boxed_str()),
        };
        (key, Val { file, path: key.to_owned(), v })
    })
}

struct Ordered<'a> {
    id: &'static str,
    /// Where it was read, across the files of its kind.
    pos: usize,
    entry: Entry<'a>,
}

/// The entries in id order: those `keys` names (the constants code uses) at their ids, every
/// other after them in the order read.
fn ordered<'a, T>(list: Vec<(&'static str, Entry<'a>)>, keys: &[(&str, T)], files: &str) -> Res<Vec<Ordered<'a>>> {
    for (i, (id, e)) in list.iter().enumerate() {
        if list[..i].iter().any(|(other, _)| other == id) {
            return Err(e.err(format!("{id:?} is defined twice")));
        }
    }
    let mut slots: Vec<Option<Ordered>> =
        list.into_iter().enumerate().map(|(pos, (id, entry))| Some(Ordered { id, pos, entry })).collect();
    let mut out = Vec::with_capacity(slots.len());
    for (name, _) in keys {
        let id = name.to_ascii_lowercase();
        let Some(slot) = slots.iter_mut().find(|s| s.as_ref().is_some_and(|o| o.id == id)) else {
            return Err(LoadError {
                file: files.to_owned(),
                line: 0,
                field: id,
                message: "missing: the game refers to it by this id".to_owned(),
            });
        };
        out.extend(slot.take());
    }
    out.extend(slots.into_iter().flatten());
    Ok(out)
}

fn index<T>(list: &[Ordered], make: impl Fn(u16) -> T) -> HashMap<&'static str, T> {
    list.iter().enumerate().map(|(i, o)| (o.id, make(i as u16))).collect()
}

/// The damage kinds by the names the files use, in `DamageKind::ALL`'s order.
const KINDS: [(&str, DamageKind); DamageKind::ALL.len()] = [
    ("small_arms", DamageKind::SmallArms),
    ("gatling", DamageKind::Gatling),
    ("vulcan", DamageKind::Vulcan),
    ("armour_piercing", DamageKind::ArmourPiercing),
    ("infantry_missile", DamageKind::InfantryMissile),
    ("jet_missile", DamageKind::JetMissile),
    ("stealth_jet_missile", DamageKind::StealthJetMissile),
    ("explosion", DamageKind::Explosion),
    ("bomb", DamageKind::Bomb),
    ("flame", DamageKind::Flame),
    ("poison", DamageKind::Poison),
    ("radiation", DamageKind::Radiation),
    ("microwave", DamageKind::Microwave),
    ("sniper", DamageKind::Sniper),
    ("laser", DamageKind::Laser),
    ("particle_beam", DamageKind::ParticleBeam),
    ("melee", DamageKind::Melee),
    ("crush", DamageKind::Crush),
    ("mine", DamageKind::Mine),
    ("stun", DamageKind::Stun),
    ("subdual_vehicle", DamageKind::SubdualVehicle),
    ("subdual_building", DamageKind::SubdualBuilding),
    ("molotov", DamageKind::Molotov),
];

/// The armour tables: by name, the percentage of each damage kind taken. `default` stands for
/// every kind not listed (100 without it).
fn armour_tables(file: File, doc: &DeTable<'static>) -> Res<HashMap<&'static str, &'static Resists>> {
    let mut out = HashMap::new();
    for (key, v) in named(file, doc) {
        let mut t = v.table()?;
        let mut table = [t.or("default", 100, percent)?; DamageKind::ALL.len()];
        for (name, kind) in KINDS {
            match t.get(name, percent)? {
                Some(p) => table[kind as usize] = p,
                // Interference only bothers what a table says it does.
                None if kind.subdues() => table[kind as usize] = 0,
                None => {}
            }
        }
        t.done()?;
        out.insert(key, &*Box::leak(Box::new(table)));
    }
    Ok(out)
}

/// 0 or more, in percent.
fn percent(v: &Val) -> Res<i32> {
    let p = v.int()?;
    if (0..=1000).contains(&p) { Ok(p) } else { Err(v.err("expected 0-1000")) }
}

struct Ids {
    defs: HashMap<&'static str, DefId>,
    upgrades: HashMap<&'static str, UpgradeId>,
    weapons: HashMap<&'static str, Weapon>,
    abilities: HashMap<&'static str, Ability>,
    resists: HashMap<&'static str, &'static Resists>,
    /// What ranks bring, the same for every unit.
    gains: Gains,
    sciences: HashMap<&'static str, ScienceId>,
    generals: HashMap<&'static str, GeneralId>,
}

/// For entries no code refers to by a constant.
const NO_KEYS: [(&str, ()); 0] = [];

/// A weapon: a name from `weapons.toml`, or a table.
fn weapon(v: &Val, ids: &Ids) -> Res<Weapon> {
    match v.v.get_ref() {
        DeValue::String(_) => v.lookup(&ids.weapons, "weapon"),
        _ => weapon_table(v.table()?, ids),
    }
}

fn weapon_table(mut t: Entry, ids: &Ids) -> Res<Weapon> {
    let flown = t.get("speed", flown)?;
    let w = Weapon {
        damage: t.need("damage", Val::points)?,
        range: t.need("range", Val::dist)?,
        cooldown_ticks: t.need("cooldown", Val::time)?,
        shell: t.get("shell", |v| {
            let mut s = v.table()?;
            let shell = Shell {
                radius: s.need("radius", Val::dist)?,
                speed: s.need("speed", Val::speed)?,
                slow: s.get("slow", Val::speed)?,
                arc: s.get("arc", arc)?,
                residue: s.get("cloud", residue)?,
            };
            s.done()?;
            Ok(shell)
        })?,
        speed: flown.map(|f| f.0),
        thrust: flown.and_then(|f| f.1),
        targets: t.or("targets", Targets::Ground, |v| {
            v.pick(&[("ground", Targets::Ground), ("air", Targets::Air), ("both", Targets::Both)])
        })?,
        suicidal: t.or("suicidal", false, Val::bool)?,
        splash: t.or("splash", Fx::ZERO, Val::dist)?,
        kind: t.need("kind", Val::kind)?,
        air_range: t.get("air_range", Val::dist)?,
        outer: t.get("outer", outer)?,
        clip: t.get("clip", |v| {
            let mut c = v.table()?;
            let clip = Clip { shots: c.need("shots", Val::int)?, reload_ticks: c.need("reload", Val::time)? };
            c.done()?;
            Ok(clip)
        })?,
        spin: t.get("spin", spin)?,
        min_range: t.or("min_range", Fx::ZERO, Val::dist)?,
        missile: t.or("missile", false, Val::bool)?,
        mark: t.get("mark", status_effect)?,
        jolt: t.or("jolt", 0, Val::time)?,
        residue: t.get("cloud", residue)?,
        scatter: t.or("scatter", Fx::ZERO, Val::dist)?,
        scatter_infantry: t.or("scatter_infantry", Fx::ZERO, Val::dist)?,
        aim_ticks: t.or("aim", 0, Val::time)?,
        spares: t.or("spares", Spares::Nobody, spares)?,
        air_damage: t.get("air_damage", Val::points)?,
        clears: t.get("clears", Val::dist)?,
        jolt_radius: t.or("jolt_radius", Fx::ZERO, Val::dist)?,
        neutron: t.or("neutron", Fx::ZERO, Val::dist)?,
        sends: t.get("sends", |v| v.def(ids))?,
        rams: t.or("rams", false, Val::bool)?,
    };
    t.done()?;
    Ok(w)
}

/// A shot's speed: one figure, or a rocket's `{ from, to, gain }`.
#[allow(clippy::type_complexity)]
fn flown(v: &Val) -> Res<(Fx, Option<(Fx, Fx)>)> {
    let Ok(mut t) = v.table() else { return Ok((v.speed()?, None)) };
    let (from, to) = (t.need("from", Val::speed)?, t.need("to", Val::speed)?);
    let gain = t.need("gain", Val::speed)? / Fx::from_int(TICKS_PER_SECOND as i64);
    if from >= to || gain <= Fx::ZERO {
        return Err(t.err("a rocket gets faster"));
    }
    t.done()?;
    Ok((to, Some((from, gain))))
}

/// The curve a shell flies.
fn arc(v: &Val) -> Res<Arc> {
    let mut t = v.table()?;
    let heights: [i64; 2] = t.need("heights", Val::ints)?;
    let percent = t.need("percent", Val::ints)?;
    t.done()?;
    Ok(Arc { heights: heights.map(|h| Fx::from_ratio(h, PER_UNIT)), percent })
}

/// How a gun speeds up as it keeps firing.
fn spin(v: &Val) -> Res<Spin> {
    let mut t = v.table()?;
    let after: [u32; 2] = t.need("after", Val::ints)?;
    let percent: [i32; 2] = t.need("percent", Val::ints)?;
    if after[0] == 0 || after[0] >= after[1] {
        return Err(t.err("a spin's second step comes after its first"));
    }
    let coast_ticks = t.need("coast", Val::time)?;
    t.done()?;
    Ok(Spin { steps: [(after[0], percent[0]), (after[1], percent[1])], coast_ticks })
}

fn spares(v: &Val) -> Res<Spares> {
    v.pick(&[("nobody", Spares::Nobody), ("kin", Spares::Kin), ("side", Spares::Side)])
}

/// The weaker outer part of a blast.
fn outer(v: &Val) -> Res<Outer> {
    let mut t = v.table()?;
    let o = Outer {
        damage: t.need("damage", Val::points)?,
        radius: t.need("radius", Val::dist)?,
        fades: t.or("fades", false, Val::bool)?,
    };
    t.done()?;
    Ok(o)
}

fn blast(v: &Val) -> Res<Blast> {
    let mut t = v.table()?;
    let mut b = Blast {
        damage: t.need("damage", Val::points)?,
        radius: t.need("radius", Val::dist)?,
        kind: t.need("kind", Val::kind)?,
        outer: t.get("outer", outer)?,
        cloud_radius: Fx::ZERO,
        cloud_damage: 0,
        cloud_ticks: 0,
        cloud_kind: DamageKind::Poison,
        spares: t.or("spares", Spares::Nobody, spares)?,
    };
    if let Some((radius, damage, ticks, kind)) = t.get("cloud", cloud)? {
        (b.cloud_radius, b.cloud_damage, b.cloud_ticks, b.cloud_kind) = (radius, damage, ticks, kind);
    }
    t.done()?;
    Ok(b)
}

/// A lingering cloud: its radius, damage a second, how long it lasts and what it harms with.
fn cloud(v: &Val) -> Res<(Fx, i32, u32, DamageKind)> {
    let mut t = v.table()?;
    let c = (
        t.need("radius", Val::dist)?,
        t.need("damage", Val::points)?,
        t.need("duration", Val::time)?,
        t.need("kind", Val::kind)?,
    );
    t.done()?;
    Ok(c)
}

fn residue(v: &Val) -> Res<Residue> {
    let (radius, damage, ticks, kind) = cloud(v)?;
    Ok(Residue { radius, damage, ticks, kind })
}

fn status_effect(v: &Val) -> Res<StatusEffect> {
    let mut t = v.table()?;
    let s = StatusEffect {
        kind: t.need("status", Val::status)?,
        percent: t.or("percent", 0, Val::int)?,
        ticks: t.need("duration", Val::time)?,
    };
    t.done()?;
    Ok(s)
}

/// Up to two `{ status, percent }` entries.
fn statuses(v: &Val) -> Res<[Option<(StatusKind, i32)>; 2]> {
    let items = v.array()?;
    if items.len() > 2 {
        return Err(v.err("at most two statuses"));
    }
    let mut out = [None; 2];
    for (o, item) in out.iter_mut().zip(&items) {
        let mut t = item.table()?;
        *o = Some((t.need("status", Val::status)?, t.or("percent", 0, Val::int)?));
        t.done()?;
    }
    Ok(out)
}

/// An area effect's fields, read from `t` (a power's own table, or an ability's `field`).
fn field(t: &mut Entry) -> Res<Field> {
    Ok(Field {
        radius: t.need("radius", Val::dist)?,
        delay_ticks: t.or("delay", 0, Val::time)?,
        hp: t.or("hp", 0, Val::points)?,
        ticks: t.or("duration", 0, Val::time)?,
        allies: t.or("allies", [None; 2], statuses)?,
        enemies: t.or("enemies", [None; 2], statuses)?,
        vehicles: t.or("vehicles", false, Val::bool)?,
        emp: t.or("emp", false, Val::bool)?,
    })
}

fn ability(mut t: Entry, ids: &Ids) -> Res<Ability> {
    let name = t.need("name", Val::str)?;
    let cooldown_ticks = t.need("cooldown", Val::time)?;
    let kind = t.need("kind", |v| {
        v.pick(&[
            ("detonate", 0),
            ("touch_off", 1),
            ("act", 2),
            ("earn", 3),
            ("switch", 4),
            ("refit", 5),
            ("drone", 6),
            ("scan", 7),
            ("clear", 8),
            ("plan", 9),
            ("salvo", 10),
            ("spy", 11),
            ("fit", 12),
            ("lay", 13),
        ])
    })?;
    let kind = match kind {
        0 => AbilityKind::Detonate { blast: t.get("blast", blast)? },
        1 => AbilityKind::TouchOff,
        2 => AbilityKind::Act {
            range: t.need("range", Val::dist)?,
            ticks: t.or("takes", 0, Val::time)?,
            act: t.need("act", act)?,
        },
        3 => AbilityKind::Earn {
            ticks: t.need("takes", Val::time)?,
            credits: t.need("credits", |v| match v.v.get_ref() {
                DeValue::Array(_) => v.ints(),
                _ => Ok([v.int()?; 4]),
            })?,
            every: t.need("every", Val::time)?,
        },
        4 => AbilityKind::Switch,
        5 => AbilityKind::Refit {
            into: t.need("into", |v| v.def(ids))?,
            credits: t.need("cost", Val::int)?,
            ticks: t.need("takes", Val::time)?,
        },
        6 => AbilityKind::Drone {
            drone: t.need("drone", |v| v.def(ids))?,
            credits: t.need("cost", Val::int)?,
            ticks: t.need("takes", Val::time)?,
        },
        7 => AbilityKind::Scan { radius: t.need("radius", Val::dist)?, ticks: t.need("lasts", Val::time)? },
        8 => AbilityKind::Clear { radius: t.need("radius", Val::dist)?, ticks: t.need("takes", Val::time)? },
        9 => AbilityKind::Plan(t.need("plan", |v| {
            v.pick(&[("bombardment", Plan::Bombardment), ("hold", Plan::Hold), ("search", Plan::Search)])
        })?),
        13 => AbilityKind::Lay {
            range: t.need("range", Val::dist)?,
            count: t.need("mines", Val::int)?,
            spread: t.need("spread", Val::dist)?,
            trip: t.need("trip", Val::dist)?,
            blast: t.need("blast", blast)?,
        },
        11 => AbilityKind::Spy { ticks: t.need("lasts", Val::time)? },
        12 => AbilityKind::Fit {
            what: match t.need("fitting", |v| v.pick(&[("rods", 0), ("netting", 1), ("mines", 2)]))? {
                0 => Fitting::Rods { power: t.need("power", Val::int)? },
                1 => Fitting::Netting,
                _ => Fitting::Mines { better: t.need("better", |v| v.upgrade(ids))? },
            },
            credits: t.need("cost", Val::int)?,
            ticks: t.need("takes", Val::time)?,
        },
        _ => AbilityKind::Salvo {
            range: t.need("range", Val::dist)?,
            count: t.or("count", 1, Val::int)?,
            every_ticks: t.or("every", 0, Val::time)?,
            spread: t.or("spread", Fx::ZERO, Val::dist)?,
            speed: t.need("speed", Val::speed)?,
            blast: t.need("blast", blast)?,
        },
    };
    let needs = t.get("needs", |v| v.upgrade(ids))?;
    t.done()?;
    Ok(Ability { name, kind, cooldown_ticks, needs })
}

/// What an "act" ability does to its target.
fn act(v: &Val) -> Res<Act> {
    let mut t = v.table()?;
    let what = t.need("do", |v| {
        v.pick(&[
            ("capture", 0),
            ("disable_building", 1),
            ("disable_vehicle", 2),
            ("steal", 3),
            ("hijack", 4),
            ("unman", 5),
            ("sabotage", 6),
            ("charge", 7),
            ("knife", 8),
            ("disguise", 9),
            ("storm", 10),
            ("rig", 11),
            ("trap", 12),
            ("bug", 13),
            ("tow", 14),
        ])
    })?;
    let a = match what {
        0 => Act::Capture,
        1 | 2 => Act::Disable {
            ticks: t.need("lasts", Val::time)?,
            vehicle: what == 2,
            hold: t.or("hold", false, Val::bool)?,
        },
        3 => Act::Steal { credits: t.need("credits", Val::int)? },
        4 => Act::Hijack,
        5 => Act::Unman,
        6 => Act::Sabotage { ticks: t.need("lasts", Val::time)?, credits: t.need("credits", Val::int)? },
        8 => Act::Knife { damage: t.need("damage", Val::points)? },
        9 => Act::Disguise,
        10 => Act::Storm,
        11 => Act::Rig { blast: t.need("blast", blast)? },
        13 => Act::Bug { ticks: t.need("lasts", Val::time)? },
        14 => Act::Tow,
        12 => Act::Trap { blast: t.need("blast", blast)? },
        _ => Act::Charge { fuse: t.get("fuse", Val::time)?, blast: t.need("blast", blast)? },
    };
    t.done()?;
    Ok(a)
}

fn power(mut t: Entry, ids: &Ids) -> Res<Power> {
    let name = t.need("name", Val::str)?;
    let cooldown_ticks = t.need("recharge", Val::time)?;
    let science = t.get("science", |v| v.science(ids))?;
    let generals = t.or("generals", &[][..], |v| v.generals(ids))?;
    let first_ticks = t.or("first", if science.is_some() { 0 } else { cooldown_ticks }, Val::time)?;
    let blind = t.or("blind", false, Val::bool)?;
    let requires = t.get("requires", |v| v.def(ids))?;
    let levels = t.or("levels", &[][..], |v| {
        let level = |v: &Val| {
            let mut l = v.table()?;
            let level = (l.need("science", |v| v.science(ids))?, power_kind(&mut l, ids)?);
            l.done()?;
            Ok(level)
        };
        Ok(leak(v.array()?.iter().map(level).collect::<Res<_>>()?))
    })?;
    let better = t.or("better", &[][..], |v| {
        let one = |v: &Val| {
            let mut b = v.table()?;
            let better = (b.need("upgrade", |v| v.upgrade(ids))?, power_kind(&mut b, ids)?);
            b.done()?;
            Ok(better)
        };
        Ok(leak(v.array()?.iter().map(one).collect::<Res<_>>()?))
    })?;
    let kind = power_kind(&mut t, ids)?;
    t.done()?;
    Ok(Power { name, kind, first_ticks, cooldown_ticks, blind, requires, science, generals, levels, better })
}

/// What a science brings besides the powers and units that name it.
fn science(mut t: Entry, ids: &Ids) -> Res<Science> {
    let s = Science {
        name: t.need("name", Val::str)?,
        text: t.or("text", "", Val::str)?,
        faction: t.get("faction", Val::faction)?,
        generals: t.or("generals", &[][..], |v| v.generals(ids))?,
        rank: t.need("rank", Val::int)?,
        after: t.get("after", |v| v.science(ids))?,
        trains: t.or("trains", &[][..], |v| v.defs(ids))?,
        bounty: t.or("bounty", 0, Val::int)?,
    };
    t.done()?;
    Ok(s)
}

/// What a support plane drops.
fn cargo(v: &Val, ids: &Ids) -> Res<Cargo> {
    let mut t = v.table()?;
    let c = if let Some(b) = t.get("bomb", blast)? {
        Cargo::Bomb(b)
    } else if let Some(d) = t.get("unit", |v| v.def(ids))? {
        Cargo::Unit(d)
    } else if let Some(f) = t.get("field", |v| {
        let mut f = v.table()?;
        let field = field(&mut f)?;
        f.done()?;
        Ok(field)
    })? {
        Cargo::Field(f)
    } else {
        Cargo::Mines {
            count: t.need("mines", Val::int)?,
            spread: t.need("spread", Val::dist)?,
            trip: t.need("trip", Val::dist)?,
            blast: t.need("blast", blast)?,
        }
    };
    t.done()?;
    Ok(c)
}

/// A power's `kind` and the fields that go with it.
fn power_kind(t: &mut Entry, ids: &Ids) -> Res<PowerKind> {
    let kind = t.need("kind", |v| {
        v.pick(&[
            ("field", 0),
            ("ambush", 1),
            ("shelling", 2),
            ("flyby", 3),
            ("beam", 4),
            ("gunship", 5),
            ("cash_hack", 6),
            ("raise", 7),
            ("scramble", 8),
            ("volley", 9),
        ])
    })?;
    Ok(match kind {
        0 => PowerKind::Field(field(t)?),
        1 => PowerKind::Ambush { def: t.need("unit", |v| v.def(ids))?, count: t.need("count", Val::int)? },
        2 => PowerKind::Shelling {
            shells: t.or("shells", 1, Val::int)?,
            delay_ticks: t.or("delay", 0, Val::time)?,
            every_ticks: t.or("every", 0, Val::time)?,
            speed: t.or("speed", Fx::ZERO, Val::speed)?,
            spread: t.or("spread", Fx::ZERO, Val::dist)?,
            blast: t.need("blast", blast)?,
        },
        9 => PowerKind::Volley {
            def: t.need("sends", |v| v.def(ids))?,
            count: t.need("count", Val::int)?,
            every_ticks: t.or("every", 0, Val::time)?,
            delay_ticks: t.or("delay", 0, Val::time)?,
            spread: t.or("spread", Fx::ZERO, Val::dist)?,
            origin: t.need("from", |v| {
                v.pick(&[
                    ("site", Origin::Site),
                    ("edge", Origin::Edge),
                    ("there", Origin::There),
                    ("water", Origin::Water),
                ])
            })?,
            blast: t.need("blast", blast)?,
        },
        3 => PowerKind::Flyby {
            def: t.need("aircraft", |v| v.def(ids))?,
            planes: t.or("planes", 1, Val::int)?,
            gap: t.or("gap", Fx::ZERO, Val::dist)?,
            count: t.or("count", 1, Val::int)?,
            every_ticks: t.or("every", 0, Val::time)?,
            spacing: t.or("spacing", Fx::ZERO, Val::dist)?,
            fall_ticks: t.need("fall", Val::time)?,
            cargo: t.need("cargo", |v| cargo(v, ids))?,
        },
        4 => PowerKind::Beam {
            delay_ticks: t.need("delay", Val::time)?,
            ticks: t.need("duration", Val::time)?,
            pulses: t.need("pulses", Val::int)?,
            damage: t.need("damage", Val::points)?,
            kind: t.need("damage_kind", Val::kind)?,
            radius: t.need("radius", Val::dist)?,
            length: t.need("length", Val::dist)?,
            sway: t.need("sway", Val::dist)?,
            speed: t.need("speed", Val::speed)?,
        },
        5 => PowerKind::Gunship {
            def: t.need("aircraft", |v| v.def(ids))?,
            ticks: t.need("duration", Val::time)?,
            area: t.need("area", Val::dist)?,
            orbit: t.need("orbit", Val::dist)?,
            speed: t.need("speed", Val::speed)?,
        },
        6 => PowerKind::CashHack { credits: t.need("credits", Val::int)? },
        7 => PowerKind::Raise { def: t.need("building", |v| v.def(ids))?, delay_ticks: t.need("delay", Val::time)? },
        _ => PowerKind::Scramble { radius: t.need("radius", Val::dist)? },
    })
}

/// `degrees` a second, by the tick.
const fn a_tick(degrees: i64) -> Angle {
    Angle((degrees * 65_536 / (360 * TICKS_PER_SECOND as i64)) as u16)
}

/// Degrees a second, up to 500.
fn turning(v: &Val) -> Res<Angle> {
    let d: i64 = v.int()?;
    if (1..=500).contains(&d) { Ok(a_tick(d)) } else { Err(v.err("expected 1-500 degrees a second")) }
}

/// A turret: degrees a second, or `{ rate, rests }`. Zero Hour's goes back after two seconds.
fn turret(v: &Val) -> Res<Turret> {
    let rests = 2 * TICKS_PER_SECOND;
    let Ok(mut t) = v.table() else { return Ok(Turret { rate: turning(v)?, rests }) };
    let turret = Turret { rate: t.need("rate", turning)?, rests: t.or("rests", rests, Val::time)? };
    t.done()?;
    Ok(turret)
}

/// `{ credits, every }`.
fn income(v: &Val) -> Res<(i64, u32)> {
    let mut i = v.table()?;
    let income = (i.need("credits", Val::int)?, i.need("every", Val::time)?);
    i.done()?;
    Ok(income)
}

fn garrison(v: &Val, ids: &Ids) -> Res<Garrison> {
    let mut t = v.table()?;
    let g = Garrison {
        capacity: t.need("capacity", Val::int)?,
        fires: t.or("fires", false, Val::bool)?,
        heal_ticks: t.or("heal_time", 0, Val::time)?,
        only: t.or("only", &[][..], |v| v.defs(ids))?,
        earn: t.get("earn", |v| {
            let mut e = v.table()?;
            let earn = (
                e.need("credits", |v| match v.v.get_ref() {
                    DeValue::Array(_) => v.ints(),
                    _ => Ok([v.int()?; 4]),
                })?,
                e.need("every", Val::time)?,
            );
            e.done()?;
            Ok(earn)
        })?,
        vehicles: t.or("vehicles", 0, Val::int)?,
        fort: t.or("fort", false, Val::bool)?,
    };
    t.done()?;
    Ok(g)
}

fn def(mut t: Entry, ids: &Ids, unit: bool) -> Res<Def> {
    let name = t.need("name", Val::str)?;
    let faction = t.get("faction", Val::faction)?;
    let class = if unit {
        Class::Unit {
            speed: t.need("speed", Val::speed)?,
            constructor: t.or("constructor", false, Val::bool)?,
            collector: t.get("collector", |v| {
                let mut c = v.table()?;
                let spec = CollectorSpec {
                    capacity: c.need("capacity", Val::int)?,
                    load_ticks: c.need("load_time", Val::time)?,
                    unload_ticks: c.need("unload_time", Val::time)? + c.or("lines_up", 0, Val::time)?,
                };
                c.done()?;
                Ok(spec)
            })?,
            weapon: t.get("weapon", |v| weapon(v, ids))?,
            flies: t.or("flies", false, Val::bool)?,
        }
    } else {
        let role = t.need("role", |v| {
            v.pick(&[
                ("command_center", Some(BuildingRole::CommandCenter)),
                ("supply_center", Some(BuildingRole::SupplyCenter)),
                ("power_plant", Some(BuildingRole::PowerPlant)),
                ("factory", Some(BuildingRole::Factory)),
                ("lab", Some(BuildingRole::Lab)),
                ("civilian", Some(BuildingRole::Civilian)),
                ("defense", Some(BuildingRole::Defense)),
                ("superweapon", Some(BuildingRole::Superweapon)),
                ("bunker", Some(BuildingRole::Bunker)),
                ("tunnel", Some(BuildingRole::Tunnel)),
                // Map features: placed by the map, never built or owned.
                ("supply_pile", None),
                ("oil_well", None),
            ])
            .map(|role| (role, v.str().ok() == Some("supply_pile")))
        })?;
        match role {
            (None, true) => Class::SupplyPile,
            (None, false) => Class::OilWell,
            (Some(role), _) => Class::Building {
                power: t.or("power", 0, Val::int)?,
                role,
                weapon: t.get("weapon", |v| weapon(v, ids))?,
            },
        }
    };
    let veterancy = t.get("ranks", |v| {
        let mut r = v.table()?;
        let veterancy = Veterancy { experience: r.need("at", |v| v.ints())?, gains: ids.gains };
        r.done()?;
        Ok(veterancy)
    })?;
    let abilities = t.or("abilities", &[][..], |v| {
        let list = v.array()?;
        if list.len() > MAX_ABILITIES {
            return Err(v.err(format!("at most {MAX_ABILITIES} abilities")));
        }
        Ok(leak(list.iter().map(|a| a.lookup(&ids.abilities, "ability")).collect::<Res<_>>()?))
    })?;
    let cruise = match class {
        Class::Unit { speed, .. } => speed,
        _ => Fx::ZERO,
    };
    let damaged = t.or("damaged_speed", cruise, Val::speed)?;
    // What the map places sees nothing by itself.
    let placed =
        matches!(class, Class::SupplyPile | Class::OilWell | Class::Building { role: BuildingRole::Civilian, .. });
    let armour = if unit { t.need("armour", Val::armour)? } else { t.or("armour", Armour::Structure, Val::armour)? };
    let vehicle = matches!(class, Class::Unit { flies: false, .. }) && armour != Armour::Infantry;
    // src: CrusherLevel and CrushableLevel, both 2 for nearly every vehicle and 0 for nearly every man.
    let crusher = t.or("crusher", if vehicle { 2 } else { 0 }, Val::int)?;
    let radius = t.need("radius", Val::dist)?;
    // Without one, the proportions of most.
    let hull = t.or("hull", [radius, radius * Fx::from_ratio(2, 3)], |v| {
        let size = v.array()?;
        let [length, width] = size.as_slice() else { return Err(v.err("expected [length, width]")) };
        // Halves, as every other extent is.
        Ok([length.dist()?, width.dist()?].map(|d| d / Fx::from_int(2)))
    })?;
    let mut d = Def {
        name,
        faction,
        class,
        resists: t.need("resists", |v| v.lookup(&ids.resists, "armour table"))?,
        hp: t.need("hp", Val::points)?,
        armour,
        cost: Cost { credits: t.or("cost", 0, Val::int)? },
        build_ticks: t.or("build_time", 0, Val::time)?,
        radius,
        produces: t.or("produces", &[][..], |v| v.defs(ids))?,
        builds: t.or("builds", &[][..], |v| v.defs(ids))?,
        deploy: t.get("deploy", |v| {
            let mut d = v.table()?;
            let deploy = Deploy { weapon: d.need("weapon", |v| weapon(v, ids))?, ticks: d.need("time", Val::time)? };
            d.done()?;
            Ok(deploy)
        })?,
        researches: t
            .or("researches", &[][..], |v| Ok(leak(v.array()?.iter().map(|u| u.upgrade(ids)).collect::<Res<_>>()?)))?,
        experience: t.or("experience", [u32::from(unit); 4], |v| match v.v.get_ref() {
            DeValue::Array(_) => v.ints(),
            _ => Ok([v.int()?; 4]),
        })?,
        veterancy,
        garrison: t.get("garrison", |v| garrison(v, ids))?,
        stealth: t.or("stealth", false, Val::bool)?,
        detection: t.or("detection", Fx::ZERO, Val::dist)?,
        abilities,
        unique: t.or("unique", false, Val::bool)?,
        blast: t.get("blast", blast)?,
        needs: t.or("needs", &[][..], |v| {
            // A name, or a list of names any one of which will do.
            let group = |v: &Val| match v.v.get_ref() {
                DeValue::Array(_) => v.defs(ids),
                _ => Ok(leak(vec![v.def(ids)?])),
            };
            Ok(leak(v.array()?.iter().map(group).collect::<Res<_>>()?))
        })?,
        needs_power: t.or("needs_power", false, Val::bool)?,
        batch: t.or("batch", 1, Val::int)?,
        comes_with: t.get("comes_with", |v| v.def(ids))?,
        regen: t.or("regen", 0, Val::int)?,
        income: t.get("income", income)?,
        second: t.get("second_weapon", |v| weapon(v, ids))?,
        still: t.or("still", false, Val::bool)?,
        sight: t.or("sight", Fx::ZERO, Val::dist)?,
        damaged_speed: damaged,
        unasked: t.or("unasked", Unasked::InSight, |v| {
            v.pick(&[("never", Unasked::Never), ("in_sight", Unasked::InSight), ("hidden", Unasked::Hidden)])
        })?,
        momentum: t.get("momentum", |v| {
            let mut m = v.table()?;
            let gain = m.need("gain", Val::gain)?;
            let go =
                Momentum { gain, damaged: m.or("damaged", gain, Val::gain)?, brakes: m.need("brakes", Val::gain)? };
            m.done()?;
            Ok(go)
        })?,
        door: t.get("door", |v| {
            let mut d = v.table()?;
            let door = Door {
                opens: d.need("opens", Val::time)?,
                stays: d.need("stays", Val::time)?,
                closes: d.need("closes", Val::time)?,
            };
            d.done()?;
            Ok(door)
        })?,
        watch: t.or("watch", Fx::from_ratio(150, PER_UNIT), Val::dist)?,
        strikes_back: t.or("strikes_back", StrikesBack::Yes, |v| {
            v.pick(&[("yes", StrikesBack::Yes), ("never", StrikesBack::Never), ("drone", StrikesBack::Drone)])
        })?,
        razes: t.or("razes", false, Val::bool)?,
        aura: t.get("aura", aura)?,
        guard: t.get("guard", |v| {
            let mut g = v.table()?;
            let guard = Guard {
                range: g.need("range", Val::dist)?,
                ticks: g.need("every", Val::time)?,
                jams: g.or("jams", false, Val::bool)?,
            };
            g.done()?;
            Ok(guard)
        })?,
        payload: t.get("payload", |v| {
            let mut p = v.table()?;
            let payload = (p.need("unit", |v| v.def(ids))?, p.need("count", Val::int)?);
            p.done()?;
            Ok(payload)
        })?,
        armed_by: t.get("armed_by", |v| v.upgrade(ids))?,
        wreck: t.get("wreck", |v| v.def(ids))?,
        jet: t.get("jet", |v| {
            let mut j = v.table()?;
            let attack_speed = j.or("attack_speed", cruise, Val::speed)?;
            let return_speed = j.or("return_speed", cruise, Val::speed)?;
            let damaged = j.or("damaged", [damaged.min(attack_speed), damaged.min(return_speed)], |v| {
                let both = v.array()?;
                let [attack, home] = both.as_slice() else { return Err(v.err("expected [attack, return]")) };
                Ok([attack.speed()?, home.speed()?])
            })?;
            let jet = Jet { attack_speed, return_speed, damaged };
            j.done()?;
            Ok(jet)
        })?,
        hangar: t.get("hangar", |v| {
            let mut h = v.table()?;
            let [x, y]: [Fx; 2] = h.need("first", |v| {
                let at = v.array()?;
                let [x, y] = at.as_slice() else { return Err(v.err("expected [x, y]")) };
                Ok([x.dist()?, y.dist()?])
            })?;
            let hangar = Hangar {
                stands: h.need("stands", Val::int)?,
                first: g2_sim::Vec2::new(x, y),
                step: h.need("step", Val::dist)?,
                runway: h.need("runway", |v| {
                    let at = v.array()?;
                    let [a, b, y] = at.as_slice() else { return Err(v.err("expected [from x, to x, y]")) };
                    Ok([a.dist()?, b.dist()?, y.dist()?])
                })?,
                mends: h.need("mends", Val::points)?,
            };
            h.done()?;
            Ok(hangar)
        })?,
        second_leads: t.or("second_leads", false, Val::bool)?,
        trip: t.or("trip", Fx::ZERO, Val::dist)?,
        crowd: t.or("crowd", 0, Val::int)?,
        science: t.get("science", |v| v.science(ids))?,
        like: None,
        version_of: None,
        drain: t.or("drain", 0, Val::int)?,
        turret: t.get("turret", turret)?,
        turns: t.or("turns", if armour == Armour::Infantry { a_tick(500) } else { a_tick(180) }, turning)?,
        body: t.get("body", |v| {
            let size = v.array()?;
            let [wide, long] = size.as_slice() else { return Err(v.err("expected [width, length]")) };
            Ok([wide.dist()? / Fx::from_int(2), long.dist()? / Fx::from_int(2)])
        })?,
        exit: t.or("exit", Fx::ZERO, Val::dist)?,
        within: t.or("within", Angle::degrees(2), |v| Ok(Angle::degrees(v.int()?)))?,
        crusher,
        crushable: t.or("crushable", if vehicle { 2 } else { 0 }, Val::int)?,
        hull,
        wary: t.or("wary", false, Val::bool)?,
        horde: t.get("horde", |v| {
            let mut h = v.table()?;
            let horde = Horde {
                count: h.need("count", Val::int)?,
                radius: h.need("radius", Val::dist)?,
                rub_off: h.need("rub_off", Val::dist)?,
                same: h.or("same", false, Val::bool)?,
                rate: h.need("rate", Val::int)?,
            };
            h.done()?;
            Ok(horde)
        })?,
        veteran: t.or("veteran", false, Val::bool)?,
        stealth_by: t.get("stealth_by", |v| v.upgrade(ids))?,
        blast_by: t.get("blast_by", |v| v.upgrade(ids))?,
        better_blast: t.get("better_blast", |v| {
            let mut b = v.table()?;
            let better = (b.need("upgrade", |v| v.upgrade(ids))?, b.need("blast", blast)?);
            b.done()?;
            Ok(better)
        })?,
        other: t.get("other_weapon", |v| weapon(v, ids))?,
        overcharge: t.get("overcharge", |v| {
            let mut o = v.table()?;
            let over = (o.need("percent", percent)?, o.need("wear", percent)?);
            o.done()?;
            Ok(over)
        })?,
        cleans: t.or("cleans", Fx::ZERO, Val::dist)?,
        crew: t.get("crew", |v| {
            let mut c = v.table()?;
            let crew = Crew {
                men: c.need("men", Val::int)?,
                hp: c.need("hp", Val::points)?,
                back_ticks: c.need("back", Val::time)?,
                resists: c.need("resists", |v| v.lookup(&ids.resists, "armour table"))?,
            };
            c.done()?;
            Ok(crew)
        })?,
        assist: t.get("assist", |v| weapon(v, ids))?,
        supplied_by: t.get("supplied_by", |v| v.def(ids))?,
        taps: t.get("taps", |v| {
            let mut a = v.table()?;
            let taps = Taps {
                first: a.need("first", |v| v.upgrade(ids))?,
                second: a.need("second", |v| v.upgrade(ids))?,
                ticks: a.need("lasts", Val::time)?,
                every: a.need("every", Val::time)?,
            };
            a.done()?;
            Ok(taps)
        })?,
        mends: t.or("mends", 0, Val::points)?,
        guns: [t.get("top_gun", |v| weapon(v, ids))?, t.get("top_gun_air", |v| weapon(v, ids))?],
        fitted: t.or("fitted", false, Val::bool)?,
        linked: t.or("linked", false, Val::bool)?,
        robot: t.or("robot", false, Val::bool)?,
        floats: t.or("floats", false, Val::bool)?,
        shore: t.or("shore", false, Val::bool)?,
    };
    // Ours all say how far they see. A mod's that doesn't sees as far as it shoots, or 100.
    if d.sight == Fx::ZERO && !placed {
        let reach = d.deploy.map(|p| p.weapon).into_iter().chain(d.weapon()).map(|w| w.range).max();
        d.sight = reach.unwrap_or(Fx::from_ratio(100, PER_UNIT));
    }
    t.done()?;
    Ok(d)
}

fn aura(v: &Val) -> Res<Aura> {
    let mut a = v.table()?;
    let aura = Aura {
        radius: a.need("radius", Val::dist)?,
        infantry: a.or("infantry", 0, Val::points)?,
        vehicles: a.or("vehicles", 0, Val::points)?,
        share: a.or("share", 0, Val::int)?,
        rate: a.or("rate", 100, Val::int)?,
        damage: a.or("damage", 0, Val::points)?,
        kind: a.or("kind", DamageKind::Microwave, Val::kind)?,
    };
    a.done()?;
    Ok(aura)
}

/// `{ unit, effect, ... }`: what an upgrade changes for one unit or building; `units` names
/// several it does the same for.
fn effects(v: &Val, ids: &Ids) -> Res<&'static [(DefId, Effect)]> {
    let mut out = Vec::new();
    for item in v.array()? {
        let mut t = item.table()?;
        let defs = match t.get("units", |v| v.defs(ids))? {
            Some(defs) => defs,
            None => leak(vec![t.need("unit", |v| v.def(ids))?]),
        };
        let kind = t.need("effect", |v| {
            v.pick(&[
                ("damage", 0),
                ("health", 1),
                ("rate", 2),
                ("range", 3),
                ("horde", 4),
                ("experience", 5),
                ("speed", 6),
                ("resists", 7),
                ("evade", 8),
                ("mend", 9),
                ("load", 10),
                ("weapon", 11),
                ("second_weapon", 12),
                ("leaves", 13),
                ("aura", 14),
                ("safe", 15),
                ("busts", 16),
                ("wired", 17),
            ])
        })?;
        let kept = |w: Weapon| -> &'static Weapon { Box::leak(Box::new(w)) };
        let effect = match kind {
            0 => Effect::Damage { percent: t.need("percent", Val::int)?, top: t.or("top", false, Val::bool)? },
            1 => Effect::Health { add: t.need("add", Val::points)? },
            2 => Effect::Rate { percent: t.need("percent", Val::int)? },
            3 => Effect::Range { percent: t.need("percent", Val::int)? },
            4 => Effect::Horde { percent: t.need("percent", Val::int)? },
            5 => Effect::Experience { percent: t.need("percent", Val::int)? },
            6 => {
                let speed = t.need("speed", Val::speed)?;
                Effect::Speed { speed, damaged: t.or("damaged", speed, Val::speed)? }
            }
            7 => Effect::Resists(t.need("resists", |v| v.lookup(&ids.resists, "armour table"))?),
            8 => Effect::Evade { percent: t.need("percent", percent)? },
            9 => Effect::Mend { hp: t.need("hp", Val::points)? },
            10 => Effect::Load { credits: t.need("credits", Val::int)? },
            11 => Effect::Weapon(kept(t.need("weapon", |v| weapon(v, ids))?)),
            12 => Effect::Second {
                weapon: kept(t.need("weapon", |v| weapon(v, ids))?),
                leads: t.or("leads", false, Val::bool)?,
            },
            13 => Effect::Leaves(t.need("cloud", residue)?),
            14 => Effect::Aura { share: t.need("share", Val::int)?, rate: t.need("rate", Val::int)? },
            15 => Effect::Safe,
            17 => Effect::Wired,
            _ => Effect::Busts { damage: t.need("damage", Val::points)? },
        };
        t.done()?;
        out.extend(defs.iter().map(|&d| (d, effect)));
    }
    Ok(leak(out))
}

fn upgrade(mut t: Entry, ids: &Ids) -> Res<Upgrade> {
    let u = Upgrade {
        name: t.need("name", Val::str)?,
        cost: Cost { credits: t.need("cost", Val::int)? },
        research_ticks: t.need("research_time", Val::time)?,
        effects: t.or("effects", &[][..], |v| effects(v, ids))?,
    };
    t.done()?;
    Ok(u)
}

/// The fields of an entry as they stand in its file.
type Fields<'a> = Vec<(&'a str, &'a Spanned<DeValue<'static>>)>;

/// A general, and their own versions of their side's units and buildings, which join `defs`:
/// under `change`, by the id of the one it stands in for, the fields that are different, and in
/// `drop` those it doesn't have. `bases` are the sides' entries, by `DefId`: id, whether it is a
/// unit, fields.
fn general<'a>(mut t: Entry<'a>, ids: &Ids, bases: &[(&str, bool, Fields<'a>)], defs: &mut Vec<Def>) -> Res<General> {
    let faction = t.need("faction", Val::faction)?;
    let mut changes = Vec::new();
    if let Some(v) = t.take("change") {
        let table = v.table()?;
        let (file, path) = (table.file, table.path.clone());
        for (key, v) in table.fields {
            let v = Val { file, path: join(&path, key), v };
            let Some(base) = bases.iter().position(|b| b.0 == key) else {
                return Err(v.err(format!("no unit or building {key:?}")));
            };
            if defs[base].faction != Some(faction) {
                return Err(v.err("isn't of this general's side"));
            }
            let mut own = v.table()?;
            own.fill(&bases[base].2)?;
            let mut d = def(own, ids, bases[base].1)?;
            d.like = defs[base].like.or(Some(DefId(base as u16)));
            d.version_of = Some(DefId(base as u16));
            changes.push((DefId(base as u16), DefId(defs.len() as u16)));
            defs.push(d);
        }
    }
    let g = General {
        name: t.need("name", Val::str)?,
        text: t.need("text", Val::str)?,
        faction,
        changes: leak(changes),
        without: t.or("without", &[][..], |v| v.defs(ids))?,
        shut: t.or("without_sciences", &[][..], |v| {
            Ok(leak(v.array()?.iter().map(|s| s.science(ids)).collect::<Res<_>>()?))
        })?,
        ranks: t.or("ranks", &[][..], |v| {
            let table = v.table()?;
            let (file, path) = (table.file, table.path.clone());
            let rank = |(key, r): (&str, _)| {
                let v = Val { file, path: join(&path, key), v: r };
                let science = ids.sciences.get(key).ok_or_else(|| v.err(format!("no science {key:?}")))?;
                Ok((*science, v.int()?))
            };
            Ok(leak(table.fields.into_iter().map(rank).collect::<Res<_>>()?))
        })?,
    };
    t.done()?;
    Ok(g)
}

fn easy_teams(mut t: Entry, ids: &Ids, defs: &[Def], generals: &[General]) -> Res<Teams> {
    let faction = t.need("faction", Val::faction)?;
    let whose = t.or("generals", &[][..], |v| {
        let list = v.generals(ids)?;
        let ours = list.iter().all(|g| generals[g.0 as usize].faction == faction);
        ours.then_some(list).ok_or_else(|| v.err("a general of another side"))
    })?;
    let every = t.need("every", |v| match v.time()? {
        0 => Err(v.err("must be more than 0")),
        n => Ok(n),
    })?;
    let units = t.need("teams", |v| {
        let mut units = Vec::new();
        for team in v.array()? {
            let mut team = team.table()?;
            let from = team.need("from", Val::time)?;
            team.need("units", |v| {
                let table = v.table()?;
                let (file, path) = (table.file, table.path.clone());
                for (key, n) in table.fields {
                    let n = Val { file, path: join(&path, key), v: n };
                    let Some(&def) = ids.defs.get(key).filter(|d| defs[d.0 as usize].is_unit()) else {
                        return Err(n.err(format!("no unit {key:?}")));
                    };
                    if defs[def.0 as usize].faction != Some(faction) {
                        return Err(n.err("isn't of this side"));
                    }
                    units.push((from, def, n.int()?));
                }
                Ok(())
            })?;
            team.done()?;
        }
        Ok(leak(units))
    })?;
    t.done()?;
    Ok(Teams { faction, generals: whose, every, units })
}
