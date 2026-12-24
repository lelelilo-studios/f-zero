//! Who lives on the lagoon: a stilt village with its lamps lit, fish farms, longtails and outriggers pulled up at the sandbanks, huts under the palms, a lighthouse.
use super::kit::*;
use super::shoals::Bed;
use super::structs::{B, HARD, Yard, glass, lamp};
use m3::*;
use sim::Track;
use std::collections::{HashMap, HashSet};

// The barrier hides whatever lies close below the road, so nearly everything here stands where a driver's eye really falls: x, z, reach in metres.
// Measured by drawing the driver's view every 50 m of a lap and adding up which patches of sea show, and how large.
const SEEN: [[f64; 3]; 20] = [[-398., -1056., 130.], [-330., -900., 150.], [522., -716., 110.], [400., -960., 90.], [-418., 2264., 90.], [22., 1884., 90.], [-378., 1924., 90.], [-278., 124., 120.], [122., 2084., 80.], [-98., 1504., 110.], [-518., 264., 120.], [602., -296., 70.], [-598., -36., 120.], [-58., 1124., 120.], [-78., 2444., 110.], [-78., -416., 150.], [-718., 764., 140.], [-698., 964., 120.], [-238., 2564., 120.], [-150., 420., 130.]];
/// what is built here has a material of its own: 0-7 roofs, 8-15 board walls, 16+ hull paint
const LOCAL: u8 = 15;

/// chance, and the colours that take a little of it
struct Dice(Mulberry);
impl Dice {
    fn n(&mut self) -> f64 { self.0.next() }
    fn of<T: Copy>(&mut self, l: &[T]) -> T { l[(self.n() * l.len() as f64) as usize] }
    fn roof(&mut self, i: usize) -> Col { col(LOCAL, i as f64, 1., self.n()) }
    fn wall(&mut self, i: usize) -> Col { col(LOCAL, 8. + i as f64, 1., self.n()) }
    fn hull(&mut self, i: usize) -> Col { col(LOCAL, 16. + i as f64, 1., self.n()) }
}
const TIMBER: u8 = m::TIMBER;
fn axes(yaw: f64) -> (V3, V3) { let d = v3(yaw.cos(), 0., yaw.sin()); (d, v3(-d.z, 0., d.x)) }

