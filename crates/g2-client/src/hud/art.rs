//! The interface's icons (docs/STYLE.md, "Interface"): class silhouettes and its own signs,
//! drawn into small images once at startup, and what a control looks like in each state. The
//! shapes are ours; nothing is traced from the alpha's HUD.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use g2_sim::defs::{Armour, BuildingRole, Def, GeneralId, PowerKind};
use g2_sim::{Class, Faction};

use crate::theme::{ACCENT, veil};

const ICON: u32 = 64;

/// A local player's own colour: EU teal, APA red, GLA sand and AOC sunflower, as the team palette (`models.rs`),
/// lifted to read on a dark surface.
pub(crate) fn trim(f: Faction) -> Color {
    match f {
        Faction::Eu => super::TEAL,
        Faction::Apa => Color::srgb(0.90, 0.26, 0.18),
        Faction::Gla => Color::srgb(0.90, 0.72, 0.34),
        Faction::Aoc => Color::srgb(0.98, 0.80, 0.16),
    }
}

/// A button face's look, by state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Face {
    Idle,
    /// Under the cursor, or a support power that is ready.
    Hover,
    /// Held down, or the slot being placed or the power being aimed.
    Pressed,
    /// Nothing to do now: a slot the player can't afford, a power not available.
    Off,
    /// An empty slot.
    Empty,
}

impl Face {
    /// The control's fill and edge.
    pub(crate) fn colors(self) -> (Color, Color) {
        match self {
            Face::Idle => (veil(0.15), veil(0.2)),
            Face::Hover => (veil(0.27), ACCENT),
            Face::Pressed => (ACCENT.with_alpha(0.14), ACCENT),
            Face::Off => (veil(0.07), veil(0.12)),
            Face::Empty => (veil(0.03), veil(0.08)),
        }
    }
}

/// Silhouettes for the selection portrait, the build buttons and the support powers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Icon {
    Infantry,
    Vehicle,
    Aircraft,
    Dozer,
    Collector,
    Hq,
    Factory,
    Power,
    Supply,
    Derrick,
    Lab,
    Defense,
    Missile,
    Building,
    Barrage,
    Repair,
    Cloak,
    Recon,
    Upgrade,
    Duck,
    Star,
    // The generals' emblems, in their order (`of_general`).
    Zenith,
    Prism,
    Skyhammer,
    IronTide,
    TenThousand,
    CriticalMass,
    GreenWind,
    Mirage,
    ShortFuse,
    HiveMind,
    LongShot,
    OpenSecret,
    // The interface's own signs, plain where the silhouettes above carry an outline.
    Menu,
    Pause,
    Bolt,
    Down,
    Up,
    Left,
    Right,
    Check,
    Cross,
    /// A dish struck through: no link.
    Unlinked,
}

const ICONS: [Icon; 43] = [
    Icon::Infantry,
    Icon::Vehicle,
    Icon::Aircraft,
    Icon::Dozer,
    Icon::Collector,
    Icon::Hq,
    Icon::Factory,
    Icon::Power,
    Icon::Supply,
    Icon::Derrick,
    Icon::Lab,
    Icon::Defense,
    Icon::Missile,
    Icon::Building,
    Icon::Barrage,
    Icon::Repair,
    Icon::Cloak,
    Icon::Recon,
    Icon::Upgrade,
    Icon::Duck,
    Icon::Star,
    Icon::Zenith,
    Icon::Prism,
    Icon::Skyhammer,
    Icon::IronTide,
    Icon::TenThousand,
    Icon::CriticalMass,
    Icon::GreenWind,
    Icon::Mirage,
    Icon::ShortFuse,
    Icon::HiveMind,
    Icon::LongShot,
    Icon::OpenSecret,
    Icon::Menu,
    Icon::Pause,
    Icon::Bolt,
    Icon::Down,
    Icon::Up,
    Icon::Left,
    Icon::Right,
    Icon::Check,
    Icon::Cross,
    Icon::Unlinked,
];

impl Icon {
    /// One of the interface's own signs: tinted by whoever shows it, so it has no outline.
    fn is_sign(self) -> bool {
        self as usize >= Icon::Menu as usize
    }

