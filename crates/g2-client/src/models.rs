//! What a model on the battlefield is: a list of parts, each a primitive, a material slot and a
//! local transform relative to the entity's ground footprint (origin on the ground, Y up). The
//! sim radius sets the scale, so the footprint matches what the sim collides with. The models
//! themselves are sculpted (`sculpt.rs`, docs/STYLE.md); here are the parts and the colours.
//!
//! Every part is its own entity, so the tests cap the counts (120 per building, 30 per unit).
//! Parts that move say how (`Motion`); `procanim.rs` moves them.

use bevy::prelude::*;
use g2_sim::{Def, Faction};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Slot {
    /// Main hull/wall colour of the faction.
    Hull,
    /// Secondary panel colour (roofs, inner walls).
    Panel,
    /// Roof decking: plates and grilles laid on a flat roof, darker than the walls.
    Deck,
    /// Dark metal: vents, frames, rotor hubs.
    Dark,
    /// Track bands: dark links with a cleat across the run every `surface::TREAD_PITCH`.
    Tread,
    /// Saturated team colour (stripes, lights, flags).
    Team,
    /// Yellow/black construction and hazard colour.
    Hazard,
    /// Concrete pads and foundations.
    Concrete,
    /// Glass/emissive panels.
    Glow,
    /// Crate colours for GLA yards and supply piles (index picks one of several).
    Crate(u8),
    /// Oil: black, glossy.
    Oil,
    /// Wood pallets and planks.
    Wood,
    /// A sculpted model's painted plate, bare metal, and dull stuff (rubber, cloth, sacking):
    /// white here, since `sculpt.rs` colours each detail itself.
    Paint,
    Metal,
    Matte,
    /// Windows and canopies: dark, smooth, and full of the sky (`sky.rs`).
    Glass,
}

#[derive(Clone, Copy, Debug)]
pub enum Prim {
    Box,
    /// A piece of a sculpted model (`sculpt.rs`).
    Sculpt {
        model: u8,
        piece: u8,
    },
}

impl Slot {
    /// A number of its own for every slot, crate colours included, to key maps by.
    pub fn index(self) -> u8 {
        match self {
            Slot::Hull => 0,
            Slot::Panel => 1,
            Slot::Dark => 2,
            Slot::Team => 3,
            Slot::Hazard => 4,
            Slot::Concrete => 5,
            Slot::Glow => 6,
            Slot::Oil => 7,
            Slot::Wood => 8,
            Slot::Deck => 9,
            Slot::Tread => 10,
            Slot::Paint => 11,
            Slot::Metal => 12,
            Slot::Matte => 13,
            Slot::Glass => 14,
            Slot::Crate(i) => 16 + i % 5,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub prim: Prim,
    pub slot: Slot,
    /// Centre of the part.
    pub at: Vec3,
    /// Full size for boxes; (diameter, height, diameter) for cylinders; diameters for spheres.
    pub size: Vec3,
    pub yaw: f32,
    pub motion: Motion,
}

impl Part {
    fn with(self, motion: Motion) -> Part {
        Part { motion, ..self }
    }

    /// Where the part sits in its model at rest.
    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.at).with_rotation(Quat::from_rotation_y(self.yaw)).with_scale(self.size)
    }
}

