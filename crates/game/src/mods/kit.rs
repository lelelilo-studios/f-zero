//! Builds the shapes of everything man-made: beams, sweeps, tubes, lathed bodies and panels, all into one mesh.
use crate::gfx::*;
use m3::*;
use std::f64::consts::PI;

/// what a surface is made of: the first number of its colour
pub mod m { pub const CONC: u8 = 0; pub const WHITE: u8 = 1; pub const STEEL: u8 = 2; pub const GLASS: u8 = 3; pub const SCREEN: u8 = 4; pub const LAMP: u8 = 5; pub const FABRIC: u8 = 6; pub const DEEP: u8 = 7; pub const ORANGE: u8 = 8; pub const START: u8 = 9; pub const METAL: u8 = 10; pub const PRINT: u8 = 11; pub const TIMBER: u8 = 12; pub const CITY: u8 = 13; pub const LAND: u8 = 17; }
/// the colour of a lamp
pub mod lc { pub const WARM: f64 = 0.; pub const CYAN: f64 = 1.; pub const AMBER: f64 = 2.; pub const RED: f64 = 3.; pub const WHITE: f64 = 4.; pub const TEAL: f64 = 5.; pub const GREEN: f64 = 6.; }
pub type Col = [f64; 4];
/// material, its number, how much sky it sees, and whatever the shader does with the fourth
pub fn col(m: u8, idx: f64, ao: f64, p: f64) -> Col { [m as f64 / 255., idx / 255., ao, p] }
pub fn mat(m: u8) -> Col { col(m, 0., 1., 0.) }
pub const UV: [f64; 8] = [0., 0., 1., 0., 1., 1., 0., 1.];

#[derive(Default, Clone)]
pub struct Kit { pub p: Vec<f32>, pub n: Vec<f32>, pub t: Vec<f32>, pub c: Vec<u8>, pub i: Vec<u32>, pub count: u32 }
#[derive(Clone, Copy)]
pub struct Sweep { pub closed: bool, pub cap: bool, pub smooth: bool }
impl Default for Sweep { fn default() -> Sweep { Sweep { closed: true, cap: true, smooth: false } } }
pub const SMOOTH: Sweep = Sweep { closed: true, cap: true, smooth: true };
/// a beam's cross-section stands on `up`; its edges are taken off by ch of its thinner side; its far end is s1 as thick
#[derive(Clone, Copy)]
pub struct Beam { pub up: V3, pub ch: f64, pub s1: f64 }
impl Default for Beam { fn default() -> Beam { Beam { up: UP, ch: 0.12, s1: 1. } } }