    /// The emblem of one of the generals (`g2_rules::ids::generals`).
    pub(crate) fn of_general(id: GeneralId) -> Icon {
        let last = Icon::OpenSecret as usize;
        ICONS.get(Icon::Zenith as usize + id.0 as usize).copied().filter(|&i| i as usize <= last).unwrap_or(Icon::Star)
    }

    /// What a def is at a glance: infantry before collector (GLA workers gather on foot), then
    /// the vehicle's job, a building's role.
    pub(crate) fn of_def(def: &Def) -> Icon {
        match def.class {
            Class::Unit { .. } if def.armour == Armour::Infantry => Icon::Infantry,
            Class::Unit { collector: Some(_), .. } => Icon::Collector,
            Class::Unit { constructor: true, .. } => Icon::Dozer,
            Class::Unit { flies: true, .. } => Icon::Aircraft,
            Class::Unit { .. } => Icon::Vehicle,
            Class::Building { role, .. } => match role {
                BuildingRole::CommandCenter => Icon::Hq,
                BuildingRole::SupplyCenter => Icon::Supply,
                BuildingRole::PowerPlant => Icon::Power,
                BuildingRole::Factory => Icon::Factory,
                BuildingRole::Lab => Icon::Lab,
                BuildingRole::Defense => Icon::Defense,
                BuildingRole::Superweapon => Icon::Missile,
                BuildingRole::Civilian | BuildingRole::Bunker | BuildingRole::Tunnel => Icon::Building,
            },
            Class::SupplyPile => Icon::Supply,
            Class::OilWell => Icon::Derrick,
        }
    }

    pub(crate) fn of_power(kind: &PowerKind) -> Icon {
        match kind {
            PowerKind::Beam { .. } => Icon::Barrage,
            // An area power: a blast for one that hits the enemy, the cross for one that helps.
            PowerKind::Field(f) if f.emp || f.enemies.iter().any(Option::is_some) => Icon::Barrage,
            PowerKind::Field(_) => Icon::Repair,
            // One alone is a drone that looks about.
            PowerKind::Ambush { count: 1, .. } => Icon::Recon,
            PowerKind::Ambush { .. } => Icon::Infantry,
            PowerKind::Flyby { cargo: g2_sim::defs::Cargo::Unit(_), .. } => Icon::Infantry,
            PowerKind::Flyby { .. } | PowerKind::Gunship { .. } => Icon::Aircraft,
            PowerKind::Volley { origin: g2_sim::defs::Origin::There, .. } => Icon::Aircraft,
            PowerKind::Volley { origin: g2_sim::defs::Origin::Water, .. } => Icon::Duck,
            PowerKind::Shelling { .. } | PowerKind::Volley { .. } => Icon::Missile,
            PowerKind::Scramble { .. } => Icon::Cloak,
            PowerKind::Raise { .. } => Icon::Building,
            PowerKind::CashHack { .. } => Icon::Supply,
        }
    }
}

#[derive(Resource)]
pub(crate) struct HudArt {
    /// By `Icon as usize`.
    icons: Vec<Handle<Image>>,
}

impl HudArt {
    pub(crate) fn icon(&self, i: Icon) -> Handle<Image> {
        self.icons[i as usize].clone()
    }
}

/// Draws every icon once.
pub(crate) fn make(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    let Some(mut images) = images else { return };
    let draw = |i: Icon| {
        paint(ICON, |p| match shape(i, p) {
            d if i.is_sign() => [1.0, 1.0, 1.0, 0.5 - d],
            d => silhouette(d, p),
        })
    };
    let icons = ICONS.iter().map(|&i| images.add(draw(i))).collect();
    commands.insert_resource(HudArt { icons });
}

