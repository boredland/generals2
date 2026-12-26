//! The generals' points of Zero Hour's rules (`Rules::sciences`): a tile beside the powers with
//! the rank and the points unspent, and the sheet it opens, where they are spent.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use g2_sim::defs::ScienceId;
use g2_sim::{PlayerId, Reject, World};

use super::art::{HudArt, Icon};
use super::{HudButton, HudPanel, HudScale, Pen, abs, root, shadow};
use crate::sim::Sim;
use crate::theme::*;

/// The levels of one thing to buy, first to last: a power's, or a single one for the rest.
type Chain = Vec<ScienceId>;

/// What `player` can ever buy under their general, by the rank it takes, in the rules' order.
fn chains(world: &World, player: PlayerId) -> Vec<(u8, Vec<Chain>)> {
    let rules = world.rules;
    let p = world.player(player);
    let open = |s: ScienceId| rules.science_open(s, p.faction, p.general);
    let ours: Vec<ScienceId> = (0..rules.sciences.len() as u16).map(ScienceId).filter(|&s| open(s)).collect();
    let mut out: Vec<(u8, Vec<Chain>)> = Vec::new();
    for &first in ours.iter().filter(|&&s| rules.science(s).after.is_none()) {
        let mut chain = vec![first];
        while let Some(&next) = ours.iter().find(|&&s| rules.science(s).after == chain.last().copied()) {
            chain.push(next);
        }
        let rank = rules.science_rank(first, p.general);
        match out.iter_mut().find(|(r, _)| *r == rank) {
            Some((_, column)) => column.push(chain),
            None => out.push((rank, vec![chain])),
        }
    }
    out.sort_by_key(|c| c.0);
    out
}

/// What `chain` is called: its first science's name without the number of its level.
fn title(world: &World, chain: &Chain) -> &'static str {
    let name = world.rules.science(chain[0]).name;
    if chain.len() > 1 { name.trim_end_matches([' ', '1']) } else { name }
}

/// The picture for what `chain` brings.
fn icon(world: &World, me: PlayerId, chain: &Chain) -> Icon {
    let r = world.rules;
    let p = world.player(me);
    if let Some(p) = r.support_powers(p.faction, p.general).into_iter().find(|p| p.science == Some(chain[0])) {
        return Icon::of_power(&p.kind);
    }
    let unit = r.defs.iter().find(|d| d.science == Some(chain[0]));
    let trained = r.science(chain[0]).trains.first().map(|&d| r.def(d));
    unit.or(trained).map_or(Icon::Supply, Icon::of_def)
}

/// Whether the points tile is there at all.
pub(super) fn any(world: &World) -> bool {
    !world.rules.sciences.is_empty()
}

/// The figures on the points tile.
#[derive(Component)]
pub(super) struct PointsFigure;

/// Its tile, for the power tray: the rank as chevrons' number, the points under it.
pub(super) fn tile(t: &mut ChildSpawnerCommands, pen: &Pen, art: &HudArt) {
    let face = pen.sizes.power;
    let named = !pen.sizes.compact();
    t.spawn(Node {
        width: pen.px(if named { 72.0 } else { face }),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: pen.px(4.0),
        ..default()
    })
    .with_children(|c| {
        c.spawn((
            Node {
                width: pen.px(face),
                height: pen.px(face),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: pen.round(),
                ..default()
            },
            BackgroundColor(veil(0.2)),
            BorderColor::all(veil(0.5)),
            PointsTile,
            HudButton::Points,
            RelativeCursorPosition::default(),
        ))
        .with_children(|f| {
            f.spawn((
                Node {
                    width: pen.px(face - 26.0),
                    height: pen.px(face - 26.0),
                    margin: UiRect::bottom(pen.px(8.0)),
                    ..default()
                },
                ImageNode::new(art.icon(Icon::Star)),
            ));
            f.spawn((abs(pen.px(5.0), auto(), pen.px(2.0), auto()), pen.text("B", 11.5, MUTED, true), shadow()));
            let mut foot = abs(px(0), px(0), auto(), pen.px(2.0));
            foot.justify_content = JustifyContent::Center;
            f.spawn(foot).with_child((pen.text("", 13.0, TEXT, true), shadow(), PointsFigure));
        });
        if named {
            c.spawn(pen.text("Points", 11.5, MUTED, true));
        }
    });
}

#[derive(Component)]
pub(super) struct PointsTile;

/// Lights the tile while there is something to spend, and counts what there is.
pub(super) fn figures(
    sim: Res<Sim>,
    mut tiles: Query<(&RelativeCursorPosition, &mut BackgroundColor, &mut BorderColor), With<PointsTile>>,
    mut texts: Query<(&mut Text, &mut TextColor), With<PointsFigure>>,
) {
    let me = sim.world.player(sim.local);
    let lit = me.points > 0 || sim.points_open;
    for (cursor, mut fill, mut edge) in &mut tiles {
        let over = if cursor.cursor_over() { 0.12 } else { 0.0 };
        fill.set_if_neq(BackgroundColor(if lit { ACCENT.with_alpha(0.2 + over) } else { veil(0.2 + over) }));
        edge.set_if_neq(BorderColor::all(if lit { ACCENT } else { veil(0.3) }));
    }
    for (mut t, mut c) in &mut texts {
        let s = if me.points > 0 { me.points.to_string() } else { format!("Rank {}", sim.world.match_rank(sim.local)) };
        if t.0 != s {
            t.0 = s;
        }
        c.set_if_neq(TextColor(if me.points > 0 { ACCENT } else { TEXT }));
    }
}

