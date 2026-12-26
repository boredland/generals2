//! The announcer: what the player should know wherever they are looking. An enemy damaging
//! something of theirs, money or power running out, a rank reached, superweapons. Each is a line
//! at the top of the screen and a sound; one that happens somewhere is a ping on the minimap
//! too, and V centres the camera on the latest of those (OpenRA's `ToLastEvent`, which is
//! Space there; Space pauses here).
//!
//! One line at a time: the more urgent goes first, one that waited too long is dropped, and the
//! same one comes back only after its `interval` (for attacks OpenRA's `DamageNotifier` and
//! `HarvesterAttackNotifier`). Own entities are always known to their player, so the fog never
//! hides an attack. Client-side only: read from the sim every step in `sim::step_sim`.

use bevy::prelude::*;
use g2_sim::link::Signal;
use g2_sim::world::Event;
use g2_sim::{BuildingRole, PlayerId, TICKS_PER_SECOND, World};

use crate::audio::Cue;
use crate::camera::RtsCamera;
use crate::sim::Sim;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// An enemy's superweapon was fired.
    Launch,
    /// The AntiOrcCoalition's drones are about to lose their link.
    Outage,
    /// They have it back.
    Restored,
    Base,
    Collector,
    /// An enemy's superweapon stands.
    Threat,
    /// Our superweapon can be fired.
    Armed,
    Unit,
    Power,
    Money,
    Rank,
}

impl Kind {
    /// The more urgent first.
    pub const ALL: [Kind; 11] = [
        Kind::Launch,
        Kind::Outage,
        Kind::Restored,
        Kind::Base,
        Kind::Collector,
        Kind::Threat,
        Kind::Armed,
        Kind::Unit,
        Kind::Power,
        Kind::Money,
        Kind::Rank,
    ];

    fn urgency(self) -> usize {
        Kind::ALL.iter().position(|&k| k == self).unwrap()
    }

    /// Ticks until the same line may come again: OpenRA's `NotifyInterval`s, 30 s for the base
    /// (`DamageNotifier`) and collectors (`HarvesterAttackNotifier`), 10 s for other units
    /// (`DamageNotifier@Unit`); the rest are ours. Counted on the match clock, so a paused match
    /// doesn't use them up.
    pub fn interval(self) -> u32 {
        let secs = match self {
            Kind::Base | Kind::Collector => 30,
            Kind::Unit | Kind::Money => 10,
            Kind::Power => 60,
            Kind::Launch | Kind::Outage | Kind::Restored | Kind::Threat | Kind::Armed | Kind::Rank => 1,
        };
        secs * TICKS_PER_SECOND
    }

    /// Its name in the announcers' lines (`voice/lines.toml`).
    pub fn key(self) -> &'static str {
        match self {
            Kind::Launch => "launch",
            Kind::Outage => "outage",
            Kind::Restored => "restored",
            Kind::Base => "base",
            Kind::Collector => "collector",
            Kind::Threat => "threat",
            Kind::Armed => "armed",
            Kind::Unit => "unit",
            Kind::Power => "power",
            Kind::Money => "money",
            Kind::Rank => "rank",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Kind::Launch => "Enemy superweapon launched",
            Kind::Outage => "Skylink is about to go down",
            Kind::Restored => "Skylink is back",
            Kind::Base => "Our base is under attack",
            Kind::Collector => "Our collector is under attack",
            Kind::Threat => "The enemy has built a superweapon",
            Kind::Armed => "Our superweapon is ready",
            Kind::Unit => "Our unit is under attack",
            Kind::Power => "Power is low: building slows down",
            Kind::Money => "Not enough money",
            Kind::Rank => "New rank: a general's point to spend",
        }
    }

    fn good(self) -> bool {
        matches!(self, Kind::Armed | Kind::Rank | Kind::Restored)
    }

    /// News of the drones' link, which everybody reads and only its own side hears.
    pub fn of_the_link(self) -> bool {
        matches!(self, Kind::Outage | Kind::Restored)
    }

    /// The order was already refused with a buzz of its own.
    fn cue(self) -> Option<Cue> {
        match self {
            Kind::Money => None,
            k if k.good() => Some(Cue::News),
            _ => Some(Cue::Alert),
        }
    }
}

