//! The build grid's tooltip: hovering a button shows what it makes in one of our panels above
//! the grid (both HUDs: the alpha's bottom bar has a tooltip proxy over its ability grid, but
//! its tooltip layouts draw abilities this game doesn't have). Name, price and build time
//! after the player's modifiers, armour and hit points, the weapon and what it is strong or
//! weak against (its per-armour bonus, as the archived unit cards state it), power, and why
//! the button would do nothing right now.

use bevy::prelude::*;
use g2_sim::{Armour, Class, Weapon};

use crate::hud::Slot;
use crate::input::Selection;
use crate::sim::Sim;
use crate::theme::{BAD, MUTED, TEXT};

/// Headless only (`--hover-slot N`): show the tooltip of grid button N as if hovered.
#[derive(Resource)]
pub struct HoverSlot(pub usize);

/// One line of a tooltip, by how it is drawn.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Line {
    Title(String),
    Info(String),
    /// Why the button would do nothing now.
    Warn(String),
}

#[derive(Component)]
struct Tip;

pub struct TooltipPlugin;

impl Plugin for TooltipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show.after(crate::menu::MenuSet));
    }
}

fn armour_name(a: Armour) -> &'static str {
    match a {
        Armour::Infantry => "infantry",
        Armour::Light => "light",
        Armour::Heavy => "heavy",
        Armour::Structure => "structures",
    }
}

fn seconds(ticks: u32) -> String {
    let tenths = (ticks * 10).div_ceil(g2_sim::TICKS_PER_SECOND);
    if tenths.is_multiple_of(10) { format!("{} s", tenths / 10) } else { format!("{}.{} s", tenths / 10, tenths % 10) }
}

/// Damage as the player is shown it: Zero Hour's rules count in hundredths.
fn shown(damage: i32, scale: i32) -> String {
    let tenths = damage * 10 / scale;
    if tenths % 10 == 0 { format!("{}", tenths / 10) } else { format!("{}.{}", tenths / 10, tenths % 10) }
}

/// What a kind of damage is for, by Zero Hour's armour tables.
fn against(kind: g2_sim::defs::DamageKind) -> &'static str {
    use g2_sim::defs::DamageKind::*;
    match kind {
        SmallArms | Vulcan | Gatling => "Strong against infantry, weak against tanks",
        ArmourPiercing | InfantryMissile => "Strong against vehicles, weak against infantry",
        JetMissile | StealthJetMissile => "Strong against everything but jeeps",
        Explosion | Molotov => "Hurts everything alike",
        Bomb | ParticleBeam => "Hurts everything, buildings most",
        Mine => "Hurts everything but buildings",
        Flame => "Strong against infantry, weak against tanks and buildings",
        Poison => "Strong against infantry, harmless to buildings",
        Radiation => "Strong against infantry, harmless to buildings",
        Sniper | Laser | Melee | Microwave | Stun => "Hurts infantry only",
        Crush => "Crushes infantry",
        SubdualVehicle => "Stops vehicles, does no harm",
        SubdualBuilding => "Shuts buildings down, does no harm",
    }
}

/// "Gun 40, range 35, every 1.5 s, ground only" and "Strong vs light (+30)".
fn weapon_lines(label: &str, w: Weapon, scale: i32) -> Vec<Line> {
    let reach = match w.targets {
        g2_sim::defs::Targets::Ground => ", ground only",
        g2_sim::defs::Targets::Air => ", air only",
        g2_sim::defs::Targets::Both => ", ground and air",
    };
    let shell = if w.shell.is_some() { " shells" } else { "" };
    let mut out = vec![Line::Info(format!(
        "{label}{shell} {}, range {}, every {}{reach}",
        shown(w.damage, scale),
        w.range.to_f32().round(),
        seconds(w.cooldown_ticks)
    ))];
    if let Some(kind) = w.kind {
        out.push(Line::Info(against(kind).to_owned()));
    }
    let by = |pick: fn(i32) -> bool| -> Vec<String> {
        [Armour::Infantry, Armour::Light, Armour::Heavy, Armour::Structure]
            .into_iter()
            .filter(|&a| pick(w.bonus[a as usize]))
            .map(|a| format!("{} ({:+})", armour_name(a), w.bonus[a as usize]))
            .collect()
    };
    let (strong, weak) = (by(|b| b > 0), by(|b| b < 0));
    if !strong.is_empty() {
        out.push(Line::Info(format!("Strong vs {}", strong.join(", "))));
    }
    if !weak.is_empty() {
        out.push(Line::Info(format!("Weak vs {}", weak.join(", "))));
    }
    if w.structure_percent < 100 {
        out.push(Line::Info(format!("{}% damage to structures", w.structure_percent)));
    }
    out
}

