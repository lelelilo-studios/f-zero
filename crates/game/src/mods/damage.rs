//! What a race does to a hull: dents where it was hit, paint scraped to primer and bare metal, soot, a glow that cools; parts that come away for good.
//! The pieces come from tools/parts.mjs.
use super::craft::Entry;
use crate::gfx::*;
use m3::*;
use sim::J;

/// wounds a hull can carry, pieces it is made of, places where it breaks
pub const NH: usize = 8;
pub const NP: usize = 24;
pub const NC: usize = 8;

/// one LOD of a hull as it is in memory: places, normals and colours (four each), and for each corner the two pieces it lies between, the axis of the cut and which cut
pub struct Hull { pub pos: Vec<f32>, pub nor: Vec<f32>, pub col: Vec<u8>, pub part: Vec<u8>, pub idx: Vec<u32> }
impl Hull { pub fn p(&self, i: usize) -> V3 { v3(self.pos[i * 3] as f64, self.pos[i * 3 + 1] as f64, self.pos[i * 3 + 2] as f64) } }
/// middle and half size of a piece
#[derive(Clone, Copy, Debug)]
pub struct Piece { pub c: V3, pub e: V3 }
/// the outline of the hull, both sides and both ends, so that a blow lands on the bodywork and not in the air beside it
#[derive(Default)]
pub struct Skin { pub z0: f64, pub z1: f64, pub x1: f64, pub side: [[Option<V3>; 24]; 2], end: [[Option<V3>; 12]; 2] }
/// from parts.json: which pieces there are to a hull and where it breaks
pub struct Parts { pub cuts: [f64; NC], pub table: Vec<[usize; 4]>, pub pieces: Vec<Option<Piece>>, pub skin: Skin }
impl Parts {
    /// fill in `part` of every LOD, and measure each piece
    pub fn fit(lods: &mut [Hull], p: &J) -> Parts {
        let mut cuts: Vec<f64> = vec![]; let raw: Vec<(usize, usize, usize, f64)> = p["table"].arr().iter().map(|t| (t.idx(0).u(), t.idx(1).u(), t.idx(2).u(), t.idx(3).f())).collect();
        let table: Vec<[usize; 4]> = raw.iter().map(|&(a, b, ax, c)| { let mut k = 0; if a != b { k = cuts.iter().position(|q| *q == c).unwrap_or_else(|| { cuts.push(c); cuts.len() - 1 }); } [a, b, ax, k] }).collect(); cuts.resize(NC, 0.);
        for (i, h) in lods.iter_mut().enumerate() { let n = h.pos.len() / 3 * 4; h.part = Vec::with_capacity(n); for r in p["lods"].idx(i).arr().chunks_exact(2) { let t = table[r[0].u()].map(|x| x as u8); for _ in 0..r[1].u() { h.part.extend_from_slice(&t); } } h.part.resize(n, 0); }
        let mut lo = [V3::all(f64::INFINITY); NP]; let mut hi = [V3::all(f64::NEG_INFINITY); NP]; let h = &lods[1]; let n = h.pos.len() / 3; let mut grow = |k: usize, v: V3| { lo[k] = lo[k].min(v); hi[k] = hi[k].max(v); };
        for i in 0..n { let v = h.p(i); let [a, b, ax, k] = [0, 1, 2, 3].map(|j| h.part[i * 4 + j] as usize); if a == b { grow(a, v); } else { let s = v[ax] - cuts[k]; if s < 0.15 { grow(a, v); } if s > -0.15 { grow(b, v); } } }
        // a long component whose vertices sit far from the cut still reaches it
        for &(a, b, ax, c) in &raw { if a != b { hi[a][ax] = hi[a][ax].max(c); lo[b][ax] = lo[b][ax].min(c); } }
        let pieces = (0..NP).map(|k| (0..3).all(|x| hi[k][x] >= lo[k][x]).then(|| Piece { c: (lo[k] + hi[k]) * 0.5, e: (hi[k] - lo[k]) * 0.5 })).collect();
        let (mut a, mut b) = (V3::all(f64::INFINITY), V3::all(f64::NEG_INFINITY)); for i in 0..n { a = a.min(h.p(i)); b = b.max(h.p(i)); } let mut s = Skin { z0: a.z, z1: b.z, x1: b.x, ..Default::default() }; let reach = |v: V3| v.x.abs() + v.y * 0.75;
        for i in 0..n {
            let v = h.p(i); let k = ((v.z - s.z0) / (s.z1 - s.z0) * 24.).floor().min(23.) as usize; let q = &mut s.side[(v.x > 0.) as usize][k]; if v.y > 0.3 && v.y < 1.12 && q.is_none_or(|q| reach(v) > reach(q)) { *q = Some(v); }
            let j = ((v.x + s.x1) / (2. * s.x1) * 12.).floor().min(11.); if j < 0. { continue; } for e in 0..2 { let r = &mut s.end[e][j as usize]; if r.is_none_or(|r| if e > 0 { v.z > r.z } else { v.z < r.z }) { *r = Some(v); } }
        }
        Parts { cuts: std::array::from_fn(|i| cuts[i]), table, pieces, skin: s }
    }
}

/// what the paint shader has to be told, for a hull that nothing has happened to yet
pub fn whole(g: &mut Gfx, m: Mat, cuts: &[f64; NC]) { g.put(m, "uHit", &[0., 0., 0., 1.].repeat(NH)); g.put(m, "uHitN", &[1., 0., 0., 0.].repeat(NH)); g.put(m, "uHitS", &[0.; 4 * NH]); g.put1(m, "uHitC", 0.); g.put1(m, "uGone", 0.); g.put(m, "uCuts", cuts); }