/// OpenRA shows a transient line for 4 s (`DisplayDurationMs: 4000`)...
const TEXT_SECS: f32 = 4.0;
/// A line stands at least this long before the next one takes its place, unless that is an
/// urgent one (about what it takes to say one).
const HOLD_SECS: f32 = 2.5;
/// A line that couldn't be shown for so long is old news.
const STALE_TICKS: u32 = 8 * TICKS_PER_SECOND;
/// ...and a radar ping for 250 of its 40 ms ticks (`RadarPingDuration`).
const PING_SECS: f32 = 10.0;
/// The ping closes in from a wide ring for its first 46 ticks (OpenRA's `FromRadius` 200 down
/// to `ToRadius` 15 at `ShrinkSpeed` 4 a tick), then pulses where it landed.
const PING_SHRINK_SECS: f32 = 1.85;

#[derive(Clone, Copy, Debug)]
pub struct Notice {
    pub kind: Kind,
    /// Where it happened, if somewhere.
    pub at: Option<g2_sim::Vec2>,
    pub tick: u32,
}

/// The throttle per kind, the notices not yet shown, what is on screen, and where the
/// latest alert was.
#[derive(Resource, Default)]
pub struct Alerts {
    /// The tick from which each kind may notify again.
    next: [u32; Kind::ALL.len()],
    /// New notices since `show` last drained them.
    pub fresh: Vec<Notice>,
    /// Lines waiting for the one on screen.
    waiting: Vec<Notice>,
    /// Whether the grid was short, and which of our superweapons were ready, a step ago.
    short: bool,
    armed: Vec<u8>,
    /// The line at the top and its age in seconds.
    pub line: Option<(Kind, f32)>,
    /// A line just put up, for the announcer to say (`audio::speak`).
    pub said: Option<Kind>,
    /// Minimap pings: where, and their age in seconds.
    pub pings: Vec<(g2_sim::Vec2, f32)>,
    /// Where V goes.
    pub last: Option<g2_sim::Vec2>,
}

impl Alerts {
    fn notice(&mut self, kind: Kind, at: Option<g2_sim::Vec2>, tick: u32) {
        let next = &mut self.next[kind.urgency()];
        if tick >= *next {
            *next = tick + kind.interval();
            self.fresh.push(Notice { kind, at, tick });
        }
    }

    /// Takes what the latest step brought `me`: at most one notice per kind whose interval has
    /// passed.
    pub fn observe(&mut self, world: &World, me: PlayerId) {
        let tick = world.tick();
        let rules = world.rules;
        for e in world.events() {
            match *e {
                Event::Hit { at, target_def, by, victim, damage, .. }
                    if victim == Some(me) && world.hostile(me, Some(by)) && damage > 0 =>
                {
                    let def = rules.def(target_def);
                    let kind = if def.is_building() {
                        Kind::Base
                    } else if def.collector().is_some() {
                        Kind::Collector
                    } else {
                        Kind::Unit
                    };
                    self.notice(kind, Some(at), tick);
                }
                Event::Completed { player, def, .. }
                    if world.hostile(me, Some(player)) && rules.def(def).role() == Some(BuildingRole::Superweapon) =>
                {
                    self.notice(Kind::Threat, None, tick);
                }
                Event::PowerUsed { player, slot, .. }
                    if world.hostile(me, Some(player)) && is_superweapon(world, player, slot) =>
                {
                    self.notice(Kind::Launch, None, tick);
                }
                Event::Rejected { player, reason: g2_sim::Reject::InsufficientFunds } if player == me => {
                    self.notice(Kind::Money, None, tick);
                }
                Event::Ranked { player, .. } if player == me => self.notice(Kind::Rank, None, tick),
                Event::Link(Signal::Warning) => self.notice(Kind::Outage, None, tick),
                Event::Link(Signal::Restored) => self.notice(Kind::Restored, None, tick),
                _ => {}
            }
        }
        let p = world.player(me);
        let short = p.power_supply < p.power_drain;
        if short && !self.short {
            self.notice(Kind::Power, None, tick);
        }
        self.short = short;
        let slots = world.player(me).power_ready.len() as u8;
        let armed: Vec<u8> =
            (0..slots).filter(|&s| world.power_wait(me, s) == Some(0) && is_superweapon(world, me, s)).collect();
        if armed.iter().any(|s| !self.armed.contains(s)) {
            self.notice(Kind::Armed, None, tick);
        }
        self.armed = armed;
    }

