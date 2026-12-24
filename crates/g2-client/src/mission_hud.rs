//! A mission's HUD: its objectives top left, under the menu key, each marked open, done or
//! failed, and the mission's messages under the match bar, the newest at the bottom, each
//! for `MESSAGE_SECS` of match time. Kept apart from `hud.rs`, which draws every match; this
//! only spawns in a mission. Both read the sim's `Run` every frame, so a replay shows the
//! same.

use bevy::prelude::*;
use g2_sim::TICKS_PER_SECOND;

use crate::hud::{abs, text};
use crate::sim::Sim;
use crate::theme::{MUTED, SURFACE, TEXT, WARN};

/// How long a message stays up, in seconds of match time: long enough to read two lines.
const MESSAGE_SECS: u32 = 8;
/// At most this many messages show at once; older ones make way.
const MESSAGES: usize = 3;

#[derive(Component)]
struct ObjectiveLine(usize);

#[derive(Component)]
struct MessageLines;

/// Behind the messages; gone when there are none.
#[derive(Component)]
struct MessagePanel;

pub struct MissionHudPlugin;

impl Plugin for MissionHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            spawn.run_if(crate::menu::scene_start.or_eager(crate::hud::rescaled::<Panel>)).after(crate::menu::MenuSet),
        )
        .add_systems(Update, update.after(spawn));
    }
}

/// The objectives and the message line, drawn again when the HUD's scale changes.
#[derive(Component)]
struct Panel;

fn spawn(
    mut commands: Commands,
    sim: Res<Sim>,
    scale: Option<Res<crate::hud::HudScale>>,
    old: Query<Entity, With<Panel>>,
) {
    for e in &old {
        commands.entity(e).try_despawn();
    }
    let scale = scale.map_or_else(Default::default, |s| *s);
    let k = scale.over();
    let Some(run) = sim.world.mission() else { return };
    let mut list = abs(px(10.0 * k), auto(), px(scale.under_bar()), auto());
    list.flex_direction = FlexDirection::Column;
    list.row_gap = px(3.0 * k);
    list.max_width = px(330.0 * k);
    list.padding = UiRect::axes(px(14.0 * k), px(10.0 * k));
    commands.spawn((crate::menu::MatchEntity, Panel, crate::theme::panel(list, SURFACE, k))).with_children(|l| {
        l.spawn(text(run.def.name, 17.0 * k, TEXT));
        for i in 0..run.def.objectives.len() {
            l.spawn((text("", 14.0 * k, MUTED), ObjectiveLine(i)));
        }
    });
    // Clear of the objectives at any width, and centred where the window is wide enough.
    let mut messages = abs(px(350.0 * k), px(350.0 * k), px(126.0 * k), auto());
    messages.min_width = px(300.0 * k);
    messages.justify_content = JustifyContent::Center;
    let pill = Node { padding: UiRect::axes(px(16.0 * k), px(9.0 * k)), display: Display::None, ..default() };
    commands.spawn((crate::menu::MatchEntity, Panel, messages)).with_children(|m| {
        m.spawn((crate::theme::panel(pill, SURFACE, k), MessagePanel)).with_child((
            text("", 16.0 * k, WARN),
            TextLayout { justify: Justify::Center, ..default() },
            MessageLines,
        ));
    });
}

fn update(
    sim: Res<Sim>,
    mut lines: Query<(&ObjectiveLine, &mut Text, &mut TextColor), Without<MessageLines>>,
    mut messages: Query<&mut Text, With<MessageLines>>,
    mut pill: Query<&mut Node, With<MessagePanel>>,
) {
    let Some(run) = sim.world.mission() else { return };
    for (line, mut t, mut colour) in &mut lines {
        let (Some(o), Some(&s)) = (run.def.objectives.get(line.0), run.objectives.get(line.0)) else { continue };
        let (mark, ink) = crate::menu::objective_mark(s);
        let wanted = format!("{mark} {}", o.text);
        if t.0 != wanted {
            t.0 = wanted;
        }
        colour.set_if_neq(TextColor(if s == g2_sim::mission::Status::Active { MUTED } else { ink }));
    }
    let now = sim.world.tick();
    let recent: Vec<&str> =
        run.said.iter().filter(|&&(t, _)| now < t + MESSAGE_SECS * TICKS_PER_SECOND).map(|&(_, s)| s).collect();
    let shown = recent[recent.len().saturating_sub(MESSAGES)..].join("\n");
    for mut t in &mut messages {
        if t.0 != shown {
            t.0.clone_from(&shown);
        }
    }
    let display = if shown.is_empty() { Display::None } else { Display::Flex };
    for mut n in &mut pill {
        if n.display != display {
            n.display = display;
        }
    }
}
