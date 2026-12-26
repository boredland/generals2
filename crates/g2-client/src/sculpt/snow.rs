//! Snow on the houses and wagons of maps where it is winter: a layer over every face that lies
//! open to the sky, worked out from the finished shape, so that no model has to know of it.

use std::collections::BTreeMap;

use super::*;

/// How thick it lies on a flat roof, in drawn metres.
const DEEP: f32 = 0.16;
/// The least a face looks up for snow to hold on it: about 73° steep, the flank of a rib
/// on a gabled roof.
const LEAST: f32 = 0.3;
/// How much of the sky a face sees where snow falls on it: on the whole, which a groove between two
/// ribs does, and at its freest corner, which the floor under an awning doesn't.
const OPEN: [f32; 2] = [0.16, 0.34];

/// The snow on the pieces of a model, near or far, given as their slots, motions and shapes.
pub(super) fn over<'a>(pieces: impl Iterator<Item = (Slot, Motion, &'a Shape)>) -> Shape {
    let mut out = Shape::default();
    // Lamps and lit windows are warm, and off what turns it falls.
    for (_, _, shape) in pieces.filter(|(slot, motion, _)| *slot != Slot::Glow && *motion == Motion::Still) {
        cover(shape, &mut out);
    }
    out
}

fn cover(shape: &Shape, out: &mut Shape) {
    let fallen = |t: &&[u32; 3]| {
        let [a, b, c] = t.map(|i| shape.pos[i as usize]);
        let up = (b - a).cross(c - a).normalize_or_zero().y;
        let open = t.map(|i| shape.open.get(i as usize).copied().unwrap_or(0.0));
        up > LEAST && open.iter().sum::<f32>() / 3.0 > OPEN[0] && open.into_iter().fold(0.0, f32::max) > OPEN[1]
    };
    let faces: Vec<&[u32; 3]> = shape.index.as_chunks::<3>().0.iter().filter(fallen).collect();
    let spot = |i: u32| (shape.pos[i as usize] * 200.0).round().as_ivec3().to_array();
    // An edge no neighbour shares is where the layer ends.
    let mut shared: BTreeMap<_, u32> = BTreeMap::new();
    for t in &faces {
        for k in 0..3 {
            let (a, b) = (spot(t[k]), spot(t[(k + 1) % 3]));
            *shared.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    let white = |p: Vec3, open: f32| {
        let c = rgb(0.90, 0.92, 0.95) * (1.0 + (noise3(p * 0.9) - 0.5) * 0.08);
        c * (0.45 + 0.55 * open)
    };
    let mut made: BTreeMap<u32, u32> = BTreeMap::new();
    for t in &faces {
        let [a, b, c] = t.map(|i| shape.pos[i as usize]);
        let face = (b - a).cross(c - a).normalize();
        let mut lay = |i: u32| {
            let k = i as usize;
            *made.entry(i).or_insert_with(|| {
                // Thick and thin by the place alone, so that neighbours meet; a sill under its
                // wall gets less.
                let blown = 0.6 + 0.8 * noise3(shape.pos[k] * 0.8 + 5.0);
                let deep = DEEP * blown * (shape.open[k] * 1.6 - 0.45).clamp(0.3, 1.0);
                let n = shape.normal[k].lerp(Vec3::Y, 0.35).normalize();
                out.push(shape.pos[k] + Vec3::Y * deep, n, face, white(shape.pos[k], shape.open[k]))
            })
        };
        let top = t.map(&mut lay);
        out.index.extend(top);
        for k in 0..3 {
            let (i, j) = (t[k], t[(k + 1) % 3]);
            let (a, b) = (spot(i), spot(j));
            if shared[&(a.min(b), a.max(b))] > 1 {
                continue;
            }
            let (p, q) = (shape.pos[i as usize], shape.pos[j as usize]);
            let side = (q - p).cross(Vec3::Y).normalize_or_zero();
            if side == Vec3::ZERO {
                continue;
            }
            let n = (side + Vec3::Y * 0.5).normalize();
            let [hi_p, hi_q] = [top[k], top[(k + 1) % 3]].map(|v| out.pos[v as usize]);
            let quad = [(p, i), (q, j), (hi_q, j), (hi_p, i)]
                .map(|(v, of)| out.push(v, n, side, white(v, shape.open[of as usize] * 0.85)));
            out.index.extend([0, 1, 2, 0, 2, 3].map(|o: usize| quad[o]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layer costs no more to draw than the house under it may, and far off a good deal less.
    /// With `--nocapture` it prints how much.
    #[test]
    fn snow_is_no_heavier_than_a_house() {
        let mut heavy = Vec::new();
        for (k, m) in MODELS.iter().enumerate().filter(|(_, m)| m.body.is_some()) {
            let built = built(k);
            let near = over(built.near.iter().map(|p| (p.slot, p.motion, &p.shape)));
            let far = over(built.near.iter().zip(&built.far).map(|(p, far)| (p.slot, p.motion, far)));
            let [near, far] = [near, far].map(|s| {
                assert!(s.pos.iter().chain(&s.normal).all(|v| v.is_finite()), "{}", m.name);
                s.index.len() / 3
            });
            println!("{}: {near} triangles, {far} far off", m.name);
            if near > 20_000 || far > 6_000 {
                heavy.push(format!("{}: {near}, {far}", m.name));
            }
        }
        assert!(heavy.is_empty(), "{heavy:#?}");
    }
}