/// How a part moves (`procanim.rs`); most stand still. Pivots are in the model's frame, as
/// `Part::at` is; rates are radians a second.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Motion {
    Still,
    /// Turns about a vertical axis through `pivot`: rotors, fan blades, radar sweeps.
    Spin {
        pivot: Vec3,
        rate: f32,
    },
    /// Turns about an axis along the model through `pivot`: propellers and ducted fans.
    Prop {
        pivot: Vec3,
        rate: f32,
    },
    /// Swings to and fro by up to `swing` about a vertical axis through `pivot`: cranes.
    Slew {
        pivot: Vec3,
        swing: f32,
        rate: f32,
    },
    /// Turns with the turret, toward the target, about a vertical axis through this point.
    Turret(Vec3),
    /// A gun barrel lying level at rest: it pitches up about a horizontal axis across the
    /// model through `trunnion` to the elevation of its shot, kicks back along its bore when it
    /// fires, and turns toward the target about a vertical axis through `pivot` (its turret's
    /// ring; a casemate gun's own breech, so it traverses in its mount). Of twin cannon each has a
    /// trunnion on its own side (`x`) and runs back only when it fires itself.
    Barrel {
        pivot: Vec3,
        trunnion: Vec3,
    },
    /// Barrels that turn about their common axis along the model through `hub` as they fire. On a
    /// gun mount (its `pivot` and `trunnion`) they move as a `Barrel` of it does besides.
    Rotary {
        hub: Vec3,
        mount: Option<(Vec3, Vec3)>,
    },
    /// Segment `k` (counted from the pole) of a cloth flag streaming downwind from a pole
    /// through `pole` (the flag's centre height), each segment `len` long: the segments ripple
    /// in a wave running out to the fly, which the wind's gusts swell and ease.
    Flag {
        pole: Vec3,
        k: u8,
        len: f32,
    },
    /// A track band, whose cleats run with the distance the vehicle covers.
    Tread,
    /// A wheel of this radius, rolling with the distance the vehicle covers.
    Wheel(f32),
    /// Part `limb` of man `k` of a model, who stands at `feet` on legs `hip` high.
    Soldier {
        k: u8,
        feet: Vec3,
        hip: f32,
        limb: Limb,
    },
    /// A collector's load and what it is lifted with, or part of a supply pile (`haul.rs`).
    Haul(Gear),
}

/// What of a load, or of the gear that lifts it, a part is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gear {
    /// The `k`th of `of` things that lie in their places: there while more than `k` are.
    Load {
        k: u8,
        of: u8,
    },
    /// The same, but brought there on the hook of this rig, and let down on it with the rest.
    Slung {
        k: u8,
        of: u8,
        rig: Rig,
    },
    /// The line from the rig to its hook, modelled as long as it is reeled in.
    Line(Rig),
    Hook(Rig),
    /// What hangs on the hook, there while something does.
    Held(Rig),
    /// The crane's arm, and what slides out of it, as long as from the arm's foot to the line.
    Boom(Rig),
    Slide(Rig),
}

/// Where a line runs down from: `top` at rest, on a crane turning about the upright through `foot`,
/// its arm along -Z.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rig {
    pub top: Vec3,
    pub foot: Option<Vec3>,
}

impl Motion {
    /// The motion of a part whose model is scaled by `s` about its origin.
    /// That of a model set down `by` from the middle.
    pub fn moved(self, by: Vec3) -> Motion {
        match self {
            Motion::Spin { pivot, rate } => Motion::Spin { pivot: pivot + by, rate },
            Motion::Prop { pivot, rate } => Motion::Prop { pivot: pivot + by, rate },
            m => m,
        }
    }

