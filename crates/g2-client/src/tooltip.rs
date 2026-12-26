//! The build grid's tooltip: hovering a button shows what it makes in one of our panels above
//! the grid (both HUDs: the alpha's bottom bar has a tooltip proxy over its ability grid, but
//! its tooltip layouts draw abilities this game doesn't have). Name, price and build time
//! after the player's modifiers, armour and hit points, the weapon and what it is strong or
//! weak against, power, and why
//! the button would do nothing right now.

use bevy::prelude::*;
use g2_sim::defs::HP_SCALE;
use g2_sim::{Armour, Class, Weapon};

use crate::hud::Slot;
use crate::input::Selection;
use crate::keys::Keys;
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

/// Damage as the player is shown it: the rules count in hundredths.
fn shown(damage: i32) -> String {
    let tenths = damage / (HP_SCALE / 10);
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

/// "Weapon 40, range 35, every 1.5 s, ground only" and what its damage is for.
fn weapon_lines(label: &str, w: Weapon) -> Vec<Line> {
    let reach = match w.targets {
        g2_sim::defs::Targets::Ground => ", ground only",
        g2_sim::defs::Targets::Air => ", air only",
        g2_sim::defs::Targets::Both => ", ground and air",
    };
    let shell = if w.shell.is_some() { " shells" } else { "" };
    let gun = Line::Info(format!(
        "{label}{shell} {}, range {}, every {}{reach}",
        shown(w.damage),
        w.range.to_f32().round(),
        seconds(w.cooldown_ticks)
    ));
    let mut out = vec![gun, Line::Info(against(w.kind).to_owned())];
    if w.jolt > 0 {
        out.push(Line::Info(format!("Stops the vehicle it hits for {}", seconds(w.jolt))));
    }
    if let Some(d) = w.sends {
        let d = g2_rules::rules().def(d);
        let name = d.name.split_once(' ').map_or(d.name, |n| n.1);
        let many = w.clip.map_or(1, |c| c.shots);
        let count = if many > 1 { format!(", up to {many} at once") } else { String::new() };
        out.push(Line::Info(format!("Sends: {name}, {} hp, can be shot down{count}", d.hp / HP_SCALE)));
    }
    if w.rams {
        out.push(Line::Info("Runs into its target, and is gone".into()));
    }
    if w.mark.is_some() {
        out.push(Line::Info("Everyone fires faster at what it points out".into()));
    }
    if let Some(c) = w.residue {
        out.push(Line::Info(format!("Leaves {} a second on the ground for {}", shown(c.damage), seconds(c.ticks))));
    }
    out
}

/// What a unit's abilities and parting blast do, a line each: "R: Capture, takes over a
/// building at range 1, takes 20 s, every 15 s".
pub fn ability_lines(def: &g2_sim::Def, keys: &Keys) -> Vec<String> {
    let mut out = Vec::new();
    for (a, key) in def.abilities.iter().zip(crate::keys::ABILITIES) {
        let key = keys.shown(key);
        let mut s = format!("{key}: {}, {}", a.name, ability_effect(a.kind));
        if a.cooldown_ticks > 0 {
            s += &format!(", every {}", seconds(a.cooldown_ticks));
        }
        out.push(s);
    }
    if let Some(b) = def.blast {
        let mut s = format!("Blows up for {} within {} when destroyed", shown(b.damage), b.radius.to_f32().round());
        if let Some(u) = def.blast_by {
            s += &format!(", once {} is researched", g2_rules::rules().upgrade(u).name);
        }
        if b.cloud_ticks > 0 {
            s += &format!(", leaving {} a second for {}", shown(b.cloud_damage), seconds(b.cloud_ticks));
        }
        out.push(s);
    }
    out
}

/// What an ability does, in a few words.
fn ability_effect(kind: g2_sim::defs::AbilityKind) -> String {
    use g2_sim::defs::AbilityKind;
    let r = |f: g2_sim::Fx| f.to_f32().round();
    match kind {
        AbilityKind::Detonate { .. } => "self-destruct".to_owned(),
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
                    format!("charge of {} on a {} fuse", shown(blast.damage), seconds(f))
                }
                Act::Charge { blast, .. } => format!("charge of {}, set off by hand", shown(blast.damage)),
                Act::Knife { .. } => "kills a soldier without a sound".to_owned(),
                Act::Disguise => return "looks like that vehicle to the enemy until it strikes".to_owned(),
                Act::Storm => "everyone gets out and attacks it, and back in when hurt or done".to_owned(),
                Act::Trap { blast } => format!(
                    "a trap of {} on a building, for the first enemy who goes in or takes it",
                    shown(blast.damage)
                ),
                Act::Bug { ticks } => {
                    format!("shows what the building sees for {}, unless a detector finds the bug", seconds(ticks))
                }
                Act::Tow => "brings home a vehicle whose crew is dead".to_owned(),
                Act::Rig { blast } => format!("turns an empty vehicle into a bomb of {}", shown(blast.damage)),
            };
            let takes = if ticks > 0 { format!(", takes {}", seconds(ticks)) } else { String::new() };
            format!("{what} at range {}{takes}", r(range))
        }
        AbilityKind::Earn { credits, every, .. } => {
            format!("${} every {} while it stays put, ${} once heroic", credits[0], seconds(every), credits[3])
        }
        AbilityKind::Switch => "switches over, and back".to_owned(),
        AbilityKind::Fit { what, ticks, .. } => {
            use g2_sim::defs::Fitting;
            let does = match what {
                Fitting::Rods { power } => format!("{power} more power for good"),
                Fitting::Netting => "hides it until it shoots or somebody comes close".to_owned(),
                Fitting::Mines { .. } => "a ring of mines around it, which grows back".to_owned(),
            };
            format!("{does}, takes {}", seconds(ticks))
        }
        AbilityKind::Refit { into, ticks, .. } => {
            let d = g2_rules::rules().def(into);
            format!("becomes a {} in {}", d.name.split_once(' ').map_or(d.name, |n| n.1), seconds(ticks))
        }
        AbilityKind::Drone { drone, ticks, .. } => {
            let d = g2_rules::rules().def(drone);
            let does = match d.weapon() {
                Some(_) if d.mends > 0 => "shoots, and mends its vehicle",
                Some(_) => "fires missiles",
                None => "sees far and finds what hides",
            };
            format!("a drone that follows it: {does}; there in {}, one at a time", seconds(ticks))
        }
        AbilityKind::Scan { radius, ticks } => {
            format!("shows any spot on the map, {} around, for {}", r(radius), seconds(ticks))
        }
        AbilityKind::Spy { ticks } => format!("shows all that any enemy sees for {}", seconds(ticks)),
        AbilityKind::Clear { ticks, .. } => format!("digs up the mines around a spot, {} each", seconds(ticks)),
        AbilityKind::Plan(plan) => {
            use g2_sim::defs::{PLAN_DAMAGE, PLAN_RANGE, PLAN_TAKEN, Plan};
            match plan {
                Plan::Bombardment => {
                    format!("the army does {}% more damage, and the lab fires a gun", PLAN_DAMAGE - 100)
                }
                Plan::Hold => {
                    format!("the army takes {}% less damage, the lab twice as much to destroy", 100 - PLAN_TAKEN)
                }
                Plan::Search => format!("the army reaches and sees {}% further, the lab far", PLAN_RANGE - 100),
            }
        }
        AbilityKind::Salvo { range, count, blast, .. } => match count {
            1 => format!("a bomb of {} right below", shown(blast.damage)),
            n => format!("{n} rockets of {} around a spot within {}", shown(blast.damage), r(range)),
        },
        AbilityKind::Lay { count, blast, .. } => format!("{count} hidden mines of {} below", shown(blast.damage)),
        AbilityKind::TouchOff => "sets off its charges".to_owned(),
    }
}