/// What a unit's special shot, abilities and parting blast do, a line each: "R: Nitro, speed
/// 150% for 5 s, every 30 s".
pub fn ability_lines(def: &g2_sim::Def, scale: i32) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(s) = def.special {
        let what = match s.blast {
            Some(b) => format!("bursts for {} within {}", b.damage, b.radius.to_f32().round()),
            None => format!("{} damage", s.weapon.damage),
        };
        out.push(format!(
            "R: {}, {what} at range {}, every {}",
            s.name,
            s.weapon.range.to_f32().round(),
            seconds(s.cooldown_ticks)
        ));
    }
    for (a, key) in def.abilities.iter().zip(crate::input::ABILITY_LABELS) {
        let mut s = format!("{key}: {}, {}", a.name, ability_effect(a.kind, scale));
        if a.cooldown_ticks > 0 {
            s += &format!(", every {}", seconds(a.cooldown_ticks));
        }
        out.push(s);
    }
    if let Some(b) = def.blast {
        let mut s =
            format!("Blows up for {} within {} when destroyed", shown(b.damage, scale), b.radius.to_f32().round());
        if b.cloud_ticks > 0 {
            s += &format!(", leaving {} a second for {}", shown(b.cloud_damage, scale), seconds(b.cloud_ticks));
        }
        out.push(s);
    }
    out
}

/// What an ability does, in a few words: "speed 150% for 5 s", "50 shells of 100 within 10
/// at range 50".
fn ability_effect(kind: g2_sim::defs::AbilityKind, scale: i32) -> String {
    use g2_sim::defs::{AbilityKind, StatusEffect, StatusKind};
    let status = |st: StatusEffect| {
        let kind = match st.kind {
            StatusKind::Toughness => "damage taken",
            StatusKind::Damage => "damage",
            StatusKind::Speed => "speed",
            StatusKind::Sight => "sight",
            StatusKind::Marked => "rate of fire at it",
            StatusKind::Rate => "rate of fire",
            StatusKind::Stun => return format!("stunned for {}", seconds(st.ticks)),
        };
        format!("{kind} {}% for {}", st.percent, seconds(st.ticks))
    };
    let r = |f: g2_sim::Fx| f.to_f32().round();
    match kind {
        AbilityKind::Boost { statuses, radius, infantry, cloak_ticks } => {
            let mut parts: Vec<String> = statuses.into_iter().flatten().map(status).collect();
            if cloak_ticks > 0 {
                parts.insert(0, format!("hidden for {}", seconds(cloak_ticks)));
            }
            let mut s = parts.join(", ");
            if radius > g2_sim::Fx::ZERO {
                let who = if infantry { "infantry" } else { "units" };
                s += &format!(" (with own {who} within {})", r(radius));
            }
            s
        }
        AbilityKind::Detonate => "self-destruct".to_owned(),
        AbilityKind::Throw { range, blast, shells, .. } => {
            let mut s = format!("{shells} grenades of {} at range {}", blast.damage, r(range));
            if blast.cloud_ticks > 0 {
                s += &format!(", burning {} a second for {}", blast.cloud_damage, seconds(blast.cloud_ticks));
            }
            s
        }
        AbilityKind::Area { range, field } => {
            let stun = field.enemies.iter().flatten().any(|&(k, _)| k == StatusKind::Stun);
            let what =
                if stun { format!("stuns enemies for {}", seconds(field.ticks)) } else { "an area effect".into() };
            format!("{what} within {} at range {}", r(field.radius), r(range))
        }
        AbilityKind::Shot { weapon } => {
            format!("one shot of {} (+{} vs heavy) at range {}", weapon.damage, weapon.bonus[2], r(weapon.range))
        }
        AbilityKind::Act { range, ticks, act } => {
            use g2_sim::defs::Act;
            let what = match act {
                Act::Capture => "takes over a building".to_owned(),
                Act::Disable { hold: true, .. } => "keeps a building shut down".to_owned(),
                Act::Disable { ticks, vehicle, .. } => {
                    format!("stops a {} for {}", if vehicle { "vehicle" } else { "building" }, seconds(ticks))
                }
                Act::Steal { credits } => format!("takes ${credits} from a supply center"),
                Act::Hijack => "takes a vehicle for good".to_owned(),
                Act::Unman => "kills a vehicle's crew".to_owned(),
                Act::Sabotage { ticks, credits } => {
                    format!("goes into a building: ${credits} from a supply center, others stop for {}", seconds(ticks))
                }
                Act::Charge { fuse: Some(f), blast } => {
                    format!("charge of {} on a {} fuse", shown(blast.damage, scale), seconds(f))
                }
                Act::Charge { blast, .. } => format!("charge of {}, set off by hand", shown(blast.damage, scale)),
            };
            let takes = if ticks > 0 { format!(", takes {}", seconds(ticks)) } else { String::new() };
            format!("{what} at range {}{takes}", r(range))
        }
        AbilityKind::Earn { credits, every, .. } => format!("${credits} every {} while it stays put", seconds(every)),
        AbilityKind::TouchOff => "sets off its charges".to_owned(),
        AbilityKind::Trap { range, radius, damage } => {
            format!("hidden trap at range {}: {damage} to aircraft within {}, once", r(range), r(radius))
        }
        AbilityKind::Sacrifice { range, radius, blast } => format!(
            "own infantry within {} of a point at range {} blow up for {} each",
            r(radius),
            r(range),
            blast.damage
        ),
    }
}