    pub fn scaled(self, s: f32) -> Motion {
        match self {
            Motion::Spin { pivot, rate } => Motion::Spin { pivot: pivot * s, rate },
            Motion::Prop { pivot, rate } => Motion::Prop { pivot: pivot * s, rate },
            Motion::Slew { pivot, swing, rate } => Motion::Slew { pivot: pivot * s, swing, rate },
            Motion::Turret(pivot) => Motion::Turret(pivot * s),
            Motion::Barrel { pivot, trunnion } => Motion::Barrel { pivot: pivot * s, trunnion: trunnion * s },
            Motion::Rotary { hub, mount } => Motion::Rotary { hub: hub * s, mount: mount.map(|(p, t)| (p * s, t * s)) },
            Motion::Flag { pole, k, len } => Motion::Flag { pole: pole * s, k, len: len * s },
            Motion::Wheel(radius) => Motion::Wheel(radius * s),
            Motion::Soldier { k, feet, hip, limb } => {
                let limb = match limb {
                    Limb::Arms(y) => Limb::Arms(y * s),
                    Limb::Hold(y) => Limb::Hold(y * s),
                    Limb::Parcel(y) => Limb::Parcel(y * s),
                    l => l,
                };
                Motion::Soldier { k, feet: feet * s, hip: hip * s, limb }
            }
            Motion::Haul(gear) => {
                let of = |r: Rig| Rig { top: r.top * s, foot: r.foot.map(|f| f * s) };
                Motion::Haul(match gear {
                    Gear::Load { .. } => gear,
                    Gear::Slung { k, of: n, rig } => Gear::Slung { k, of: n, rig: of(rig) },
                    Gear::Line(r) => Gear::Line(of(r)),
                    Gear::Hook(r) => Gear::Hook(of(r)),
                    Gear::Held(r) => Gear::Held(of(r)),
                    Gear::Boom(r) => Gear::Boom(of(r)),
                    Gear::Slide(r) => Gear::Slide(of(r)),
                })
            }
            m => m,
        }
    }

    /// Whether a part is only there at times, so that it neither shades nor buries the others.
    pub fn comes_and_goes(self) -> bool {
        matches!(
            self,
            Motion::Haul(Gear::Load { .. } | Gear::Slung { .. } | Gear::Held(_))
                | Motion::Soldier { limb: Limb::Hold(_) | Limb::Parcel(_), .. }
        )
    }

    /// Whether a model standing still for its picture does without it.
    pub fn out_of_sight(self) -> bool {
        matches!(self, Motion::Haul(Gear::Held(_)) | Motion::Soldier { limb: Limb::Hold(_) | Limb::Parcel(_), .. })
    }
}

/// Which part of a soldier a part is: legs swing from the hip, a launcher rests on the
/// shoulder; the rest moves with the body.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Limb {
    Body,
    Launcher,
    /// Arms and what they hold, modelled as it is fired and lowered otherwise, turning about
    /// the shoulders this high.
    Arms(f32),
    /// A worker's arms round a box, instead of `Arms` while he has one or bends for one, and the box.
    Hold(f32),
    Parcel(f32),
    LeftLeg,
    RightLeg,
}

/// Radians a second a rotor turns.
pub const ROTOR_SPEED: f32 = 18.0;

fn bx(slot: Slot, at: Vec3, size: Vec3) -> Part {
    Part { prim: Prim::Box, slot, at, size, yaw: 0.0, motion: Motion::Still }
}

/// Box resting on `y0`, centred at `(x, z)`.
fn block(slot: Slot, x: f32, z: f32, y0: f32, w: f32, h: f32, d: f32) -> Part {
    bx(slot, Vec3::new(x, y0 + h / 2.0, z), Vec3::new(w, h, d))
}

/// Height of a soldier's hips: the top of his legs, which swing from there.
pub const SOLDIER_HIP: f32 = 0.6;

/// The Thunderfist's stabiliser legs, fully out; the view scales them across while it sets up
/// or packs up and hides them while packed.
pub fn outriggers(def: &Def) -> Vec<Part> {
    let r = def.hull[1].to_f32() * 1.2;
    let (l, wd) = (r * 2.4, r * 1.35);
    let mut p = Vec::new();
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        p.push(block(Slot::Dark, x * wd * 0.85, z * l * 0.32, 0.15, 0.5, 0.3, 0.5));
        p.push(block(Slot::Panel, x * wd * 0.63, z * l * 0.32, 0.45, wd * 0.45, 0.2, 0.25));
    }
    p
}

