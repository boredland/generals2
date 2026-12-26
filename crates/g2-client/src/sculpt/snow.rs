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

/// The least piece worth cutting out or keeping, in square metres.
const SLIVER: f32 = 0.01;
/// And the least face of a model that snow shows on.
const SPECK: f32 = 0.0015;
/// Up to what height the yard of a side's building is swept, in drawn metres: its paving, runway
/// and what is painted on them.
const SWEPT: f32 = 0.5;

/// The snow on the pieces of a model, near or far, given as their slots, motions and shapes.
/// Somebody is at work in a side's building (`manned`): the ground there is swept, and so are its
/// colours, or nobody could tell whose it is.
pub(super) fn over<'a>(pieces: impl Iterator<Item = (Slot, Motion, &'a Shape)>, manned: bool) -> Shape {
    let still: Vec<_> = pieces.filter(|(_, motion, _)| *motion == Motion::Still).collect();
    let (colours, rest): (Vec<_>, Vec<_>) = still.into_iter().partition(|(slot, ..)| manned && *slot == Slot::Team);
    let corners = |s: &Shape, t: &[u32; 3]| t.map(|i| s.pos[i as usize]);
    let plates: Vec<[Vec3; 3]> = colours
        .iter()
        .flat_map(|(.., s)| s.index.as_chunks::<3>().0.iter().map(|t| corners(s, t)))
        .filter(|[a, b, c]| (*b - *a).cross(*c - *a).normalize_or_zero().y > LEAST)
        .collect();
    let mut out = Shape::default();
    // Lamps and lit windows are warm, and off what turns it falls.
    for (.., shape) in rest.into_iter().filter(|(slot, ..)| *slot != Slot::Glow) {
        cover(shape, &plates, if manned { SWEPT } else { f32::MIN }, &mut out);
    }
    out
}

/// A corner of what snow lies on.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec3,
    normal: Vec3,
    open: f32,
}

impl Corner {
    fn to(self, other: Corner, t: f32) -> Corner {
        Corner {
            at: self.at.lerp(other.at, t),
            normal: self.normal.lerp(other.normal, t),
            open: self.open + (other.open - self.open) * t,
        }
    }

    fn spot(&self) -> [i32; 3] {
        (self.at * 200.0).round().as_ivec3().to_array()
    }
}

/// How much of the ground a convex face covers.
fn spread(face: &[Corner]) -> f32 {
    let part = |k: usize| (face[k].at - face[0].at).cross(face[k + 1].at - face[0].at).y / 2.0;
    (1..face.len().saturating_sub(1)).map(part).sum::<f32>().abs()
}

/// What is left of the convex `face`, seen from above, outside `plate`, in convex pieces.
fn outside(face: Vec<Corner>, plate: &[Vec3; 3], out: &mut Vec<Vec<Corner>>) {
    let mut inside = face.clone();
    let mut pieces = Vec::new();
    for k in 0..3 {
        let (a, b) = (plate[k].xz(), plate[(k + 1) % 3].xz());
        // Positive outside: a face that looks up runs clockwise from above.
        let far = |c: &Corner| (b - a).perp_dot(c.at.xz() - a) / (b - a).length().max(1e-6);
        let (mut within, mut beyond) = (Vec::new(), Vec::new());
        for n in 0..inside.len() {
            let (c, d) = (inside[n], inside[(n + 1) % inside.len()]);
            let (fc, fd) = (far(&c), far(&d));
            if fc <= 0.0 { &mut within } else { &mut beyond }.push(c);
            if (fc <= 0.0) != (fd <= 0.0) {
                let edge = c.to(d, fc / (fc - fd));
                within.push(edge);
                beyond.push(edge);
            }
        }
        if beyond.len() > 2 && spread(&beyond) > SLIVER {
            pieces.push(beyond);
        }
        inside = within;
        if inside.len() < 3 || spread(&inside) < SLIVER {
            // They don't meet.
            out.push(face);
            return;
        }
    }
    out.extend(pieces);
}

/// Whether `plate` lies on the plane through `at` that faces `n`, no higher than snow would.
fn lies_on(plate: &[Vec3; 3], at: Vec3, n: Vec3) -> bool {
    let up = ((plate[0] + plate[1] + plate[2]) / 3.0 - at).dot(n);
    (-0.02..DEEP * 1.6).contains(&up)
}