struct Lagoon<'a> { y: &'a mut Yard, r: Dice, bed: &'a Bed, /** where the road is low enough to matter */ road: Vec<V3>, palms: HashMap<(i32, i32), Vec<(f64, f64)>>, /** one mesh for all the boats of a bay */ bays: HashMap<(i32, i32), usize>, taken: Vec<V3> }
impl Lagoon<'_> {
    fn free(&self, x: f64, z: f64, d: f64) -> bool { let (a, b) = ((x / 8.).floor() as i32, (z / 8.).floor() as i32); !(-1..2).any(|i| (-1..2).any(|j| self.palms.get(&(a + i, b + j)).is_some_and(|l| l.iter().any(|p| (p.0 - x).hypot(p.1 - z) < d)))) }
    fn clear(&self, p: V3, d: f64) -> bool { !self.road.iter().any(|q| (q.x - p.x).abs() < d && (q.z - p.z).abs() < d && (q.x - p.x).hypot(q.z - p.z) < d) }
    fn taken(&mut self, p: V3, d: f64) -> bool { if self.taken.iter().any(|o| (o.x - p.x).hypot(o.z - p.z) < d) { return true; } self.taken.push(p); false }
    fn bay(&mut self, x: f64, z: f64) -> usize { let y = &mut *self.y; *self.bays.entry(((x / 260.).floor() as i32, (z / 260.).floor() as i32)).or_insert_with(|| y.kit()) }

    // ---- boats
    fn longtail(&mut self, x: f64, z: f64, yaw: f64, s: f64) {
        let k = self.bay(x, z); let (k, r) = (&mut self.y[k], &mut self.r); let (d, w) = axes(yaw); let c = v3(x, 0., z); let at = |l: f64, a: f64, h: f64| c.mad(d, l * s).mad(w, a * s).mad(UP, h * s); let t = mat(TIMBER); let paint = r.of(&[1, 2, 3, 5]); let paint = r.hull(paint); let st = [[-5.6, 0.62, 0.62], [-4., 0.82, 0.56], [-1., 0.95, 0.52], [2., 0.86, 0.60], [4.4, 0.52, 0.95], [5.8, 0.20, 1.65], [6.6, 0.06, 2.35]];
        k.sweep(&st.map(|[l, b, h]| [[-1., h], [-0.96, h - 0.20], [-0.55, -0.22], [0., -0.34], [0.55, -0.22], [0.96, h - 0.20], [1., h], [0.86, h], [0.5, 0.10], [-0.5, 0.10], [-0.86, h]].map(|[a, y]| at(l, a * b, if l > 5. { y.max(h - 0.55) } else { y })).to_vec()), t, HARD);
        for e in [-1., 1.] { let p: Vec<V3> = st[..6].iter().map(|[l, b, h]| at(*l, e * b, h - 0.06)).collect(); k.tube(&p, 0.055 * s, paint, 5, None); }
        if r.n() < 0.75 {
            for (l, e) in [(-3.4, -1.), (-3.4, 1.), (-0.6, -1.), (-0.6, 1.), (2., -1.), (2., 1.)] { k.tube(&[at(l, e * 0.72, 0.4), at(l, e * 0.70, 2.05)], 0.03 * s, t, 4, None); }
            let ring = |l: f64| -> Vec<V3> { let e = |h: f64| move |a: f64| (a, h + 0.26 * (1. - a * a)); [-1., -0.6, 0., 0.6, 1.].map(e(2.04)).into_iter().chain([1., 0.6, 0., -0.6, -1.].map(e(1.99))).map(|(a, h)| at(l, a * 0.95, h)).collect() }; let cloth = [0, 1, 2, 4].map(|i| r.hull(i)); k.sweep(&[ring(-4.), ring(-0.8), ring(2.5)], r.of(&cloth), HARD);
        }
        for l in [-2.6, -1.2, 0.4, 1.8] { k.beam(at(l, -0.8, 0.42), at(l, 0.8, 0.42), 0.26 * s, 0.05 * s, t, B); } k.tube(&[at(-5., 0., 1.0), at(-8.6, 0.5, 0.1)], 0.035 * s, mat(m::STEEL), 5, None); k.block(at(-5., 0., 1.05), w * (0.45 * s), v3(0., 0.4 * s, 0.), d * (0.7 * s), r.hull(4), 0.06);
        for (q, c) in [(0., 3), (0.06, 4), (0.12, 1)] { k.tube(&[at(6.2 + q, -0.12, 1.95 + q * 2.), at(6.2 + q, 0.12, 1.95 + q * 2.), at(6.15 + q, 0., 1.55)], 0.04 * s, r.hull(c), 4, None); }
        self.y.foam.push([x, z, 1.4, 0.35]);
    }
    fn outrigger(&mut self, x: f64, z: f64, yaw: f64, s: f64) {
        let k = self.bay(x, z); let (k, r) = (&mut self.y[k], &mut self.r); let (d, w) = axes(yaw); let c = v3(x, 0., z); let at = |l: f64, a: f64, h: f64| c.mad(d, l * s).mad(w, a * s).mad(UP, h * s); let st = [[-7., 0.70, 1.05], [-6., 0.95, 0.92], [-2., 1.12, 0.85], [3., 1.0, 0.95], [6., 0.55, 1.25], [7.6, 0.06, 1.75]]; let stripe = r.of(&[1, 2, 5, 3]); let stripe = r.hull(stripe);
        k.sweep(&st.map(|[l, b, h]| [[-1., h], [-0.98, h * 0.55], [-0.55, -0.35], [0., -0.55], [0.55, -0.35], [0.98, h * 0.55], [1., h]].map(|[a, y]| at(l, a * b, if l > 7. { y.max(0.7) } else { y })).to_vec()), r.hull(0), HARD); for e in [-1., 1.] { k.tube(&st.map(|[l, b, h]| at(l, e * b * 1.01, h - 0.08)), 0.07 * s, stripe, 5, None); }
        let ring = |l: f64, b: f64, h0: f64, h1: f64| vec![at(l, -b, h0), at(l, -b, h1), at(l, b, h1), at(l, b, h0)]; k.sweep(&[ring(-5.2, 0.9, 0.9, 1.9), ring(2.2, 0.85, 0.9, 1.9)], glass(45), HARD); let top = if r.n() < 0.5 { 0 } else { 6 }; k.sweep(&[ring(-6., 1.25, 1.92, 2.04), ring(3., 1.15, 1.92, 2.04)], r.hull(top), HARD);
        for l in [-4.6, -0.8, 3.] { k.tube(&[at(l, -4.4, 0.18), at(l, -2.6, 1.05), at(l, 0., 1.25), at(l, 2.6, 1.05), at(l, 4.4, 0.18)], 0.05 * s, mat(TIMBER), 5, None); } for e in [-1., 1.] { for o in [0., 0.22] { k.tube(&[at(-6.2, e * (4.4 + o), 0.22), at(0., e * (4.45 + o), 0.10), at(5.8, e * (4.4 + o), 0.30)], 0.065 * s, r.hull(6), 5, None); } } self.y.foam.push([x, z, 1.8, 0.3]);
    }
    // ---- a fish farm: walkways of planks round square pens, on drums, with a watchman's hut
    fn farm(&mut self, x: f64, z: f64, yaw: f64, n: i32, m: i32) {
        let k = self.y.kit(); let (k, r) = (&mut self.y[k], &mut self.r); let (d, w) = axes(yaw); const P: f64 = 5.4; let at = |i: f64, j: f64, h: f64| v3(x, h, z).mad(d, (i - n as f64 / 2.) * P).mad(w, (j - m as f64 / 2.) * P); let t = mat(TIMBER); let flat = Beam { ch: 0.05, ..B };
        let mut gone = HashSet::new(); for i in 0..n { for j in 0..m { if (i == 0 || j == 0 || i == n - 1 || j == m - 1) && r.n() < 0.22 { gone.insert((i, j)); } } } let has = |i: i32, j: i32| i >= 0 && j >= 0 && i < n && j < m && !gone.contains(&(i, j));
        for i in 0..=n { for j in 0..=m {
            let (a, b) = (i as f64, j as f64);
            if i < n && (has(i, j) || has(i, j - 1)) { let y = 0.42 + r.n() * 0.06; for e in [-0.36, 0., 0.36] { k.beam(at(a, b, y).mad(w, e), at(a + 1., b, y).mad(w, e), 0.30, 0.07, t, flat); } for q in [0.2, 0.75] { let c = r.of(&[1, 0, 5, 2]); k.tube(&[at(a + q, b, 0.14).mad(w, -0.55), at(a + q, b, 0.14).mad(w, 0.55)], 0.29, r.hull(c), 7, None); } }
            if j < m && (has(i, j) || has(i - 1, j)) { let y = 0.40 + r.n() * 0.06; for e in [-0.2, 0.2] { k.beam(at(a, b, y).mad(d, e), at(a, b + 1., y).mad(d, e), 0.30, 0.07, t, flat); } }
            if (has(i, j) || has(i - 1, j - 1)) && r.n() < 0.5 { k.tube(&[at(a, b, 0.3), at(a, b, 1.3 + r.n() * 0.7)], 0.05, t, 4, None); }
            if has(i, j) && r.n() < 0.55 { for (p, q) in [([0.08, 0.08], [0.92, 0.08]), ([0.92, 0.08], [0.92, 0.92]), ([0.92, 0.92], [0.08, 0.92]), ([0.08, 0.92], [0.08, 0.08])] { let c = if r.n() < 0.5 { 1 } else { 0 }; k.tube(&[at(a + p[0], b + p[1], 0.95), at(a + q[0], b + q[1], 0.95)], 0.035, r.hull(c), 4, None); } }
        } }
        let k = self.y.kit(); let hi = 1. + (r.n() * (n - 2) as f64).floor(); let hj = 1. + (r.n() * (m - 2) as f64).floor(); house(&mut self.y[k], r, at(hi + 0.5, hj + 0.5, 0.55), d, [4.4, 3.6, 2.3], 0., None, None); self.y.foam.push([x, z, 3., 0.16]);
    }
    // ---- the village: lanes of planks on stilts, houses down both sides, a pavilion with tiered roofs at the head of the pier
    fn village(&mut self, cx: f64, cz: f64, yaw: f64, lanes: usize, len: f64) {
        let (d, x) = axes(yaw); let at = |a: f64, b: f64, y: f64| v3(cx, y, cz).mad(d, a).mad(x, b); const Y: f64 = 2.7; let t = mat(TIMBER); let bed = self.bed;
        let deck = |k: &mut Kit, a0: f64, b0: f64, a1: f64, b1: f64, w: f64| { k.beam(at(a0, b0, Y), at(a1, b1, Y), w, 0.16, t, Beam { ch: 0.05, ..B }); let n = ((a1 - a0).hypot(b1 - b0) / 5.).ceil() as usize; let q = v3(a1 - a0, 0., b1 - b0).norm(); for i in 0..=n { let c = i as f64 / n as f64; for e in [-1., 1.] { let o = at(lerp(a0, a1, c) - q.z * e * w * 0.42, lerp(b0, b1, c) + q.x * e * w * 0.42, 0.); k.tube(&[v3(o.x, bed.height(o.x, o.z) - 0.4, o.z), v3(o.x, Y + if i % 2 == 1 { 0.1 } else { 1.05 }, o.z)], 0.09, t, 5, None); } } }; let half = (lanes as f64 - 1.) * 12.5;
        for q in 0..lanes {
            let b = (q as f64 - (lanes as f64 - 1.) / 2.) * 25.; let mut k = self.y.kit(); deck(&mut self.y[k], -len / 2., b, len / 2., b, 2.4); let mut a = -len / 2. + 6.; while a < len / 2. { post(&mut self.y[k], at(a, b + 1.05, Y), 0.26); a += 13.; }
            let mut i = 0; for e in [-1., 1.] { let mut a = -len / 2. + 4.; while a < len / 2. - 2. {
                let w = 5.4 + self.r.n() * 4.; let l = 5.2 + self.r.n() * 2.6; let o = at(a + w / 2., b + e * (2.2 + l / 2.), 0.); if self.r.n() > 0.88 || !self.clear(o, 22.) { a += w + 1.; continue; } if i % 6 == 0 { k = self.y.kit(); } i += 1; let (kk, r) = (&mut self.y[k], &mut self.r);
                let g = v3(o.x, Y + 0.15 + r.n() * 0.25, o.z); let two = r.n() < 0.16; if two { let c = (r.n() * 4.) as usize; house(kk, r, g, d, [w, l, 2.7], 0., Some(c), None); } let c = if r.n() < 0.22 { 4 } else { (r.n() * 4.) as usize }; let (up, s, u, legs) = if two { (2.75, 0.96, 0.94, 0.) } else { (0., 1., 1., 3.4) }; house(kk, r, v3(g.x, g.y + up, g.z), d, [w * s, l * u, 2.6], legs, Some(c), None);
                if two { for m in [-0.5, 0.5] { for n in [-0.5, 0.5] { let o = g.mad(d, m * w).mad(x, n * l); kk.tube(&[v3(o.x, -1.6, o.z), v3(o.x, g.y, o.z)], 0.11, t, 5, None); } } } self.y.foam.push([g.x, g.z, 2.2, 0.10]); a += w + 0.7 + self.r.n() * 1.6;
            } }
        }
        let k = self.y.kit(); let k = &mut self.y[k]; for a in [-len / 2., 0., len / 2.] { deck(k, a, -half, a, half, 2.2); } let e0 = half; deck(k, 0., e0, 0., e0 + 52., 2.8); let mut b = e0 + 8.; while b < e0 + 46. { post(k, at(1.2, b, Y), 0.34); b += 9.; } deck(k, -9., e0 + 46., 9., e0 + 46., 3.4);
        let g = at(0., e0 + 60., Y); let k = self.y.kit(); let (k, r) = (&mut self.y[k], &mut self.r); k.block(g, d * 17., v3(0., 0.3, 0.), x * 17., t, 0.04); for a in [-1., 1.] { for b in [-1., 1.] { for m in [0.95, 0.55] { let p = g.mad(d, a * 7.6 * m).mad(x, b * 7.6); k.tube(&[v3(p.x, -2., p.z), v3(p.x, Y + 3.6, p.z)], 0.2, r.hull(3), 6, None); } } }
        let mut y = Y + 3.4; for (w, h) in [(10.4, 2.0), (7.6, 2.0), (4.9, 2.2), (2.6, 3.2)] { let ring = |q: f64, yy: f64| [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[a, b]| v3(g.x, yy, g.z).mad(d, a * q).mad(x, b * q)); let (lo, hi) = (ring(w, y), ring(w * 0.52, y + h)); for i in 0..4 { let j = (i + 1) % 4; k.quad([lo[i], lo[j], hi[j], hi[i]], r.roof(0), [0., h * 1.6, w * 2., h * 1.6, w * 1.5, 0., w * 0.5, 0.], None); k.beam(lo[i], lo[j], 0.22, 0.30, r.hull(4), B); k.beam(lo[i].mad(UP, 0.1), hi[i].mad(UP, 0.1), 0.20, 0.24, r.hull(4), B); } y += h * 0.86; }
        k.lathe(v3(g.x, y + 0.2, g.z), &[[0.42, 0.], [0.55, 0.3], [0.22, 0.9], [0.30, 1.2], [0.08, 2.0], [0.02, 3.6]], r.hull(4), 10, None); for a in [-6., 6.] { for b in [-6., 6.] { post(k, g.mad(d, a).mad(x, b), 0.34); } } self.y.foam.push([g.x, g.z, 7., 0.12]);
        for i in 0..9 { let e = if i % 2 == 1 { 1. } else { -1. }; let a = -len / 2. + (i as f64 + 0.5) / 9. * len; let p = at(a, e * (half + 14. + self.r.n() * 9.), 0.); if self.clear(p, 26.) && a.abs() > 14. { let q = yaw + e * 1.57 + (self.r.n() - 0.5) * 0.9; let s = 0.95 + self.r.n() * 0.2; self.longtail(p.x, p.z, q, s); } }
    }
}
/// a room with a pitched roof; b is the floor. w, l, h: its size; legs: how long they are, 0 for only a floor of planks
#[allow(clippy::too_many_arguments)]
fn house(k: &mut Kit, r: &mut Dice, b: V3, d: V3, [w, l, h]: [f64; 3], legs: f64, roof: Option<usize>, wall: Option<usize>) {
    let roof = roof.unwrap_or_else(|| (r.n() * 4.) as usize); let wall = wall.unwrap_or_else(|| (r.n() * 6.) as usize); let x = v3(-d.z, 0., d.x); let at = |a: f64, c: f64, y: f64| b.mad(d, a * w / 2.).mad(x, c * l / 2.).mad(UP, y); let (cw, cr, t) = (r.wall(wall), r.roof(roof), mat(TIMBER)); let rise = l * (0.24 + 0.10 * r.n()); const O: f64 = 1.16;
    for (p, q, t) in [([-1., -1.], [1., -1.], w), ([1., 1.], [-1., 1.], w), ([1., -1.], [1., 1.], l), ([-1., 1.], [-1., -1.], l)] { k.quad([at(p[0], p[1], 0.), at(q[0], q[1], 0.), at(q[0], q[1], h), at(p[0], p[1], h)], cw, [0., 0., t, 0., t, h, 0., h], None); }
    for e in [-1., 1.] { let g = at(e, 0., h + rise); k.quad([at(e, -1., h), at(e, 1., h), g, g], cw, [0., 2.7, l, 2.7, l / 2., 3.4, l / 2., 3.4], None); }
    let sl = (l / 2. * O).hypot(rise * O); for e in [-1., 1.] { let y0 = h - rise * (O - 1.); let p = [at(-1.12, e * O, y0), at(1.12, e * O, y0), at(1.12, 0., h + rise), at(-1.12, 0., h + rise)]; k.quad(p, cr, [0., sl, w * 1.12, sl, w * 1.12, 0., 0., 0.], None); k.beam(p[0], p[1], 0.10, 0.10, t, B); }
    k.block(at(0., 0., -0.12), d * (w * 1.18), v3(0., 0.18, 0.), x * (l * 1.2), t, 0.04); if legs > 0. { for a in [-1., 0., 1.] { for c in [-1., 1.] { k.tube(&[at(a * 1.05, c * 1.05, -legs), at(a * 1.05, c * 1.05, -0.1)], 0.11, t, 5, None); } } }
}
/// a lamp on a pole
fn post(k: &mut Kit, p: V3, b: f64) { k.tube(&[p, v3(p.x, p.y + 2.3, p.z)], 0.045, mat(TIMBER), 4, None); k.block(v3(p.x, p.y + 2.4, p.z), v3(0.20, 0., 0.), v3(0., 0.26, 0.), v3(0., 0., 0.20), lamp(lc::WARM, b), 0.06); }