impl Kit {
    pub fn new() -> Kit { Kit::default() }
    pub fn vert(&mut self, p: V3, n: V3, u: f64, w: f64, c: Col) -> u32 { self.p.extend(p.f32()); self.n.extend(n.f32()); self.t.extend([u as f32, w as f32]); self.c.extend(c.map(|x| round(sat(x) * 255.) as u8)); self.count += 1; self.count - 1 }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) { self.i.extend([a, b, c]); }
    pub fn quad(&mut self, q: [V3; 4], col: Col, uv: [f64; 8], n: Option<V3>) { let n = n.unwrap_or_else(|| (q[1] - q[0]).cross(q[3] - q[0]).norm()); let i = self.count; for (k, p) in q.iter().enumerate() { self.vert(*p, n, uv[k * 2], uv[k * 2 + 1], col); } self.i.extend([i, i + 1, i + 2, i, i + 2, i + 3]); }
    /// rings of equal length; flat or smooth across the profile; end caps by fan
    pub fn sweep(&mut self, rings: &[Vec<V3>], col: Col, o: Sweep) {
        let (nr, m) = (rings.len(), rings[0].len()); let ks = if o.closed { m } else { m - 1 }; let mid: Vec<V3> = rings.iter().map(|r| r.iter().fold(ZERO, |a, p| a + *p) * (1. / m as f64)).collect(); let mut l = 0.; let ls: Vec<f64> = (0..nr).map(|i| { if i > 0 { l += mid[i].dist(mid[i - 1]); } l }).collect();
        if o.smooth {
            let mut ix: Vec<Vec<u32>> = vec![]; for (i, r) in rings.iter().enumerate() { let (a, b) = (&rings[i.saturating_sub(1)], &rings[(i + 1).min(nr - 1)]); let mut l = vec![]; for (j, p) in r.iter().enumerate() { let (du, dv) = (b[j] - a[j], r[(j + 1) % m] - r[(j + m - 1) % m]); let mut n = dv.cross(du).norm(); if n.dot(*p - mid[i]) < 0. { n = -n; } l.push(self.vert(*p, n, ls[i], j as f64 / m as f64, col)); } ix.push(l); }
            for i in 0..nr - 1 { for j in 0..ks { let (a, b, c, d) = (ix[i][j], ix[i][(j + 1) % m], ix[i + 1][(j + 1) % m], ix[i + 1][j]); self.i.extend([a, b, c, a, c, d]); } }
        } else { for j in 0..ks {
            // faces stay crisp across the profile but shade smoothly along it, so a hoop is round rather than a string of boxes
            let j1 = (j + 1) % m; let mut ns = vec![]; for i in 0..nr - 1 { let (a, b, c, d) = (rings[i][j], rings[i][j1], rings[i + 1][j1], rings[i + 1][j]); let mut n = (b - a).cross(d - a); if n.len2() < 1e-12 { n = (c - b).cross(d - b); } n = n.norm(); if o.closed && n.dot((a + b) * 0.5 - mid[i]) < 0. { n = -n; } ns.push(n); }
            let round_ = nr > 3 && rings[0][j].dist(rings[nr - 1][j]) < 1e-3; let s = ns.len(); let mix = |n: V3, o: Option<V3>| match o { Some(o) if n.dot(o) > 0.9 => (n + o).norm(), _ => n };
            for i in 0..s { let a = mix(ns[i], if i > 0 { Some(ns[i - 1]) } else if round_ { Some(ns[s - 1]) } else { None }); let b = mix(ns[i], if i + 1 < s { Some(ns[i + 1]) } else if round_ { Some(ns[0]) } else { None }); let q = self.count; self.vert(rings[i][j], a, ls[i], 0., col); self.vert(rings[i][j1], a, ls[i], 1., col); self.vert(rings[i + 1][j1], b, ls[i + 1], 1., col); self.vert(rings[i + 1][j], b, ls[i + 1], 0., col); self.i.extend([q, q + 1, q + 2, q, q + 2, q + 3]); }
        } }
        if o.cap && o.closed { for (r, a, b) in [(0, 0, 1), (nr - 1, nr - 1, nr - 2)] { let n = (mid[a] - mid[b]).norm(); let v: Vec<u32> = rings[r].iter().map(|p| self.vert(*p, n, p.x, p.z, col)).collect(); for j in 1..m - 1 { self.i.extend([v[0], v[j], v[j + 1]]); } } }
    }
    /// chamfered beam between two points; size w (along side) by h (along up)
    pub fn beam(&mut self, a: V3, b: V3, w: f64, h: f64, col: Col, o: Beam) {
        let d = (b - a).norm(); let mut x = d.cross(o.up); if x.len2() < 1e-6 { x = v3(1., 0., 0.); } x = x.norm(); let y = x.cross(d).norm(); let c = (o.ch * w.min(h)).min(0.4);
        let ring = |p: V3, s: f64| -> Vec<V3> { let (w, h) = (w / 2. * s, h / 2. * s); [[-w + c, -h], [w - c, -h], [w, -h + c], [w, h - c], [w - c, h], [-w + c, h], [-w, h - c], [-w, -h + c]].iter().map(|[i, j]| p.mad(x, *i).mad(y, *j)).collect() }; self.sweep(&[ring(a, 1.), ring(b, o.s1)], col, Sweep::default());
    }
    /// rr: a radius for every point, in place of r
    pub fn tube(&mut self, pts: &[V3], r: f64, col: Col, n: usize, rr: Option<&[f64]>) {
        let f: Vec<Vec<V3>> = pts.iter().enumerate().map(|(i, p)| { let d = (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).norm(); let x = d.cross(if d.y.abs() > 0.95 { v3(1., 0., 0.) } else { UP }).norm(); let y = x.cross(d); let r = rr.map_or(r, |q| q[i]); (0..n).map(|k| { let a = k as f64 / n as f64 * PI * 2.; p.mad(x, a.cos() * r).mad(y, a.sin() * r) }).collect() }).collect(); self.sweep(&f, col, SMOOTH);
    }
    /// a turned body: radius and height from c, about the y axis or about ax (across, along, across)
    pub fn lathe(&mut self, c: V3, prof: &[[f64; 2]], col: Col, n: usize, ax: Option<[V3; 3]>) {
        let f: Vec<Vec<V3>> = prof.iter().map(|[r, y]| (0..n).map(|k| { let a = k as f64 / n as f64 * PI * 2.; match ax { Some(q) => c.mad(q[0], a.cos() * r).mad(q[1], *y).mad(q[2], a.sin() * r), None => v3(c.x + a.cos() * r, c.y + y, c.z + a.sin() * r) } }).collect()).collect(); self.sweep(&f, col, SMOOTH);
    }
    pub fn panel(&mut self, c: V3, hx: V3, hy: V3, col: Col, uv: [f64; 8]) { let p = |i: f64, j: f64| c.mad(hx, i).mad(hy, j); self.quad([p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)], col, uv, None); }
    /// x, y, z: its edges
    pub fn block(&mut self, c: V3, x: V3, y: V3, z: V3, col: Col, ch: f64) { self.beam(c.mad(z, -0.5), c.mad(z, 0.5), x.len(), y.len(), col, Beam { up: y.norm(), ch, s1: 1. }); }
    /// wind every face the way its normals point; the shader trusts gl_FrontFacing to flip normals on the far side of thin sheets
    pub fn orient(&mut self) {
        let (p, n) = (&self.p, &self.n); let at = |v: &[f32], i: u32| { let i = i as usize * 3; v3(v[i] as f64, v[i + 1] as f64, v[i + 2] as f64) };
        for t in self.i.chunks_exact_mut(3) { let (a, b, c) = (at(p, t[0]), at(p, t[1]), at(p, t[2])); if (b - a).cross(c - a).dot(at(n, t[0]) + at(n, t[1]) + at(n, t[2])) < 0. { t.swap(1, 2); } }
    }
    pub fn shape(mut self) -> Shape { self.orient(); Shape::new().f("position", 3, &self.p).f("normal", 3, &self.n).f("uv", 2, &self.t).raw("color", 4, Kind::U8N, &self.c).index(self.i) }
    pub fn mesh(self, g: &mut Gfx, parent: Node, mat: Mat, name: &str) -> Node { let geo = g.geo(self.shape()); let n = g.mesh(parent, geo, mat); g.style(n).name = name.into(); n }
}
