//! What lies outside the glass of the Undertow: a sculpted seabed, rock, kelp, shoals, big slow animals, shafts of light and a seabed station.
//! All of it is placed from the road itself, so it can never end up inside the tube. Motion is analytic in the vertex shaders.
//! The open sea at the foot of the Skyway has a set of its own: a reef round a pit that the road drops into, one great ball of fish, and the feet of the bridges.
use super::Paint;
use crate::gfx::*;
use m3::*;
use sim::{J, Track};
use std::cell::LazyCell;

/// what lives in one of the two seas. fill: how much of everything; wall: from where to where the reef rises, in metres from the road; sch: shoals (how far along 0..1, metres to the side, height, size);
/// ray and whale (along, side, height, size, which way); hubs: domes of the station (along, side, radius, height, metres further on: those that have some hang on the last one that has none)
pub struct Life { seed: i64, fill: f64, beds: usize, wall: [f64; 2], sch: &'static [[f64; 4]], ray: &'static [[f64; 5]], whale: &'static [[f64; 5]], hubs: &'static [[f64; 5]] }
pub const TUBE: Life = Life { seed: 515, fill: 1., beds: 22, wall: [46., 215.], sch: &[[0.17, 32., 6., 9.], [0.33, -34., 12., 11.], [0.46, 36., 2., 12.], [0.52, -30., 16., 9.], [0.66, -38., 5., 12.], [0.78, 33., 12., 10.], [0.90, -32., 8., 9.]], ray: &[[0.20, -36., 20., 1.5, 1.], [0.215, -45., 24., 1.1, 1.], [0.44, 30., 27., 1.6, -1.], [0.60, 40., 14., 1.4, 1.], [0.615, 48., 18., 1.0, 1.], [0.80, -34., 22., 1.5, -1.]], whale: &[[0.37, 62., 15., 1.35, 1.]], hubs: &[[0.335, 88., 15., 11., 0.], [0.335, 96., 10., 9., 44.], [0.335, 104., 9., 8., -38.], [0.60, -86., 13., 10., 0.], [0.60, -96., 9., 8., 38.]] };
pub const PIT: Life = Life { seed: 733, fill: 0.72, beds: 20, wall: [34., 150.], sch: &[[0.30, -30., 10., 9.], [0.40, 34., 5., 13.], [0.40, 34., 9., 10.], [0.40, 34., 1., 11.], [0.62, -36., 14., 11.], [0.80, 30., 8., 9.]], ray: &[[0.34, -28., 24., 1.7, -1.], [0.36, -38., 20., 1.2, -1.], [0.66, 28., 25., 1.5, 1.], [0.68, 37., 28., 1.0, 1.]], whale: &[[0.60, -58., 20., 1.5, -1.], [0.56, -78., 13., 0.8, -1.]], hubs: &[[0.76, 74., 13., 10., 0.], [0.76, 84., 9., 8., 36.]] };

