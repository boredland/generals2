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
    Ability, AbilityKind, Act, Armour, Aura, Blast, BuildingRole, Cargo, Class, Clip, CollectorSpec, Cost, DamageKind,
    Def, DefId, Deploy, Economy, Effect, Faction, Field, Gains, Garrison, General, GeneralUnit, Guard, Hangar, Jet,
    MAX_ABILITIES, Modifier, Outer, Perk, PerkId, Power, PowerKind, PowerTuning, Residue, Resists, Rules, Science,
    ScienceId, Shell, Special, Spin, StatusEffect, StatusKind, Targets, Upgrade, UpgradeId, Veterancy, Weapon,
};
use g2_sim::{Fx, TICKS_PER_SECOND};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

/// Every rules file with its embedded text, in the order they are read.
pub const FILES: [(&str, &str); 8] = [
    ("weapons.toml", include_str!("../data/weapons.toml")),
    ("abilities.toml", include_str!("../data/abilities.toml")),
    ("buildings.toml", include_str!("../data/buildings.toml")),
    ("units.toml", include_str!("../data/units.toml")),
    ("powers.toml", include_str!("../data/powers.toml")),
    ("upgrades.toml", include_str!("../data/upgrades.toml")),
    ("perks.toml", include_str!("../data/perks.toml")),
    ("generals.toml", include_str!("../data/generals.toml")),
];

/// The files of Zero Hour's rules (`docs/ZERO_HOUR.md`), being written beside the older ones
/// until they are complete: in `FILES`'s order, then the armour tables. There are no perks and
/// no generals to pick.
const ZERO_HOUR: [(&str, &str); 9] = [
    ("zh/weapons.toml", include_str!("../data/zh/weapons.toml")),
    ("zh/abilities.toml", include_str!("../data/zh/abilities.toml")),
    ("zh/buildings.toml", include_str!("../data/zh/buildings.toml")),
    ("zh/units.toml", include_str!("../data/zh/units.toml")),
    ("zh/powers.toml", include_str!("../data/zh/powers.toml")),
    ("zh/upgrades.toml", include_str!("../data/zh/upgrades.toml")),
    ("zh/perks.toml", ""),
    ("zh/generals.toml", ""),
    ("zh/armour.toml", include_str!("../data/zh/armour.toml")),
];

/// How many of the sim's points make one of a file's hit points and damage under Zero Hour's
/// rules: its shots go down to 1.25 points (`Rules::hp_scale`).
const FINE: i32 = 100;

/// What is wrong with a rules file, and where: `units.toml:212: eu_recon.hp: expected a whole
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