/// The tooltip of build-grid `slot` for the local player and the selection.
pub fn lines(sim: &Sim, sel: &Selection, slot: Slot) -> Vec<Line> {
    let world = &sim.world;
    let rules = world.rules;
    let me = sim.local;
    let mut out = vec![Line::Title(slot.name(rules).to_owned())];
    let (cost, ticks) = match slot {
        Slot::Def(d) => (world.cost_for(me, d).credits, world.build_ticks_for(me, d)),
        Slot::Upgrade(u) => (rules.upgrade(u).cost.credits, rules.upgrade(u).research_ticks.max(1)),
        Slot::Cancel => {
            let back = crate::hud::refund(sim, sel).unwrap_or(0);
            out.push(Line::Info(format!("Removes the foundation and pays back ${back}")));
            return out;
        }
        Slot::Sell => {
            let back = crate::hud::refund(sim, sel).unwrap_or(0);
            out.push(Line::Info(format!("Pays back ${back}, half its price, at once")));
            out.push(Line::Info("Whatever it is making is refunded in full".into()));
            out.push(Line::Warn("Click twice to sell".into()));
            return out;
        }
    };
    out.push(Line::Info(format!("${}  ·  {}", crate::hud::thousands(cost), seconds(ticks))));
    let focus = sel.0.first().and_then(|&id| world.entity(id));
    match slot {
        Slot::Def(d) => {
            let def = rules.def(d);
            let armour = match def.armour {
                Armour::Structure => "Structure".to_owned(),
                a => format!("{}{} armour", armour_name(a)[..1].to_uppercase(), &armour_name(a)[1..]),
            };
            // The def's hit points plus the health upgrades and perks the player already has,
            // as a fresh one would get (`World::max_hp_of`).
            let extra: i32 = world
                .effects(me, d)
                .map(|x| match x {
                    g2_sim::defs::Effect::Health { add } => add,
                    _ => 0,
                })
                .sum();
            let scale = rules.hp_scale;
            out.push(Line::Info(format!("{armour}, {} hp", (def.hp + extra) / scale)));
            if let Some(w) = def.weapon() {
                out.extend(weapon_lines(if def.is_building() { "Turret" } else { "Weapon" }, w, scale));
            }
            if let Some(w) = def.second {
                out.extend(weapon_lines("Also", w, scale));
            }
            if let Some(dep) = def.deploy {
                out.extend(weapon_lines("Deployed", dep.weapon, scale));
            }
            if let Some((credits, every)) = def.income {
                out.push(Line::Info(format!("Pays ${credits} every {}", seconds(every))));
            }
            out.extend(ability_lines(def, scale).into_iter().map(Line::Info));
            if let Some(c) = def.collector() {
                out.push(Line::Info(format!("Carries ${} a load", c.capacity)));
            }
            if let Class::Building { power, .. } = def.class
                && world.player(me).faction.uses_power()
            {
                match power {
                    p if p > 0 => out.push(Line::Info(format!("Supplies {p} power"))),
                    p if p < 0 => out.push(Line::Info(format!("Uses {} power", -p))),
                    _ => {}
                }
            }
            if let (Some(_), Some(focus)) = (def.collector(), focus)
                && let Some(g2_sim::BuildingRole::SupplyCenter { collector_cap }) = rules.def(focus.def).role()
                && world.depot_load(focus.id) >= collector_cap
            {
                out.push(Line::Warn(format!("This supply center has its {collector_cap} collectors")));
            }
        }
        Slot::Upgrade(u) => {
            let mut names: Vec<&str> = rules.upgrade(u).effects.iter().map(|&(d, _)| rules.def(d).name).collect();
            names.dedup();
            out.push(Line::Info(format!("Improves {}", names.join(", "))));
        }
        // Answered above, before the price line.
        Slot::Cancel | Slot::Sell => {}
    }
    if let Slot::Def(d) = slot
        && let Some((_, why)) = crate::hud::locked(world, me, d)
    {
        out.push(Line::Warn(why));
    }
    // An upgrade being researched here is paid for already.
    let paid = matches!(slot, Slot::Upgrade(u) if focus.is_some_and(|e| crate::hud::queued_here(e, u)));
    if !paid && world.player(me).credits < cost {
        out.push(Line::Warn(format!("Not enough money: ${} short", cost - world.player(me).credits)));
    }
    let builds = focus.is_some_and(|e| rules.def(e.def).is_constructor());
    if !builds && focus.is_some_and(|e| e.queue.len() >= world.rules.economy.queue) {
        out.push(Line::Warn(format!("Queue full ({} items)", world.rules.economy.queue)));
    }
    if !builds
        && let Some(item) = slot.product()
        && focus.is_some_and(|e| e.queue.iter().any(|p| p.item == item))
    {
        out.push(Line::Info("Right-click: cancel one, full refund".into()));
    }
    if !builds && focus.is_some_and(|e| !e.powered) && world.player(me).faction.uses_power() {
        out.push(Line::Warn(match world.build_speed(me) {
            100 => "Unpowered: half speed".into(),
            speed => format!("Short of power: works at {speed}%"),
        }));
    }
    out
}