/// Lays snow on `shape` wherever it can lie more than `above` the ground, and not on `plates`.
fn cover(shape: &Shape, plates: &[[Vec3; 3]], above: f32, out: &mut Shape) {
    let mut faces: Vec<(Vec3, Vec<Corner>)> = Vec::new();
    for t in shape.index.as_chunks::<3>().0 {
        let corners = t.map(|i| i as usize).map(|i| Corner {
            at: shape.pos[i],
            normal: shape.normal[i],
            open: shape.open.get(i).copied().unwrap_or(0.0),
        });
        let [a, b, c] = corners.map(|c| c.at);
        let face = (b - a).cross(c - a).normalize_or_zero();
        let open = corners.map(|c| c.open);
        let high = a.y.max(b.y).max(c.y) > above;
        let free = open.iter().sum::<f32>() / 3.0 > OPEN[0] && open.into_iter().fold(0.0, f32::max) > OPEN[1];
        if !high || face.y <= LEAST || !free || spread(&corners) < SPECK {
            continue;
        }
        let mut left = vec![corners.to_vec()];
        for plate in plates.iter().filter(|p| lies_on(p, a, face)) {
            for piece in std::mem::take(&mut left) {
                outside(piece, plate, &mut left);
            }
        }
        faces.extend(left.into_iter().map(|p| (face, p)));
    }
    // An edge no neighbour shares is where the layer ends.
    let edge = |a: &Corner, b: &Corner| (a.spot().min(b.spot()), a.spot().max(b.spot()));
    let mut shared: BTreeMap<_, u32> = BTreeMap::new();
    for (_, f) in &faces {
        for k in 0..f.len() {
            *shared.entry(edge(&f[k], &f[(k + 1) % f.len()])).or_default() += 1;
        }
    }
    let white = |p: Vec3, open: f32| {
        let c = rgb(0.90, 0.92, 0.95) * (1.0 + (noise3(p * 0.9) - 0.5) * 0.08);
        c * (0.45 + 0.55 * open)
    };
    let mut made: BTreeMap<_, u32> = BTreeMap::new();
    for (face, f) in &faces {
        let mut lay = |c: &Corner| {
            let turned = (c.normal * 50.0).round().as_ivec3().to_array();
            *made.entry((c.spot(), turned)).or_insert_with(|| {
                // Thick and thin by the place alone, so that neighbours meet; a sill under its
                // wall gets less.
                let blown = 0.6 + 0.8 * noise3(c.at * 0.8 + 5.0);
                let deep = DEEP * blown * (c.open * 1.6 - 0.45).clamp(0.3, 1.0);
                let n = c.normal.lerp(Vec3::Y, 0.35).normalize();
                out.push(c.at + Vec3::Y * deep, n, *face, white(c.at, c.open))
            })
        };
        let top: Vec<u32> = f.iter().map(&mut lay).collect();
        for k in 1..top.len() - 1 {
            out.index.extend([top[0], top[k], top[k + 1]]);
        }
        for k in 0..f.len() {
            let (p, q) = (&f[k], &f[(k + 1) % f.len()]);
            if shared[&edge(p, q)] > 1 {
                continue;
            }
            let side = (q.at - p.at).cross(Vec3::Y).normalize_or_zero();
            if side == Vec3::ZERO {
                continue;
            }
            let n = (side + Vec3::Y * 0.5).normalize();
            let [hi_p, hi_q] = [top[k], top[(k + 1) % top.len()]].map(|v| out.pos[v as usize]);
            let quad = [(p.at, p), (q.at, q), (hi_q, q), (hi_p, p)]
                .map(|(v, of)| out.push(v, n, side, white(v, of.open * 0.85)));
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
        for (k, m) in MODELS.iter().enumerate().filter(|(k, _)| holds_snow(*k as u8)) {
            let built = built(k);
            let manned = m.body.is_none();
            let near = over(built.near.iter().map(|p| (p.slot, p.motion, &p.shape)), manned);
            let far = over(built.near.iter().zip(&built.far).map(|(p, far)| (p.slot, p.motion, far)), manned);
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

    /// Snow stays off a plate on a roof, right up to its edge, and lies on all the rest of it.
    #[test]
    fn snow_is_cut_out_round_a_plate() {
        let at = |x: f32, z: f32, y: f32| Vec3::new(x, y, z);
        let corner = |at: Vec3| Corner { at, normal: Vec3::Y, open: 1.0 };
        let roof = [at(0.0, 0.0, 3.0), at(0.0, 8.0, 3.0), at(8.0, 0.0, 3.0)].map(corner).to_vec();
        assert_eq!(spread(&roof), 32.0);
        // Inside, half over the edge, all over it, and beside it.
        for (x, z, size, left) in
            [(1.0, 1.0, 2.0, 30.0), (-1.0, 0.0, 2.0, 31.5), (-9.0, -9.0, 50.0, 0.0), (9.0, 9.0, 2.0, 32.0)]
        {
            let plate = [at(x, z, 3.05), at(x, z + size, 3.05), at(x + size, z, 3.05)];
            assert!(lies_on(&plate, roof[0].at, Vec3::Y));
            let mut out = Vec::new();
            outside(roof.clone(), &plate, &mut out);
            let sum: f32 = out.iter().map(|p| spread(p)).sum();
            assert!((sum - left).abs() < 1e-3, "{sum} of {left} left at {x}, {z}");
        }
        assert!(!lies_on(&[at(0.0, 0.0, 5.0); 3], roof[0].at, Vec3::Y), "what stands high above it is no plate");
    }

    /// It lies on what stands, never on what drives, flies or walks; and a side's colours and its
    /// yard are clear of it.
    #[test]
    fn snow_lies_on_buildings_only() {
        for d in g2_rules::rules().defs {
            assert_eq!(
                snow_for(d.name, d.radius.to_f32()).is_some(),
                d.is_building() && model_of(d.name).is_some(),
                "{}",
                d.name
            );
        }
        let built = built(model_of("EU Command Center").unwrap() as usize);
        let snow = over(built.near.iter().map(|p| (p.slot, p.motion, &p.shape)), true);
        assert!(snow.pos.iter().all(|p| p.y > SWEPT / 2.0));
    }
}