/// `files`, each one `dir` holds replaced by its copy there.
fn from_dir<const N: usize>(
    mut files: [(&'static str, &'static str); N],
    dir: Option<&Path>,
) -> Res<[(&'static str, &'static str); N]> {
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
pub fn parse(files: [(&'static str, &'static str); 8]) -> Res<Rules> {
    read(files.map(|(name, text)| File { name, text, zero_hour: false }), None)
}

/// Zero Hour's rules, as far as they are written: the embedded files, or, for each one `dir`
/// holds (in its folder `zh`), its copy there.
pub fn zero_hour(dir: Option<&Path>) -> Res<Rules> {
    let [files @ .., armour] = from_dir(ZERO_HOUR, dir)?.map(|(name, text)| File { name, text, zero_hour: true });
    read(files, Some(armour))
}

fn read(files: [File; 8], armour: Option<File>) -> Res<Rules> {
    let tables = match armour {
        Some(f) => armour_tables(f)?,
        None => HashMap::new(),
    };
    // The names code refers to entries by are the older rules'.
    let old = armour.is_none();
    let mut docs = Vec::with_capacity(files.len());
    for f in files {
        docs.push(f.parse()?);
    }
    let [weapons, abilities, buildings, units, powers, upgrades, perks, generals] = files;
    let [d_weapons, d_abilities, d_buildings, d_units, d_powers, d_upgrades, d_perks, d_generals] = &docs[..] else {
        unreachable!("eight files")
    };

    // Ids first, so an entry may name one defined after it, in any file.
    let mut def_list = keyed(list(buildings, d_buildings, "building", &[])?)?;
    let first_unit = def_list.len();
    def_list.extend(keyed(list(units, d_units, "unit", &["ranks"])?)?);
    let keys = if old { crate::ids::KEYS } else { crate::zero_hour_ids::KEYS };
    let def_list = ordered(def_list, keys, "buildings.toml, units.toml")?;
    let upgrade_list = ordered(
        keyed(list(upgrades, d_upgrades, "upgrade", &[])?)?,
        if old { crate::upgrades::KEYS } else { &[] },
        upgrades.name,
    )?;
    let perk_list =
        ordered(keyed(list(perks, d_perks, "perk", &[])?)?, if old { crate::perks::KEYS } else { &[] }, perks.name)?;
    let general_list = ordered(
        keyed(list(generals, d_generals, "general", &[])?)?,
        if old { crate::generals::KEYS } else { &[] },
        generals.name,
    )?;
    let mut ids = Ids {
        defs: index(&def_list, DefId),
        upgrades: index(&upgrade_list, UpgradeId),
        perks: index(&perk_list, PerkId),
        weapons: HashMap::new(),
        abilities: HashMap::new(),
        resists: tables,
        gains: None,
        sciences: HashMap::new(),
    };
    for (key, v) in named(weapons, d_weapons) {
        ids.weapons.insert(key, weapon_table(v.table()?)?);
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

    let ranks = match d_units.get("ranks") {
        Some(v) => {
            let mut t = Val { file: units, path: "ranks".to_owned(), v }.table()?;
            if let Some(health) = t.get("health", |v| v.ints())? {
                let gains = Gains {
                    health,
                    damage: t.need("damage", |v| v.ints())?,
                    rate: t.need("rate", |v| v.ints())?,
                    heal: t.need("heal", Val::points)?,
                };
                t.done()?;
                ids.gains = Some(gains);
                None
            } else {
                let defaults = (t.need("at", |v| v.ints::<u32, 3>())?, t.need("idle_regen", Val::int)?);
                t.done()?;
                Some(defaults)
            }
        }
        None => None,
    };
    let defs = def_list.into_iter().map(|o| def(o.entry, &ids, o.pos >= first_unit, ranks)).collect::<Res<Vec<_>>>()?;
    let upgrades = upgrade_list.into_iter().map(|o| upgrade(o.entry, &ids)).collect::<Res<Vec<_>>>()?;
    let perks = perk_list.into_iter().map(|o| perk(o.entry, &ids)).collect::<Res<Vec<_>>>()?;
    let generals = general_list.into_iter().map(|o| general(o.entry, &ids)).collect::<Res<Vec<_>>>()?;
    let sciences = science_list.into_iter().map(|o| science(o.entry, &ids)).collect::<Res<Vec<_>>>()?;
    let support = list(powers, d_powers, "support", &["science", "ranks"])?
        .into_iter()
        .map(|mut e| Ok((e.need("faction", Val::faction)?, power(e, &ids)?)))
        .collect::<Res<Vec<_>>>()?;

    Ok(Rules {
        hp_scale: if old { 1 } else { FINE },
        economy: if old { Economy::OLD } else { Economy::ZERO_HOUR },
        defs: leak(defs),
        generals: leak(generals),
        upgrades: leak(upgrades),
        perks: leak(perks),
        support: leak(support),
        sciences: leak(sciences),
        ranks: leak(match_ranks),
        missions: if old { &crate::missions::MISSIONS } else { &crate::missions::zero_hour::MISSIONS },
    })
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    if v.is_empty() { &[] } else { Box::leak(v.into_boxed_slice()) }
}

#[derive(Clone, Copy)]
struct File {
    name: &'static str,
    text: &'static str,
    /// Distances are Zero Hour's, hit points and damage are read in hundredths, and times are
    /// rounded up to a whole tick, as it does.
    zero_hour: bool,
}

impl File {
    /// How many of the file's units of distance make one of the sim's: a Zero Hour rifle reaches
    /// 100 and its tanks are 30 long, where this game's units are drawn for 25 and 7.
    fn per_unit(self) -> i64 {
        if self.zero_hour { 4 } else { 1 }
    }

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

    /// Hit points or damage, in the sim's points (`Rules::hp_scale`).
    fn points(&self) -> Res<i32> {
        if !self.file.zero_hour {
            return self.int();
        }
        let (n, d) = self.ratio()?;
        let n = n.checked_mul(FINE as i64).ok_or_else(|| self.err("too large"))?;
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
        Ok(Fx::from_ratio(n, d * self.file.per_unit()))
    }

    /// World units per second, stored per tick.
    fn speed(&self) -> Res<Fx> {
        let (n, d) = self.ratio()?;
        if n.unsigned_abs() >= 1 << 40 {
            return Err(self.err("too large"));
        }
        Ok(Fx::from_ratio(n, d * self.file.per_unit() * TICKS_PER_SECOND as i64))
    }

    /// Seconds (`2`, `6.27`, rounded down to a whole tick), or ticks as `"1 tick"`, `"4 ticks"`.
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
            .and_then(|t| u32::try_from(if self.file.zero_hour { (t + d - 1) / d } else { t / d }).ok())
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
        self.pick(&[("eu", Faction::Eu), ("apa", Faction::Apa), ("gla", Faction::Gla)])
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
        self.pick(&[
            ("toughness", StatusKind::Toughness),
            ("damage", StatusKind::Damage),
            ("speed", StatusKind::Speed),
            ("sight", StatusKind::Sight),
            ("stun", StatusKind::Stun),
            ("marked", StatusKind::Marked),
        ])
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
fn armour_tables(file: File) -> Res<HashMap<&'static str, &'static Resists>> {
    let doc: &'static DeTable = Box::leak(Box::new(file.parse()?));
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
    perks: HashMap<&'static str, PerkId>,
    weapons: HashMap<&'static str, Weapon>,
    abilities: HashMap<&'static str, Ability>,
    resists: HashMap<&'static str, &'static Resists>,
    /// Zero Hour's rank gains, the same for every unit.
    gains: Option<Gains>,
    sciences: HashMap<&'static str, ScienceId>,
}

/// For entries no code refers to by a constant.
const NO_KEYS: [(&str, ()); 0] = [];

fn bonus(v: &Val) -> Res<[i32; 4]> {
    let mut t = v.table()?;
    let b = [
        t.or("infantry", 0, Val::int)?,
        t.or("light", 0, Val::int)?,
        t.or("heavy", 0, Val::int)?,
        t.or("structure", 0, Val::int)?,
    ];
    t.done()?;
    Ok(b)
}

/// A weapon: a name from `weapons.toml`, or a table.
fn weapon(v: &Val, ids: &Ids) -> Res<Weapon> {
    match v.v.get_ref() {
        DeValue::String(_) => v.lookup(&ids.weapons, "weapon"),
        _ => weapon_table(v.table()?),
    }
}

fn weapon_table(mut t: Entry) -> Res<Weapon> {
    let w = Weapon {
        damage: t.need("damage", Val::points)?,
        bonus: t.or("bonus", [0; 4], bonus)?,
        range: t.need("range", Val::dist)?,
        cooldown_ticks: t.need("cooldown", Val::time)?,
        shell: t.get("shell", |v| {
            let mut s = v.table()?;
            let shell = Shell {
                radius: s.need("radius", Val::dist)?,
                speed: s.need("speed", Val::speed)?,
                min_range: s.or("min_range", Fx::ZERO, Val::dist)?,
                residue: s.get("cloud", cloud)?.map(|(radius, damage, ticks, kind)| Residue {
                    radius,
                    damage,
                    ticks,
                    kind,
                }),
            };
            s.done()?;
            Ok(shell)
        })?,
        targets: t.or("targets", Targets::Ground, |v| {
            v.pick(&[("ground", Targets::Ground), ("air", Targets::Air), ("both", Targets::Both)])
        })?,
        air_range: t.get("air_range", Val::dist)?,
        garrison_bonus: t.or("garrison_bonus", 0, Val::int)?,
        suicidal: t.or("suicidal", false, Val::bool)?,
        splash: t.or("splash", Fx::ZERO, Val::dist)?,
        structure_percent: t.or("structure_percent", 100, |v| {
            let p: i32 = v.int()?;
            if !(0..=100).contains(&p) {
                return Err(v.err("expected 0-100"));
            }
            Ok(p)
        })?,
        kind: t.get("kind", Val::kind)?,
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
    };
    // A landing shell carries its damage and bonus, not this share (`World::land_shells`).
    if w.shell.is_some() && w.structure_percent != 100 {
        return Err(t.err("structure_percent is for direct fire, not shells"));
    }
    t.done()?;
    Ok(w)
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
        bonus: t.or("bonus", [0; 4], bonus)?,
        radius: t.need("radius", Val::dist)?,
        kind: t.get("kind", Val::kind)?,
        outer: t.get("outer", outer)?,
        cloud_radius: Fx::ZERO,
        cloud_damage: 0,
        cloud_ticks: 0,
        cloud_kind: None,
    };
    if let Some((radius, damage, ticks, kind)) = t.get("cloud", cloud)? {
        (b.cloud_radius, b.cloud_damage, b.cloud_ticks, b.cloud_kind) = (radius, damage, ticks, kind);
    }
    t.done()?;
    Ok(b)
}

/// A lingering cloud: its radius, damage a second, how long it lasts and what it harms with.
fn cloud(v: &Val) -> Res<(Fx, i32, u32, Option<DamageKind>)> {
    let mut t = v.table()?;
    let c = (
        t.need("radius", Val::dist)?,
        t.need("damage", Val::points)?,
        t.need("duration", Val::time)?,
        t.get("kind", Val::kind)?,
    );
    t.done()?;
    Ok(c)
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
        damage: t.or("damage", 0, Val::points)?,
        hp: t.or("hp", 0, Val::points)?,
        ranks: t.or("ranks", 0, Val::int)?,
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
            ("boost", 0),
            ("detonate", 1),
            ("throw", 2),
            ("area", 3),
            ("shot", 4),
            ("trap", 5),
            ("sacrifice", 6),
            ("act", 7),
            ("earn", 8),
            ("touch_off", 9),
        ])
    })?;
    let kind = match kind {
        0 => {
            let items = t.need("statuses", Val::array)?;
            if items.len() > 2 {
                return Err(t.err("at most two statuses"));
            }
            let mut statuses = [None; 2];
            for (s, item) in statuses.iter_mut().zip(&items) {
                *s = Some(status_effect(item)?);
            }
            AbilityKind::Boost {
                statuses,
                radius: t.or("radius", Fx::ZERO, Val::dist)?,
                infantry: t.or("infantry", false, Val::bool)?,
                cloak_ticks: t.or("cloak", 0, Val::time)?,
            }
        }
        1 => AbilityKind::Detonate,
        2 => AbilityKind::Throw {
            range: t.need("range", Val::dist)?,
            blast: t.need("blast", blast)?,
            shells: t.need("shells", Val::int)?,
            every_ticks: t.need("every", Val::time)?,
            spread: t.need("spread", Val::dist)?,
            speed: t.need("speed", Val::speed)?,
        },
        3 => AbilityKind::Area {
            range: t.need("range", Val::dist)?,
            field: t.need("field", |v| {
                let mut f = v.table()?;
                let field = field(&mut f)?;
                f.done()?;
                Ok(field)
            })?,
        },
        4 => AbilityKind::Shot { weapon: t.need("weapon", |v| weapon(v, ids))? },
        5 => AbilityKind::Trap {
            range: t.need("range", Val::dist)?,
            radius: t.need("radius", Val::dist)?,
            damage: t.need("damage", Val::int)?,
        },
        7 => AbilityKind::Act {
            range: t.need("range", Val::dist)?,
            ticks: t.or("takes", 0, Val::time)?,
            act: t.need("act", act)?,
        },
        8 => AbilityKind::Earn {
            ticks: t.need("takes", Val::time)?,
            credits: t.need("credits", Val::int)?,
            every: t.need("every", Val::time)?,
        },
        9 => AbilityKind::TouchOff,
        _ => AbilityKind::Sacrifice {
            range: t.need("range", Val::dist)?,
            radius: t.need("radius", Val::dist)?,
            blast: t.need("blast", blast)?,
        },
    };
    let needs = t.get("needs", |v| v.lookup(&ids.upgrades, "upgrade"))?;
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
        _ => Act::Charge { fuse: t.get("fuse", Val::time)?, blast: t.need("blast", blast)? },
    };
    t.done()?;
    Ok(a)
}