/// Rebuilds the tooltip every frame: over the hovered grid button (or `HoverSlot`), above the
/// HUD panel that holds the button (so it never covers the selection's name over the grid),
/// its right edge in line with the button's, kept on screen.
#[allow(clippy::too_many_arguments)]
fn show(
    mut commands: Commands,
    sim: Res<Sim>,
    sel: Option<Res<Selection>>,
    forced: Option<Res<HoverSlot>>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
    headless: Option<Res<crate::hud::HeadlessScreen>>,
    ui: Option<Res<crate::menu::Ui>>,
    buttons: Query<(&crate::hud::GridButton, &ComputedNode, &bevy::ui::UiGlobalTransform, &InheritedVisibility)>,
    panels: crate::hud::Panels,
    old: Query<Entity, With<Tip>>,
    scale: Option<Res<crate::hud::HudScale>>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(sel) = sel else { return };
    if ui.is_some_and(|u| u.paused || u.screen != crate::menu::Screen::Match) {
        return;
    }
    let screen = match (window.single(), &headless) {
        (Ok(w), _) => w.size(),
        (Err(_), Some(h)) => h.0,
        _ => return,
    };
    let cursor = window.single().ok().and_then(Window::cursor_position);
    let hovered = buttons.iter().find(|(b, n, tf, v)| {
        v.get()
            && match (&forced, cursor) {
                (Some(f), _) => b.0 == f.0,
                (None, Some(c)) => n.contains_point(**tf, c / n.inverse_scale_factor()),
                _ => false,
            }
    });
    let Some((button, node, tf, _)) = hovered else { return };
    let Some(&slot) = crate::hud::build_menu(&sim, &sel).get(button.0).and_then(Option::as_ref) else { return };
    // Boxes in logical pixels: the button's, and the top of the HUD panel under its top edge
    // (our bottom-right panel, or the alpha bar's art around its grid).
    let rect = |n: &ComputedNode, tf: &bevy::ui::UiGlobalTransform| {
        let s = n.inverse_scale_factor();
        (tf.translation * s - n.size() * s / 2.0, tf.translation * s + n.size() * s / 2.0)
    };
    let (lo, hi) = rect(node, tf);
    let probe = Vec2::new((lo.x + hi.x) / 2.0, lo.y + 1.0);
    let top = panels
        .iter()
        .filter(|(n, t, v)| v.get() && n.contains_point(**t, probe / n.inverse_scale_factor()))
        .map(|(n, t, _)| rect(n, t).0.y)
        .fold(lo.y, f32::min);
    let mut tip = crate::hud::abs(auto(), px((screen.x - hi.x).max(4.0)), auto(), px(screen.y - top + 6.0));
    tip.flex_direction = FlexDirection::Column;
    let k = scale.map_or(1.0, |s| s.over());
    tip.row_gap = px(2.0 * k);
    tip.min_width = px(300.0 * k);
    tip.max_width = px(360.0 * k);
    commands.spawn((crate::menu::MatchEntity, crate::hud::panel_node(tip, k), GlobalZIndex(20), Tip)).with_children(
        |p| {
            for line in lines(&sim, &sel, slot) {
                let (s, size, color) = match line {
                    Line::Title(s) => (s, 18.0, TEXT),
                    Line::Info(s) => (s, 14.0, MUTED),
                    Line::Warn(s) => (s, 14.0, BAD),
                };
                p.spawn(crate::hud::text(&s, size * k, color));
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The APA war factory's Warlord: the card's price, time, armour and gun (40, +30 vs.
    /// light, 1.5 s, range 35), what it is strong against, and the money it lacks.
    #[test]
    fn warlord_tooltip_states_its_card() {
        use g2_rules::ids::*;
        let mut players = Sim::players([g2_sim::Faction::Apa, g2_sim::Faction::Eu], false);
        players[0].starting_credits = 500;
        let sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let cc = sim.world.entities().find(|e| e.owner == Some(sim.local)).unwrap().id;
        let text: Vec<Line> = lines(&sim, &Selection(vec![cc]), Slot::Def(APA_WARLORD));
        let def = g2_rules::played().def(APA_WARLORD);
        let want = [
            Line::Title("APA Warlord Tank".into()),
            Line::Info(format!("${}  ·  {}", def.cost.credits, seconds(def.build_ticks))),
            Line::Info("Heavy armour, 610 hp".into()),
            Line::Info("Weapon 40, range 35, every 1.5 s, ground only".into()),
            Line::Info("Strong vs light (+30)".into()),
            Line::Warn(format!("Not enough money: ${} short", def.cost.credits - 500)),
        ];
        assert_eq!(text, want);
    }

    /// Zero Hour's: hit points and damage as its cards state them (its rules count in
    /// hundredths), and what a building or unit still waits for.
    #[test]
    fn zero_hours_tooltip_says_what_is_missing() {
        let r = g2_rules::zero_hour();
        let players = Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Apa], false);
        let setup = g2_sim::MatchSetup { map: g2_rules::crater_ridge(), seed: 1, players: players.to_vec() };
        let w = g2_sim::World::new(&setup, r);
        let me = g2_sim::PlayerId(0);
        let missing = |name: &str| crate::hud::locked(&w, me, r.find(name).unwrap()).map(|l| l.1);
        assert_eq!(missing("EU Power Plant"), None);
        assert_eq!(missing("EU Supply Center").unwrap(), "Needs a Power Plant first");
        assert_eq!(missing("EU Tech Lab").unwrap(), "Needs a War Factory or an Airfield first");
        assert_eq!(missing("EU Heavy Assault Laser").unwrap(), "Takes a general's point: Heavy Assault Laser (B)");
        let tank = r.def(r.find("EU Aegis Tank").unwrap());
        let Line::Info(gun) = &weapon_lines("Weapon", tank.weapon().unwrap(), r.hp_scale)[0] else { panic!() };
        assert!(gun.starts_with("Weapon 60, range 38"), "{gun}");
    }
}