const LOSABLE: [usize; 7] = [16, 17, 18, 19, 12, 13, 1];
/// a wound: where, which way the blow went, how bad 0..1, how far across, how much longer than wide, how hot still
#[derive(Clone, Copy, Debug, Default)]
pub struct Wound { pub p: V3, pub n: V3, pub a: f64, pub r: f64, pub s: f64, pub h: f64 }
/// the state of one hull: up to eight wounds, and which pieces are gone, one bit each
#[derive(Clone, Debug)]
pub struct Damage { pub w: Vec<Wound>, pub gone: u32, pub lost: u32, pub hull: f64, /** the hull as the bar shows it, running after the real one */ pub lag: f64 }
impl Default for Damage { fn default() -> Damage { Damage { w: vec![], gone: 0, lost: 0, hull: 1., lag: 1. } } }
impl Damage {
    /// a point on the bodywork from a rough direction: side -1 or 1, with z along the craft
    pub fn at(e: &Entry, side: f64, z: f64) -> V3 {
        let s = &e.parts.skin; let l = &s.side[(side > 0.) as usize]; let k = clamp(round((z - s.z0) / (s.z1 - s.z0) * 24. - 0.5), 0., 23.) as i32; let mut best: Option<V3> = None; let reach = |v: V3| v.x.abs() + v.y * 0.75;
        for d in -1..=1 { if let Some(q) = l.get((k + d) as usize).copied().flatten() { if best.is_none_or(|b| reach(q) > reach(b)) { best = Some(q); } } } best.unwrap_or(v3(side * s.x1 * 0.9, 0.5, z))
    }
    /// …or from an end: the nose (-1) or the tail (1), with x across
    pub fn tip(e: &Entry, end: f64, x: f64) -> V3 { let s = &e.parts.skin; let l = &s.end[(end > 0.) as usize]; let k = clamp(((x + s.x1) / (2. * s.x1) * 12.).floor(), 0., 11.) as i32; for d in 0..12 { for j in [k - d, k + d] { if let Some(q) = l.get(j as usize).copied().flatten() { return q; } } } v3(x, 0.5, end * 3.) }
    /// p: hull space; n: which way the blow went; a 0..1; streak: how much longer than wide
    pub fn hit(&mut self, p: V3, n: V3, a: f64, streak: f64, r: f64) {
        if a <= 0. { return; } let i = self.w.iter().position(|q| hypot3(q.p.x - p.x, (q.p.y - p.y) * 0.7, (q.p.z - p.z) / (1. + q.s.max(streak))) < 0.55 * (q.r + 0.15));
        let i = if let Some(i) = i { let h = &mut self.w[i]; let k = a / (h.a + a); h.p += (p - h.p) * k * 0.5; h.a = (h.a + a * 0.8).min(1.); h.r = (h.r.max(r) + a * 0.14).min(1.25); h.s = h.s.max(streak); i }
            else { if self.w.len() >= NH { let mut k = 0; for (i, q) in self.w.iter().enumerate() { if q.a < self.w[k].a { k = i; } } self.w.remove(k); } self.w.push(Wound { p, n, a: a.min(1.), r, s: streak, h: 0. }); self.w.len() - 1 };
        let h = &mut self.w[i]; h.h = h.h.max(0.45 + a * 1.6).min(1.2); h.n = n;
    }
    /// the worst of it, for smoke and for deciding what falls off next
    pub fn worst(&self) -> Option<&Wound> { let mut b: Option<&Wound> = None; for h in &self.w { if b.is_none_or(|b| h.a > b.a) { b = Some(h); } } b }
    /// a piece that gives way near a wound
    pub fn shed(&mut self, e: &Entry, p: V3, hull: f64) -> Option<usize> {
        let may = ((1. - hull) * 5.6).floor().min(5.); if self.lost as f64 >= may { return None; } let mut b = None; let mut bd = 2.1;
        for id in LOSABLE { let Some(q) = e.parts.pieces[id] else { continue }; if self.gone >> id & 1 == 1 || id == 1 && self.lost < 4 { continue; } let d = hypot3(((p.x - q.c.x).abs() - q.e.x).max(0.), ((p.y - q.c.y).abs() - q.e.y).max(0.) * 0.6, ((p.z - q.c.z).abs() - q.e.z).max(0.)); if d < bd { bd = d; b = Some(id); } }
        if let Some(b) = b { self.gone |= 1 << b; self.lost += 1; } b
    }
    pub fn heal(&mut self) { *self = Damage::default(); }
    pub fn update(&mut self, g: &mut Gfx, m: Mat, dt: f64, hull: f64) {
        if hull > self.hull + 1e-5 { let k = ((1. - hull) / (1. - self.hull).max(1e-4)).max(0.); for h in &mut self.w { h.a *= k; } self.w.retain(|h| h.a > 0.015); if self.gone != 0 && hull > 0.80 { self.gone = 0; self.lost = 0; } } self.hull = hull; self.lag = if hull > self.lag { hull } else { hull.max(self.lag - dt * 0.42) };
        let (mut a, mut b, mut c) = ([0.; NH * 4], [0.; NH * 4], [0.; NH * 4]); for (i, h) in self.w.iter_mut().enumerate() { h.h *= (-dt * 1.15).exp(); let i = i * 4; a[i..i + 4].copy_from_slice(&[h.p.x, h.p.y, h.p.z, h.r]); b[i..i + 3].copy_from_slice(&h.n.arr()); c[i..i + 3].copy_from_slice(&[h.a, h.h, h.s]); }
        if !self.w.is_empty() { g.put(m, "uHit", &a); g.put(m, "uHitN", &b); g.put(m, "uHitS", &c); } g.put1(m, "uHitC", self.w.len() as f64); g.put1(m, "uGone", self.gone as f64);
    }
}
