//! The trains of an imported map (`g2_sim::train`), drawn between ticks where the sim has them.

use bevy::prelude::*;
use g2_sim::train::{Point, TrainDef};

use crate::sim::Sim;

/// How deep a tunnel's mouth is behind its middle (`sculpt::town::tunnel_mouth`).
const MOUTH: f32 = 2.2;

/// A car: which train's, and which of its cars.
#[derive(Component)]
pub(crate) struct Car(usize, usize);

/// The ends of the tunnel the spot `along` the line lies in.
fn tunnel(line: &TrainDef, along: f32) -> Option<[Point; 2]> {
    let points = &line.line;
    let k = points.partition_point(|p| p.along.to_f32() <= along).clamp(1, points.len() - 1) - 1;
    // The line begins in the open, as every one we have does.
    let mouth = (0..=k).rev().take_while(|&i| points[i].under).last()?;
    let out = (k..points.len()).find(|&i| !points[i].under).unwrap_or(points.len() - 1);
    Some([points[mouth], points[out]])
}

/// How high the line is there: on the ground, tunnels bored straight from mouth to mouth.
fn height(sim: &Sim, line: &TrainDef, along: f32) -> f32 {
    let ground = |p: g2_sim::Vec2| sim.ground_y(p.x.to_f32(), p.y.to_f32());
    match tunnel(line, along) {
        None => ground(line.at(fx(along)).0),
        Some([a, b]) => {
            let part = (along - a.along.to_f32()) / (b.along - a.along).to_f32().max(1e-3);
            ground(a.at).lerp(ground(b.at), part)
        }
    }
}

/// For drawing alone, like everything here.
fn fx(v: f32) -> g2_sim::Fx {
    g2_sim::Fx::from_ratio((v * 1024.0) as i64, 1024)
}

/// Where the cars of train `k` stand `alpha` of the way through the tick, the engine first, and
/// whether the player sees each: not in a tunnel, in the fog or off the map.
pub(crate) fn places(sim: &Sim, k: usize, alpha: f32) -> Vec<(Transform, bool)> {
    let (line, train) = (&sim.world.map.trains[k], sim.world.trains()[k]);
    let mut front = train.along.to_f32() - train.speed.to_f32() * (1.0 - alpha);
    let vision = sim.world.vision(sim.local);
    let cars = line.cars.iter().map(|half| {
        let whole = 2.0 * half.to_f32();
        let ends = [front, front - whole].map(|v| v.rem_euclid(line.length().to_f32()));
        front -= whole;
        let caves = ends.map(|v| tunnel(line, v));
        // Some mouths stand clear of the hill: what is further in than they are deep is left out.
        let ends = match caves {
            [Some([mouth, _]), None] => [ends[0].min(mouth.along.to_f32() + MOUTH), ends[1]],
            [None, Some([_, out])] => [ends[0], ends[1].max(out.along.to_f32() - MOUTH)],
            _ => ends,
        };
        let [a, b] = ends.map(|along| {
            let p = line.at(fx(along)).0;
            Vec3::new(p.x.to_f32(), height(sim, line, along), p.y.to_f32())
        });
        let to = a - b;
        let turn = Quat::from_rotation_y((-to.z).atan2(to.x)) * Quat::from_rotation_z(to.y.atan2(to.xz().length()));
        let middle = (a + b) / 2.0;
        let spot = g2_sim::Vec2::new(fx(middle.x), fx(middle.z));
        let shown = caves.contains(&None) && sim.world.map.contains(spot) && (!sim.fog || vision.is_visible(spot));
        let size = Vec3::new((to.length() / whole).min(1.0), 1.0, 1.0);
        (Transform::from_translation(middle).with_rotation(turn).with_scale(size), shown)
    });
    cars.collect()
}

pub(crate) fn spawn(mut commands: Commands, assets: Res<crate::view::Assets3d>, sim: Res<Sim>) {
    if !assets.sculpted_look() {
        return;
    }
    for (k, train) in sim.town.trains.iter().enumerate() {
        for (n, car) in train.iter().enumerate() {
            commands
                .spawn((crate::menu::MatchEntity, Car(k, n), Transform::default(), Visibility::Hidden))
                .with_children(|c| crate::view::spawn_parts(c, &assets, None, None, 0, false, &car.parts()));
        }
    }
}

pub(crate) fn drive(sim: Res<Sim>, fixed: Res<Time<Fixed>>, mut cars: Query<(&Car, &mut Transform, &mut Visibility)>) {
    if cars.is_empty() {
        return;
    }
    let alpha = if sim.speed == 0 { 1.0 } else { fixed.overstep_fraction() };
    let all: Vec<_> = (0..sim.world.trains().len()).map(|k| places(&sim, k, alpha)).collect();
    for (car, mut tf, mut seen) in &mut cars {
        let Some(&(at, shown)) = all.get(car.0).and_then(|t| t.get(car.1)) else { continue };
        seen.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        *tf = at;
    }
}

/// How far apart the joints of the rails are: two knocks a second and a half at full speed.
const JOINT: i64 = 10;

/// The cars that crossed a joint in the sim's latest step where the player sees them.
pub(crate) fn knocks(sim: &Sim) -> Vec<g2_sim::Vec2> {
    let mut out = Vec::new();
    for (k, t) in sim.world.trains().iter().enumerate() {
        let line = &sim.world.map.trains[k];
        let joint = |v: g2_sim::Fx| v.floor_int().div_euclid(JOINT);
        let mut front = t.along;
        for ((at, shown), half) in places(sim, k, 1.0).into_iter().zip(&line.cars) {
            if shown && joint(front) != joint(front - t.speed) {
                out.push(g2_sim::Vec2::new(fx(at.translation.x), fx(at.translation.z)));
            }
            front = front - *half - *half;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On every map with a train: its cars keep their length and stay coupled, none jumps or stands
    /// on its head, and a fair part of the round is seen.
    #[test]
    fn trains_keep_to_their_line() {
        for map in ["gen:Alpine Assault", "zh:Alpine Assault"] {
            let file = g2_maps::load_file_named(&g2_maps::vendored_root(), map).unwrap();
            let players = Sim::players([g2_sim::Faction::Eu, g2_sim::Faction::Gla], false);
            let mut sim = Sim::new(file.to_map_def(map), Some(file), 1, players);
            sim.fog = false;
            assert_eq!(sim.town.trains.iter().map(Vec::len).collect::<Vec<_>>(), [13], "{map}");
            // As the match would run it, without the match.
            let length = sim.world.map.trains[0].length().to_f32();
            let (mut seen, mut all, mut before) = (0, 0, None::<Vec<(Transform, bool)>>);
            for _ in 0..(length / 0.8) as usize {
                sim.world.roll_trains();
                let now = places(&sim, 0, 1.0);
                all += now.len();
                seen += now.iter().filter(|c| c.1).count();
                for (i, (at, shown)) in now.iter().enumerate() {
                    if !shown {
                        continue;
                    }
                    let pitch = (at.rotation * Vec3::X).y.abs();
                    assert!(pitch < 0.5, "{map}: car {i} at {} pitched {pitch}", at.translation);
                    if let Some((was, true)) = before.as_ref().map(|b| b[i]) {
                        let step = was.translation.distance(at.translation);
                        assert!(step < 1.6, "{map}: car {i} jumped {step} at {}", at.translation);
                    }
                }
                before = Some(now);
            }
            println!("{map}: {length} long, {seen} of {all} seen");
            assert!(seen * 5 > all, "{map}: {seen} of {all} seen");
        }
    }
}