fn power(mut t: Entry, ids: &Ids) -> Res<Power> {
    let name = t.need("name", Val::str)?;
    let cooldown_ticks = t.need("recharge", Val::time)?;
    let science = t.get("science", |v| v.science(ids))?;
    let first_ticks = t.or("first", if science.is_some() { 0 } else { cooldown_ticks }, Val::time)?;
    let blind = t.or("blind", false, Val::bool)?;
    let requires = t.get("requires", |v| v.def(ids))?;
    let rank = t.or("rank", 1, Val::int)?;
    let levels = t.or("levels", &[][..], |v| {
        let level = |v: &Val| {
            let mut l = v.table()?;
            let level = (l.need("science", |v| v.science(ids))?, power_kind(&mut l, ids)?);
            l.done()?;
            Ok(level)
        };
        Ok(leak(v.array()?.iter().map(level).collect::<Res<_>>()?))
    })?;
    let kind = power_kind(&mut t, ids)?;
    t.done()?;
    Ok(Power { name, kind, first_ticks, cooldown_ticks, blind, requires, rank, science, levels })
}

/// What a science brings besides the powers and units that name it.
fn science(mut t: Entry, ids: &Ids) -> Res<Science> {
    let s = Science {
        name: t.need("name", Val::str)?,
        text: t.or("text", "", Val::str)?,
        faction: t.get("faction", Val::faction)?,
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
            ("barrage", 0),
            ("field", 1),
            ("ambush", 2),
            ("airstrike", 3),
            ("recon", 4),
            ("missiles", 5),
            ("cloak", 6),
            ("sabotage", 7),
            ("decoys", 8),
            ("shelling", 9),
            ("flyby", 10),
            ("beam", 11),
            ("gunship", 12),
            ("cash_hack", 13),
            ("raise", 14),
            ("scramble", 15),
        ])
    })?;
    Ok(match kind {
        0 => PowerKind::Barrage {
            shells: t.need("shells", Val::int)?,
            delay_ticks: t.need("delay", Val::time)?,
            every_ticks: t.need("every", Val::time)?,
            damage: t.need("damage", Val::int)?,
            bonus: t.or("bonus", [0; 4], bonus)?,
            radius: t.need("radius", Val::dist)?,
        },
        1 => PowerKind::Field(field(t)?),
        2 => PowerKind::Ambush { def: t.need("unit", |v| v.def(ids))?, count: t.need("count", Val::int)? },
        3 => PowerKind::Airstrike {
            def: t.need("aircraft", |v| v.def(ids))?,
            jets: t.need("jets", Val::int)?,
            spread: t.or("spread", Fx::ZERO, Val::dist)?,
            bombs: t.need("bombs", Val::int)?,
            spacing: t.or("spacing", Fx::ZERO, Val::dist)?,
            damage: t.need("damage", Val::int)?,
            bonus: t.or("bonus", [0; 4], bonus)?,
            radius: t.need("radius", Val::dist)?,
        },
        4 => PowerKind::Recon { def: t.need("aircraft", |v| v.def(ids))? },
        5 => {
            let missiles = t.need("missiles", Val::int)?;
            let delay_ticks = t.need("delay", Val::time)?;
            let every_ticks = t.need("every", Val::time)?;
            let speed = t.need("speed", Val::speed)?;
            let spread = t.need("spread", Val::dist)?;
            let damage = t.need("damage", Val::int)?;
            let radius = t.need("radius", Val::dist)?;
            let (cloud_radius, cloud_damage, cloud_ticks, _) = t.or("cloud", (Fx::ZERO, 0, 0, None), cloud)?;
            PowerKind::Missiles {
                missiles,
                delay_ticks,
                every_ticks,
                speed,
                spread,
                damage,
                radius,
                cloud_radius,
                cloud_damage,
                cloud_ticks,
            }
        }
        6 => PowerKind::Cloak { radius: t.need("radius", Val::dist)?, ticks: t.need("duration", Val::time)? },
        7 => PowerKind::Sabotage { damage: t.need("damage", Val::int)? },
        8 => PowerKind::Decoys { radius: t.need("radius", Val::dist)?, ticks: t.need("duration", Val::time)? },
        9 => PowerKind::Shelling {
            shells: t.or("shells", 1, Val::int)?,
            delay_ticks: t.or("delay", 0, Val::time)?,
            every_ticks: t.or("every", 0, Val::time)?,
            speed: t.or("speed", Fx::ZERO, Val::speed)?,
            spread: t.or("spread", Fx::ZERO, Val::dist)?,
            blast: t.need("blast", blast)?,
        },
        10 => PowerKind::Flyby {
            def: t.need("aircraft", |v| v.def(ids))?,
            planes: t.or("planes", 1, Val::int)?,
            gap: t.or("gap", Fx::ZERO, Val::dist)?,
            count: t.or("count", 1, Val::int)?,
            every_ticks: t.or("every", 0, Val::time)?,
            spacing: t.or("spacing", Fx::ZERO, Val::dist)?,
            fall_ticks: t.need("fall", Val::time)?,
            cargo: t.need("cargo", |v| cargo(v, ids))?,
        },
        11 => PowerKind::Beam {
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
        12 => PowerKind::Gunship {
            def: t.need("aircraft", |v| v.def(ids))?,
            ticks: t.need("duration", Val::time)?,
            area: t.need("area", Val::dist)?,
            orbit: t.need("orbit", Val::dist)?,
            speed: t.need("speed", Val::speed)?,
        },
        13 => PowerKind::CashHack { credits: t.need("credits", Val::int)? },
        14 => PowerKind::Raise { def: t.need("building", |v| v.def(ids))?, delay_ticks: t.need("delay", Val::time)? },
        _ => PowerKind::Scramble { radius: t.need("radius", Val::dist)? },
    })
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
        range_bonus: t.or("range_bonus", Fx::ZERO, Val::dist)?,
        heal_ticks: t.or("heal_time", 0, Val::time)?,
        only: t.or("only", &[][..], |v| v.defs(ids))?,
        earn: t.get("earn", income)?,
    };
    t.done()?;
    Ok(g)
}