/// Construction site: grey steel scaffolding with team-coloured safety netting on two sides and a
/// single tower crane. `w` is the footprint. Steel parts use `Slot::Panel`; netting `Slot::Team`.
pub fn scaffold(w: f32, height: f32) -> Vec<Part> {
    let mut p = Vec::new();
    let t = 0.3;
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        p.push(block(Slot::Panel, x * w / 2.0, z * w / 2.0, 0.0, t, height, t));
    }
    for k in 1..=2 {
        let y = height * k as f32 / 2.0;
        p.push(bx(Slot::Panel, Vec3::new(0.0, y, -w / 2.0), Vec3::new(w, t, t)));
        p.push(bx(Slot::Panel, Vec3::new(0.0, y, w / 2.0), Vec3::new(w, t, t)));
        p.push(bx(Slot::Panel, Vec3::new(-w / 2.0, y, 0.0), Vec3::new(t, t, w)));
        p.push(bx(Slot::Panel, Vec3::new(w / 2.0, y, 0.0), Vec3::new(t, t, w)));
    }
    // Netting hangs on the two far sides only, so the rising building stays visible.
    p.push(bx(Slot::Team, Vec3::new(0.0, height * 0.6, -w / 2.0 - 0.1), Vec3::new(w * 0.95, height * 0.7, 0.08)));
    p.push(bx(Slot::Team, Vec3::new(-w / 2.0 - 0.1, height * 0.6, 0.0), Vec3::new(0.08, height * 0.7, w * 0.95)));
    // Tower crane: lattice mast at one corner, counter-jib and hook block; the jib and its hook
    // slew to and fro over the site while it builds.
    let (cx, cz) = (w * 0.42, -w * 0.42);
    let slew = Motion::Slew { pivot: Vec3::new(cx, 0.0, cz), swing: 0.6, rate: 0.35 };
    p.push(block(Slot::Dark, cx, cz, 0.0, 0.7, height + 4.0, 0.7));
    let mut jib = block(Slot::Team, cx, cz, height + 3.6, 0.5, 0.5, w * 0.8).with(slew);
    jib.at.z += w * 0.3;
    p.push(jib);
    p.push(block(Slot::Dark, cx, cz - w * 0.15, height + 3.4, 1.0, 0.8, 1.0).with(slew));
    p.push(block(Slot::Dark, cx, cz + w * 0.55, height - 1.0, 0.12, 4.2, 0.12).with(slew));
    p
}

/// Team colours, in the order players claim them: the factions' own (EU teal, APA red, GLA
/// sand, AOC green) first, then colours that read apart from those on the ground and under fog.
pub const TEAM_PALETTE: [Color; 8] = [
    Color::srgb(0.10, 0.62, 0.78),
    Color::srgb(0.80, 0.14, 0.10),
    Color::srgb(0.80, 0.62, 0.20),
    Color::srgb(0.30, 0.72, 0.22),
    Color::srgb(0.58, 0.30, 0.78),
    Color::srgb(0.92, 0.45, 0.08),
    Color::srgb(0.88, 0.88, 0.86),
    Color::srgb(0.16, 0.28, 0.80),
];

/// Each player's index into `TEAM_PALETTE`: their faction's own colour unless an earlier
/// player already holds it, else the first colour nobody holds. Two players never share one.
pub fn team_slots(factions: &[Faction]) -> Vec<usize> {
    let mut taken = [false; TEAM_PALETTE.len()];
    factions
        .iter()
        .map(|&f| {
            let own = f as usize;
            let i = if taken[own] { taken.iter().position(|&t| !t).unwrap_or(own) } else { own };
            taken[i] = true;
            i
        })
        .collect()
}

