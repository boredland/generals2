//! Grid pathfinding around structures and resources.
//!
//! The map is divided into square cells of `CELL` world units. A cell is blocked when it lies
//! inside any non-unit entity's circle grown by `CLEARANCE` (every unit has radius 2, so a path
//! through free cells keeps units out of buildings) or inside the box it stands on. The grid is derived state: it is rebuilt from the
//! entities whenever the set of statics changes, so it needs no place in the state hash.
//!
//! A* uses integer octile costs (10 straight, 14 diagonal) and breaks ties by cell index, so
//! every machine finds the same path. Diagonal steps may not cut a blocked corner. The raw
//! cell path is shortened with a grid line-of-sight check, leaving only the turning points.
//! The heuristic is consistent, so each cell is expanded at most once and a search is bounded
//! by the grid size; an unreachable goal yields a route to the reachable cell closest to it.

use std::collections::BinaryHeap;

use crate::fixed::{Angle, Fx, Vec2};

/// Cell edge in world units.
pub const CELL: i64 = 2;
/// An area of the terrain with fewer free cells than this is taken for rock.
const POCKET: usize = 25;
/// Extra margin around statics: the radius of a small unit. A wider one squeezes through what is
/// free only for that (`World::separate_units`).
pub const CLEARANCE: i64 = 2;

/// Something that stands in the way, both a circle and the box of a building that fills it.
#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub at: Vec2,
    pub radius: Fx,
    /// Half its width and half its length, and the way that runs (a unit vector).
    pub half: [Fx; 2],
    pub ahead: Vec2,
}

/// Blocked cells of the map. `w`×`h` cells, row-major.
#[derive(Clone, Debug, Default)]
pub struct Grid {
    pub w: i32,
    pub h: i32,
    blocked: Vec<bool>,
    /// Summed-area table of `blocked`, `(w + 1)`×`(h + 1)`: entry `(x, y)` counts the blocked
    /// cells above and left of cell `(x, y)`, so any box is counted in four lookups.
    sums: Vec<u32>,
    /// Which connected area of free cells each cell belongs to (0 for blocked cells), so a
    /// destination can be checked for reachability without a search.
    area: Vec<u32>,
    /// The nearest free cell is found however far off it is.
    far: bool,
}

/// How far a box of `half` its width and length that faces `facing` reaches from its middle along
/// x and y.
pub(crate) fn span(half: [Fx; 2], facing: Angle) -> [Fx; 2] {
    if facing == Angle(0) {
        return half;
    }
    let ahead = facing.ahead();
    let (s, c) = (ahead.x.abs(), ahead.y.abs());
    [half[0] * c + half[1] * s, half[0] * s + half[1] * c]
}