fn def(mut t: Entry, ids: &Ids, unit: bool, ranks: Option<([u32; 3], i32)>) -> Res<Def> {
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
                    unload_ticks: c.need("unload_time", Val::time)?,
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
                ("supply_center", Some(BuildingRole::SupplyCenter { collector_cap: 0 })),
                ("power_plant", Some(BuildingRole::PowerPlant)),
                ("oil_derrick", Some(BuildingRole::OilDerrick { credits_per_second: 0 })),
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
            (Some(role), _) => {
                let role = match role {
                    BuildingRole::SupplyCenter { .. } => {
                        BuildingRole::SupplyCenter { collector_cap: t.or("collector_cap", u32::MAX, Val::int)? }
                    }
                    BuildingRole::OilDerrick { .. } => {
                        BuildingRole::OilDerrick { credits_per_second: t.need("credits_per_second", Val::int)? }
                    }
                    role => role,
                };
                Class::Building {
                    power: t.or("power", 0, Val::int)?,
                    power_radius: t.or("power_radius", Fx::ZERO, Val::dist)?,
                    role,
                    weapon: t.get("weapon", |v| weapon(v, ids))?,
                }
            }
        }
    };
    let veterancy = t.get("ranks", |v| {
        let mut r = v.table()?;
        if let Some(gains) = ids.gains {
            let at = r.need("at", |v| v.ints())?;
            r.done()?;
            return Ok(Veterancy {
                experience: at,
                health: 0,
                idle_regen: 0,
                cooldown_percent: 100,
                gains: Some(gains),
            });
        }
        let (at, idle_regen) = match ranks {
            Some((at, regen)) => (r.or("at", at, |v| v.ints())?, r.or("idle_regen", regen, Val::int)?),
            None => (r.need("at", |v| v.ints())?, r.need("idle_regen", Val::int)?),
        };
        let vet = Veterancy {
            experience: at,
            health: r.need("health", Val::int)?,
            idle_regen,
            cooldown_percent: r.need("cooldown_percent", Val::int)?,
            gains: None,
        };
        r.done()?;
        Ok(vet)
    })?;
    let abilities = t.or("abilities", &[][..], |v| {
        let list = v.array()?;
        if list.len() > MAX_ABILITIES {
            return Err(v.err(format!("at most {MAX_ABILITIES} abilities")));
        }
        Ok(leak(list.iter().map(|a| a.lookup(&ids.abilities, "ability")).collect::<Res<_>>()?))
    })?;
    let resists = match t.take("resists") {
        Some(v) => Some(v.lookup(&ids.resists, "armour table")?),
        None if ids.resists.is_empty() => None,
        None => return Err(t.err("needs resists, one of armour.toml's tables")),
    };
    let cruise = match class {
        Class::Unit { speed, .. } => speed,
        _ => Fx::ZERO,
    };
    let d = Def {
        name,
        faction,
        class,
        resists,
        hp: t.need("hp", Val::points)?,
        armour: if unit { t.need("armour", Val::armour)? } else { t.or("armour", Armour::Structure, Val::armour)? },
        cost: Cost { credits: t.or("cost", 0, Val::int)? },
        build_ticks: t.or("build_time", 0, Val::time)?,
        radius: t.need("radius", Val::dist)?,
        produces: t.or("produces", &[][..], |v| v.defs(ids))?,
        builds: t.or("builds", &[][..], |v| v.defs(ids))?,
        deploy: t.get("deploy", |v| {
            let mut d = v.table()?;
            let deploy = Deploy { weapon: d.need("weapon", |v| weapon(v, ids))?, ticks: d.need("time", Val::time)? };
            d.done()?;
            Ok(deploy)
        })?,
        researches: t.or("researches", &[][..], |v| {
            Ok(leak(v.array()?.iter().map(|u| u.lookup(&ids.upgrades, "upgrade")).collect::<Res<_>>()?))
        })?,
        experience: t.or("experience", [u32::from(unit); 4], |v| match v.v.get_ref() {
            DeValue::Array(_) => v.ints(),
            _ => Ok([v.int()?; 4]),
        })?,
        veterancy,
        garrison: t.get("garrison", |v| garrison(v, ids))?,
        stealth: t.or("stealth", false, Val::bool)?,
        detection: t.or("detection", Fx::ZERO, Val::dist)?,
        becomes: t.get("becomes", |v| v.def(ids))?,
        special: t.get("special", |v| {
            let mut s = v.table()?;
            let special = Special {
                name: s.need("name", Val::str)?,
                weapon: s.need("weapon", |v| weapon(v, ids))?,
                cooldown_ticks: s.need("cooldown", Val::time)?,
                blast: s.get("blast", blast)?,
            };
            s.done()?;
            Ok(special)
        })?,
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
        aura: t.get("aura", |v| {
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
        })?,
        guard: t.get("guard", |v| {
            let mut g = v.table()?;
            let guard = Guard { range: g.need("range", Val::dist)?, ticks: g.need("every", Val::time)? };
            g.done()?;
            Ok(guard)
        })?,
        payload: t.get("payload", |v| {
            let mut p = v.table()?;
            let payload = (p.need("unit", |v| v.def(ids))?, p.need("count", Val::int)?);
            p.done()?;
            Ok(payload)
        })?,
        armed_by: t.get("armed_by", |v| v.lookup(&ids.upgrades, "upgrade"))?,
        wreck: t.get("wreck", |v| v.def(ids))?,
        jet: t.get("jet", |v| {
            let mut j = v.table()?;
            let jet = Jet {
                attack_speed: j.or("attack_speed", cruise, Val::speed)?,
                return_speed: j.or("return_speed", cruise, Val::speed)?,
            };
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
                mends: h.need("mends", Val::points)?,
            };
            h.done()?;
            Ok(hangar)
        })?,
        second_leads: t.or("second_leads", false, Val::bool)?,
        trip: t.or("trip", Fx::ZERO, Val::dist)?,
        crowd: t.or("crowd", 0, Val::int)?,
        science: t.get("science", |v| v.science(ids))?,
    };
    t.done()?;
    Ok(d)
}