/// Material colours per faction (sRGB); the hulls carry the faction's character. `Slot::Team`
/// here is the faction's own colour, for previews; in a match each player's comes from
/// `team_slots`.
pub fn color(faction: Option<Faction>, slot: Slot) -> Color {
    let f = faction.unwrap_or(Faction::Gla);
    match slot {
        // Tuned against the 2013 footage under our grade: EU a warm mid grey (near-white blew
        // out in the sun), APA dark steel, GLA rust-brown scrap; hazard trim leans orange.
        Slot::Hull => match f {
            Faction::Eu => Color::srgb(0.60, 0.60, 0.58),
            Faction::Apa => Color::srgb(0.32, 0.33, 0.34),
            Faction::Gla => Color::srgb(0.46, 0.37, 0.27),
            Faction::Aoc => Color::srgb(0.40, 0.42, 0.31),
        },
        Slot::Panel => match f {
            Faction::Eu => Color::srgb(0.44, 0.45, 0.45),
            Faction::Apa => Color::srgb(0.21, 0.22, 0.23),
            Faction::Gla => Color::srgb(0.36, 0.30, 0.23),
            Faction::Aoc => Color::srgb(0.30, 0.32, 0.23),
        },
        // The footage's EU roofs are darker than their walls: grating and deck plates measure
        // about 96-103 sRGB luminance in [dtl2Q_tUDDQ] at 270 s, against 124 on the lit wall tops.
        Slot::Deck => match f {
            Faction::Eu => Color::srgb(0.31, 0.31, 0.32),
            Faction::Apa => Color::srgb(0.17, 0.18, 0.19),
            Faction::Gla => Color::srgb(0.30, 0.25, 0.19),
            Faction::Aoc => Color::srgb(0.24, 0.24, 0.18),
        },
        Slot::Dark | Slot::Tread => Color::srgb(0.11, 0.11, 0.12),
        Slot::Team => TEAM_PALETTE[f as usize],
        Slot::Hazard => Color::srgb(0.90, 0.52, 0.08),
        Slot::Concrete => Color::srgb(0.42, 0.40, 0.36),
        // Lamplight in people's windows, the sides' own in theirs.
        Slot::Glow if faction.is_none() => Color::srgb(0.80, 0.52, 0.22),
        Slot::Glow => Color::srgb(0.35, 0.75, 0.85),
        Slot::Crate(i) => [
            Color::srgb(0.50, 0.31, 0.25),
            Color::srgb(0.35, 0.40, 0.28),
            Color::srgb(0.58, 0.50, 0.36),
            Color::srgb(0.34, 0.38, 0.41),
            Color::srgb(0.56, 0.38, 0.26),
        ][i as usize % 5],
        Slot::Oil => Color::srgb(0.02, 0.02, 0.02),
        Slot::Wood => Color::srgb(0.38, 0.28, 0.17),
        Slot::Paint | Slot::Metal | Slot::Matte | Slot::Glass => Color::WHITE,
    }
}

