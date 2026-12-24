//! The training match: a skirmish against an Easy AI with a panel of instructions, one step at
//! a time, from selecting the bulldozer to finding the enemy. Each step watches the match and
//! ticks itself off once the player has done it, in whatever way they did; nothing is locked,
//! and the match is an ordinary one otherwise. Client-side only.

use bevy::prelude::*;
use g2_sim::{BuildingRole, Entity as Unit, Faction, Fx, Order, TICKS_PER_SECOND};

use crate::hud::{abs, text};
use crate::input::Selection;
use crate::menu::{SkirmishConfig, Slot};
use crate::sim::Sim;
use crate::theme::{ACCENT, SURFACE, TEXT};

/// The match: the EU with money to spare on the built-in map, against an Easy GLA.
pub fn config() -> SkirmishConfig {
    let slot = |faction, ai| Slot { faction, general: None, ai, team: 0 };
    SkirmishConfig {
        map: "Crater Ridge".to_owned(),
        slots: vec![slot(Faction::Eu, None), slot(Faction::Gla, Some(g2_sim::AiLevel::Easy))],
        credits: 10_000,
        fog: true,
        seed: 1,
    }
}

struct Step {
    title: &'static str,
    how: &'static str,
    /// The same for fingers (`touch.rs`).
    touch: &'static str,
    done: fn(&Sim, &Selection, &crate::select::Groups) -> bool,
}

fn mine(sim: &Sim) -> impl Iterator<Item = &Unit> {
    sim.world.entities().filter(|e| e.owner == Some(sim.local))
}

/// Whether we have `n` finished entities that are `what`.
fn have(sim: &Sim, n: usize, what: impl Fn(&g2_sim::Def) -> bool) -> bool {
    mine(sim).filter(|e| e.is_complete() && what(sim.world.rules.def(e.def))).count() >= n
}

/// Whether we have a finished building that trains `what`.
fn trains(sim: &Sim, what: &str) -> bool {
    let rules = sim.world.rules;
    have(sim, 1, |d| d.is_building() && d.produces.iter().any(|&u| rules.def(u).name == what))
}

const POWER: Step = Step {
    title: "Build a Power Plant",
    how: "With the bulldozer selected, click POWER PLANT in the build grid, bottom right, then click open ground \
          near the Command Center. Buildings without power work at half speed.",
    touch: "With the bulldozer selected, tap POWER PLANT in the build grid, bottom right, then drag the \
            building onto open ground near the Command Center and let go. Buildings without power work \
            at half speed.",
    done: |sim, _, _| have(sim, 1, |d| d.role() == Some(BuildingRole::PowerPlant)),
};

const FACTORY: Step = Step {
    title: "Build a War Factory",
    how: "Tanks win the open ground. Watch your money at the bottom left: a second Supply Center by another \
          supply pile brings in more.",
    touch: "Tanks win the open ground. Watch your money at the bottom left: a second Supply Center by another \
          supply pile brings in more.",
    done: |sim, _, _| trains(sim, "EU Aegis Tank"),
};

const TANKS: Step = Step {
    title: "Train three Aegis Tanks",
    how: "Select the War Factory and queue three. Damaged vehicles are repaired there: select them and \
          right-click it. A bulldozer repairs a damaged building the same way.",
    touch: "Select the War Factory and queue three. Damaged vehicles are repaired there: select them and \
            tap it. A bulldozer repairs a damaged building the same way.",
    done: |sim, _, _| have(sim, 3, |d| d.name == "EU Aegis Tank"),
};

const GROUP: Step = Step {
    title: "Make your army a group",
    how: "Drag a box around your tanks and squads, then press Ctrl + 1. From now on 1 selects them, and 1 twice \
          jumps to them.",
    touch: "Tap Army for every fighting unit you have. Or hold a finger still, then drag a box around \
            some of them. A double tap picks all of one kind.",
    // Fingers have no number keys: having them selected is as good.
    done: |sim, sel, groups| {
        let fights = |id| sim.world.entity(id).is_some_and(|e| sim.world.rules.def(e.def).weapon().is_some());
        groups.groups.iter().any(|g| g.len() >= 3) || sel.0.iter().filter(|&&id| fights(id)).count() >= 3
    },
};