/// The open sheet's root.
#[derive(Component)]
pub(super) struct Sheet;

/// What the sheet last showed, to build it anew only when that changes.
#[derive(PartialEq, Clone)]
pub(super) struct Shown {
    open: bool,
    rank: u8,
    points: u32,
    skill: u32,
    sciences: Vec<ScienceId>,
    scale: HudScale,
}

/// Opens, renews and closes the sheet.
pub(super) fn sheet(
    mut commands: Commands,
    sim: Res<Sim>,
    scale: Res<HudScale>,
    art: Option<Res<HudArt>>,
    fonts: Option<Res<Fonts>>,
    old: Query<Entity, With<Sheet>>,
    mut shown: Local<Option<Shown>>,
) {
    let (world, me) = (&sim.world, sim.local);
    let p = world.player(me);
    let now = Shown {
        open: sim.points_open && any(world),
        rank: world.match_rank(me),
        points: p.points,
        skill: p.skill,
        sciences: p.sciences.clone(),
        scale: *scale,
    };
    if shown.as_ref() == Some(&now) && old.is_empty() != now.open {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    let (Some(art), true) = (art, now.open) else {
        *shown = Some(now);
        return;
    };
    let compact = scale.compact;
    let pen = Pen::new(*scale, fonts.as_deref());
    let k = pen.k;
    // The whole width, so that the sheet can sit in its middle.
    let mut middle = abs(px(0), px(0), pen.px(if compact { 38.0 } else { 62.0 }), auto());
    middle.justify_content = JustifyContent::Center;
    commands.spawn((root(), Sheet, middle, GlobalZIndex(20))).with_children(|m| {
        let mut body = Node { flex_direction: FlexDirection::Column, row_gap: pen.px(10.0), ..default() };
        body.padding = UiRect::all(pen.px(if compact { 8.0 } else { 16.0 }));
        m.spawn((panel(body, RAISED, k), HudPanel)).with_children(|b| {
            head(b, &pen, &art, world, me);
            b.spawn(Node { column_gap: pen.px(if compact { 6.0 } else { 12.0 }), ..default() }).with_children(|row| {
                for (rank, column) in chains(world, me) {
                    row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: pen.px(4.0), ..default() })
                        .with_children(|c| {
                            let open = now.rank >= rank;
                            c.spawn(pen.text(&format!("Rank {rank}"), 13.0, if open { TEXT } else { MUTED }, true));
                            for chain in column {
                                card(c, &pen, &art, world, me, &chain);
                            }
                        });
                }
            });
        });
    });
    *shown = Some(now);
}