    /// Puts the next waiting line up, if it may: the more urgent first, after the one on screen
    /// has stood a while or at once over a less urgent one. Its kind, when there is a new one.
    fn announce(&mut self, now: u32) -> Option<Kind> {
        self.waiting.retain(|n| now.saturating_sub(n.tick) <= STALE_TICKS);
        let first = (0..self.waiting.len()).min_by_key(|&i| (self.waiting[i].kind.urgency(), i))?;
        let n = self.waiting[first];
        let free = self.line.is_none_or(|(k, age)| age >= HOLD_SECS || n.kind.urgency() < k.urgency());
        if !free {
            return None;
        }
        self.waiting.remove(first);
        // One gathered while no frame ran (a screenshot's warm-up) starts as old as it is.
        self.line = Some((n.kind, now.saturating_sub(n.tick) as f32 / TICKS_PER_SECOND as f32));
        Some(n.kind)
    }
}

/// Whether `player`'s power in `slot` is what a superweapon of theirs fires.
fn is_superweapon(world: &World, player: PlayerId, slot: u8) -> bool {
    let site = world.power_in(player, slot).and_then(|p| p.requires);
    site.is_some_and(|d| world.rules.def(d).role() == Some(BuildingRole::Superweapon))
}

/// The alert line and the minimap pings, rebuilt every frame like the HUD's overlays.
#[derive(Component)]
struct Drawn;

pub struct AlertsPlugin;

// A new match gets fresh `Alerts` from `menu::swap_world`.
impl Plugin for AlertsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show.after(crate::menu::MenuSet))
            .add_systems(Update, jump.in_set(crate::input::InputSet).run_if(crate::menu::playing));
    }
}

/// V: the camera to the latest alert.
fn jump(keys: crate::keys::Pressed, sim: Res<Sim>, alerts: Res<Alerts>, mut cam: Query<&mut RtsCamera>) {
    if keys.just(crate::keys::Action::LastAlert)
        && let (Some(at), Ok(mut cam)) = (alerts.last, cam.single_mut())
    {
        let p = sim.to_world(at);
        cam.pivot = Vec3::new(p.x, cam.pivot.y, p.z);
    }
}

/// What the line says from an outage's announcement to its end.
fn countdown(o: g2_sim::link::Outage, now: u32) -> String {
    let secs = |until: u32| (until - now).div_ceil(TICKS_PER_SECOND);
    if now < o.from {
        format!("Skylink goes down in {}", secs(o.from))
    } else {
        format!("Skylink is down: drones wait, {} s", secs(o.until))
    }
}