/// `{ unit, effect, ... }`: what an upgrade or perk changes for one unit or building.
fn effects(v: &Val, ids: &Ids) -> Res<&'static [(DefId, Effect)]> {
    let mut out = Vec::new();
    for item in v.array()? {
        let mut t = item.table()?;
        let def = t.need("unit", |v| v.def(ids))?;
        let kind = t.need("effect", |v| {
            v.pick(&[
                ("damage", 0),
                ("shell_damage", 1),
                ("cooldown", 2),
                ("toughness", 3),
                ("health", 4),
                ("repair", 5),
                ("experience", 6),
                ("rate", 7),
                ("range", 8),
            ])
        })?;
        let effect = match kind {
            0 => Effect::Damage { percent: t.need("percent", Val::int)?, against: t.get("against", Val::armour)? },
            1 => Effect::ShellDamage { percent: t.need("percent", Val::int)? },
            2 => Effect::Cooldown { percent: t.need("percent", Val::int)? },
            3 => Effect::Toughness { percent: t.need("percent", Val::int)? },
            4 => Effect::Health { add: t.need("add", Val::points)? },
            5 => Effect::Repair { hp: t.need("hp", Val::points)?, calm_ticks: t.need("calm", Val::time)? },
            6 => Effect::Experience { percent: t.need("percent", Val::int)? },
            7 => Effect::Rate { percent: t.need("percent", Val::int)? },
            _ => Effect::Range { percent: t.need("percent", Val::int)? },
        };
        t.done()?;
        out.push((def, effect));
    }
    Ok(leak(out))
}