pub fn build(y: &mut Yard, track: &Track, bed: &Bed, palms: &[[f64; 8]]) {
    let beside = |s: f64, u: f64| { let f = track.frame(s); let q = f.r.x.hypot(f.r.z); v3(f.p.x + f.r.x / q * u, 0., f.p.z + f.r.z / q * u) }; let mut near: HashMap<(i32, i32), Vec<(f64, f64)>> = HashMap::new(); for p in palms { near.entry(((p[0] / 8.).floor() as i32, (p[2] / 8.).floor() as i32)).or_default().push((p[0], p[2])); }
    let mut road = vec![]; let mut s = 0.; while s < track.length { let p = track.frame(s).p; if p.y < 260. { road.push(p); } s += 12.; } let mut w = Lagoon { y, r: Dice(Mulberry::new(606)), bed, road, palms: near, bays: HashMap::new(), taken: vec![] };
    w.village(-352., -968., 2.30, 3, 104.); w.village(446., -640., 1.25, 2, 78.);
    for (x, z, yaw, n, m) in [(-505., -905., 0.5, 6, 4), (-250., -1085., 1.1, 5, 3), (556., -800., 0.4, 5, 4), (-400., 2205., 0.2, 6, 4), (-340., 2235., 0.5, 4, 3), (30., 1838., 1.0, 5, 4), (-350., 1962., 0.3, 5, 3), (-262., 60., 1.4, 6, 4), (-215., 130., 1.1, 4, 4), (150., 2040., 0.7, 5, 3), (-90., 1490., 0.3, 6, 4), (-545., 250., 1.4, 6, 4), (-615., 20., 1.2, 5, 4), (612., -300., 0.9, 4, 3), (-40., 1090., 1.3, 5, 4), (600., 470., 0.2, 6, 4), (-60., -440., 0.8, 6, 5), (-700., 720., 1.3, 6, 4)] { if bed.height(x, z) < -0.7 && w.clear(v3(x, 0., z), 34.) { w.farm(x, z, yaw, n, m); } }
    // ---- boats nosed in at the banks and beaches facing the road; huts above the tide line
    let (mut boats, mut huts, mut moored, mut hut) = (0, 0, 0, 0);
    for _ in 0..60000 {
        if boats >= 70 && huts >= 46 && moored >= 150 { break; } let s = w.r.n() * track.length; let u = if w.r.n() < 0.62 { 1. } else { -1. } * (46. + w.r.n() * 260.); if s > 2280. && s < track.sea[1] + 140. || s < 700. || s > track.sky.a + 300. && s < track.sky.b { continue; } let q = SEEN[(w.r.n().powf(1.5) * SEEN.len() as f64) as usize]; let pick = w.r.n() < 0.7;
        let p = if pick { let mut o = |c: f64| c + (w.r.n() + w.r.n() - 1.) * q[2] * 1.3; let x = o(q[0]); v3(x, 0., o(q[1])) } else { beside(s, u) }; let at = |a: f64, b: f64| bed.height(p.x + a, p.z + b); let h = at(0., 0.); let (gx, gz) = (at(5., 0.) - at(-5., 0.), at(0., 5.) - at(0., -5.)); let gl = gx.hypot(gz); let rock = bed.rock(p.x, p.z);
        if h > -1.25 && h < -0.55 && gl > 0.5 && boats < 70 && w.clear(p, 34.) && w.free(p.x, p.z, 0.) && rock > 9. {
            let a = gz.atan2(gx) + (w.r.n() - 0.5) * 0.5; if w.taken(p, 9.) { continue; } if w.r.n() < 0.55 { let s = 0.95 + w.r.n() * 0.25; w.longtail(p.x, p.z, a, s); } else { let a = a + if w.r.n() < 0.4 { PI } else { 0. }; let s = 0.85 + w.r.n() * 0.3; w.outrigger(p.x, p.z, a, s); } boats += 1;
        } else if pick && h < -1.4 && moored < 150 && w.clear(p, 26.) && rock > 12. && w.r.n() < 0.5 && !w.taken(p, 13.) { // at anchor, all swung the same way by the tide
            let a = 0.9 + (w.r.n() - 0.5) * 0.9; if w.r.n() < 0.5 { let s = 0.95 + w.r.n() * 0.25; w.longtail(p.x, p.z, a, s); } else { let s = 0.9 + w.r.n() * 0.35; w.outrigger(p.x, p.z, a, s); } moored += 1;
        } else if h > 1.35 && h < 2.6 && huts < 46 && rock > 8. && w.clear(p, 34.) && w.free(p.x, p.z, 3.4) && !w.taken(p, 11.) {
            if huts % 5 == 0 { hut = w.y.kit(); } let (k, r) = (&mut w.y[hut], &mut w.r); let d = axes(gz.atan2(gx) + (r.n() - 0.5) * 0.4 + PI / 2.).0; let size = [4.6 + r.n() * 1.6, 4.2 + r.n(), 2.35]; let wall = r.of(&[3, 1, 3, 5]); house(k, r, v3(p.x, h + 0.75, p.z), d, size, 1.3, Some(4), Some(wall)); post(k, v3(p.x, h - 0.1, p.z).mad(d, 4.), 0.3); huts += 1;
        }
    }
    // ---- the light at the end of the reef
    let p = beside(8560., 400.); let mut o = v3(p.x, bed.height(p.x, p.z), p.z); for _ in 0..400 { let x = p.x + (w.r.n() - 0.5) * 220.; let z = p.z + (w.r.n() - 0.5) * 120.; let h = bed.height(x, z); if h > o.y && w.free(x, z, 5.) { o = v3(x, h, z); } }
    let V3 { x, y, z } = o; let k = w.y.kit(); let (k, r) = (&mut w.y[k], &mut w.r); let base = v3(x, y - 0.6, z); let (conc, steel) = (mat(m::CONC), mat(m::STEEL)); k.lathe(base, &[[5.4, 0.], [5.4, 1.5], [4.6, 1.7], [3.4, 1.7]], conc, 20, None);
    for (a, b, c) in [(1.6, 6.4, 0), (6.4, 11.2, 3), (11.2, 16., 0), (16., 20.8, 3), (20.8, 25., 0)] { let at = |h: f64| [lerp(3.3, 2.05, h / 25.), h]; k.lathe(base, &[at(a), at((a + b) / 2.), at(b)], r.hull(c), 24, None); }
    k.lathe(base, &[[2.05, 25.], [3.1, 25.2], [3.1, 25.5], [1.6, 25.5]], conc, 20, None); for i in 0..14 { let (s, c) = (i as f64 / 14. * 6.2832).sin_cos(); k.tube(&[v3(x + c * 2.95, y + 24.9, z + s * 2.95), v3(x + c * 2.95, y + 26., z + s * 2.95)], 0.035, steel, 4, None); }
    k.lathe(base, &[[1.5, 25.5], [1.5, 28.4]], glass(45), 12, None); k.lathe(base, &[[0.7, 26.], [0.7, 27.9]], lamp(lc::WARM, 0.7), 10, None); k.lathe(base, &[[1.9, 28.4], [1.5, 29.2], [0.5, 30.], [0.12, 30.3], [0.04, 31.6]], r.hull(3), 16, None);
    let k = w.y.kit(); house(&mut w.y[k], &mut w.r, v3(x + 10., bed.height(x + 10., z + 3.) + 0.5, z + 3.), v3(1., 0., 0.), [8., 6., 2.8], 0.8, Some(0), Some(5));
}