const ADVANCE: Step = Step {
    title: "Attack-move across the crater",
    how: "Select the group, hold Ctrl and right-click far out, toward the opposite corner of the minimap. Your \
          units fight whatever they meet on the way; a plain right click only moves them.",
    touch: "With your army selected, tap the far corner of the minimap to look there, then Attack, then \
            the ground. Your units fight whatever they meet on the way; without Attack they only move.",
    done: |sim, _, _| {
        let home = mine(sim).find(|e| sim.world.rules.def(e.def).role() == Some(BuildingRole::CommandCenter));
        home.is_some_and(|home| {
            mine(sim).any(
                |e| matches!(e.order, Order::AttackMove { dest, .. } if dest.distance(home.pos) > Fx::from_int(70)),
            )
        })
    },
};

/// The course under the older rules.
const STEPS: [Step; 9] = [
    Step {
        title: "Select your bulldozer",
        how: "Left-click the bulldozer beside your Command Center. WASD or the screen edge moves the view, \
              the mouse wheel zooms. Your harvesters already bring in money on their own.",
        touch: "Tap the bulldozer below your Command Center, or Builder on the right. Drag to move \
                the view, pinch to zoom. Your harvesters already bring in money on their own.",
        done: |sim, sel, _| {
            sel.0.iter().any(|&id| sim.world.entity(id).is_some_and(|e| sim.world.rules.def(e.def).is_constructor()))
        },
    },
    POWER,
    Step {
        title: "Build a Barracks",
        how: "Same again: the bulldozer, BARRACKS in the grid, a spot in your base. Hold Shift while placing to line \
              up several buildings. H stops a unit, N finds the next idle bulldozer.",
        touch: "Same again: the bulldozer, BARRACKS in the grid, a spot in your base. A red spot can't be \
                built on: try another. CANCEL puts the building away.",
        done: |sim, _, _| trains(sim, "EU Recon Squad"),
    },
    Step {
        title: "Train two Recon Squads",
        how: "Click the Barracks, then RECON SQUAD twice in its grid. A right click on a cell cancels one for a full \
              refund. A right click on the ground sets where new squads gather.",
        touch: "Tap DESELECT, then the Barracks, then RECON SQUAD twice in its grid. Holding a cell cancels \
                one for a full refund. A tap on open ground sets where new squads gather.",
        done: |sim, _, _| have(sim, 2, |d| d.name == "EU Recon Squad"),
    },
    FACTORY,
    TANKS,
    GROUP,
    ADVANCE,
    Step {
        title: "Destroy the enemy base",
        how: "It is in the far corner. Right-click a building to attack it. Keep training while you fight, and win \
              by destroying every one of their buildings. F3 sends a spy drone to look first.",
        touch: "It is in the far corner. Tap a building to attack it. Keep training while you fight, and win \
                by destroying every one of their buildings. The spy drone beside the minimap looks first.",
        done: |sim, _, _| sim.world.winner().is_some(),
    },
];