/// `def`'s model, which is sculpted (`sculpt.rs`).
pub fn parts_for(def: &Def) -> Vec<Part> {
    let Some(model) = crate::sculpt::model_of(def.name) else { return Vec::new() };
    crate::sculpt::parts_for(model, def.radius.to_f32())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_def_has_a_model_that_stays_inside_its_footprint() {
        let rules = g2_rules::rules();
        for def in rules.defs.iter() {
            let parts = parts_for(def);
            assert!(!parts.is_empty(), "{} has no model", def.name);
            let r = def.radius.to_f32();
            let reach_limit = if def.is_unit() && def.armour != g2_sim::Armour::Infantry { 2.0 } else { 1.3 };
            for p in &parts {
                let reach = Vec2::new(p.at.x, p.at.z).length() - p.size.x.max(p.size.z) / 2.0;
                // A ship is far longer than the circle it keeps clear.
                let limit = (r * reach_limit).max(def.body.filter(|_| def.floats).map_or(0.0, |b| b[1].to_f32()));
                assert!(reach <= limit, "{} part at {:?} pokes out of its {r} footprint", def.name, p.at);
            }
        }
    }

    /// The hull the sim keeps out of others (`Def::body`) is the one drawn, without its gun: a model
    /// that outgrew it would show up in its neighbours.
    #[test]
    fn hulls_are_as_big_as_they_are_drawn() {
        let mut off = Vec::new();
        for def in g2_rules::rules().defs.iter().filter(|d| d.is_unit()) {
            let Some(body) = def.body.map(|b| b.map(|b| b.to_f32())) else {
                assert_eq!(def.armour, g2_sim::Armour::Infantry, "{} has no body", def.name);
                continue;
            };
            let hull = |m: Motion| matches!(m, Motion::Still | Motion::Tread | Motion::Wheel(_)) || def.flies();
            let (mut wide, mut front, mut back) = (0.0_f32, 0.0_f32, 0.0_f32);
            for p in parts_for(def).iter().filter(|p| hull(p.motion)) {
                wide = wide.max(p.at.x.abs() + p.size.x / 2.0);
                front = front.max(p.at.z + p.size.z / 2.0);
                back = back.max(p.size.z / 2.0 - p.at.z);
            }
            let near = |a: f32, b: f32| (a / b - 1.0).abs() < 0.1;
            if !near(wide, body[0]) || !near((front + back) / 2.0, body[1]) {
                off.push(format!("{}: drawn {wide} by {}, body {body:?}", def.name, (front + back) / 2.0));
            }
        }
        assert!(off.is_empty(), "{off:#?}");
    }

    /// Vehicles keep out of the box a building stands on in the sim: `Def::body`, or a square of nine
    /// tenths of its circle. It is about the one drawn.
    #[test]
    fn buildings_stand_on_the_box_they_are_drawn_on() {
        let mut off = Vec::new();
        for def in g2_rules::rules().defs.iter().filter(|d| d.is_building()) {
            let square = [def.radius.to_f32() * 0.9; 2];
            let body = def.body.map_or(square, |b| b.map(|b| b.to_f32()));
            // What a vehicle would touch: not roofs and masts higher up.
            let low = |p: &&Part| p.at.y - p.size.y / 2.0 < 2.5;
            let (mut wide, mut long) = (0.0_f32, 0.0_f32);
            for p in parts_for(def).iter().filter(low) {
                wide = wide.max(p.at.x.abs() + p.size.x / 2.0);
                long = long.max(p.at.z.abs() + p.size.z / 2.0);
            }
            if wide / body[0] > 1.25 || long / body[1] > 1.25 {
                off.push(format!("{}: drawn {wide} by {long}, box {body:?}", def.name));
            }
        }
        assert!(off.is_empty(), "{off:#?}");
    }

    /// How large the vehicles are drawn is Zero Hour's: their hulls' width and length, but for
    /// barrels, blades and bumpers. With `--nocapture` it prints everyone's size, in its units.
    #[test]
    fn vehicles_are_drawn_as_large_as_their_hulls() {
        for def in g2_rules::rules().defs.iter().filter(|d| d.faction.is_some()) {
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for p in parts_for(def) {
                (lo, hi) = (lo.min(p.at - p.size / 2.0), hi.max(p.at + p.size / 2.0));
            }
            let s = (hi - lo) * 4.0;
            println!("{}: {:.1} long, {:.1} wide, {:.1} high", def.name, s.z, s.x, s.y);
            if !def.is_unit() || def.flies() {
                continue;
            }
            if def.armour == g2_sim::Armour::Infantry {
                assert!(def.crowd > 0 || (11.5..14.0).contains(&s.y), "{} stands {:.1} tall", def.name, s.y);
                continue;
            }
            let [length, width] = def.hull.map(|h| h.to_f32() * 8.0);
            assert!((0.70..1.55).contains(&(s.x / width)), "{}: {:.1} wide, not {width}", def.name, s.x);
            assert!((0.77..1.65).contains(&(s.z / length)), "{}: {:.1} long, not {length}", def.name, s.z);
        }
    }

    /// Every part is a mesh and an entity, so the counts are a performance budget, not a
    /// style choice.
    #[test]
    fn every_model_stays_inside_its_part_budget() {
        let rules = g2_rules::rules();
        for def in rules.defs.iter() {
            let parts = parts_for(def);
            let cap = if def.is_building() { 120 } else { 30 };
            assert!(parts.len() <= cap, "{} needs {} parts, its budget is {cap}", def.name, parts.len());
        }
    }
}