/// Turns fresh notices into the line, a ping and a cue, ages them (not while effects are
/// frozen for a screenshot), and redraws them: the line under the match bar, fading over its
/// last second, and each ping as a red ring on the minimap.
#[allow(clippy::too_many_arguments)]
fn show(
    mut commands: Commands,
    sim: Res<Sim>,
    time: Res<Time>,
    frozen: Option<Res<crate::view::FreezeEffects>>,
    mut alerts: ResMut<Alerts>,
    (heard, voices): (Option<ResMut<crate::sim::Heard>>, Option<Res<crate::voice::Lines>>),
    minimap: Query<(Entity, &ComputedNode, &Node), With<crate::hud::MinimapView>>,
    old: Query<Entity, With<Drawn>>,
    scale: Option<Res<crate::hud::HudScale>>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let now = sim.world.tick();
    let fresh = core::mem::take(&mut alerts.fresh);
    for n in fresh {
        // The minimap shows it at once, whatever is being said.
        if let Some(at) = n.at {
            let age = now.saturating_sub(n.tick) as f32 / TICKS_PER_SECOND as f32;
            alerts.pings.push((at, age));
            alerts.last = Some(at);
        }
        alerts.waiting.push(n);
    }
    let new = alerts.announce(now);
    if new.is_some() {
        alerts.said = new;
    }
    // A tone where there is no voice to say it.
    let ours = sim.world.player(sim.local).faction == g2_sim::Faction::Aoc;
    let silent = |k: &Kind| voices.is_none() || k.of_the_link() && !ours;
    let tone = new.filter(silent).and_then(Kind::cue);
    if let (Some(mut heard), Some(cue)) = (heard, tone) {
        heard.0.push((cue, None));
    }
    let dt = if frozen.is_some() { 0.0 } else { time.delta_secs() };
    if let Some((_, age)) = &mut alerts.line {
        *age += dt;
    }
    alerts.line = alerts.line.filter(|&(_, age)| age < TEXT_SECS);
    for (_, age) in &mut alerts.pings {
        *age += dt;
    }
    alerts.pings.retain(|&(_, age)| age < PING_SECS);

    // An outage counts down in a row of its own for as long as it lasts.
    let link = sim.world.outage().map(|o| (Kind::Outage, countdown(o, now), 0.0));
    let line = alerts.line.filter(|l| link.is_none() || l.0 != Kind::Outage);
    let line = line.map(|(kind, age)| (kind, kind.text().to_owned(), age));
    let k = scale.map_or(1.0, |s| s.over());
    for (i, (kind, text, age)) in link.into_iter().chain(line).enumerate() {
        let alpha = (TEXT_SECS - age).clamp(0.0, 1.0);
        let (panel, edge) = if kind.good() {
            (Color::srgb(0.05, 0.12, 0.05), crate::theme::GOOD)
        } else {
            (Color::srgb(0.24, 0.03, 0.03), crate::theme::BAD)
        };
        let mut row = crate::hud::abs(percent(50), auto(), px((92.0 + 38.0 * i as f32) * k), auto());
        row.margin = UiRect::left(px(-200.0 * k));
        row.width = px(400.0 * k);
        row.justify_content = JustifyContent::Center;
        commands.spawn((crate::menu::MatchEntity, row, Drawn)).with_children(|r| {
            // On a panel, so it reads over bright roofs.
            r.spawn((
                Node {
                    padding: UiRect::axes(px(16.0 * k), px(5.0 * k)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(panel.with_alpha(0.9 * alpha)),
                BorderColor::all(edge.with_alpha(0.7 * alpha)),
            ))
            .with_child(crate::hud::text(&text, 17.0 * k, crate::theme::TEXT.with_alpha(alpha)));
        });
    }
    let Ok((map_node, computed, node)) = minimap.single() else { return };
    let side = crate::hud::minimap_side(computed, node);
    let (w, h) = (sim.world.map.width.to_f32(), sim.world.map.height.to_f32());
    let pings = alerts.pings.clone();
    commands.entity(map_node).with_children(|m| {
        for (at, age) in pings {
            let r = ping_radius(age);
            let (x, y) = (at.x.to_f32() / w * side, at.y.to_f32() / h * side);
            m.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x - r),
                    top: px(y - r),
                    width: px(2.0 * r),
                    height: px(2.0 * r),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BorderColor::all(Color::srgb(1.0, 0.15, 0.1)),
                ZIndex(10),
                Drawn,
            ));
        }
    });
}