impl Grid {
    /// Builds the grid for a `width`×`height` map with `obstacles`, plus the map's impassable
    /// `terrain` cells (same layout, may be empty).
    pub fn new(width: Fx, height: Fx, obstacles: &[Obstacle], terrain: &[bool]) -> Grid {
        let (w, h) = Self::dims(width, height);
        let (w, h) = (w as i32, h as i32);
        let mut blocked =
            if terrain.len() == (w * h) as usize { terrain.to_vec() } else { vec![false; (w * h) as usize] };
        // A few free cells in the middle of rock lead nowhere, but one pushed onto the rock would
        // start from them, being nearest, and never find its way back down.
        if terrain.contains(&true) {
            let area = Self::areas(w, h, &blocked);
            let mut size = vec![0; area.iter().max().map_or(0, |&n| n as usize) + 1];
            area.iter().for_each(|&a| size[a as usize] += 1);
            for (b, &a) in blocked.iter_mut().zip(&area) {
                *b |= size[a as usize] < POCKET;
            }
        }
        let clearance = Fx::from_int(CLEARANCE);
        for &Obstacle { at: c, radius, half: [wide, long], ahead } in obstacles {
            // Hulls are kept out of the box itself (`World::part_hulls`), so it needs less room.
            let (wide, long) = (wide + Fx::ONE, long + Fx::ONE);
            let round = radius + clearance;
            // Its box as far as it reaches across and down the map.
            let (ax, ay) = (ahead.x.abs(), ahead.y.abs());
            let reach = round.max(wide * ay + long * ax).max(wide * ax + long * ay);
            let (x0, x1) = (Self::cell_of(c.x - reach).max(0), Self::cell_of(c.x + reach).min(w - 1));
            let (y0, y1) = (Self::cell_of(c.y - reach).max(0), Self::cell_of(c.y + reach).min(h - 1));
            for cy in y0..=y1 {
                for cx in x0..=x1 {
                    // Blocked when the cell centre is inside the grown circle or the grown box.
                    let at = Self::centre(cx, cy);
                    let to = at - c;
                    let along = (to.x * ahead.x + to.y * ahead.y).abs();
                    let across = (to.x * ahead.y - to.y * ahead.x).abs();
                    if at.distance(c) < round || across < wide && along < long {
                        blocked[(cy * w + cx) as usize] = true;
                    }
                }
            }
        }
        let stride = (w + 1) as usize;
        let mut sums = vec![0u32; stride * (h + 1) as usize];
        for cy in 0..h as usize {
            let mut row = 0;
            for cx in 0..w as usize {
                row += blocked[cy * w as usize + cx] as u32;
                sums[(cy + 1) * stride + cx + 1] = sums[cy * stride + cx + 1] + row;
            }
        }
        let area = Self::areas(w, h, &blocked);
        Grid { w, h, blocked, sums, area, far: false }
    }