const N: i64 = 64;
/// smooth chance over the plane, 0..1
struct Lattice(Vec<f64>);
impl Lattice {
    fn new() -> Lattice { let mut r = Mulberry::new(909); Lattice((0..N * N).map(|_| r.next() as f32 as f64).collect()) }
    fn at(&self, x: f64, y: f64) -> f64 { let (i, j) = (x.floor(), y.floor()); let (f, g) = (x - i, y - j); let (p, q) = (f * f * (3. - 2. * f), g * g * (3. - 2. * g)); let (i, j) = (i as i64, j as i64); let a = |u: i64, w: i64| self.0[(w.rem_euclid(N) * N + u.rem_euclid(N)) as usize]; lerp(lerp(a(i, j), a(i + 1, j), p), lerp(a(i, j + 1), a(i + 1, j + 1), p), q) }
    fn fbm(&self, x: f64, y: f64) -> f64 { self.at(x, y) * 0.5 + self.at(x * 2.1 + 7., y * 2.1 + 3.) * 0.25 + self.at(x * 4.3 + 1., y * 4.3 + 9.) * 0.125 + self.at(x * 8.7, y * 8.7) * 0.0625 }
}
/// a mesh being put together
#[derive(Default)]
struct Shell { p: Vec<f32>, n: Vec<f32>, t: Vec<f32>, i: Vec<u32> }
impl Shell {
    fn count(&self) -> u32 { self.p.len() as u32 / 3 }
    fn vert(&mut self, p: V3, n: V3) { self.p.extend(p.f32()); self.n.extend(n.f32()); }
    fn vert_uv(&mut self, p: V3, n: V3, u: f64, v: f64) { self.vert(p, n); self.t.extend([u as f32, v as f32]); }
    /// faces over (n+1) rows of m+1 points each that begin at b. turned: seen from the other side
    fn faces(&mut self, b: u32, n: u32, m: u32, turned: bool) { for i in 0..n { for j in 0..m { let a = b + i * (m + 1) + j; let (c, d, e) = (a + 1, a + m + 1, a + m + 2); self.i.extend(if turned { [a, d, c, c, d, e] } else { [a, c, d, c, e, d] }); } } }
    fn shape(self) -> Shape { let s = Shape::new().f("position", 3, &self.p).f("normal", 3, &self.n); (if self.t.is_empty() { s } else { s.f("uv", 2, &self.t) }).index(self.i) }
}
/// a normal for every point: that of the faces round it, the larger ones counting for more
fn smooth(p: &[f32], i: &[u32]) -> Vec<f32> {
    let at = |k: u32| { let k = k as usize * 3; v3(p[k] as f64, p[k + 1] as f64, p[k + 2] as f64) }; let mut n = vec![ZERO; p.len() / 3]; for t in i.chunks_exact(3) { let (a, b, c) = (at(t[0]), at(t[1]), at(t[2])); let f = (c - b).cross(a - b); for k in t { n[*k as usize] += f; } } n.into_iter().flat_map(|n| n.norm().f32()).collect()
}
/// a sheet of n by m faces, f: where it is at (0..1, 0..1). Added to what there is already
fn seg(o: &mut Shell, n: u32, m: u32, f: impl Fn(f64, f64) -> V3) {
    let mut s = Shell::default(); for i in 0..=n { for j in 0..=m { s.p.extend(f(i as f64 / n as f64, j as f64 / m as f64).f32()); } } s.faces(0, n, m, false); let b = o.count(); o.n.extend(smooth(&s.p, &s.i)); o.p.extend(s.p); o.i.extend(s.i.iter().map(|i| i + b));
}
fn ray() -> Shell {
    let mut o = Shell::default(); for sg in [1., -1.] { seg(&mut o, 24, 14, |x, y| { let u = x * 2. - 1.; let a = u.abs(); let lead = -1.05 + 1.15 * a.powf(1.55); let trail = 0.95 - 0.72 * a.powf(0.62) + 0.25 * a.powi(4); let z = lerp(lead, trail.max(lead + 0.02), y); let th = 0.22 * (1. - a).powf(1.2) * (PI * y).sin().powf(0.8) + 0.02 * (1. - a); v3(u * 2.6, sg * th * if sg > 0. { 1.2 } else { 0.8 }, z) }); }
    seg(&mut o, 8, 6, |x, y| { let (s, c) = (y * TAU).sin_cos(); let q = 0.045 * (1. - x * 0.8); v3(c * q, s * q, 0.85 + x * 2.6) }); for e in [-1., 1.] { seg(&mut o, 5, 6, |x, y| { let (s, c) = (y * TAU).sin_cos(); let q = 0.07 * (1. - x * 0.5); v3(e * (0.34 + x * 0.06) + c * q, s * q * 1.6 - x * 0.05, -0.92 - x * 0.42) }); } o
}
fn whale() -> Shell {
    let mut o = Shell::default(); let girth = |x: f64| 1.55 * (PI * (x * 1.02 + 0.02).min(1.).powf(0.72)).sin().max(0.).powf(0.82) * (1. - 0.30 * x) + 0.05;
    seg(&mut o, 40, 20, |x, y| { let (s, c) = (y * TAU).sin_cos(); let q = girth(x); let jaw = if x < 0.3 && s < 0. { 1. + 0.16 * (x / 0.3 * PI).sin() } else { 1. }; v3(c * q * (1. - 0.45 * ss(0.72, 1., x)), s * q * jaw * (1. - 0.25 * ss(0.7, 1., x)) - 0.3 * (1. - x) * x, -7. + x * 13.2) });
    // flippers, flukes and the fin on its back: from where, which way, how broad, how far swept back, how thick, how long
    for (at, d, chord, sweep, th, len) in [(v3(1.25, -0.75, -2.4), v3(0.86, -0.42, 0.), 1.25, 0.35, 0.14, 4.1), (v3(-1.25, -0.75, -2.4), v3(-0.86, -0.42, 0.), 1.25, 0.35, 0.14, 4.1), (v3(0., -0.05, 6.1), v3(0.98, 0.10, 0.), 1.5, 0.32, 0.10, 2.7), (v3(0., -0.05, 6.1), v3(-0.98, 0.10, 0.), 1.5, 0.32, 0.10, 2.7), (v3(0., 1.15, 2.6), v3(0., 1., 0.), 1.3, 0.9, 0.02, 0.75)] {
        for sg in [1., -1.] { seg(&mut o, 14, 8, |x, y| { let c = chord * (1. - 0.75 * x.powf(1.6)) * (1. - 0.9 * x.powi(9)); at.mad(d, x * len) + v3(0., sg * th * (1. - x) * (PI * y).sin().powf(0.8), sweep * x * x * len + (y - 0.35) * c) }); }
    } o
}
/// where the road is, every few metres, and how far a point is from it
struct Way { line: Vec<[f64; 4]> }
impl Way {
    /// how far, how high the road is there, and where along it that is
    fn near(&self, x: f64, z: f64) -> [f64; 3] { let (mut d, mut k) = (1e9, 0); for (i, l) in self.line.iter().enumerate() { let q = (l[0] - x) * (l[0] - x) + (l[2] - z) * (l[2] - z); if q < d { d = q; k = i; } } [d.sqrt(), self.line[k][1], self.line[k][3]] }
}
/// the bed as a grid of heights
struct Floor { h: Vec<f32>, x0: f64, z0: f64, st: f64, nx: usize, nz: usize }
impl Floor {
    fn at(&self, x: f64, z: f64) -> f64 { let (a, b) = (clamp((x - self.x0) / self.st, 0., self.nx as f64 - 0.001), clamp((z - self.z0) / self.st, 0., self.nz as f64 - 0.001)); let (i, j) = (a as usize, b as usize); let (p, q, w) = (a - i as f64, b - j as f64, self.nx + 1); let h = |i: usize, j: usize| self.h[j * w + i] as f64; lerp(lerp(h(i, j), h(i + 1, j), p), lerp(h(i, j + 1), h(i + 1, j + 1), p), q) }
}