/// The tooltip of build-grid `slot` for the local player and the selection.
pub fn lines(sim: &Sim, sel: &Selection, slot: Slot, keys: &Keys) -> Vec<Line> {
    let world = &sim.world;
    let rules = world.rules;
    let me = sim.local;
    let mut out = vec![Line::Title(slot.name(rules).to_owned())];
    let (cost, ticks) = match slot {
        Slot::Def(d) => (world.cost_of(d).credits, world.build_ticks_of(d)),
        Slot::Upgrade(u) => (rules.upgrade(u).cost.credits, rules.upgrade(u).research_ticks.max(1)),
        Slot::Ability(d, n) => {
            let a = rules.def(d).abilities[n as usize];
            if a.kind.price() > 0 {
                out.push(Line::Info(format!("${}", crate::hud::thousands(a.kind.price()))));
            }
            let mut s = ability_effect(a.kind);
            s.get_mut(..1).into_iter().for_each(str::make_ascii_uppercase);
            if a.cooldown_ticks > 0 {
                s += &format!(", every {}", seconds(a.cooldown_ticks));
            }
            out.push(Line::Info(s));
            out.push(Line::Info(format!("Key {}", keys.shown(crate::keys::ABILITIES[n as usize]))));
            if let Some(u) = a.needs.filter(|u| !world.player(me).upgrades.contains(u)) {
                out.push(Line::Warn(format!("Needs {} researched", rules.upgrade(u).name)));
            }
            return out;
        }
        Slot::Cancel => {
            let back = crate::hud::refund(sim, sel).unwrap_or(0);
            out.push(Line::Info(format!("Removes the foundation and pays back ${back}")));
            return out;
        }
        Slot::Sell => {
            let back = crate::hud::refund(sim, sel).unwrap_or(0);
            out.push(Line::Info(format!("Pays back ${back}, half its price, once it is down in six seconds")));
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
            // The def's hit points plus the health upgrades the player already has,
            // as a fresh one would get (`World::max_hp_of`).
            let extra: i32 = world
                .effects(me, d)
                .map(|x| match x {
                    g2_sim::defs::Effect::Health { add } => add,
                    _ => 0,
                })
                .sum();
            out.push(Line::Info(format!("{armour}, {} hp", (def.hp + extra) / HP_SCALE)));
            if let Some(w) = def.weapon() {
                out.extend(weapon_lines(if def.is_building() { "Turret" } else { "Weapon" }, w));
            }
            if let Some(w) = def.second {
                out.extend(weapon_lines("Also", w));
            }
            for w in def.guns.into_iter().flatten() {
                out.extend(weapon_lines("On top", w));
            }
            if let Some(dep) = def.deploy {
                out.extend(weapon_lines("Deployed", dep.weapon));
            }
            if let Some((credits, every)) = def.income {
                out.push(Line::Info(format!("Pays ${credits} every {}", seconds(every))));
            }
            out.extend(ability_lines(def, keys).into_iter().map(Line::Info));
            if def.floats {
                out.push(Line::Info("Keeps to the water".into()));
            }
            if def.shore {
                out.push(Line::Info("Stands by the water, and only there".into()));
            }
            if def.linked {
                let does = if def.flies() { "hangs still" } else { "sends nothing" };
                out.push(Line::Info(format!("Needs the Skylink: {does} during an outage")));
            }
            if let Some(u) = def.stealth_by {
                out.push(Line::Info(format!("Hidden once {} is researched", rules.upgrade(u).name)));
            }
            if let Some(h) = def.horde {
                let who = if h.same { "of them" } else { "such soldiers" };
                out.push(Line::Info(format!("{} {who} together fire {}% faster", h.count, h.rate - 100)));
            }
            if def.crusher > 2 {
                out.push(Line::Info("Runs over soldiers and vehicles".into()));
            } else if def.crusher > 0 {
                out.push(Line::Info("Runs over soldiers".into()));
            }
            if def.veteran {
                out.push(Line::Info("Starts as a veteran".into()));
            }
            if def.drain > 0 {
                out.push(Line::Info(format!("Uses {} power, holds its fire without", def.drain)));
            }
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
        }
        Slot::Upgrade(u) => {
            let mut what = crate::dossier::improves(rules, world.player(me).general, u);
            what[..1].make_ascii_uppercase();
            out.push(Line::Info(what));
        }
        // Answered above, before the price line.
        Slot::Ability(..) | Slot::Cancel | Slot::Sell => {}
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
    if !builds && focus.is_some_and(|e| e.queue.len() >= g2_sim::defs::QUEUE) {
        out.push(Line::Warn(format!("Queue full ({} items)", g2_sim::defs::QUEUE)));
    }
    if !builds
        && let Some(item) = slot.product()
        && focus.is_some_and(|e| e.queue.iter().any(|p| p.item == item))
    {
        out.push(Line::Info("Right-click: cancel one, full refund".into()));
    }
    if !builds && focus.is_some_and(|e| !e.powered) && world.player(me).faction.uses_power() {
        out.push(Line::Warn(match world.build_speed(me) {
            100 => "Unpowered".into(),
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
    settings: Res<crate::settings::Settings>,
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
    // One width, or a line that wraps is not counted into the height.
    tip.width = px(360.0 * k);
    commands.spawn((crate::menu::MatchEntity, crate::hud::panel_node(tip, k), GlobalZIndex(20), Tip)).with_children(
        |p| {
            for line in lines(&sim, &sel, slot, &settings.keys) {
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

    /// The APA war factory's Warlord: name, price and time, armour, gun and what it is for, and
    /// what keeps the button from working.
    #[test]
    fn warlord_tooltip_states_its_card() {
        use g2_rules::ids::*;
        let mut players = Sim::players([g2_sim::Faction::Apa, g2_sim::Faction::Eu], false);
        players[0].starting_credits = 500;
        let sim = Sim::new(g2_rules::crater_ridge(), None, 1, players);
        let cc = sim.world.entities().find(|e| e.owner == Some(sim.local)).unwrap().id;
        let text: Vec<Line> = lines(&sim, &Selection(vec![cc]), Slot::Def(APA_WARLORD), &Keys::default());
        let want = [
            Line::Title("APA Warlord Tank".into()),
            Line::Info("$800  ·  10 s".into()),
            Line::Info("Heavy armour, 400 hp".into()),
            Line::Info("Weapon 60, range 38, every 2 s, ground only".into()),
            Line::Info("Strong against vehicles, weak against infantry".into()),
            Line::Info(
                "Blows up for 25 within 6 when destroyed, once Nuclear Tanks is researched, leaving 6.6 a second for \
                 2.5 s"
                    .into(),
            ),
            Line::Info("5 of them together fire 50% faster".into()),
            Line::Info("Runs over soldiers".into()),
            Line::Warn("Not enough money: $300 short".into()),
        ];
        assert_eq!(text, want);
    }

    /// Damage as the cards state it (the rules count in hundredths), and what a building or unit
    /// still waits for.
    #[test]
    fn a_tooltip_says_what_is_missing() {
        let r = g2_rules::rules();
        let players = Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Apa], false);
        let setup =
            g2_sim::MatchSetup { map: g2_rules::crater_ridge(), seed: 1, players: players.to_vec(), outages: true };
        let w = g2_sim::World::new(&setup, r);
        let me = g2_sim::PlayerId(0);
        let missing = |name: &str| crate::hud::locked(&w, me, r.find(name).unwrap()).map(|l| l.1);
        assert_eq!(missing("EU Power Plant"), None);
        assert_eq!(missing("EU Supply Center").unwrap(), "Needs a Power Plant first");
        assert_eq!(missing("EU Tech Lab").unwrap(), "Needs a War Factory or an Airfield first");
        assert_eq!(missing("EU Heavy Assault Laser").unwrap(), "Takes a general's point: Heavy Assault Laser (B)");
        let tank = r.def(r.find("EU Aegis Tank").unwrap());
        let Line::Info(gun) = &weapon_lines("Weapon", tank.weapon().unwrap())[0] else { panic!() };
        assert!(gun.starts_with("Weapon 60, range 38"), "{gun}");
    }
}
