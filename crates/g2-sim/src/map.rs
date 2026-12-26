use crate::defs::Faction;
use crate::fixed::{Angle, Fx, Vec2};

#[derive(Clone, Debug)]
pub struct MapDef {
    pub name: String,
    /// World size: `0..width` × `0..height`.
    pub width: Fx,
    pub height: Fx,
    pub spawns: Vec<Vec2>,
    pub supply_piles: Vec<(Vec2, i64)>,
    pub oil_wells: Vec<(Vec2, i64)>,
    /// Cells ground units can't enter (cliffs, water), laid out like `nav::Grid`. Empty means
    /// open ground everywhere.
    pub terrain: Vec<bool>,
    /// Cells under water, same layout: what boats go by (`crate::sea`), under bridges too. Empty
    /// means a dry map.
    pub water: Vec<bool>,
    /// Cells on a bridge deck, same layout: walkable, but nothing may be built there, or a
    /// building could close the only crossing. Empty means no bridges.
    pub decks: Vec<bool>,
    /// Neutral buildings infantry can garrison.
    pub civilians: Vec<House>,
    /// The bridges whose decks `decks` marks, in map order (`World::bridges` follows it).
    pub bridges: Vec<BridgeDef>,
    /// Ground heights (`crate::sight`); empty on flat maps.
    pub heights: Heights,
    /// The trains that run on it.
    pub trains: Vec<crate::train::TrainDef>,
}

/// A building of a map's own that infantry can garrison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct House {
    pub at: Vec2,
    /// The circle inside its walls, by which it is told what it is (`Rules::civilian_for`).
    pub radius: Fx,
    /// Half the width and half the length of its walls, and the way its length runs.
    pub body: [Fx; 2],
    pub facing: Angle,
}

impl House {
    /// How far it reaches from its middle at most: its corners.
    pub fn reach(&self) -> Fx {
        Vec2::new(self.body[0], self.body[1]).length().max(self.radius)
    }

    /// How far `p` is from its walls, nothing inside them.
    pub fn distance(&self, p: Vec2) -> Fx {
        let (d, ahead) = (p - self.at, self.facing.ahead());
        let along = (d.x * ahead.x + d.y * ahead.y).abs() - self.body[1];
        let across = (d.x * ahead.y - d.y * ahead.x).abs() - self.body[0];
        Vec2::new(along.max(Fx::ZERO), across.max(Fx::ZERO)).length()
    }
}

/// Ground height samples on a square grid with `step` world units between samples, sample
/// `(0, 0)` at the map's origin, `w` across and `h` down, row-major. Heights are in world
/// units. Empty means flat ground.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heights {
    pub step: Fx,
    pub w: u32,
    pub h: u32,
    pub z: Vec<Fx>,
}

/// One bridge: its deck runs straight from `a` to `b` and is `width` wide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BridgeDef {
    pub a: Vec2,
    pub b: Vec2,
    pub width: Fx,
    /// Hit points; `None` for a bridge the map makes indestructible.
    pub hp: Option<i32>,
    /// Nav cells (`nav::Grid` layout) on this deck, where ground units die when it falls.
    pub cells: Vec<u32>,
    /// The subset of `cells` that is water or cliff below the deck: closed while it is down.
    pub gap: Vec<u32>,
}

impl BridgeDef {
    /// The two points weapons aim at, as Zero Hour's `getBridgeAttackPoints`: each end moved
    /// half the deck's width in along it.
    pub fn attack_points(&self) -> [Vec2; 2] {
        let d = self.b - self.a;
        let len = d.length();
        if len <= self.width {
            let mid = self.a + d.scale(Fx::from_ratio(1, 2));
            return [mid, mid];
        }
        let step = d.scale(self.width / Fx::from_int(2) / len);
        [self.a + step, self.b - step]
    }

    /// Distance from `p` to the line between the attack points.
    pub fn distance(&self, p: Vec2) -> Fx {
        p.distance(self.nearest(p))
    }

    /// The point of the line between the attack points that is nearest `p`.
    pub fn nearest(&self, p: Vec2) -> Vec2 {
        let [s, e] = self.attack_points();
        let d = e - s;
        let len_sq = d.length_sq();
        if len_sq == Fx::ZERO {
            return s;
        }
        let t = ((p.x - s.x) * d.x + (p.y - s.y) * d.y) / len_sq;
        let t = t.max(Fx::ZERO).min(Fx::ONE);
        s + d.scale(t)
    }
}