/// far: the islands, whose meshes the rocks down there borrow. sa..sb: where the road is under water; piles: x, z, radius of what stands in this sea. The fish keep away from `uFlee`: where the player is, and by how many metres
#[allow(clippy::too_many_arguments)]
pub fn build(g: &mut Gfx, track: &Track, meta: &J, t: &Paint, far: Node, lite: bool, [sa, sb]: [f64; 2], o: &Life, piles: &[[f64; 4]]) -> Node {
    let scene = g.scene; let top = g.node(scene); g.style(top).name = "undersea".into(); let mut rng = Mulberry::new(o.seed); let mut r = || rng.next(); let rich = if lite { 0.5 } else { 1. } * o.fill; let many = |n: f64| round(n * rich) as usize; let lattice = LazyCell::new(Lattice::new);
    let rock = g.set(); g.pic(rock, "tR", t.rock_d); g.pic(rock, "tRN", t.rock_n); let stone = g.mat("sea_rock"); g.uses(stone, rock); let stones = g.mat("sea_rock USE_INSTANCING"); g.uses(stones, rock);
    let add = |g: &mut Gfx, s: Shape, m: Mat, name: &str, cull: bool| { let geo = g.geo(s); let n = g.mesh(top, geo, m); let d = g.style(n); d.name = name.into(); d.cull = cull; n };
    let mut line = vec![]; let mut s = sa - 160.; while s <= sb + 170. { let p = track.frame(s).p; line.push([p.x, p.y, p.z, s]); s += 6.; } let way = Way { line };
    // the big rocks go down to the bed: x, z, radius at the foot
    let feet: Vec<[f64; 3]> = meta["near"].arr().iter().map(|l| { let (a, b) = (l[0]["lo"].n::<3>(), l[0]["hi"].n::<3>()); [(a[0] + b[0]) / 2., (a[2] + b[2]) / 2., (b[0] - a[0]).min(b[2] - a[2]) * 0.34] }).collect();
    let height = |x: f64, z: f64| {
        let [d, y, _] = way.near(x, z); let (n, m, k) = (lattice.fbm(x / 95., z / 95.), lattice.fbm(x / 31. + 20., z / 31.), lattice.fbm(x / 160. + 40., z / 160. + 11.)); let mut h = -67. + n * 13. + m * 3.5;
        h += 44. * ss(o.wall[0], o.wall[1], d) * ss(0.30, 0.62, k) + 20. * ss(0.52, 0.66, n) * ss(24., 60., d); // reef walls stand back from the road, with gaps to look through
        for [a, b, q] in &feet { let e = (x - a).hypot(z - b); if e < q + 95. { h = h.max(-5. - (e - q).max(0.) * 0.78 - m * 9. + (n - 0.5) * 12.); } }
        h.min(y - 7.5 + (d - 13.).max(0.) * 1.25 + (m - 0.5) * 2.).min(-3.5)
    };
    // ---- seabed
    let ends = |k: usize| way.line.iter().fold((f64::MAX, f64::MIN), |(a, b), l| (a.min(l[k]), b.max(l[k]))); let ((x0, x1), (z0, z1)) = (ends(0), ends(2)); let (x0, x1, z0, z1) = (x0 - 330., x1 + 330., z0 - 190., z1 + 220.); let st = if lite { 7.5 } else { 5. }; let (nx, nz) = (((x1 - x0) / st).ceil() as usize, ((z1 - z0) / st).ceil() as usize);
    let at = |i: usize, j: usize| (x0 + i as f64 * st, z0 + j as f64 * st); let mut h = Vec::with_capacity((nx + 1) * (nz + 1)); for j in 0..=nz { for i in 0..=nx { let (x, z) = at(i, j); h.push(height(x, z) as f32); } } let bed = Floor { h, x0, z0, st, nx, nz }; let floor = |x: f64, z: f64| bed.at(x, z);
    let mut s = Shell::default(); let h = |i: usize, j: usize| bed.h[j.min(nz) * (nx + 1) + i.min(nx)] as f64; for j in 0..=nz { for i in 0..=nx { let (x, z) = at(i, j); s.vert(v3(x, h(i, j), z), v3(h(i.saturating_sub(1), j) - h(i + 1, j), 2. * st, h(i, j.saturating_sub(1)) - h(i, j + 1)).norm()); } } s.faces(0, nz as u32, nx as u32, true); add(g, s.shape(), stone, "seabed", true);
    // u metres to the side of the road at s, whichever way it banks; y: how high the road is there
    let beside = |s: f64, u: f64| { let f = track.frame(s); let q = f.r.x.hypot(f.r.z); (f.p.x + f.r.x / q * u, f.p.z + f.r.z / q * u, f.p.y) };
    // ---- standing rock: the island meshes again, small, sunk into the bed
    for (kind, n, s0, s1) in [(4, 26., 0.16, 0.42), (9, 20., 0.16, 0.34), (8, 9., 0.16, 0.30)] {
        let isles: Vec<(Node, String)> = g.family(far).into_iter().filter(|n| g.at(*n).mat.is_some_and(|m| !g.mat_name(m).contains("FAR"))).map(|n| (n, g.at(n).name.clone())).collect(); let find = |q: usize| isles.iter().find(|i| i.1 == format!("isle{kind}_{q}")).map(|i| (i.0, q)); let Some((src, q)) = find(1).or_else(|| find(0)) else { continue }; let Some(geo) = g.at(src).geo else { continue };
        let m = &meta["isles"][kind][q]; let lo = V3::from(m["lo"].n::<3>()); let sz = V3::from(m["hi"].n::<3>()) - lo; let base = M4::shift(lo) * M4::size(sz); let n = many(n); let mut all: Vec<f32> = vec![];
        for _ in 0..400 {
            if all.len() == n * 16 { break; } let s = lerp(sa - 20., sb + 10., r()); let side = if r() < 0.5 { -1. } else { 1. }; let sc = lerp(s0, s1, r().powf(1.5)); let half = sz.x.hypot(sz.z) / 2. * sc; let u = side * (30. + half + r().powf(1.4) * 130.); let (x, z, _) = beside(s, u); if way.near(x, z)[0] < half + 25. { continue; } let y = floor(x, z); if y + sz.y * sc > -4. { continue; }
            let turn = M4::rot_y(r() * 6.28); let tall = sc * lerp(0.8, 1.5, r()); all.extend((M4::shift(v3(x, y - 1.5, z)) * turn * M4::size(v3(sc, tall, sc)) * base).f32());
        }
        if all.is_empty() { continue; } let geo = g.geo_with(geo, Shape::new().inst("instanceMatrix", 16, &all)); let n = g.mesh(top, geo, stones); let d = g.style(n); d.name = "searock".into(); d.cull = false;
    }
    // ---- kelp: a stipe with blades up both sides, thinning to a canopy that trails with the current
    let mut k = Shell::default(); let mut leaf = |q: [[f64; 3]; 4], t: [f64; 8]| { let b = k.count(); for (p, t) in q.into_iter().zip(t.chunks_exact(2)) { k.vert_uv(p.into(), v3(0., 0.2, 1.), t[0], t[1]); } k.i.extend([b, b + 1, b + 2, b, b + 2, b + 3]); };
    for i in 0..9 { let (a, b) = (i as f64 / 9., (i as f64 + 1.) / 9.); leaf([[-0.045, a, 0.], [0.045, a, 0.], [0.045, b, 0.], [-0.045, b, 0.]], [0., a, 0., a, 0., b, 0., b]); } for i in 0..52 {
        // a blade: rooted at a point, widest at a third of its length, drawn out to a tip. uv: how far along it (from half to one), and which side of its midrib
        let q = i as f64; let y = 0.04 + 0.95 * (q / 52.); let l = 0.85 + 0.75 * (q * 2.4).sin().powi(2); let (sn, cs) = (q * 2.4).sin_cos(); let b = k.count();
        for (a, w) in [(0., 0.), (0.16, -0.6), (0.16, 0.6), (0.42, -1.), (0.42, 1.), (0.74, -0.68), (0.74, 0.68), (1., 0.)] { let w: f64 = w; k.vert_uv(v3(cs * l * a - sn * w * 0.05, y, sn * l * a + cs * w * 0.05), v3(-sn, 0.35, cs), 0.5 + 0.5 * a, w); }
        k.i.extend([0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4, 4, 5, 6, 5, 7, 6].map(|n: u32| b + n));
    }
    let n = many(1100.); let (mut a, mut b): (Vec<f32>, Vec<f32>) = (vec![], vec![]); let beds: Vec<[f64; 2]> = (0..o.beds).map(|_| { let s = lerp(sa + 40., sb - 40., r()); let e = if r() < 0.5 { -1. } else { 1. }; [s, e * lerp(27., 78., r().powf(1.3))] }).collect();
    for _ in 0..9000 { if b.len() == n * 2 { break; } let q = beds[(r() * beds.len() as f64) as usize]; let (sn, cs) = (r() * 6.28).sin_cos(); let d = r().powf(0.7) * 26.; let (x, z, _) = beside(q[0], q[1]); let (x, z) = (x + cs * d * 1.6, z + sn * d); if way.near(x, z)[0] < 22.5 { continue; } let y = floor(x, z); let up = (y + lerp(17., 40., r())).min(-2.5); if up - y < 9. { continue; } a.extend(v3(x, y - 0.3, z).w(up - y).f32()); b.extend([(r() * 6.28) as f32, r() as f32]); }
    let m = g.mat("kelp"); add(g, k.shape().inst("iP", 4, &a).inst("iR", 2, &b), m, "kelp", false);
    // ---- shoals
    let p: Vec<f32> = [[0., 0., -0.62], [0.10, 0.02, -0.18], [0., 0.19, -0.12], [-0.10, 0.02, -0.18], [0., -0.17, -0.12], [0.045, 0., 0.34], [0., 0.07, 0.34], [-0.045, 0., 0.34], [0., -0.07, 0.34], [0., 0.22, 0.66], [0., -0.22, 0.66], [0., 0., 0.50]].concat(); let i = [[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 1], [1, 5, 2], [5, 6, 2], [2, 6, 3], [6, 7, 3], [3, 7, 4], [7, 8, 4], [4, 8, 1], [8, 5, 1], [6, 9, 11], [8, 11, 10]].concat();
    let per = many(210.); let (mut a, mut b): (Vec<f32>, Vec<f32>) = (vec![], vec![]); for [q, u, h, w] in o.sch { let (x, z, y) = beside(lerp(sa, sb, *q), *u); for _ in 0..per { a.extend(v3(x, y + h + 6., z).w(w * (0.5 + 0.7 * r())).f32()); b.extend([r() * 6.28, (r() + r() + r() - 1.5) * 7., r(), 0.55 + 0.6 * r()].map(|x| x as f32)); } }
    g.put(SH, "uFlee", &[0.; 4]); let m = g.mat("fish"); let n = smooth(&p, &i); add(g, Shape::new().f("position", 3, &p).f("normal", 3, &n).index(i).inst("iP", 4, &a).inst("iQ", 4, &b), m, "fish", false);
    // ---- the big ones: rays that beat their wings, and a whale that takes the whole lap to go by
    for (shell, big, list) in [(ray(), false, o.ray), (whale(), true, o.whale)] {
        let (mut a, mut b): (Vec<f32>, Vec<f32>) = (vec![], vec![]); for (i, [q, u, h, size, way]) in list.iter().enumerate() { let s = lerp(sa, sb, *q); let (x, z, y) = beside(s, *u); let t = track.frame(s).t; a.extend(v3(x, y + h, z).w(*size).f32()); b.extend([-t.x * way, -t.z * way, i as f64 * 2.1, if big { 1.7 } else { 2.6 }].map(|x| x as f32)); }
        let m = g.mat(if big { "ray WHALE" } else { "ray" }); add(g, shell.shape().inst("iP", 4, &a).inst("iD", 4, &b), m, if big { "whale" } else { "rays" }, false);
    }
    // ---- the station: pressure domes on legs, lit from within, at the end of the long look down each bend
    let mut k = Shell::default();
    // turned round an upright axis; id says what it is made of
    let round_ = |k: &mut Shell, c: V3, prof: &[[f64; 2]], n: u32, id: f64| { let b = k.count(); let m = prof.len(); for (i, [q, y]) in prof.iter().enumerate() { let (a, d) = (prof[i.saturating_sub(1)], prof[(i + 1).min(m - 1)]); let (tx, ty) = (d[0] - a[0], d[1] - a[1]); let l = tx.hypot(ty); let l = if l == 0. { 1. } else { l }; for j in 0..=n { let f = j as f64 / n as f64; let (sn, cs) = (f * TAU).sin_cos(); k.vert_uv(c + v3(cs * q, *y, sn * q), v3(cs * ty / l, -tx / l, sn * ty / l), id + f * 0.999, *y); } } k.faces(b, m as u32 - 1, n, true); };
    let hub = |k: &mut Shell, s: f64, u: f64, r: f64, h: f64| {
        let (x, z, _) = beside(s, u); let c = v3(x, floor(x, z), z); let mut dome = vec![[r * 0.72, 2.5], [r, 3.6], [r, h]]; dome.extend((1..11).map(|i| { let (s, c) = (i as f64 / 10. * PI / 2.).sin_cos(); [c * r + 0.02, h + s * r * 0.78] })); round_(k, c, &dome, 40, 1.); round_(k, c, &[[r * 1.06, h - 0.5], [r * 1.12, h - 0.25], [r * 1.12, h + 0.25], [r * 1.06, h + 0.5]], 40, 3.);
        for i in 0..6 { let (s, q) = (i as f64 * 1.047).sin_cos(); round_(k, c + v3(q * r * 0.8, -3., s * r * 0.8), &[[0.7, 0.], [0.5, 7.]], 8, 5.); } round_(k, c.mad(UP, h + r * 0.78), &[[0.5, 0.], [0.3, 5.], [0.02, 5.4]], 8, 7.); c.mad(UP, h * 0.6)
    };
    let tunnel = |k: &mut Shell, a: V3, b: V3, r: f64| { let d = b - a; let l = d.len(); let d = d.norm(); let x = d.cross(UP).norm(); let y = x.cross(d); let c = k.count(); for i in 0..=12 { for j in 0..=14 { let (i, j) = (i as f64 / 12., j as f64 / 14.); let (sn, cs) = (j * TAU).sin_cos(); let n = (x * cs).mad(y, sn); k.vert_uv(a.mad(d, l * i).mad(n, r), n, 9. + j * 0.99, l * i); } } k.faces(c, 12, 14, false); };
    let mut first = ZERO; for [q, u, r, h, ds] in o.hubs { let c = hub(&mut k, sa + (sb - sa) * q + ds, *u, *r, *h); if *ds != 0. { tunnel(&mut k, first, c, 2.3); } else { first = c; } } let m = g.mat("station"); add(g, k.shape(), m, "station", true);
    // ---- what the bridges stand on: from under the waves down into the bed, thick with growth
    let mut k = Shell::default();
    for [x, z, w, _] in piles { let d = way.near(*x, *z)[0]; if d > 260. || d < 14.5 + w * 0.52 { continue; } let y = floor(*x, *z) - 2.; let (b, q) = (k.count(), w * 0.52); for i in 0..=12 { let f = i as f64 / 12.; let h = lerp(-3., y, f); for j in 0..=18 { let (sn, cs) = (j as f64 / 18. * TAU).sin_cos(); let w = q * (1. + 0.16 * f.powi(3)) + 0.55 * lattice.at((j % 18) as f64 * 0.9 + x, h * 0.35 + z); k.vert(v3(x + cs * w, h, z + sn * w), v3(cs, 0., sn)); } } k.faces(b, 12, 18, false); }
    if !k.i.is_empty() { add(g, k.shape(), stone, "piles", false); }
    // ---- shafts of light under the waves, and the slow snow every sea has
    let n = many(54.); let mut a: Vec<f32> = vec![]; for i in 0..n { let s = lerp(sa - 30., sb + 20., (i as f64 + r()) / n as f64); let e = if r() < 0.5 { -1. } else { 1. }; let (x, z, _) = beside(s, e * lerp(16., 90., r())); a.extend(v3(x, 0., z).w(r()).f32()); }
    let m = g.mat("sea_shaft"); let n = add(g, Shape::new().f("position", 3, &[-1., 0., 0., 1., 0., 0., 1., 1., 0., -1., 1., 0.]).index(vec![0, 1, 2, 0, 2, 3]).inst("iP", 4, &a), m, "shafts", false); g.style(n).order = 16;
    let a: Vec<f32> = (0..many(520.) * 4).map(|_| r() as f32).collect(); let m = g.mat("sea_snow"); let n = add(g, Shape::new().f("position", 3, &[-1., -1., 0., 1., -1., 0., 1., 1., 0., -1., 1., 0.]).index(vec![0, 1, 2, 0, 2, 3]).inst("iR", 4, &a), m, "snow", false); g.style(n).order = 17;
    for n in g.family(top) { g.style(n).rare = true; } g.show(top, false); top
}