fn paint(side: u32, f: impl Fn(Vec2) -> [f32; 4]) -> Image {
    let mut data = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            let c = f(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
            data.extend(c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
    let mut image = Image::new(
        Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = bevy::image::ImageSampler::linear();
    image
}

/// A light silhouette, shaded darker toward its foot, with a soft dark outline, from a signed
/// distance (negative inside) in the icon's 64-pixel space.
fn silhouette(d: f32, p: Vec2) -> [f32; 4] {
    let fill = (0.5 - d).clamp(0.0, 1.0);
    let a = fill.max((2.2 - d).clamp(0.0, 1.0) * 0.8);
    let shade = 1.0 - 0.3 * p.y / ICON as f32;
    let c = if a > 0.0 { shade * fill / a } else { 0.0 };
    [c, c, c, a]
}

fn circle(p: Vec2, c: Vec2, r: f32) -> f32 {
    p.distance(c) - r
}

/// A box of half-size `h` about `c` with corners rounded by `r`.
fn rect(p: Vec2, c: Vec2, h: Vec2, r: f32) -> f32 {
    let q = (p - c).abs() - h + Vec2::splat(r);
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
}

/// A capsule from `a` to `b`, radius `r`.
fn seg(p: Vec2, a: Vec2, b: Vec2, r: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);
    (pa - ba * h).length() - r
}

/// Any simple polygon (Inigo Quilez's exact polygon distance).
fn poly(p: Vec2, v: &[Vec2]) -> f32 {
    let mut d = (p - v[0]).length_squared();
    let mut s = 1.0;
    let mut j = v.len() - 1;
    for i in 0..v.len() {
        let (e, w) = (v[j] - v[i], p - v[i]);
        let b = w - e * (w.dot(e) / e.dot(e)).clamp(0.0, 1.0);
        d = d.min(b.length_squared());
        let c = [p.y >= v[i].y, p.y < v[j].y, e.x * w.y > e.y * w.x];
        if c.iter().all(|&c| c) || c.iter().all(|&c| !c) {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

fn union(ds: &[f32]) -> f32 {
    ds.iter().copied().fold(f32::MAX, f32::min)
}

/// `a` with `b` cut out of it.
fn minus(a: f32, b: f32) -> f32 {
    a.max(-b)
}

/// The icon shapes, in a 64-pixel square, y down, standing on about y = 56.
fn shape(icon: Icon, p: Vec2) -> f32 {
    let v = Vec2::new;
    match icon {
        Icon::Star => {
            let tip = |k: usize| {
                let (s, c) = (k as f32 * std::f32::consts::PI / 5.0).sin_cos();
                let r = if k.is_multiple_of(2) { 27.0 } else { 11.5 };
                v(32.0 + s * r, 33.0 - c * r)
            };
            poly(p, &std::array::from_fn::<_, 10, _>(tip))
        }
        // A ring in orbit and the beam below it.
        Icon::Zenith => union(&[
            minus(circle(p, v(32.0, 18.0), 14.0), circle(p, v(32.0, 18.0), 9.0)),
            circle(p, v(32.0, 18.0), 4.0),
            poly(p, &[v(29.0, 35.0), v(35.0, 35.0), v(46.0, 59.0), v(18.0, 59.0)]),
        ]),
        // A ray in on one side, three out on the other.
        Icon::Prism => union(&[
            minus(
                poly(p, &[v(30.0, 10.0), v(53.0, 52.0), v(7.0, 52.0)]),
                poly(p, &[v(30.0, 21.0), v(44.0, 46.5), v(16.0, 46.5)]),
            ),
            seg(p, v(3.0, 38.0), v(16.0, 33.0), 1.6),
            seg(p, v(46.0, 29.0), v(61.0, 22.0), 1.6),
            seg(p, v(48.0, 33.0), v(61.0, 31.0), 1.6),
            seg(p, v(50.0, 37.0), v(61.0, 40.0), 1.6),
        ]),
        // A hammer with wings.
        Icon::Skyhammer => {
            let q = v((p.x - 32.0).abs(), p.y);
            union(&[
                rect(p, v(32.0, 17.0), v(10.0, 8.0), 2.0),
                rect(p, v(32.0, 40.0), v(3.0, 19.0), 1.5),
                poly(q, &[v(12.0, 14.0), v(30.0, 8.0), v(27.0, 17.0), v(12.0, 21.0)]),
                poly(q, &[v(12.0, 23.0), v(26.0, 20.0), v(22.0, 28.0), v(9.0, 28.5)]),
            ])
        }
        // A tank head-on, two guns in its turret.
        Icon::IronTide => {
            let q = v((p.x - 32.0).abs(), p.y);
            union(&[
                rect(q, v(20.0, 46.0), v(6.0, 11.0), 2.5),
                poly(q, &[v(-1.0, 35.0), v(16.0, 35.0), v(12.5, 50.0), v(-1.0, 50.0)]),
                minus(
                    poly(q, &[v(-1.0, 17.0), v(12.0, 17.0), v(17.0, 32.0), v(-1.0, 32.0)]),
                    minus(circle(q, v(6.0, 25.0), 4.4), circle(q, v(6.0, 25.0), 1.8)),
                ),
            ])
        }
        // One in front, and those behind.
        Icon::TenThousand => {
            let q = v((p.x - 32.0).abs(), p.y);
            let man = |c: Vec2, s: f32| {
                union(&[circle(q, c, 6.5 * s), rect(q, c + v(0.0, 20.0 * s), v(10.0, 11.5) * s, 6.0 * s)])
            };
            let front = man(v(0.0, 21.0), 1.25);
            front.min(minus(man(v(19.0, 17.0), 1.0), front - 3.0))
        }
        // The sign for what radiates.
        Icon::CriticalMass => {
            let q = p - v(32.0, 33.0);
            let sixth = std::f32::consts::FRAC_PI_3;
            // The angle to the nearest blade's middle: up left, up right and down.
            let off = (q.y.atan2(q.x) + sixth / 2.0).rem_euclid(2.0 * sixth) - sixth;
            let r = q.length();
            let blade = (r - 27.0).max(9.0 - r).max((off.abs() - sixth / 2.0) * r.max(1.0));
            blade.min(r - 5.0)
        }
        // A drop of it.
        Icon::GreenWind => {
            let drop = union(&[
                circle(p, v(32.0, 40.0), 17.0),
                poly(p, &[v(32.0, 5.0), v(46.6, 31.5), v(32.0, 40.0), v(17.4, 31.5)]),
            ]);
            let gleam = minus(circle(p, v(32.0, 40.0), 11.5), circle(p, v(35.5, 37.0), 11.5));
            minus(drop, gleam)
        }
        // An eye that sees nothing.
        Icon::Mirage => {
            let lens = circle(p, v(32.0, 52.0), 32.0).max(circle(p, v(32.0, 14.0), 32.0));
            let eye = minus(lens, minus(circle(p, v(32.0, 33.0), 9.5), circle(p, v(32.0, 33.0), 4.5)));
            let (a, b) = (v(12.0, 55.0), v(52.0, 11.0));
            minus(eye, seg(p, a, b, 5.0)).min(seg(p, a, b, 2.2))
        }
        // A bomb whose fuse is lit.
        Icon::ShortFuse => {
            let spark = |k: f32| {
                let (s, c) = (k * std::f32::consts::FRAC_PI_3).sin_cos();
                seg(p, v(52.0, 13.0) + v(s, c) * 3.5, v(52.0, 13.0) + v(s, c) * 8.0, 1.2)
            };
            union(&[
                minus(
                    circle(p, v(27.0, 40.0), 18.0),
                    minus(circle(p, v(27.0, 40.0), 13.0), circle(p, v(30.5, 43.5), 14.5)),
                ),
                poly(p, &[v(33.0, 19.0), v(43.0, 26.5), v(39.0, 32.0), v(29.0, 24.0)]),
                seg(p, v(38.0, 23.0), v(45.0, 15.0), 1.6),
                spark(0.0).min(spark(1.0)).min(spark(2.0)).min(spark(3.0)).min(spark(4.0)).min(spark(5.0)),
            ])
        }
        // It floats, and looks past you.
        Icon::Duck => union(&[
            minus(circle(p, v(24.0, 18.0), 11.0), circle(p, v(20.0, 15.5), 2.4)),
            poly(p, &[v(14.5, 16.0), v(14.5, 23.5), v(3.0, 23.0), v(4.0, 19.0)]),
            poly(
                p,
                &[
                    v(14.0, 31.0),
                    v(33.0, 24.0),
                    v(42.0, 32.0),
                    v(59.0, 24.0),
                    v(56.0, 40.0),
                    v(47.0, 49.0),
                    v(20.0, 49.0),
                    v(11.0, 41.0),
                ],
            ),
            seg(p, v(6.0, 57.0), v(58.0, 57.0), 2.0),
        ]),
        // Four propellers on a comb of the hive.
        Icon::HiveMind => {
            let q = v((p.x - 32.0).abs(), (p.y - 32.0).abs());
            let comb = |r: f32| q.y.max(q.x * 0.866 + q.y * 0.5) - r;
            union(&[
                minus(comb(13.0), minus(comb(8.5), comb(4.0))),
                seg(q, v(8.0, 8.0), v(20.0, 20.0), 2.2),
                minus(
                    circle(q, v(20.0, 20.0), 9.5),
                    minus(circle(q, v(20.0, 20.0), 6.5), circle(q, v(20.0, 20.0), 2.6)),
                ),
            ])
        }
        // An arc from here to there, and there is a cross.
        Icon::LongShot => {
            let ring = minus(circle(p, v(32.0, 50.0), 25.5), circle(p, v(32.0, 50.0), 21.0));
            let arc = ring.max(p.y - 48.0).max(p.x - 47.0);
            union(&[
                arc,
                poly(p, &[v(39.0, 27.5), v(49.0, 20.5), v(55.5, 40.0)]),
                seg(p, v(50.0, 47.0), v(61.0, 58.0), 2.2),
                seg(p, v(61.0, 47.0), v(50.0, 58.0), 2.2),
                rect(p, v(9.0, 53.5), v(7.0, 3.0), 1.0),
            ])
        }
        // Whoever that is behind the newspaper.
        Icon::OpenSecret => {
            let paper = rect(p, v(32.0, 43.0), v(24.0, 16.0), 2.0);
            let fold = seg(p, v(32.0, 26.0), v(32.0, 60.0), 1.0);
            let eyes = circle(p, v(23.0, 38.0), 3.8).min(circle(p, v(41.0, 38.0), 3.8));
            let lines = union(&[
                seg(p, v(13.0, 49.0), v(27.0, 49.0), 1.2),
                seg(p, v(37.0, 49.0), v(51.0, 49.0), 1.2),
                seg(p, v(13.0, 54.0), v(24.0, 54.0), 1.2),
                seg(p, v(37.0, 54.0), v(48.0, 54.0), 1.2),
            ]);
            union(&[
                minus(paper, fold.min(eyes).min(lines)),
                poly(p, &[v(21.0, 21.0), v(23.5, 8.0), v(40.5, 8.0), v(43.0, 21.0)]),
                rect(p, v(32.0, 21.5), v(19.0, 2.6), 2.5),
            ])
        }
        Icon::Infantry => union(&[
            circle(p, v(30.0, 13.0), 6.0),
            rect(p, v(30.0, 29.0), v(7.0, 10.0), 3.0),
            seg(p, v(27.0, 38.0), v(23.0, 55.0), 3.5),
            seg(p, v(33.0, 38.0), v(38.0, 55.0), 3.5),
            seg(p, v(18.0, 27.0), v(52.0, 21.0), 1.8),
            seg(p, v(30.0, 23.0), v(42.0, 26.0), 2.8),
        ]),
        Icon::Vehicle => {
            let wheels = union(&[14.0, 24.0, 34.0, 44.0, 54.0].map(|x| circle(p, v(x, 48.0), 2.4)));
            union(&[
                minus(rect(p, v(32.0, 48.0), v(26.0, 6.0), 5.5), wheels),
                poly(p, &[v(9.0, 42.0), v(55.0, 42.0), v(51.0, 34.0), v(15.0, 34.0)]),
                rect(p, v(28.0, 29.0), v(10.0, 5.5), 3.0),
                seg(p, v(36.0, 28.0), v(60.0, 26.0), 1.8),
            ])
        }
        Icon::Aircraft => union(&[
            poly(p, &[v(32.0, 4.0), v(36.0, 14.0), v(36.0, 50.0), v(32.0, 58.0), v(28.0, 50.0), v(28.0, 14.0)]),
            poly(p, &[v(32.0, 20.0), v(60.0, 42.0), v(60.0, 46.0), v(32.0, 38.0), v(4.0, 46.0), v(4.0, 42.0)]),
            poly(p, &[v(32.0, 46.0), v(44.0, 57.0), v(44.0, 60.0), v(32.0, 56.0), v(20.0, 60.0), v(20.0, 57.0)]),
        ]),
        Icon::Dozer => union(&[
            rect(p, v(36.0, 49.0), v(18.0, 5.5), 5.0),
            rect(p, v(37.0, 38.0), v(15.0, 7.0), 2.0),
            minus(rect(p, v(42.0, 25.0), v(8.0, 7.0), 1.5), rect(p, v(43.0, 24.0), v(5.0, 3.5), 0.5)),
            poly(p, &[v(4.0, 30.0), v(12.0, 32.0), v(12.0, 55.0), v(4.0, 55.0)]),
            seg(p, v(12.0, 44.0), v(24.0, 40.0), 2.2),
            seg(p, v(30.0, 31.0), v(30.0, 20.0), 1.5),
        ]),
        Icon::Collector => {
            let hubs = union(&[14.0, 32.0, 51.0].map(|x| circle(p, v(x, 48.0), 2.0)));
            union(&[
                minus(
                    poly(p, &[v(42.0, 24.0), v(54.0, 24.0), v(60.0, 34.0), v(60.0, 44.0), v(42.0, 44.0)]),
                    poly(p, &[v(46.0, 27.0), v(53.0, 27.0), v(57.0, 34.0), v(46.0, 34.0)]),
                ),
                rect(p, v(23.0, 40.0), v(18.0, 4.0), 1.0),
                rect(p, v(14.0, 30.0), v(7.0, 6.0), 0.8),
                rect(p, v(30.0, 30.0), v(7.0, 6.0), 0.8),
                rect(p, v(22.0, 19.0), v(7.0, 5.0), 0.8),
                minus(union(&[14.0, 32.0, 51.0].map(|x| circle(p, v(x, 48.0), 5.5))), hubs),
            ])
        }
        Icon::Hq => {
            let windows = union(&[16.0, 26.0, 38.0, 48.0].map(|x| rect(p, v(x, 46.0), v(2.5, 2.5), 0.0)));
            union(&[
                minus(rect(p, v(32.0, 46.0), v(26.0, 8.0), 1.0), windows),
                rect(p, v(32.0, 34.0), v(18.0, 6.0), 1.0),
                rect(p, v(30.0, 24.0), v(9.0, 5.0), 1.0),
                seg(p, v(40.0, 24.0), v(40.0, 6.0), 1.4),
                minus(circle(p, v(22.0, 14.0), 6.0), circle(p, v(25.0, 11.0), 6.0)),
                seg(p, v(22.0, 14.0), v(26.0, 20.0), 1.2),
            ])
        }
        Icon::Factory => union(&[
            minus(rect(p, v(30.0, 44.0), v(24.0, 10.0), 1.0), rect(p, v(26.0, 49.0), v(8.0, 6.0), 0.0)),
            poly(
                p,
                &[
                    v(6.0, 34.0),
                    v(6.0, 26.0),
                    v(18.0, 18.0),
                    v(18.0, 26.0),
                    v(30.0, 18.0),
                    v(30.0, 26.0),
                    v(42.0, 18.0),
                    v(42.0, 26.0),
                    v(54.0, 26.0),
                    v(54.0, 34.0),
                ],
            ),
            rect(p, v(50.0, 16.0), v(3.5, 12.0), 0.5),
        ]),
        Icon::Power => {
            let tower = |x: f32| {
                poly(
                    p,
                    &[
                        v(x - 10.0, 54.0),
                        v(x - 6.0, 36.0),
                        v(x - 7.0, 22.0),
                        v(x + 7.0, 22.0),
                        v(x + 6.0, 36.0),
                        v(x + 10.0, 54.0),
                    ],
                )
            };
            union(&[tower(20.0), tower(44.0), circle(p, v(22.0, 13.0), 5.0), circle(p, v(30.0, 9.0), 4.0)])
        }
        Icon::Supply => {
            let crate_at =
                |x: f32, y: f32| minus(rect(p, v(x, y), v(11.0, 8.0), 1.0), rect(p, v(x, y), v(1.0, 8.0), 0.0));
            union(&[crate_at(19.0, 46.0), crate_at(43.0, 46.0), crate_at(31.0, 29.0)])
        }
        Icon::Derrick => union(&[
            rect(p, v(32.0, 55.0), v(26.0, 3.0), 0.5),
            seg(p, v(24.0, 54.0), v(34.0, 22.0), 2.0),
            seg(p, v(44.0, 54.0), v(34.0, 22.0), 2.0),
            seg(p, v(10.0, 26.0), v(56.0, 18.0), 2.8),
            poly(p, &[v(4.0, 22.0), v(14.0, 20.0), v(16.0, 36.0), v(8.0, 38.0)]),
            circle(p, v(52.0, 30.0), 5.0),
            seg(p, v(9.0, 36.0), v(9.0, 54.0), 1.2),
        ]),
        Icon::Lab => union(&[
            circle(p, v(32.0, 42.0), 17.0).max(p.y - 42.0),
            rect(p, v(32.0, 47.0), v(24.0, 5.0), 1.0),
            seg(p, v(40.0, 28.0), v(50.0, 8.0), 1.4),
            circle(p, v(50.0, 8.0), 3.0),
        ]),
        Icon::Defense => union(&[
            poly(p, &[v(12.0, 56.0), v(52.0, 56.0), v(46.0, 42.0), v(18.0, 42.0)]),
            circle(p, v(32.0, 36.0), 10.0),
            seg(p, v(38.0, 32.0), v(60.0, 20.0), 2.6),
        ]),
        Icon::Missile => union(&[
            poly(p, &[v(32.0, 3.0), v(38.0, 14.0), v(38.0, 44.0), v(26.0, 44.0), v(26.0, 14.0)]),
            poly(p, &[v(26.0, 32.0), v(17.0, 48.0), v(26.0, 45.0)]),
            poly(p, &[v(38.0, 32.0), v(47.0, 48.0), v(38.0, 45.0)]),
            rect(p, v(32.0, 55.0), v(22.0, 3.0), 0.5),
        ]),
        Icon::Building => {
            let holes = union(&[
                rect(p, v(32.0, 51.0), v(4.0, 6.0), 0.0),
                rect(p, v(20.0, 42.0), v(3.5, 3.5), 0.0),
                rect(p, v(44.0, 42.0), v(3.5, 3.5), 0.0),
            ]);
            union(&[
                minus(rect(p, v(32.0, 44.0), v(20.0, 12.0), 0.5), holes),
                poly(p, &[v(6.0, 32.0), v(32.0, 10.0), v(58.0, 32.0)]),
            ])
        }
        Icon::Barrage => {
            let shell = |x: f32, y: f32| {
                poly(p, &[v(x, y + 30.0), v(x + 5.0, y + 22.0), v(x + 5.0, y), v(x - 5.0, y), v(x - 5.0, y + 22.0)])
            };
            union(&[shell(16.0, 16.0), shell(32.0, 6.0), shell(48.0, 16.0)])
        }
        Icon::Repair => union(&[rect(p, v(32.0, 32.0), v(7.0, 22.0), 2.0), rect(p, v(32.0, 32.0), v(22.0, 7.0), 2.0)]),
        Icon::Cloak | Icon::Recon => {
            let lens = circle(p, v(32.0, 64.0), 40.0).max(circle(p, v(32.0, 0.0), 40.0));
            let eye = union(&[minus(lens, circle(p, v(32.0, 32.0), 8.0)), circle(p, v(32.0, 32.0), 4.5)]);
            if icon == Icon::Cloak {
                union(&[
                    minus(eye, seg(p, v(14.0, 50.0), v(50.0, 14.0), 4.5)),
                    seg(p, v(14.0, 50.0), v(50.0, 14.0), 2.2),
                ])
            } else {
                eye
            }
        }
        Icon::Upgrade => {
            let chevron = |y: f32| {
                poly(
                    p,
                    &[
                        v(32.0, y),
                        v(54.0, y + 22.0),
                        v(44.0, y + 22.0),
                        v(32.0, y + 10.0),
                        v(20.0, y + 22.0),
                        v(10.0, y + 22.0),
                    ],
                )
            };
            union(&[chevron(8.0), chevron(28.0)])
        }
        Icon::Menu => union(&[18.0, 32.0, 46.0].map(|y| seg(p, v(13.0, y), v(51.0, y), 3.2))),
        Icon::Pause => union(&[22.0, 42.0].map(|x| rect(p, v(x, 32.0), v(5.5, 18.0), 2.5))),
        Icon::Bolt => {
            poly(p, &[v(36.0, 5.0), v(13.0, 36.0), v(29.0, 36.0), v(25.0, 59.0), v(51.0, 25.0), v(34.0, 25.0)])
        }
        Icon::Down | Icon::Up | Icon::Left | Icon::Right => {
            // One chevron, turned.
            let q = p - v(32.0, 32.0);
            let q = match icon {
                Icon::Down => q,
                Icon::Up => v(q.x, -q.y),
                Icon::Left => v(q.y, -q.x),
                _ => v(q.y, q.x),
            };
            seg(v(q.x.abs(), q.y), v(18.0, -9.0), v(0.0, 9.0), 4.0)
        }
        Icon::Check => union(&[seg(p, v(12.0, 33.0), v(26.0, 47.0), 4.0), seg(p, v(26.0, 47.0), v(52.0, 18.0), 4.0)]),
        Icon::Unlinked => {
            // A bowl looking up to the right, its feed on an arm, a foot; and a bar across.
            let bowl = minus(circle(p, v(27.0, 31.0), 19.0), circle(p, v(39.0, 19.0), 20.5));
            let dish = union(&[
                bowl,
                seg(p, v(24.0, 34.0), v(41.0, 17.0), 1.8),
                circle(p, v(42.0, 16.0), 4.0),
                poly(p, &[v(20.0, 44.0), v(30.0, 47.0), v(36.0, 58.0), v(12.0, 58.0)]),
            ]);
            union(&[minus(dish, seg(p, v(8.0, 8.0), v(56.0, 56.0), 6.0)), seg(p, v(8.0, 8.0), v(56.0, 56.0), 3.2)])
        }
        Icon::Cross => union(&[seg(p, v(16.0, 16.0), v(48.0, 48.0), 4.0), seg(p, v(48.0, 16.0), v(16.0, 48.0), 4.0)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each silhouette covers a fair part of its square (a shape that drew nothing, or filled
    /// the square, would be a broken distance function) and no two look alike.
    #[test]
    fn icons_are_drawn_and_distinct() {
        let masks: Vec<Vec<bool>> = ICONS
            .iter()
            .map(|&i| {
                (0..ICON * ICON)
                    .map(|n| Vec2::new((n % ICON) as f32 + 0.5, (n / ICON) as f32 + 0.5))
                    .map(|p| shape(i, p) < 0.0)
                    .collect()
            })
            .collect();
        for (i, m) in ICONS.iter().zip(&masks) {
            let cover = m.iter().filter(|&&b| b).count() as f32 / (ICON * ICON) as f32;
            assert!((0.05..0.6).contains(&cover), "{i:?} covers {cover:.2} of its square");
        }
        for a in 0..masks.len() {
            for b in a + 1..masks.len() {
                let differ = masks[a].iter().zip(&masks[b]).filter(|(x, y)| x != y).count();
                assert!(differ > 150, "{:?} and {:?} differ in only {differ} pixels", ICONS[a], ICONS[b]);
            }
        }
    }
}