/// A ping's radius in minimap pixels `age` seconds in: closing in from 30 to 6, then pulsing
/// between 6 and 9 twice a second.
fn ping_radius(age: f32) -> f32 {
    if age < PING_SHRINK_SECS {
        30.0 - 24.0 * age / PING_SHRINK_SECS
    } else {
        6.0 + 3.0 * (0.5 - 0.5 * (std::f32::consts::TAU * 2.0 * (age - PING_SHRINK_SECS)).cos())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use g2_rules::ids::*;
    use g2_sim::{CommandKind, Vec2};

    /// GLA rebels attack-moving into the EU base: the first hit on a building
    /// notifies at once, no second base alert comes within 30 s however many hits land, and
    /// the next one comes once 30 s have passed; V then centres the camera there. Hits on our
    /// own stuff by ourselves never count.
    #[test]
    fn base_alerts_are_throttled_and_jumpable() {
        let mut players = crate::sim::Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], false);
        players[1].ai = None;
        players[1].starting_credits = 100_000;
        let mut sim = crate::sim::Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let (me, them) = (sim.local, PlayerId(1));
        let w = &mut sim.world;
        let worker = w.entities().find(|e| e.owner == Some(them) && e.def == GLA_WORKER).unwrap().id;
        w.submit(
            them,
            CommandKind::Build {
                builder: worker,
                def: GLA_BARRACKS,
                pos: Vec2::from_int(290, 270),
                facing: g2_sim::Angle(0),
            },
        );
        let barracks = loop {
            w.step();
            if let Some(b) = w.entities().find(|e| e.def == GLA_BARRACKS && e.is_complete()) {
                break b.id;
            }
        };
        for _ in 0..5 {
            w.submit(them, CommandKind::Train { producer: barracks, def: GLA_REBEL });
        }
        while w.entities().filter(|e| e.def == GLA_REBEL).count() < 5 {
            w.step();
        }
        let squad: Vec<_> = w.entities().filter(|e| e.def == GLA_REBEL).map(|e| e.id).collect();
        let (cc, at) = w.entities().find(|e| e.owner == Some(me) && e.def == EU_CC).map(|e| (e.id, e.pos)).unwrap();
        w.submit(them, CommandKind::AttackMove { units: squad.clone(), target: at });

        let mut alerts = Alerts::default();
        let mut base = Vec::new();
        let mut hits_between = 0;
        for t in 0..30 * 150 {
            // Refused until they see it.
            if t % 30 == 0 {
                sim.world.submit(them, CommandKind::Attack { units: squad.clone(), target: cc });
            }
            sim.world.step();
            alerts.observe(&sim.world, me);
            let on_base = sim.world.events().iter().any(|e| {
                matches!(e, Event::Hit { victim: Some(v), target_def, .. }
                    if *v == me && sim.world.rules.def(*target_def).is_building())
            });
            for n in alerts.fresh.drain(..) {
                assert_ne!(n.kind, Kind::Collector, "no collector of ours is out yet");
                if n.kind == Kind::Base {
                    base.push(n);
                }
            }
            if base.len() == 1 && on_base {
                hits_between += 1;
            }
            if base.len() == 2 {
                break;
            }
        }
        assert_eq!(base.len(), 2, "two base alerts in 150 s of attack");
        assert!(hits_between > 3, "the base was hit {hits_between} times between them");
        assert!(base[1].tick - base[0].tick >= Kind::Base.interval(), "{:?}", base);

        // V centres on the latest alert.
        let mut app = App::new();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyV);
        app.insert_resource(keys).insert_resource(sim).insert_resource(Alerts { last: base[1].at, ..default() });
        app.world_mut().spawn(RtsCamera { pivot: Vec3::ZERO, distance: 100.0, yaw: 0.0, pitch: 1.0 });
        app.add_systems(Update, jump);
        app.update();
        let pivot = app.world_mut().query::<&RtsCamera>().single(app.world()).unwrap().pivot;
        let at = base[1].at.unwrap();
        let want = bevy::math::Vec2::new(at.x.to_f32(), at.y.to_f32());
        assert!((bevy::math::Vec2::new(pivot.x, pivot.z) - want).length() < 0.01, "{pivot} vs {want}");
    }

    /// One line at a time: the next waits until the last has stood a while, the more urgent goes
    /// first and over a lesser one at once, and what waited too long is never shown.
    #[test]
    fn the_announcer_says_one_thing_at_a_time() {
        let mut a = Alerts::default();
        let say = |a: &mut Alerts, kind, tick| a.waiting.push(Notice { kind, at: None, tick });
        say(&mut a, Kind::Rank, 100);
        say(&mut a, Kind::Money, 100);
        assert_eq!(a.announce(100), Some(Kind::Money), "the more urgent of two");
        assert_eq!(a.announce(101), None, "the other waits its turn");
        say(&mut a, Kind::Base, 102);
        assert_eq!(a.announce(102), Some(Kind::Base), "an attack interrupts");
        assert_eq!(a.announce(103), None);
        a.line = Some((Kind::Base, HOLD_SECS));
        assert_eq!(a.announce(160), Some(Kind::Rank));
        say(&mut a, Kind::Unit, 200);
        a.line = None;
        assert_eq!(a.announce(200 + STALE_TICKS + 1), None, "old news");
        assert!(a.waiting.is_empty());
    }

    /// What isn't an attack: a refused order for want of money, a grid that falls short (once, not
    /// every step it stays so), and an enemy's superweapon, theirs when it stands and ours when it
    /// is charged.
    #[test]
    fn the_announcer_knows_money_power_and_superweapons() {
        let mut players = crate::sim::Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], false);
        players[1].ai = None;
        players[0].starting_credits = 0;
        players[1].starting_credits = 100_000;
        let mut sim = crate::sim::Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let (me, them) = (sim.local, PlayerId(1));
        let (mut ours, mut theirs) = (Alerts::default(), Alerts::default());
        let mut step = |w: &mut World| {
            w.step();
            ours.observe(w, me);
            theirs.observe(w, them);
            let kinds = |a: &mut Alerts| a.fresh.drain(..).map(|n| n.kind).collect::<Vec<_>>();
            (kinds(&mut ours), kinds(&mut theirs))
        };
        let w = &mut sim.world;
        let one = |w: &World, p, def| w.entities().find(|e| e.owner == Some(p) && e.def == def).map(|e| e.id);
        // Open ground near `at`.
        let spot = |w: &World, def, at: Vec2| {
            (1..12)
                .flat_map(|r| [(-1, 0), (0, -1), (-1, -1), (1, 0), (0, 1), (1, 1)].map(|(x, y)| (x * r, y * r)))
                .map(|(x, y)| at + Vec2::from_int(x * 30, y * 30))
                .find(|&p| w.check_placement(def, p, g2_sim::Angle(0)).is_ok())
        };
        let dozer = one(w, me, EU_DOZER).unwrap();
        let pos = spot(w, EU_POWER, w.entity(dozer).unwrap().pos).unwrap();
        w.submit(me, CommandKind::Build { builder: dozer, def: EU_POWER, pos, facing: g2_sim::Angle(0) });
        let said: Vec<Kind> = (0..10).flat_map(|_| step(w).0).collect();
        assert_eq!(said, [Kind::Money]);
        // The GLA's way to a Scud Storm.
        let worker = one(w, them, GLA_WORKER).unwrap();
        let start = w.entity(worker).unwrap().pos;
        let mut seen = (Vec::new(), Vec::new());
        for (k, name) in
            ["GLA Supply Stash", "GLA Barracks", "GLA War Factory", "GLA Tech Lab", "GLA Scud Storm"].iter().enumerate()
        {
            let rules = w.rules;
            let def = rules.defs.iter().position(|d| d.name == *name && d.like.is_none()).unwrap();
            let def = g2_sim::DefId(def as u16);
            let pos = spot(w, def, start).unwrap_or_else(|| panic!("no room for step {k}"));
            w.submit(them, CommandKind::Build { builder: worker, def, pos, facing: g2_sim::Angle(0) });
            for _ in 0..30 * 150 {
                let (a, b) = step(w);
                seen.0.extend(a);
                seen.1.extend(b);
                if one(w, them, def).is_some_and(|b| w.entity(b).unwrap().is_complete()) {
                    break;
                }
            }
        }
        assert_eq!(seen.0, [Kind::Threat], "we hear of it once");
        for _ in 0..30 * 301 {
            seen.1.extend(step(w).1);
        }
        assert_eq!(seen.1, [Kind::Armed]);
    }

    #[test]
    fn pings_close_in_then_pulse() {
        assert_eq!(ping_radius(0.0), 30.0);
        assert!((ping_radius(PING_SHRINK_SECS) - 6.0).abs() < 1e-4);
        let pulse: Vec<f32> = (0..20).map(|k| ping_radius(PING_SHRINK_SECS + k as f32 * 0.05)).collect();
        assert!(pulse.iter().all(|&r| (6.0..=9.0).contains(&r)) && pulse.iter().any(|&r| r > 8.5));
    }
}