impl MapDef {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= Fx::ZERO && p.y >= Fx::ZERO && p.x <= self.width && p.y <= self.height
    }

    pub fn clamp(&self, p: Vec2) -> Vec2 {
        Vec2::new(p.x.max(Fx::ZERO).min(self.width), p.y.max(Fx::ZERO).min(self.height))
    }

    /// Whether ground units can stand at `p`: inside the map and not on impassable terrain.
    pub fn walkable(&self, p: Vec2) -> bool {
        if !self.contains(p) {
            return false;
        }
        if self.terrain.is_empty() {
            return true;
        }
        let (w, h) = crate::nav::Grid::dims(self.width, self.height);
        let cell = |v: Fx, n: usize| (v.floor_int().max(0) / crate::nav::CELL).min(n as i64 - 1) as usize;
        !self.terrain[cell(p.y, h) * w + cell(p.x, w)]
    }

    /// Whether `p` lies under water that is on the map (`MapDef::water`).
    pub fn wet(&self, p: Vec2) -> bool {
        let (w, h) = crate::nav::Grid::dims(self.width, self.height);
        let cell = |v: Fx, n: usize| (v.floor_int().max(0) / crate::nav::CELL).min(n as i64 - 1) as usize;
        self.contains(p) && self.water.get(cell(p.y, h) * w + cell(p.x, w)) == Some(&true)
    }

    /// Whether any cell where buildings may not stand (impassable terrain, bridge decks) has its
    /// centre within `r` of `c`.
    pub fn terrain_within(&self, c: Vec2, r: Fx) -> bool {
        self.no_ground(c, [r; 2], |p| p.distance(c) < r)
    }

    /// The same for the box of `half` its width and length about `c` that faces `facing`.
    pub fn terrain_in_box(&self, c: Vec2, half: [Fx; 2], facing: crate::fixed::Angle) -> bool {
        let back = crate::fixed::Angle(0).minus(facing);
        self.no_ground(c, crate::nav::span(half, facing), |p| {
            let off = (p - c).turned(back);
            off.x.abs() < half[0] && off.y.abs() < half[1]
        })
    }

    /// Whether a cell nothing can stand on has its middle `under` what reaches `reach` from `c`.
    fn no_ground(&self, c: Vec2, reach: [Fx; 2], under: impl Fn(Vec2) -> bool) -> bool {
        if self.terrain.is_empty() && self.decks.is_empty() {
            return false;
        }
        let (w, h) = crate::nav::Grid::dims(self.width, self.height);
        let cell = |v: Fx, n: usize| (v.floor_int().max(0) / crate::nav::CELL).min(n as i64 - 1) as i32;
        let (x0, x1) = (cell(c.x - reach[0], w), cell(c.x + reach[0], w));
        let (y0, y1) = (cell(c.y - reach[1], h), cell(c.y + reach[1], h));
        let no_build = |i: usize| self.terrain.get(i) == Some(&true) || self.decks.get(i) == Some(&true);
        (y0..=y1)
            .any(|y| (x0..=x1).any(|x| no_build(y as usize * w + x as usize) && under(crate::nav::Grid::centre(x, y))))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerSetup {
    pub faction: Faction,
    pub starting_credits: i64,
    /// Played by the built-in AI at this level; `None` for a human.
    pub ai: Option<AiLevel>,
    /// The chosen general of `faction`, or `None` to play the plain faction.
    pub general: Option<crate::defs::GeneralId>,
    /// The player's side: players with the same non-zero team are allies (they never shoot or
    /// splash each other, share their vision and win together); 0, the default, plays alone,
    /// as Generals' LAN lobby's "-" team.
    pub team: u8,
}

/// How strong the built-in AI plays. `Easy` is the original wave AI. `Normal` and `Hard`
/// judge the battle (army strength seen, threats at home, their own fights) before attacking,
/// retreat from losing fights, guard their constructors and expand when their base's supply
/// runs low. `Onslaught` runs no economy: its waves appear on a schedule (`crate::onslaught`)
/// and attack.
///
/// In a skirmish the levels also differ in pace (`AiLevel::pace`), and Easy plays with the
/// handicaps Zero Hour gives its campaign's Easy (there only in single-player, here borrowed
/// for the skirmish): its weapons fire at 80% of their rate (`SOLO_AI_EASY RATE_OF_FIRE 80%`)
/// and a human's units and buildings take two thirds of the damage it deals (their health at
/// 150%, `HumanSoloPlayerHealthBonus_Easy`). In a mission, whose own difficulty sets the pace,
/// Normal plays as Hard and Easy without handicaps.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum AiLevel {
    #[default]
    Easy,
    Normal,
    Hard,
    Onslaught,
}

/// A skirmish AI's pace: when its first attack may leave, how fast its army may grow, and
/// whether it adds factories beyond its core barracks and war factory when credits pile up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pace {
    /// No wave leaves and no support power is used before this tick; the base is still
    /// defended.
    pub first_attack: u32,
    /// Its army is limited by price, more the longer the match lasts (`ai::base`).
    pub limited: bool,
    pub extra_factories: bool,
}

impl AiLevel {
    /// The levels that play a skirmish; `Onslaught` is its own mode.
    pub const ALL: [AiLevel; 3] = [AiLevel::Easy, AiLevel::Normal, AiLevel::Hard];

    pub fn name(self) -> &'static str {
        match self {
            AiLevel::Easy => "Easy",
            AiLevel::Normal => "Normal",
            AiLevel::Hard => "Hard",
            AiLevel::Onslaught => "Onslaught",
        }
    }

    /// Its skirmish pace. Hard plays at full speed. Normal's first attack waits four minutes
    /// and Easy's six, time for a new player to stand up a base and a first army, and their
    /// armies are limited by the time played.
    pub fn pace(self) -> Pace {
        let second = crate::world::TICKS_PER_SECOND;
        match self {
            AiLevel::Easy => Pace { first_attack: 360 * second, limited: true, extra_factories: false },
            AiLevel::Normal => Pace { first_attack: 240 * second, limited: true, extra_factories: false },
            AiLevel::Hard | AiLevel::Onslaught => Pace { first_attack: 0, limited: false, extra_factories: true },
        }
    }

    /// Whether it judges the battle (`Normal`, `Hard`) rather than sending waves (`Easy`).
    pub fn judges(self) -> bool {
        matches!(self, AiLevel::Normal | AiLevel::Hard)
    }
}

#[derive(Clone, Debug)]
pub struct MatchSetup {
    pub map: MapDef,
    pub seed: u64,
    pub players: Vec<PlayerSetup>,
    /// Whether the satellite link goes now and then (`crate::link`), which only the
    /// AntiOrcCoalition feels; without one of them in the match it makes no difference.
    pub outages: bool,
}