/// The course under Zero Hour's rules: the base starts with nothing but the Command Center, and
/// a general has points to spend.
const ZERO_HOUR_STEPS: [Step; 11] = [
    Step {
        title: "Select your bulldozer",
        how: "Left-click the bulldozer beside your Command Center. WASD or the screen edge moves the view, \
              the mouse wheel zooms.",
        touch: "Tap the bulldozer below your Command Center, or Builder on the right. Drag to move \
                the view, pinch to zoom.",
        done: |sim, sel, _| {
            sel.0.iter().any(|&id| sim.world.entity(id).is_some_and(|e| sim.world.rules.def(e.def).is_constructor()))
        },
    },
    POWER,
    Step {
        title: "Build a Supply Center",
        how: "Place it right beside a supply pile, the closer the better: it comes with a harvester that drives \
              back and forth on its own. A pale cell in the grid names what has to stand first.",
        touch: "Place it right beside a supply pile, the closer the better: it comes with a harvester that drives \
                back and forth on its own. A pale cell in the grid names what has to stand first.",
        done: |sim, _, _| have(sim, 1, |d| matches!(d.role(), Some(BuildingRole::SupplyCenter { .. }))),
    },
    Step {
        title: "Build a Barracks",
        how: "Same again: the bulldozer, BARRACKS in the grid, a spot in your base. Hold Shift while placing to line \
              up several buildings. H stops a unit, N finds the next idle bulldozer.",
        touch: "Same again: the bulldozer, BARRACKS in the grid, a spot in your base. A red spot can't be \
                built on: try another. CANCEL puts the building away.",
        done: |sim, _, _| trains(sim, "EU Recon Trooper"),
    },
    Step {
        title: "Train two Recon Troopers",
        how: "Click the Barracks, then RECON TROOPER twice in its grid. A right click on a cell cancels one for a \
              full refund. A right click on the ground sets where new soldiers gather.",
        touch: "Tap DESELECT, then the Barracks, then RECON TROOPER twice in its grid. Holding a cell cancels \
                one for a full refund. A tap on open ground sets where new soldiers gather.",
        done: |sim, _, _| have(sim, 2, |d| d.name == "EU Recon Trooper"),
    },
    FACTORY,
    TANKS,
    Step {
        title: "Spend a general's point",
        how: "Press B, or click the star beside the minimap, and pick a card. You start with one point; destroying \
              enemies raises your rank and brings more. Some cards unlock units, others powers.",
        touch: "Tap the star beside the minimap and pick a card. You start with one point; destroying enemies \
                raises your rank and brings more. Some cards unlock units, others powers.",
        done: |sim, _, _| !sim.world.player(sim.local).sciences.is_empty(),
    },
    GROUP,
    ADVANCE,
    Step {
        title: "Destroy the enemy base",
        how: "It is in the far corner. Right-click a building to attack it. Keep training while you fight, and win \
              by destroying every one of their buildings.",
        touch: "It is in the far corner. Tap a building to attack it. Keep training while you fight, and win \
                by destroying every one of their buildings.",
        done: |sim, _, _| sim.world.winner().is_some(),
    },
];

/// The course for the match's rules.
fn steps(sim: &Sim) -> &'static [Step] {
    if sim.world.rules.economy.grid { &ZERO_HOUR_STEPS } else { &STEPS }
}

/// How long a finished step stays up, ticked off, before the next one: match time.
const LINGER: u32 = 2 * TICKS_PER_SECOND;

/// Where the training match is; `None` in any other match.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub struct Training {
    step: Option<usize>,
    /// The tick the current step was done on.
    done_at: Option<u32>,
}

impl Training {
    pub fn begin() -> Training {
        Training { step: Some(0), done_at: None }
    }
}

#[derive(Component)]
enum Line {
    Title,
    How,
}

pub struct TrainingPlugin;

impl Plugin for TrainingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Training>()
            .add_systems(
                Update,
                spawn
                    .run_if(crate::menu::scene_start.or_eager(crate::hud::rescaled::<Panel>))
                    .after(crate::menu::MenuSet),
            )
            // Headless screenshots have no control groups, and no one to train.
            .add_systems(
                Update,
                (advance.run_if(resource_exists::<crate::select::Groups>), show)
                    .chain()
                    .after(spawn)
                    .run_if(crate::menu::playing),
            );
    }
}

/// Drawn again when the HUD's scale changes.
#[derive(Component)]
struct Panel;

/// The panel, where a mission shows its objectives: top left, under the menu and speed buttons.
fn spawn(
    mut commands: Commands,
    training: Res<Training>,
    scale: Option<Res<crate::hud::HudScale>>,
    old: Query<Entity, With<Panel>>,
) {
    for e in &old {
        commands.entity(e).try_despawn();
    }
    let scale = scale.map_or_else(Default::default, |s| *s);
    let k = scale.over();
    if training.step.is_none() {
        return;
    }
    let mut panel = abs(px(10.0 * k), auto(), px(scale.under_bar()), auto());
    panel.flex_direction = FlexDirection::Column;
    panel.row_gap = px(4.0 * k);
    panel.width = px(330.0 * k);
    panel.padding = UiRect::axes(px(14.0 * k), px(12.0 * k));
    commands.spawn((crate::menu::MatchEntity, Panel, crate::theme::panel(panel, SURFACE, k))).with_children(|p| {
        p.spawn((text("", 17.0 * k, ACCENT), Line::Title));
        p.spawn((text("", 14.5 * k, TEXT), Line::How));
    });
}