/// `{ unit, cost_percent | build_time_percent }`.
fn modifiers(v: &Val, ids: &Ids) -> Res<&'static [Modifier]> {
    let mut out = Vec::new();
    for item in v.array()? {
        let mut t = item.table()?;
        let def = t.need("unit", |v| v.def(ids))?;
        match (t.get("cost_percent", Val::int)?, t.get("build_time_percent", Val::int)?) {
            (Some(percent), None) => out.push(Modifier::Cost { def, percent }),
            (None, Some(percent)) => out.push(Modifier::BuildTime { def, percent }),
            _ => return Err(t.err("give one of cost_percent or build_time_percent")),
        }
        t.done()?;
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

fn perk(mut t: Entry, ids: &Ids) -> Res<Perk> {
    let p = Perk {
        name: t.need("name", Val::str)?,
        description: t.need("description", Val::str)?,
        rank: t.need("rank", Val::int)?,
        price: t.need("price", Val::int)?,
        requires: t.get("requires", |v| v.lookup(&ids.perks, "perk"))?,
        effects: t.or("effects", &[][..], |v| effects(v, ids))?,
        modifiers: t.or("modifiers", &[][..], |v| modifiers(v, ids))?,
        power: t.get("power_tuning", |v| {
            let mut p = v.table()?;
            let tuning = match (p.get("cooldown_percent", Val::int)?, p.get("strength_percent", Val::int)?) {
                (Some(percent), None) => PowerTuning::Cooldown { percent },
                (None, Some(percent)) => PowerTuning::Strength { percent },
                _ => return Err(p.err("give one of cooldown_percent or strength_percent")),
            };
            p.done()?;
            Ok(tuning)
        })?,
        adds_power: t.get("adds_power", |v| power(v.table()?, ids))?,
    };
    t.done()?;
    Ok(p)
}

fn general(mut t: Entry, ids: &Ids) -> Res<General> {
    let g = General {
        name: t.need("name", Val::str)?,
        faction: t.need("faction", Val::faction)?,
        modifiers: t.or("modifiers", &[][..], |v| modifiers(v, ids))?,
        power: t.get("power", |v| power(v.table()?, ids))?,
        power_levels: t.or("power_levels", &[][..], |v| {
            Ok(leak(v.array()?.iter().map(|p| power(p.table()?, ids)).collect::<Res<_>>()?))
        })?,
        units: t.or("units", &[][..], |v| {
            let mut out = Vec::new();
            for item in v.array()? {
                let mut u = item.table()?;
                out.push(GeneralUnit {
                    unit: u.need("unit", |v| v.def(ids))?,
                    replaces: u.get("replaces", |v| v.def(ids))?,
                    at: u.need("at", |v| v.def(ids))?,
                });
                u.done()?;
            }
            Ok(leak(out))
        })?,
        perks: t.or("perks", &[][..], |v| {
            Ok(leak(v.array()?.iter().map(|p| p.lookup(&ids.perks, "perk")).collect::<Res<_>>()?))
        })?,
    };
    t.done()?;
    Ok(g)
}