    /// Labels the connected areas of free cells, numbered from 1 in scan order. Four-way
    /// flood fill: a diagonal step is only taken when both cells beside it are free (see
    /// `find`), so it never joins areas the straight steps don't.
    fn areas(w: i32, h: i32, blocked: &[bool]) -> Vec<u32> {
        let mut area = vec![0u32; blocked.len()];
        let mut next = 0;
        let mut stack = Vec::new();
        for start in 0..blocked.len() {
            if blocked[start] || area[start] != 0 {
                continue;
            }
            next += 1;
            area[start] = next;
            stack.push(start);
            while let Some(i) = stack.pop() {
                let (x, y) = ((i as i32) % w, (i as i32) / w);
                for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    let j = (ny * w + nx) as usize;
                    if !blocked[j] && area[j] == 0 {
                        area[j] = next;
                        stack.push(j);
                    }
                }
            }
        }
        area
    }

    /// This grid, but the nearest free cell is found however far off it is: water lies where it
    /// lies.
    pub(crate) fn far_seeing(self) -> Grid {
        Grid { far: true, ..self }
    }

    /// The cell nearest `c` that is `fit`, anywhere on the grid.
    fn nearest(&self, c: (i32, i32), fit: impl Fn(i32, i32) -> bool) -> Option<(i32, i32)> {
        let mut best: Option<(i32, i32, i32)> = None;
        for r in 1..=self.w.max(self.h) {
            // A corner of a ring is further off than the sides of those outside it.
            if best.is_some_and(|b| r * r > b.0) {
                break;
            }
            for k in -r..=r {
                for (dx, dy) in [(k, -r), (k, r), (-r, k), (r, k)] {
                    let (x, y, off) = (c.0 + dx, c.1 + dy, dx * dx + dy * dy);
                    if best.is_none_or(|b| (off, y, x) < b) && fit(x, y) {
                        best = Some((off, y, x));
                    }
                }
            }
        }
        best.map(|(_, y, x)| (x, y))
    }

    /// The connected area cell `i` belongs to, 0 for a blocked one.
    pub(crate) fn area_of(&self, i: usize) -> u32 {
        self.area[i]
    }

    fn area_at(&self, p: Vec2) -> u32 {
        let (x, y) = self.cell(p);
        self.area[(y * self.w + x) as usize]
    }

    pub(crate) fn blocked_at(&self, p: Vec2) -> bool {
        let (x, y) = self.cell(p);
        self.blocked(x, y)
    }

    /// Whether `a` and `b` lie in free cells of one area.
    pub(crate) fn same_area(&self, a: Vec2, b: Vec2) -> bool {
        self.area_at(a) != 0 && self.area_at(a) == self.area_at(b)
    }

    /// The centres of the free cells of the area `p` lies in.
    pub(crate) fn area_cells(&self, p: Vec2) -> impl Iterator<Item = Vec2> + '_ {
        let want = self.area_at(p);
        let all = self.area.iter().enumerate().filter(move |&(_, &a)| want != 0 && a == want);
        all.map(|(i, _)| Self::centre(i as i32 % self.w, i as i32 / self.w))
    }

    fn cell_of(v: Fx) -> i32 {
        (v.floor_int().max(0) / CELL) as i32
    }

    /// Cells across and down for a `width`×`height` map.
    pub fn dims(width: Fx, height: Fx) -> (usize, usize) {
        ((width.floor_int() / CELL + 1) as usize, (height.floor_int() / CELL + 1) as usize)
    }

    pub fn centre(cx: i32, cy: i32) -> Vec2 {
        let half = Fx::from_ratio(CELL, 2);
        Vec2::new(Fx::from_int(cx as i64 * CELL) + half, Fx::from_int(cy as i64 * CELL) + half)
    }

    pub fn cell(&self, p: Vec2) -> (i32, i32) {
        (Self::cell_of(p.x).min(self.w - 1), Self::cell_of(p.y).min(self.h - 1))
    }

    pub fn blocked(&self, cx: i32, cy: i32) -> bool {
        cx < 0 || cy < 0 || cx >= self.w || cy >= self.h || self.blocked[(cy * self.w + cx) as usize]
    }

    /// Whether any cell in the box spanned by cells `a` and `b` (inclusive, both on the grid)
    /// is blocked.
    pub fn any_blocked_in(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        let (x0, x1) = (a.0.min(b.0) as usize, a.0.max(b.0) as usize + 1);
        let (y0, y1) = (a.1.min(b.1) as usize, a.1.max(b.1) as usize + 1);
        let s = |x: usize, y: usize| self.sums.get(y * (self.w + 1) as usize + x).copied().unwrap_or(0);
        s(x1, y1) + s(x0, y0) != s(x0, y1) + s(x1, y0)
    }

    /// Whether a straight walk between two cells crosses only free cells (supercover line, so
    /// a diagonal that grazes a blocked corner counts as blocked).
    fn line_free(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        let (mut x, mut y) = a;
        let (dx, dy) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
        let (sx, sy) = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
        let mut err = dx - dy;
        loop {
            if self.blocked(x, y) {
                return false;
            }
            if (x, y) == b {
                return true;
            }
            let e2 = 2 * err;
            match (e2 > -dy, e2 < dx) {
                (true, true) => {
                    // Exact corner: both side cells must be free too.
                    if self.blocked(x + sx, y) || self.blocked(x, y + sy) {
                        return false;
                    }
                    err += dx - dy;
                    x += sx;
                    y += sy;
                }
                (true, false) => {
                    err -= dy;
                    x += sx;
                }
                (false, _) => {
                    err += dx;
                    y += sy;
                }
            }
        }
    }

    /// Path from `from` to the nearest free cell that satisfies `goal`, as world-space turning
    /// points (excluding the start, ending at `end` when it is in sight). `goal(cell_centre)`
    /// decides arrival; `end` is where the unit finally steers. When no goal cell is
    /// reachable, the route ends at the reachable cell closest to `end`. `None` only when the
    /// unit stands deep inside blocked cells.
    pub fn find(&self, from: Vec2, end: Vec2, goal: impl Fn(Vec2) -> bool) -> Option<Vec<Vec2>> {
        self.search(from, end, goal, |_| 1).map(|(way, _)| way)
    }

    /// The way from `from` to `to` for a road that takes up `half` on either side: round about
    /// rather than through a gap too narrow for it, but not at any price. `None` if there is none.
    pub(crate) fn road(&self, from: Vec2, to: Vec2, half: Fx) -> Option<Vec<Vec2>> {
        let r = (half.floor_int() / CELL + 1) as i32;
        // The cells at either end lie at a building's edge.
        let (a, b) = (self.cell(from), self.cell(to));
        let near = |c: (i32, i32), e: (i32, i32)| (c.0 - e.0).abs().max((c.1 - e.1).abs()) <= r + 1;
        let toll = |c: (i32, i32)| {
            let edge = |v: i32, size: i32| v.clamp(0, size - 1);
            let (low, high) =
                ((edge(c.0 - r, self.w), edge(c.1 - r, self.h)), (edge(c.0 + r, self.w), edge(c.1 + r, self.h)));
            if near(c, a) || near(c, b) || !self.any_blocked_in(low, high) { 1 } else { 5 }
        };
        let (way, there) = self.search(from, to, |c| c.distance(to) <= Fx::from_int(CELL), toll)?;
        there.then_some(way)
    }

    /// `find` where a step into cell `c` costs `toll(c)` times as much; also whether it gets there.
    pub(crate) fn search(
        &self,
        from: Vec2,
        end: Vec2,
        goal: impl Fn(Vec2) -> bool,
        toll: impl Fn((i32, i32)) -> i32,
    ) -> Option<(Vec<Vec2>, bool)> {
        let start = self.nearest_free(self.cell(from))?;
        let idx = |(x, y): (i32, i32)| (y * self.w + x) as usize;
        let target = self.cell(end);
        let h = |(x, y): (i32, i32)| {
            let (dx, dy) = ((x - target.0).abs(), (y - target.1).abs());
            10 * dx.max(dy) + 4 * dx.min(dy)
        };
        let n = (self.w * self.h) as usize;
        let mut g = vec![i32::MAX; n];
        let mut closed = vec![false; n];
        let mut parent = vec![u32::MAX; n];
        let mut open = BinaryHeap::new();
        g[idx(start)] = 0;
        // Closest expanded cell to `end` (lowest h, then index), the fallback destination.
        let mut best = (h(start), idx(start));
        // Max-heap of (−f, −h, −index): lowest f, then lowest h, then lowest index first.
        open.push((-h(start), -h(start), -(idx(start) as i64)));
        while let Some((_, _, neg_i)) = open.pop() {
            let i = (-neg_i) as usize;
            if closed[i] {
                continue;
            }
            closed[i] = true;
            let c = ((i as i32) % self.w, (i as i32) / self.w);
            if goal(Self::centre(c.0, c.1)) {
                return Some((self.smooth(start, c, &parent, Some(end), &toll), true));
            }
            best = best.min((h(c), i));
            for (dx, dy, cost) in
                [(1, 0, 10), (-1, 0, 10), (0, 1, 10), (0, -1, 10), (1, 1, 14), (1, -1, 14), (-1, 1, 14), (-1, -1, 14)]
            {
                let nb = (c.0 + dx, c.1 + dy);
                if self.blocked(nb.0, nb.1) {
                    continue;
                }
                if dx != 0 && dy != 0 && (self.blocked(c.0 + dx, c.1) || self.blocked(c.0, c.1 + dy)) {
                    continue;
                }
                let ng = g[i] + cost * toll(nb);
                let j = idx(nb);
                if ng < g[j] {
                    g[j] = ng;
                    parent[j] = i as u32;
                    open.push((-(ng + h(nb)), -h(nb), -(j as i64)));
                }
            }
        }
        let b = best.1 as i32;
        Some((self.smooth(start, (b % self.w, b / self.w), &parent, None, &toll), false))
    }

    /// The centre of the nearest free cell to `p`, or `p` itself when its own cell is free (or
    /// nothing free is near). Move destinations are snapped with this, so a route can end there.
    pub fn free_point(&self, p: Vec2) -> Vec2 {
        let c = self.cell(p);
        match self.nearest_free(c) {
            Some(f) if f != c => Self::centre(f.0, f.1),
            _ => p,
        }
    }

    /// Like `free_point`, but only cells a unit standing at `from` can walk to count: a free
    /// cell in a pocket walled in by buildings is no destination. `p` itself when its cell
    /// is reachable; `free_point(p)` when nothing reachable is near (or `from` is walled in).
    pub fn reachable_point(&self, p: Vec2, from: Vec2) -> Vec2 {
        let Some(f) = self.nearest_free(self.cell(from)) else { return self.free_point(p) };
        let want = self.area[(f.1 * self.w + f.0) as usize];
        let reachable = |x: i32, y: i32| !self.blocked(x, y) && self.area[(y * self.w + x) as usize] == want;
        let c = self.cell(p);
        if reachable(c.0, c.1) {
            return p;
        }
        if self.far {
            return self.nearest(c, reachable).map_or(p, |(x, y)| Self::centre(x, y));
        }
        for r in 1..32_i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) == r && reachable(c.0 + dx, c.1 + dy) {
                        return Self::centre(c.0 + dx, c.1 + dy);
                    }
                }
            }
        }
        self.free_point(p)
    }

    /// Nearest free cell to `c` (ring search), for starts inside a grown obstacle.
    fn nearest_free(&self, c: (i32, i32)) -> Option<(i32, i32)> {
        if !self.blocked(c.0, c.1) {
            return Some(c);
        }
        if self.far {
            return self.nearest(c, |x, y| !self.blocked(x, y));
        }
        for r in 1..16_i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) == r && !self.blocked(c.0 + dx, c.1 + dy) {
                        return Some((c.0 + dx, c.1 + dy));
                    }
                }
            }
        }
        None
    }

    /// Walks the parent chain back to `start` and keeps only the cells needed to stay in
    /// line of sight, then appends `end` (or the goal cell's centre when there is none).
    fn smooth(
        &self,
        start: (i32, i32),
        goal: (i32, i32),
        parent: &[u32],
        end: Option<Vec2>,
        toll: &impl Fn((i32, i32)) -> i32,
    ) -> Vec<Vec2> {
        let mut cells = vec![goal];
        let mut i = (goal.1 * self.w + goal.0) as usize;
        while parent[i] != u32::MAX {
            i = parent[i] as usize;
            cells.push(((i as i32) % self.w, (i as i32) / self.w));
        }
        cells.reverse();
        debug_assert_eq!(cells[0], start);
        let mut out = Vec::new();
        let mut anchor = 0;
        let mut k = 1;
        // A short cut mustn't cost more than the way round.
        let worth = |a: usize, k: usize| {
            let dear = cells[a..=k].iter().map(|&c| toll(c)).max().unwrap_or(1);
            let (from, to) = (Self::centre(cells[a].0, cells[a].1), Self::centre(cells[k].0, cells[k].1));
            let steps = (from.distance(to).floor_int() / CELL).max(1);
            dear > 1 || (1..steps).all(|s| toll(self.cell(from + (to - from).scale(Fx::from_ratio(s, steps)))) == 1)
        };
        while k < cells.len() {
            if !self.line_free(cells[anchor], cells[k]) || !worth(anchor, k) {
                anchor = k - 1;
                out.push(Self::centre(cells[anchor].0, cells[anchor].1));
            }
            k += 1;
        }
        // Steer to `end` only if it's in sight of the last turning point; else stop at the goal cell.
        let last = cells[anchor];
        match end {
            Some(end) if self.line_free(last, self.cell(end)) => out.push(end),
            _ => out.push(Self::centre(goal.0, goal.1)),
        }
        out
    }
}