/// Ticks the step off once it is done, and moves on after a moment. A later step already done
/// (a player ahead of the text) is ticked off in its turn.
fn advance(sim: Res<Sim>, sel: Res<Selection>, groups: Res<crate::select::Groups>, mut training: ResMut<Training>) {
    let Some(i) = training.step else { return };
    let (now, steps) = (sim.world.tick(), steps(&sim));
    match training.done_at {
        None if (steps[i].done)(&sim, &sel, &groups) => training.done_at = Some(now),
        Some(t) if now >= t + LINGER && i + 1 < steps.len() => {
            *training = Training { step: Some(i + 1), done_at: None };
        }
        _ => {}
    }
}

fn show(
    sim: Res<Sim>,
    training: Res<Training>,
    touch: Option<Res<crate::touch::Touch>>,
    mut lines: Query<(&Line, &mut Text)>,
) {
    let Some(i) = training.step else { return };
    let steps = steps(&sim);
    let touching = touch.is_some_and(|t| t.active);
    let mark = if training.done_at.is_some() { "Done: " } else { "" };
    for (line, mut t) in &mut lines {
        let want = match line {
            Line::Title => format!("{mark}{}/{}  {}", i + 1, steps.len(), steps[i].title),
            Line::How => if touching { steps[i].touch } else { steps[i].how }.to_owned(),
        };
        if t.0 != want {
            t.0 = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use g2_rules::ids::*;
    use g2_sim::{CommandKind, EntityId, Vec2};

    /// A headless match view runs the plugin without the control groups' plugin.
    #[test]
    fn runs_without_control_groups() {
        let mut app = App::new();
        app.insert_resource(config().build(&[], 1).unwrap()).init_resource::<Selection>().add_plugins(TrainingPlugin);
        app.update();
    }

    /// Zero Hour's course, the same way: each step open before its instruction is followed and
    /// ticked off after, in order, with the money the match starts with and brings in.
    #[test]
    fn every_zero_hour_step_can_be_done_in_order() {
        use g2_rules::zero_hour_ids::*;
        let mut sim = config().build(&[], 1).unwrap();
        // As `--zero-hour` starts it, whose piles are deeper.
        let mut setup = sim.setup.clone();
        setup.map.supply_piles.iter_mut().for_each(|p| p.1 = 30_000);
        sim.world = g2_sim::World::new(&setup, g2_rules::zero_hour());
        let mut app = App::new();
        app.insert_resource(sim)
            .init_resource::<Selection>()
            .init_resource::<crate::select::Groups>()
            .insert_resource(Training::begin())
            .add_systems(Update, advance);
        let at = |app: &App| app.world().resource::<Training>().step.unwrap();
        let first = |app: &App, def| {
            let sim = app.world().resource::<Sim>();
            mine(sim).find(|e| e.def == def).unwrap_or_else(|| panic!("no {def:?}")).id
        };
        let order = |app: &mut App, kind| app.world_mut().resource_mut::<Sim>().order(kind);
        let reach = |app: &mut App, n: usize| {
            for _ in 0..12_000 {
                app.update();
                if at(app) == n {
                    return;
                }
                app.world_mut().resource_mut::<Sim>().world.step();
            }
            panic!("stuck at step {} ({})", at(app) + 1, ZERO_HOUR_STEPS[at(app)].title);
        };
        let place = |app: &mut App, def, x, y| {
            let builder = first(app, EU_DOZER);
            order(app, CommandKind::Build { builder, def, pos: Vec2::from_int(x, y) });
        };
        for _ in 0..200 {
            app.update();
            app.world_mut().resource_mut::<Sim>().world.step();
        }
        assert_eq!(at(&app), 0, "nothing is ticked off by waiting");
        let dozer = first(&app, EU_DOZER);
        app.world_mut().resource_mut::<Selection>().0 = vec![dozer];
        reach(&mut app, 1);
        place(&mut app, EU_POWER, 60, 110);
        reach(&mut app, 2);
        place(&mut app, EU_SUPPLY, 125, 85);
        reach(&mut app, 3);
        place(&mut app, EU_BARRACKS, 45, 80);
        reach(&mut app, 4);
        let barracks = first(&app, EU_BARRACKS);
        (0..2).for_each(|_| order(&mut app, CommandKind::Train { producer: barracks, def: EU_RANGER }));
        reach(&mut app, 5);
        place(&mut app, EU_FACTORY, 100, 130);
        reach(&mut app, 6);
        let factory = first(&app, EU_FACTORY);
        (0..3).for_each(|_| order(&mut app, CommandKind::Train { producer: factory, def: EU_AEGIS }));
        reach(&mut app, 7);
        let sim = app.world().resource::<Sim>();
        let army: Vec<EntityId> = mine(sim).filter(|e| e.def == EU_AEGIS).map(|e| e.id).collect();
        let (world, me) = (&sim.world, sim.local);
        let card = (0..world.rules.sciences.len() as u16).map(g2_sim::defs::ScienceId);
        let science = card.into_iter().find(|&s| world.can_buy(me, s).is_ok()).expect("a card for the first point");
        order(&mut app, CommandKind::BuyScience { science });
        reach(&mut app, 8);
        app.world_mut().resource_mut::<crate::select::Groups>().groups[0] = army.clone();
        reach(&mut app, 9);
        order(&mut app, CommandKind::AttackMove { units: army, target: Vec2::from_int(300, 300) });
        reach(&mut app, 10);
        assert_eq!(app.world().resource::<Training>().done_at, None, "the enemy still stands");
    }

    /// The whole course can be done as its steps say: each is open before its instruction is
    /// followed and ticked off after, in order.
    #[test]
    fn every_step_can_be_done_in_order() {
        let mut app = App::new();
        app.insert_resource(config().build(&[], 1).unwrap())
            .init_resource::<Selection>()
            .init_resource::<crate::select::Groups>()
            .insert_resource(Training::begin())
            .add_systems(Update, advance);
        let at = |app: &App| app.world().resource::<Training>().step.unwrap();
        let first = |app: &App, def| {
            let sim = app.world().resource::<Sim>();
            mine(sim).find(|e| e.def == def).unwrap_or_else(|| panic!("no {def:?}")).id
        };
        let order = |app: &mut App, kind| app.world_mut().resource_mut::<Sim>().order(kind);
        // Steps the match until the course reaches step `n`.
        let reach = |app: &mut App, n: usize| {
            for _ in 0..12_000 {
                app.update();
                if at(app) == n {
                    return;
                }
                app.world_mut().resource_mut::<Sim>().world.step();
            }
            panic!("stuck at step {} ({})", at(app) + 1, STEPS[at(app)].title);
        };
        let place = |app: &mut App, def, x, y| {
            let builder = first(app, EU_DOZER);
            order(app, CommandKind::Build { builder, def, pos: Vec2::from_int(x, y) });
        };
        let train = |app: &mut App, from: EntityId, def, n: usize| {
            for _ in 0..n {
                order(app, CommandKind::Train { producer: from, def });
            }
        };
        for _ in 0..200 {
            app.update();
            app.world_mut().resource_mut::<Sim>().world.step();
        }
        assert_eq!(at(&app), 0, "nothing is ticked off by waiting");
        let dozer = first(&app, EU_DOZER);
        app.world_mut().resource_mut::<Selection>().0 = vec![dozer];
        reach(&mut app, 1);
        place(&mut app, EU_POWER, 80, 115);
        reach(&mut app, 2);
        place(&mut app, EU_BARRACKS, 110, 80);
        reach(&mut app, 3);
        let barracks = first(&app, EU_BARRACKS);
        train(&mut app, barracks, EU_RECON, 2);
        reach(&mut app, 4);
        place(&mut app, EU_FACTORY, 115, 115);
        reach(&mut app, 5);
        let factory = first(&app, EU_FACTORY);
        train(&mut app, factory, EU_AEGIS, 3);
        reach(&mut app, 6);
        let sim = app.world().resource::<Sim>();
        let army: Vec<EntityId> = mine(sim).filter(|e| e.def == EU_AEGIS).map(|e| e.id).collect();
        app.world_mut().resource_mut::<crate::select::Groups>().groups[0] = army.clone();
        reach(&mut app, 7);
        order(&mut app, CommandKind::AttackMove { units: army, target: Vec2::from_int(300, 300) });
        reach(&mut app, 8);
        assert_eq!(app.world().resource::<Training>().done_at, None, "the enemy still stands");
    }
}