/// The sheet's first line: the rank, what is left to the next, the points, and the way out.
fn head(b: &mut ChildSpawnerCommands, pen: &Pen, art: &HudArt, world: &World, me: PlayerId) {
    let p = world.player(me);
    let rank = world.match_rank(me);
    let ranks = world.rules.ranks;
    b.spawn(Node { align_items: AlignItems::Center, column_gap: pen.px(14.0), ..default() }).with_children(|h| {
        h.spawn(pen.text(&format!("Rank {rank}"), 19.0, TEXT, true));
        let from = ranks.get(rank as usize - 1).map_or(0, |r| r.0);
        if let Some(next) = ranks.get(rank as usize) {
            let part = (p.skill - from) as f32 / (next.0 - from).max(1) as f32;
            h.spawn((
                Node { width: pen.px(120.0), height: pen.px(6.0), border_radius: BorderRadius::MAX, ..default() },
                BackgroundColor(TRACK),
            ))
            .with_child((
                Node {
                    width: percent(part * 100.0),
                    height: percent(100),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(ACCENT),
            ));
            h.spawn(pen.text(&format!("{} to rank {}", next.0 - p.skill, rank + 1), 13.0, MUTED, false));
        }
        let (points, color) = match p.points {
            0 => ("No points to spend: destroy enemies to rise in rank".to_owned(), MUTED),
            1 => ("1 point to spend".to_owned(), ACCENT),
            n => (format!("{n} points to spend"), ACCENT),
        };
        h.spawn((Node { flex_grow: 1.0, ..default() }, pen.text(&points, 14.0, color, true)));
        h.spawn((
            Node {
                width: pen.px(30.0),
                height: pen.px(30.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: pen.round(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            RelativeCursorPosition::default(),
            HudButton::Points,
        ))
        .with_child((
            Node { width: pen.px(16.0), height: pen.px(16.0), ..default() },
            ImageNode::new(art.icon(Icon::Cross)).with_color(TEXT),
        ));
    });
}

/// One thing to buy: its picture and name, a dot a level, what the next level does. Lit when it
/// can be bought now, plain once all of it is, dim while its rank isn't reached.
fn card(c: &mut ChildSpawnerCommands, pen: &Pen, art: &HudArt, world: &World, me: PlayerId, chain: &Chain) {
    let compact = pen.sizes.compact();
    let own = world.player(me).sciences.iter().filter(|s| chain.contains(s)).count();
    let next = chain.get(own).copied();
    let buy = next.map(|s| world.can_buy(me, s));
    let (fill, edge, ink) = match buy {
        None => (veil(0.12), veil(0.4), TEXT),
        Some(Ok(())) => (ACCENT.with_alpha(0.08), ACCENT, TEXT),
        Some(Err(Reject::NoPoint)) => (veil(0.08), veil(0.2), MUTED),
        Some(Err(_)) => (Color::NONE, veil(0.12), MUTED.with_alpha(0.6)),
    };
    let node = Node {
        width: pen.px(if compact { 178.0 } else { 236.0 }),
        min_height: pen.px(if compact { 32.0 } else { 52.0 }),
        padding: UiRect::axes(pen.px(8.0), pen.px(if compact { 3.0 } else { 6.0 })),
        column_gap: pen.px(8.0),
        align_items: AlignItems::Center,
        border: UiRect::all(px(1)),
        border_radius: pen.round(),
        ..default()
    };
    let mut e = c.spawn((node, BackgroundColor(fill), BorderColor::all(edge)));
    if let (Some(s), Some(Ok(()))) = (next, buy) {
        e.insert((HudButton::Learn(s), RelativeCursorPosition::default()));
    }
    e.with_children(|r| {
        let side = pen.px(if compact { 20.0 } else { 30.0 });
        r.spawn((
            Node { width: side, height: side, flex_shrink: 0.0, ..default() },
            ImageNode::new(art.icon(icon(world, me, chain))).with_color(ink),
        ));
        r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() })
            .with_children(|t| {
                t.spawn(Node { align_items: AlignItems::Center, column_gap: pen.px(4.0), ..default() }).with_children(
                    |line| {
                        let name = pen.text(title(world, chain), 13.5, ink, true);
                        line.spawn((Node { flex_grow: 1.0, ..default() }, name));
                        for i in 0..chain.len() {
                            line.spawn((
                                Node {
                                    width: pen.px(7.0),
                                    height: pen.px(7.0),
                                    border: UiRect::all(px(1)),
                                    border_radius: BorderRadius::MAX,
                                    ..default()
                                },
                                BackgroundColor(if i < own { ACCENT } else { Color::NONE }),
                                BorderColor::all(if i < own { ACCENT } else { ink }),
                            ));
                        }
                    },
                );
                // What the next level brings; once there is none, what the last one did.
                let text = world.rules.science(next.unwrap_or(*chain.last().unwrap())).text;
                if !compact && !text.is_empty() {
                    t.spawn((pen.text(text, 11.5, if ink == TEXT { MUTED } else { ink }, false),));
                }
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every science of a side, and of each of its generals, is on their sheet once, in one of the
    /// three columns, with a text; the levels of a power share a card.
    #[test]
    fn the_sheet_offers_everything_once() {
        use g2_sim::{Faction, MatchSetup, PlayerSetup};
        let r = g2_rules::rules();
        let generals = r.generals.iter().zip(0..).map(|(g, i)| (g.faction, Some(g2_sim::defs::GeneralId(i))));
        for (faction, general) in Faction::ALL.map(|f| (f, None)).into_iter().chain(generals) {
            let p = PlayerSetup { faction, starting_credits: 0, ai: None, general, team: 0 };
            let setup =
                MatchSetup { map: g2_rules::crater_ridge(), seed: 1, players: vec![p.clone(), p], outages: true };
            let w = World::new(&setup, r);
            let who = general.map_or(faction.name(), |g| r.general(g).name);
            let all = chains(&w, PlayerId(0));
            // The fourth side has nothing for a general's last rank yet (docs/AOC.md, step 3).
            let ranks: &[_] = if faction == Faction::Aoc { &[1, 3] } else { &[1, 3, 5] };
            assert_eq!(all.iter().map(|c| c.0).collect::<Vec<_>>(), ranks, "{who}");
            let mut listed: Vec<_> = all.iter().flat_map(|c| c.1.iter().flatten().copied()).collect();
            listed.sort();
            let ours: Vec<_> = (0..r.sciences.len() as u16).map(ScienceId).collect();
            let ours: Vec<_> = ours.into_iter().filter(|&s| r.science_open(s, faction, general)).collect();
            assert_eq!(listed, ours, "{who}");
            assert!(all.iter().all(|c| c.1.len() <= 7), "{who}: more than a phone has room for");
        }
        assert!(r.sciences.iter().all(|s| !s.text.is_empty()));
    }
}