/// Smallest-first priority helper kept for clarity in tests.
#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: i64, y: i64) -> Vec2 {
        Vec2::from_int(x, y)
    }

    fn round(at: Vec2, r: i64) -> Obstacle {
        Obstacle { at, radius: Fx::from_int(r), half: [Fx::ZERO; 2], ahead: v(0, 1) }
    }

    /// A long building that stands at an angle blocks the ground under it and no more.
    #[test]
    fn a_turned_box_blocks_what_it_covers() {
        let ahead = crate::fixed::Angle::degrees(45).ahead();
        let house = Obstacle { at: v(50, 50), radius: Fx::ONE, half: [Fx::from_int(3), Fx::from_int(15)], ahead };
        let grid = Grid::new(Fx::from_int(100), Fx::from_int(100), &[house], &[]);
        let blocked = |x, y| {
            let c = grid.cell(v(x, y));
            grid.blocked(c.0, c.1)
        };
        assert!(blocked(58, 58) && blocked(42, 42), "along it");
        assert!(!blocked(58, 42) && !blocked(42, 58), "beside it");
        assert!(!blocked(65, 65), "past its end");
    }

    #[test]
    fn walks_around_a_wall_of_buildings_and_is_deterministic() {
        // Three overlapping buildings form a wall across x = 50 between y = 20 and y = 80.
        let wall = [round(v(50, 30), 10), round(v(50, 50), 10), round(v(50, 70), 10)];
        let grid = Grid::new(Fx::from_int(100), Fx::from_int(100), &wall, &[]);
        let (from, to) = (v(20, 50), v(80, 50));
        let path = grid.find(from, to, |c| c.distance(to) <= Fx::from_int(2)).expect("a way around");
        assert_eq!(*path.last().unwrap(), to);
        // Every leg stays clear of every building (radius + unit radius).
        let mut prev = from;
        for &p in &path {
            for k in 0..=20 {
                let q = prev + (p - prev).scale(Fx::from_ratio(k, 20));
                for &Obstacle { at: c, radius: r, .. } in &wall {
                    assert!(q.distance(c) >= r + Fx::from_int(1), "leg {prev:?}->{p:?} enters {c:?} at {q:?}");
                }
            }
            prev = p;
        }
        assert!(path.len() >= 2, "goes around, not through: {path:?}");
        assert_eq!(grid.find(from, to, |c| c.distance(to) <= Fx::from_int(2)), Some(path));
    }

    /// A long box turned a quarter lies across, and one turned an eighth along the diagonal.
    #[test]
    fn a_turned_box_blocks_where_it_lies() {
        let long = |d| Obstacle {
            at: v(50, 50),
            radius: Fx::from_int(4),
            half: [Fx::from_int(6), Fx::from_int(20)],
            ahead: Angle::degrees(d).ahead(),
        };
        let grid = |d| Grid::new(Fx::from_int(100), Fx::from_int(100), &[long(d)], &[]);
        let at = |g: &Grid, x, y| {
            let c = g.cell(v(x, y));
            g.blocked(c.0, c.1)
        };
        let spots = |g: &Grid| [at(g, 50, 66), at(g, 66, 50), at(g, 62, 62), at(g, 62, 38)];
        assert_eq!(spots(&grid(0)), [true, false, false, false]);
        assert_eq!(spots(&grid(90)), [false, true, false, false]);
        assert_eq!(spots(&grid(45)), [false, false, true, false]);
        assert_eq!(spots(&grid(135)), [false, false, false, true]);
    }

    #[test]
    fn open_ground_is_a_single_straight_leg() {
        let grid = Grid::new(Fx::from_int(100), Fx::from_int(100), &[], &[]);
        let to = v(90, 10);
        assert_eq!(grid.find(v(5, 95), to, |c| c.distance(to) <= Fx::from_int(2)), Some(vec![to]));
    }

    #[test]
    fn box_test_matches_a_scan_of_every_cell() {
        let rocks = [round(v(30, 20), 5), round(v(70, 60), 3)];
        let grid = Grid::new(Fx::from_int(100), Fx::from_int(80), &rocks, &[]);
        let cells: Vec<(i32, i32)> =
            (0..grid.h).step_by(3).flat_map(|y| (0..grid.w).step_by(3).map(move |x| (x, y))).collect();
        let (mut hits, mut misses) = (0, 0);
        for &a in &cells {
            for &b in cells.iter().step_by(7) {
                let scan =
                    (a.1.min(b.1)..=a.1.max(b.1)).any(|y| (a.0.min(b.0)..=a.0.max(b.0)).any(|x| grid.blocked(x, y)));
                assert_eq!(grid.any_blocked_in(a, b), scan, "{a:?}..{b:?}");
                if scan { hits += 1 } else { misses += 1 }
            }
        }
        assert!(hits > 100 && misses > 100, "both outcomes covered: {hits}/{misses}");
    }

    #[test]
    fn enclosed_goals_route_to_the_closest_reachable_cell() {
        // A ring of buildings around (50,50) with the goal in its centre.
        let ring: Vec<_> = (0..16)
            .map(|k| {
                let a = k as f64 * std::f64::consts::TAU / 16.0;
                round(v(50 + (a.cos() * 20.0) as i64, 50 + (a.sin() * 20.0) as i64), 6)
            })
            .collect();
        let grid = Grid::new(Fx::from_int(100), Fx::from_int(100), &ring, &[]);
        let to = v(50, 50);
        let path = grid.find(v(5, 5), to, |c| c.distance(to) <= Fx::from_int(2)).expect("a partial route");
        let stop = *path.last().unwrap();
        let c = grid.cell(stop);
        assert!(!grid.blocked(c.0, c.1), "stops on a free cell: {stop:?}");
        // Outside the ring (radius 20 + 6 + clearance), as close to it as the free cells allow.
        let d = stop.distance(to);
        assert!(d > Fx::from_int(26) && d < Fx::from_int(32), "stops just outside the ring, {d:?} from the goal");
    }

    #[test]
    fn impassable_terrain_is_walked_around() {
        // A river of terrain cells across the whole map at x = 48..52 except a ford at the top.
        let (w, h) = Grid::dims(Fx::from_int(100), Fx::from_int(100));
        let terrain: Vec<bool> = (0..w * h).map(|i| (24..=26).contains(&(i % w)) && i / w > 5).collect();
        let grid = Grid::new(Fx::from_int(100), Fx::from_int(100), &[], &terrain);
        let (from, to) = (v(20, 80), v(80, 80));
        let path = grid.find(from, to, |c| c.distance(to) <= Fx::from_int(2)).unwrap();
        assert_eq!(*path.last().unwrap(), to);
        assert!(path.iter().any(|p| p.y < Fx::from_int(14)), "crosses at the ford: {path:?}");
    }

    #[test]
    fn a_spot_in_a_walled_pocket_snaps_to_one_the_unit_can_reach() {
        // The same ring as above: (50,50) is free but walled in.
        let ring: Vec<_> = (0..16)
            .map(|k| {
                let a = k as f64 * std::f64::consts::TAU / 16.0;
                round(v(50 + (a.cos() * 20.0) as i64, 50 + (a.sin() * 20.0) as i64), 6)
            })
            .collect();
        let grid = Grid::new(Fx::from_int(100), Fx::from_int(100), &ring, &[]);
        let inside = v(50, 50);
        assert_eq!(grid.free_point(inside), inside, "free, so free_point keeps it");
        let outside = grid.reachable_point(inside, v(5, 5));
        // `find` stops within the goal's reach (2), so a route ends at or just short of it.
        let path = grid.find(v(5, 5), outside, |c| c.distance(outside) <= Fx::from_int(2)).unwrap();
        let end = *path.last().unwrap();
        assert!(end.distance(outside) <= Fx::from_int(2), "a route reaches the snapped spot: {path:?}");
        assert!(outside.distance(inside) > Fx::from_int(26), "outside the ring: {outside:?}");
        // From inside the ring, the spot itself is reachable and kept.
        assert_eq!(grid.reachable_point(inside, v(52, 48)), inside);
    }
}
