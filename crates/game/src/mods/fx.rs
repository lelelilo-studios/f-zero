//! Everything that glows, burns, sprays or trails. All motion is worked out from the clock in the vertex shader; here only what is thrown is written down, once.
use super::plunge::Plunge;
use super::slip::Slip;
use super::splash::Splash;
use super::submerged::Submerged;
use crate::gfx::*;
use m3::*;
use sim::{Craft, SCALE, Vis};
use std::collections::VecDeque;

/// plumes, corners along a trail, trails (four a craft), blades and wheels of light
const PLUMES: usize = 48;
const R: usize = 44;
const NR: usize = 56;
const SHELLS: usize = 14;
const NEVER: f32 = -1e4;

pub fn quad() -> Shape { Shape::new().f("position", 3, &[-1., -1., 0., 1., -1., 0., 1., 1., 0., -1., 1., 0.]).index(vec![0, 1, 2, 0, 2, 3]) }

/// what is thrown: burning metal, light and drops of water; smoke, dust and mist; bubbles
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum To { Sp, Pf, Bu }

/// things that are thrown and then left alone. The newest takes the place of the oldest
struct Pool { node: Node, geo: Geo, n: usize, i: usize, a: Vec<(&'static str, usize, Vec<f32>)>, /** written since the card last heard */ fresh: usize, /** the last of them is gone by then */ until: f64 }
impl Pool {
    fn new(g: &mut Gfx, base: Shape, prog: &str, set: Set, n: usize, names: [(&'static str, usize); 4], order: i32, name: &str) -> Pool {
        let mut a: Vec<_> = names.iter().map(|(k, c)| (*k, *c, vec![0f32; n * c])).collect(); for q in a[0].2.chunks_exact_mut(4) { q[3] = NEVER; } let shape = a.iter().fold(base, |s, (k, c, v)| s.live_inst(k, *c as u8, v)); let geo = g.geo(shape); let m = g.mat(prog); g.uses(m, set); let s = g.scene; let node = add(g, s, geo, m, order, name);
        Pool { node, geo, n, i: 0, a, fresh: 0, until: -1e9 }
    }
    /// v: one after another what belongs under each of the names
    fn put(&mut self, v: [&[f64]; 4]) { self.i = (self.i + 1) % self.n; self.fresh += 1; for ((_, c, a), v) in self.a.iter_mut().zip(v) { for (o, x) in a[self.i * *c..][..*c].iter_mut().zip(v) { *o = *x as f32; } } self.until = self.until.max(v[0][3] + v[1][3]); }
    fn flush(&mut self, g: &mut Gfx, t: f64) {
        g.show(self.node, t <= self.until); if self.fresh == 0 { return; } let k = self.fresh.min(self.n); self.fresh = 0; let from = (self.i + 1 + self.n - k) % self.n; let first = k.min(self.n - from);
        for (name, c, a) in &self.a { g.rewrite(self.geo, name, from as u32, &a[from * c..][..first * c]); if k > first { g.rewrite(self.geo, name, 0, &a[..(k - first) * c]); } }
    }
    fn clear(&mut self) { for q in self.a[0].2.chunks_exact_mut(4) { q[3] = NEVER; } self.fresh = self.n; self.until = -1e9; }
}
fn add(g: &mut Gfx, parent: Node, geo: Geo, mat: Mat, order: i32, name: &str) -> Node { let n = g.mesh(parent, geo, mat); let d = g.style(n); d.cull = false; d.order = order; d.name = name.into(); n }

#[derive(Clone, Copy)]
struct Bead { p: V3, i: f64, t: f64, w: f64, c: [f64; 3] }
/// one trail: where a nozzle or a wing tip has been, newest first
#[derive(Default)]
struct Trail { h: VecDeque<Bead>, /** vapour, not light */ vapour: bool, /** the player's own hangs a little longer */ own: bool, blank: bool }

/// How a craft glows, from one picture to the next. Its visual owns one; events set `hit`, `hs` and `pad`, the stage `flow` and `flow_c`, the rest is kept here
#[derive(Clone, Copy, Debug)]
pub struct Glow { /** how far the flame has gone over to the colour of the pads */ pub magenta: f64, /** how much air burns along its edges, and in what colour */ pub flow: f64, pub flow_c: [f64; 3], pub ch: f64, pub ram: f64, pub hit: f64, /** the side it was struck from: -1, 1 */ pub hs: f64, pub pad: f64, pub warn: f64 }
impl Default for Glow { fn default() -> Glow { Glow { magenta: 0., flow: 0., flow_c: [0.4, 0.7, 1.], ch: 0., ram: 0., hit: 0., hs: 1., pad: 0., warn: 0. } } }
/// a craft as the effects need to see it, picture by picture
pub struct Seen<'a> {
    /// the hull's place, scale and all, and which way it leans; `vis` is the same without the leaning
    pub root: M4, pub origin: V3, pub right: V3, pub up: V3, pub vis: &'a Vis, pub hidden: bool, /** one of its shapes is on */ pub drawn: bool, pub thr: f64, pub spin_dir: f64, pub flame: [f64; 3], /** uNear: how close to the lens it begins to fade; 0: it does not */ pub near: f64,
    /// the sheath of light over the hull: program craft_aura or whatever takes uE, uF and uFR
    pub aura: Node, pub aura_mat: Mat, pub glow: &'a mut Glow,
}
/// whatever draws a craft
pub trait Flyer { fn seen(&mut self) -> Seen<'_>; }

pub struct Fx {
    /** the world's clock: whoever throws something before `update` sets it first */ pub t: f64, pub cam_vel: V3, last_cam: Option<V3>, set: Set,
    /** how much sun falls on the smoke that is thrown next */ pub lit: f64,
    /** the road at the player and at the last wreck, by which smoke and flame thin out above it */ pub u_dk: [M4; 2], pub u_db: [V3; 2],
    /** flecks in the air: how many are seen */ pub u_mote: f64, /** colour of a burst and how much of one there is; how much of the air shows; how far it has run */ pub u_rush: [f64; 4], pub u_air: f64, pub u_run: f64, /** the player's own axes, for the sheets off its bow */ pub u_ship: M4,
    pub slip: Slip, pub sea: Splash, pub sub: Submerged, pub dives: [Plunge; 2],
    plume: Geo, pl: [Vec<f32>; 4], flame: Vec<f64>, ribbon: Geo, ra: [Vec<f32>; 4], rib: Vec<Trail>, sp: Pool, pf: Pool, bu: Pool, bl: Pool, db: Pool, shell: Geo, sh: [Vec<f32>; 5],
}
const PL: [(&str, u8); 4] = [("iP", 3), ("iD", 3), ("iS", 4), ("iC", 3)];
const RA: [(&str, usize); 4] = [("position", 3), ("aD", 3), ("aS", 4), ("aC", 3)];
const SH_: [&str; 5] = ["iP", "iX", "iU", "iE", "iG"];

/// a tube of 20 by 22, open at both ends, from 0 to 1 along z
fn tube() -> Shape {
    let (n, m) = (20u32, 22u32); let p: Vec<f32> = (0..=m).flat_map(|y| (0..=n).flat_map(move |x| { let (s, c) = (x as f64 / n as f64 * TAU).sin_cos(); v3(s, -c, 1. - y as f64 / m as f64).f32() })).collect();
    let mut i = vec![]; for x in 0..n { for y in 0..m { let a = y * (n + 1) + x; let b = a + n + 1; i.extend([a, b, a + 1, b, b + 1, a + 1]); } } Shape::new().f("position", 3, &p).index(i)
}
/// a ball of 40 by 24
fn ball() -> Shape {
    let (n, m) = (40u32, 24u32); let p: Vec<f32> = (0..=m).flat_map(|y| (0..=n).flat_map(move |x| { let ((s, c), (st, ct)) = ((x as f64 / n as f64 * TAU).sin_cos(), (y as f64 / m as f64 * PI).sin_cos()); v3(-c * st, ct, s * st).f32() })).collect();
    let mut i = vec![]; for y in 0..m { for x in 0..n { let b = y * (n + 1) + x; let (a, c, d) = (b + 1, b + n + 1, b + n + 2); if y > 0 { i.extend([a, b, d]); } if y < m - 1 { i.extend([b, c, d]); } } } Shape::new().f("position", 3, &p).index(i)
}
/// a shard: a ring of ragged outline round a bent middle, thin, painted on one face and bare carbon on the other
fn shard() -> Shape {
    const O: [[f64; 2]; 8] = [[-0.62, -0.10], [-0.34, -0.36], [0.05, -0.24], [0.40, -0.38], [0.66, 0.02], [0.30, 0.18], [0.12, 0.40], [-0.28, 0.22]];
    let (mut p, mut n, mut f, mut ix) = (vec![], vec![], vec![], vec![]); let mut v = |x: f64, y: f64, z: f64, ny: f64, e: f64, k: f64| { p.extend(v3(x, y, z).f32()); n.extend(v3(x * 0.5, ny, 0.).f32()); f.extend([e as f32, k as f32]); (p.len() / 3 - 1) as u32 };
    for (y, up, k) in [(0.035, 1., 1.), (-0.035, -1., 0.)] {
        let c = v(0., y, 0., up, 0., k); let q = O.map(|[x, z]| v(x * 0.6, y - x * x * 0.10, z * 0.6, up, 0.35, k)); let r = O.map(|[x, z]| v(x, y * 0.4 - x * x * 0.30, z, up, 1., k));
        for k in 0..8 { let l = (k + 1) % 8; ix.extend([c, q[k], q[l], q[k], r[k], r[l], q[k], r[l], q[l]]); }
    }
    Shape::new().f("position", 3, &p).f("normal", 3, &n).f("aF", 2, &f).index(ix)
}
/// -1..1
fn r1() -> f64 { (rnd() - 0.5) * 2. }

impl Fx {
    /// motes: flecks in the air round the eye. fine 0..1: how much water a dive throws up
    pub fn new(g: &mut Gfx, motes: usize, fine: f64) -> Fx {
        let s = g.scene; let set = g.set(); g.put(set, "uCV", &[0.; 3]); g.put1(set, "uShut", 1. / 70.); g.put1(set, "uMote", 1.); let mesh = |g: &mut Gfx, geo: Geo, prog: &str, order: i32, name: &str| { let m = g.mat(prog); g.uses(m, set); add(g, s, geo, m, order, name) };
        // ---- exhaust plumes: a soft shell shaded by view angle reads as a volume
        let zero = |n: usize| vec![0f32; n]; let pl = PL.map(|(_, c)| zero(PLUMES * c as usize)); let plume = g.geo(PL.iter().zip(&pl).fold(tube(), |s, ((n, c), v)| s.live_inst(n, *c, v)).count(0)); mesh(g, plume, "plume", 40, "plume");
        // ---- light trails and wing-tip vapour
        let ra = RA.map(|(_, c)| zero(R * NR * 2 * c)); let idx = (0..NR as u32).flat_map(|r| (0..R as u32 - 1).flat_map(move |i| { let b = (r * R as u32 + i) * 2; [b, b + 1, b + 2, b + 1, b + 3, b + 2] })).collect(); let ribbon = g.geo(RA.iter().zip(&ra).fold(Shape::new(), |s, ((n, c), v)| s.live(n, *c as u8, v)).index(idx)); mesh(g, ribbon, "ribbon", 38, "ribbons");
        // ---- sparks, smoke, bubbles
        let u_dk = [M4::ID; 2]; let u_db = [v3(0., 0., 9.); 2]; let k = [("iP", 4), ("iV", 4), ("iK", 4), ("iC", 3)];
        let sp = Pool::new(g, quad(), "spark", set, 1400, k, 42, "sparks"); let pf = Pool::new(g, quad(), "smoke", set, 1000, k, 36, "puffs"); let bu = Pool::new(g, quad(), "bubble", set, 1100, k, 41, "bubbles");
        // ---- what drifts in the air: it wraps around the camera, and streaks with speed
        let a: Vec<f32> = (0..motes * 4).map(|_| rnd() as f32).collect(); let m = g.geo(quad().inst("iR", 4, &a)); mesh(g, m, "mote", 44, "motes");
        // ---- one-shot light: 0 a shock ring lying across an axis, 1 a burst facing the eye, 2 a ball of fire
        let bl = Pool::new(g, quad(), "blob", set, 190, [("iP", 4), ("iV", 4), ("iN", 4), ("iC", 4)], 41, "bursts");
        // ---- torn-off bodywork
        let db = Pool::new(g, shard(), "debris", set, 90, [("iP", 4), ("iV", 4), ("iA", 4), ("iC", 4)], 3, "debris");
        // ---- a blade of light on the side a craft rams, a wheel of it when it spins
        let sh: [Vec<f32>; 5] = std::array::from_fn(|_| zero(SHELLS * 4)); let shell = g.geo(SH_.iter().zip(&sh).fold(ball(), |s, (n, v)| s.live_inst(n, 4, v)).count(0)); mesh(g, shell, "sheath", 43, "shells");
        let slip = Slip::new(g); let sea = Splash::new(g); let sub = Submerged::new(g); let dives = [Plunge::new(g, fine), Plunge::new(g, fine)];
        let rib = (0..NR).map(|_| Trail { h: VecDeque::with_capacity(R + 1), ..Default::default() }).collect(); let mut o = Fx { t: 0., cam_vel: ZERO, last_cam: None, set, lit: 0.5, u_dk, u_db, u_mote: 1., u_rush: [1., 0.1, 0.5, 0.], u_air: 0., u_run: 0., u_ship: M4::ID, slip, sea, sub, dives, plume, pl, flame: vec![], ribbon, ra, rib, sp, pf, bu, bl, db, shell, sh }; o.tell(g); o
    }
    /// what the shaders read besides
    fn tell(&mut self, g: &mut Gfx) {
        let s = self.set; g.put3(s, "uCV", self.cam_vel); g.put1(s, "uMote", self.u_mote); g.putm(SH, "uShip", &self.u_ship);
        // the explosion thins out over the road by the same two
        let mut m = [0.; 32]; for (o, q) in m.chunks_exact_mut(16).zip(&self.u_dk) { o.copy_from_slice(&q.0); } g.put(SH, "uDk", &m); let [a, b] = self.u_db; g.put(SH, "uDb", &[a.x, a.y, a.z, b.x, b.y, b.z]);
    }

    // ---- throwing things. Nothing of it reaches the card before `update`
    /// kind: 0 a streak of light, -1 a drop of water or a bubble, above that a puff that grows by so many times its size
    pub fn emit(&mut self, to: To, p: V3, v: V3, life: f64, size: f64, grav: f64, drag: f64, kind: f64, c: [f64; 3]) { let t = self.t; let q = match to { To::Sp => &mut self.sp, To::Pf => &mut self.pf, To::Bu => &mut self.bu }; q.put([&[p.x, p.y, p.z, t], &[v.x, v.y, v.z, life], &[size, grav, drag, kind], &c]); }
    /// struck off something that moves at `base`, away from a surface that faces n. pow: 1 as a rule
    pub fn sparks(&mut self, p: V3, n: V3, base: V3, count: usize, pow: f64) {
        for _ in 0..count {
            let s = pow * (4. + rnd() * 16.); let a = rnd() * 6.28; let sp = rnd() * 0.7; let h = rnd(); let at = v3(p.x + (rnd() - 0.5) * 0.8, p.y + (rnd() - 0.5) * 0.5, p.z + (rnd() - 0.5) * 0.8); let k = 0.42 + 0.34 * h;
            let v = v3(base.x * k + (n.x + a.cos() * sp) * s, base.y * 0.55 + (n.y + 0.35 + a.sin() * sp) * s, base.z * k + (n.z + (a * 1.7).sin() * sp) * s); let life = 0.14 + rnd().powi(2) * 0.95; self.emit(To::Sp, at, v, life, 0.007 + 0.030 * h.powi(5), 26., 1.1 + 1.4 * rnd(), 0., [20. + 30. * h, 8. + 15. * h, 2. + 7. * h]);
        }
    }
    /// a ring of light that opens across axis n and rides along at velocity v. k: how bright (1), late: seconds from now (0), rough: torn, not even
    pub fn ring(&mut self, p: V3, n: V3, v: V3, r: f64, life: f64, col: [f64; 3], k: f64, late: f64, rough: bool) { self.bl.put([&[p.x, p.y, p.z, self.t + late], &[v.x, v.y, v.z, life], &[n.x, n.y, n.z, r], &[col[0] * k, col[1] * k, col[2] * k, if rough { 0.3 } else { 0. }]]); }
    pub fn burst(&mut self, p: V3, v: V3, r: f64, life: f64, col: [f64; 3], k: f64) { self.bl.put([&[p.x, p.y, p.z, self.t], &[v.x, v.y, v.z, life], &[0., 0., 0., r], &[col[0] * k, col[1] * k, col[2] * k, 1.]]); }
    /// k: how bright (1), sp: how fast the balls fly apart (3)
    pub fn fire(&mut self, p: V3, v: V3, n: usize, r: f64, life: f64, k: f64, sp: f64) {
        for i in 0..n { let at = [p.x + r1() * r * 0.35, p.y + r1() * r * 0.25, p.z + r1() * r * 0.35, self.t + i as f64 * 0.025]; let v = [v.x + r1() * sp, v.y + rnd() * sp + 1., v.z + r1() * sp, life * (0.7 + 0.6 * rnd())]; let n = [0., 1., 0., r * (0.7 + 0.6 * rnd())]; self.bl.put([&at, &v, &n, &[rnd(), k, 0., 2.]]); }
    }
    /// sp: how fast the pieces fly apart (14)
    pub fn debris(&mut self, p: V3, v: V3, n: usize, cols: &[[f64; 3]], sp: f64) {
        for i in 0..n {
            let a = v3(r1(), r1(), r1()).norm(); let c = cols[i % cols.len()]; let h = 0.5 + 0.5 * rnd(); let at = [p.x + r1() * 0.8, p.y + r1() * 0.3, p.z + r1() * 0.8, self.t]; let v = [v.x * h + r1() * sp, v.y * 0.5 + rnd() * sp * 0.9 + 3., v.z * h + r1() * sp, 1.1 + rnd()];
            let a = [a.x, a.y, a.z, 6. + 20. * rnd()]; self.db.put([&at, &v, &a, &[c[0], c[1], c[2], 0.22 + 0.75 * rnd().powf(2.2)]]);
        }
    }
    /// coloured sparks thrown about velocity v: sp how fast (6), life (0.5), size (0.02), grav (0); up: they climb that way
    pub fn motes(&mut self, p: V3, v: V3, n: usize, col: [f64; 3], sp: f64, life: f64, size: f64, grav: f64, up: Option<V3>) {
        let up = up.map_or(ZERO, |u| u * sp * 1.4); for _ in 0..n { let at = v3(p.x + r1() * 0.9, p.y + r1() * 0.2, p.z + r1() * 1.6); let v = v3(v.x + r1() * sp + up.x, v.y + r1() * sp + up.y, v.z + r1() * sp + up.z); let life = life * (0.5 + 0.8 * rnd()); self.emit(To::Sp, at, v, life, size * (0.6 + 0.8 * rnd()), grav, 0.8, 0., col); }
    }
    /// dens: how thick; dark 0 mist and dust, 1 soot, below 0 spray; spread (3), life (0.8), drag (2.2)
    pub fn puff(&mut self, p: V3, v: V3, count: usize, size: f64, dens: f64, dark: f64, spread: f64, life: f64, drag: f64) {
        for _ in 0..count { let at = v3(p.x + r1() * 0.6, p.y + r1() * 0.3, p.z + r1() * 0.6); let v = v3(v.x + r1() * spread, v.y + rnd() * spread, v.z + r1() * spread); let life = life * (0.6 + rnd() * 0.7); let size = size * (0.7 + rnd() * 0.6); self.emit(To::Pf, at, v, life, size, -0.5, drag, 3.2, [dens * (0.6 + 0.5 * rnd()), dark, self.lit]); }
    }

    /// once a picture, after everything has been thrown: fleet[i] draws craft[i]
    pub fn update<F: Flyer>(&mut self, g: &mut Gfx, dt: f64, t: f64, fleet: &mut [F], craft: &[Craft], cam: &Cam) {
        self.t = t; if let (Some(c), true) = (self.last_cam, dt > 0.) { let v = (cam.pos - c) / dt; self.cam_vel = if v.len2() < 250000. { v } else { ZERO }; } self.last_cam = Some(cam.pos);
        let mut k = 0; if self.flame.len() < fleet.len() { self.flame.resize(fleet.len(), 0.); }
        for (i, (f, c)) in fleet.iter_mut().zip(craft).enumerate() {
            let f = f.seen(); if f.hidden || c.dead > 0. { self.cut(i); continue; } let m = &f.root; let nb = &mut self.flame[i]; *nb += (if c.surge_t > 0. || c.pad_t > 0.25 { 1. } else if c.kick > 0. { 0.55 } else { 0. } - *nb) * damp(9., dt); let nb = *nb;
            let mg = &mut f.glow.magenta; *mg += (if c.pad_t > 0.1 { 1. } else { 0. } - *mg) * damp(8., dt); let mg = *mg * 0.85; let col = [lerp(f.flame[0], 1.25, mg), lerp(f.flame[1], 0.10, mg), lerp(f.flame[2], 0.55, mg)];
            for (j, n) in c.spec.noz.iter().enumerate() {
                if k == PLUMES { break; } let p = v3(n[0], n[1], n[2] - 0.10).at(m); let near = if f.near > 0. { sat((p.dist(cam.pos) / f.near - 2.6) / 3.4) } else { 1. }; // a flame goes with the hull it belongs to
                let d = v3(0., 0., 1.).dir(m); self.pl[0][k * 3..][..3].copy_from_slice(&p.f32()); self.pl[1][k * 3..][..3].copy_from_slice(&d.f32()); self.pl[2][k * 4..][..4].copy_from_slice(&v4(n[3] * SCALE, f.thr.min(1.) * near, nb * near, i as f64 * 3.1 + j as f64).f32()); self.pl[3][k * 3..][..3].copy_from_slice(&V3::from(col).f32()); k += 1;
            }
            // ribbons: two exhaust trails, two vapour lines
            if i * 4 + 3 >= NR { continue; } let pods = &c.spec.noz[c.spec.noz.len() - 2..]; let tp = c.spec.tips; let load = (c.slip.abs() * 3.2 + c.ab_l.max(c.ab_r) * 0.35).min(1.) * sat((c.speed - 95.) / 70.) + if c.air_time > 0.15 { 0.35 } else { 0. } + if c.wet { 1.3 } else { 0. }; let hot = nb * 0.55 + if c.draft > 0.4 { 0.12 } else { 0. };
            for q in 0..2 {
                let n = pods[q]; self.rib[i * 4 + q].own = c.is_player; self.push(i * 4 + q, v3(n[0], n[1], n[2] + 0.4).at(m), hot, n[3] * 0.72 * SCALE, col.map(|x| x * 1.5), false);
                self.push(i * 4 + 2 + q, v3(if q == 1 { -tp[0] } else { tp[0] }, tp[1], tp[2] - 0.1).at(m), (load - 0.4).max(0.) * 0.17, 0.014 + 0.02 * load, [1.; 3], true);
            }
        }
        g.g(self.plume).instances = k as u32; if k > 0 { for ((n, c), v) in PL.iter().zip(&self.pl) { g.rewrite(self.plume, n, 0, &v[..k * *c as usize]); } }
        self.build(g); self.shells(g, dt, fleet, craft); for p in [&mut self.bu, &mut self.sp, &mut self.pf, &mut self.bl, &mut self.db] { p.flush(g, t); } self.tell(g);
    }
    fn shells<F: Flyer>(&mut self, g: &mut Gfx, dt: f64, fleet: &mut [F], craft: &[Craft]) {
        let mut k = 0; for (f, c) in fleet.iter_mut().zip(craft) {
            let f = f.seen(); let e = &mut *f.glow; if f.hidden || c.dead > 0. { e.ch = 0.; e.ram = 0.; e.hit = 0.; e.pad = 0.; e.warn = 0.; g.show(f.aura, false); continue; }
            let to = |e: &mut f64, v: f64, up: f64, dn: f64| *e += (v - *e) * damp(if v.abs() > e.abs() { up } else { dn }, dt); to(&mut e.ch, if c.charging > 0.4 { 1. } else { 0. }, 14., 10.); to(&mut e.ram, if c.shunt_t > 0. { c.shunt_dir } else { 0. }, 60., 9.); e.hit = (e.hit - dt * 3.0).max(0.); e.pad = (e.pad - dt * 2.5).max(0.);
            e.warn = if c.warn_t > 0. { (if c.warn_s == 0. { 1. } else { c.warn_s }) * if (self.t * 42.).sin() > -0.2 { 1. } else { 0.15 } } else { 0. }; let sp = if c.spin_t > 0. { c.spin_a.max(0.001) } else { 0. };
            let lit = e.flow > 0.015 || e.ram.abs() > 0.02 || e.ch > 0.02 || e.hit > 0.02 || e.pad > 0.02 || e.warn != 0.; g.show(f.aura, lit && f.drawn); if lit { let q = e.flow_c; g.put(f.aura_mat, "uE", &[e.ch, e.pad, e.hit * e.hs, e.warn]); g.put(f.aura_mat, "uF", &[q[0], q[1], q[2], e.flow]); g.put1(f.aura_mat, "uFR", self.u_run); }
            let e = *e; let half = c.spec.half * SCALE; let o = f.origin; if c.shunt_t > 0. && dt > 0. { let n = (dt * 420.).ceil() as usize; let d = -c.shunt_dir; for z in [0.9, -1.6] { self.motes(o.mad(f.right, d * half * 0.82).mad(f.vis.fwd, z), c.vel.mad(f.right, d * 34.), n, if c.is_player { [38., 17., 4.] } else { [38., 8., 4.] }, 3.2, 0.13, 0.03, 0., None); } }
            if k >= SHELLS || e.ram.abs() < 0.02 && sp == 0. { continue; } let (a, b, rr) = if sp > 0. { (f.vis.right, f.vis.up, [half * 2.55, 0.36, half * 2.55]) } else { (f.right, f.up, [half * 1.22 + 0.12, 0.78, 2.7]) }; let z = |x: f64| if sp > 0. { 0. } else { x };
            for (l, v) in self.sh.iter_mut().zip([o.w(rr[2]), a.w(rr[0]), b.w(rr[1]), v4(z(e.ch), z(e.ram), sp, e.hit), v4(z(e.pad), z(e.warn), if f.spin_dir == 0. { 1. } else { f.spin_dir }, if c.is_player { 0. } else { 1. })]) { l[k * 4..][..4].copy_from_slice(&v.f32()); } k += 1;
        }
        g.g(self.shell).instances = k as u32; if k > 0 { for (n, v) in SH_.iter().zip(&self.sh) { g.rewrite(self.shell, n, 0, &v[..k * 4]); } }
    }
    /// its trails end here
    pub fn cut(&mut self, i: usize) { for q in self.rib.iter_mut().skip(i * 4).take(4) { q.h.clear(); } }
    fn push(&mut self, r: usize, p: V3, i: f64, w: f64, c: [f64; 3], vapour: bool) { let q = &mut self.rib[r]; if q.h.front().is_some_and(|b| (p - b.p).len2() > 625.) { q.h.clear(); } q.vapour = vapour; q.h.push_front(Bead { p, i, t: self.t, w, c }); q.h.truncate(R); }
    fn build(&mut self, g: &mut Gfx) {
        const V: usize = R * 2; let (mut from, mut n) = (0, 0); let t = self.t; let [pos, ad, as_, ac] = &mut self.ra;
        for (ri, r) in self.rib.iter_mut().enumerate() {
            let h = &r.h; let l = h.len(); let blank = l < 3; let same = blank && r.blank; r.blank = blank; if !same {
                for i in 0..R {
                    let b = (ri * R + i) * 2; if blank { for o in b..b + 2 { as_[o * 4..][..4].fill(0.); pos[o * 3..][..3].copy_from_slice(&[0., -99., 0.]); } continue; }
                    let k = i.min(l - 1); let q = h[k]; let (a, z) = (h[k.saturating_sub(1)], h[(i + 1).min(l - 1)]); let d = (a.p - z.p).norm(); let age = t - q.t; let f = (1. - age / if r.vapour { 0.22 } else if r.own { 0.17 } else { 0.10 }).max(0.);
                    let light = if i >= l { 0. } else { q.i * if r.vapour { f * f } else { f * f * f } * f64::min(1., i as f64 / if r.vapour { 3. } else { 1. }) * f64::min(1., (l - 1 - i) as f64 / 5.) }; let w = q.w * if r.vapour { 1. + age * 16. } else { 0.12 + 0.88 * f * f };
                    for (o, e) in [(b, -1.), (b + 1, 1.)] { pos[o * 3..][..3].copy_from_slice(&q.p.f32()); ad[o * 3..][..3].copy_from_slice(&d.f32()); as_[o * 4..][..4].copy_from_slice(&v4(e, w, light, if r.vapour { 1. } else { 0. }).f32()); ac[o * 3..][..3].copy_from_slice(&q.c.map(|x| x as f32)); }
                }
                if n == 0 { from = ri; } n += 1; if ri + 1 < NR { continue; }
            }
            // as far as they were written one after another, they go over in one piece
            if n > 0 { for ((name, c), v) in RA.iter().zip([&*pos, &*ad, &*as_, &*ac]) { g.rewrite(self.ribbon, name, (from * V) as u32, &v[from * V * c..][..n * V * c]); } n = 0; }
        }
    }
    pub fn reset(&mut self, g: &mut Gfx) { self.sea.reset(g); for d in &mut self.dives { d.reset(g); } for r in &mut self.rib { r.h.clear(); } self.last_cam = None; self.u_rush[3] = 0.; self.u_air = 0.; self.slip.reset(g); for p in [&mut self.sp, &mut self.pf, &mut self.bl, &mut self.db] { p.clear(); } }
}
