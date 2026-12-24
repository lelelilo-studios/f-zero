//! A craft that comes apart: not a puff of generic shards but the thing itself. The hull is cut along its real joints into the pieces of tools/parts.mjs,
//! the big shells break along ragged lines, and inside there are frames, spars, an engine and a loom of wires. Each piece is a rigid body: it is torn off,
//! flies, strikes the road on whichever corner is lowest, throws sparks, tumbles and slides to a stop.
use super::craft::{CraftVisual, Entry, Ships, craft_material, whole_bytes};
use super::damage::{Hull, NP};
use crate::gfx::*;
use crate::pipeline::Pipeline;
use m3::*;
use sim::SCALE;
use std::collections::HashMap;

fn r1() -> f64 { rnd() * 2. - 1. }
fn rv() -> V3 { v3(r1(), r1(), r1()) }
/// the outline of a component where a plane z = z0 cuts it: points round its middle
struct Section { c: [f64; 2], r: Vec<[f64; 2]> }
fn section(h: &Hull, ids: [usize; 2], z0: f64) -> Option<Section> {
    const N: usize = 26; let part = |i: usize| h.part[i] as usize; let at = |i: u32| { let i = i as usize * 3; [h.pos[i] as f64, h.pos[i + 1] as f64, h.pos[i + 2] as f64] }; let mut pts: Vec<[f64; 2]> = vec![];
    for t in h.idx.chunks_exact(3) { let a = t[0] as usize * 4; if part(a) == part(a + 1) || !ids.contains(&part(a)) || !ids.contains(&part(a + 1)) { continue; } for e in 0..3 { let (p, q) = (at(t[e]), at(t[(e + 1) % 3])); if (p[2] - z0) * (q[2] - z0) < 0. { let k = (z0 - p[2]) / (q[2] - p[2]); pts.push([p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k]); } } }
    if pts.len() < 8 { return None; } let (mut lo, mut hi) = ([9f64; 2], [-9f64; 2]); for p in &pts { for k in 0..2 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } } let c = [(lo[0] + hi[0]) / 2., (lo[1] + hi[1]) / 2.]; let mut r = [0f32; N];
    for [x, y] in pts { let a = (y - c[1]).atan2(x - c[0]); let k = ((a / 6.2832 + 1.) * N as f64).floor() as usize % N; r[k] = r[k].max((x - c[0]).hypot(y - c[1]) as f32); }
    for k in 0..N { if r[k] == 0. { let (mut a, mut b) = (1, 1); while r[(k + a) % N] == 0. && a < N { a += 1; } while r[(k + N - b) % N] == 0. && b < N { b += 1; } r[k] = ((r[(k + a) % N] as f64 * b as f64 + r[(k + N - b) % N] as f64 * a as f64) / (a + b) as f64) as f32; } }
    Some(Section { c, r: (0..N).map(|k| { let a = (k as f64 + 0.5) / N as f64 * 6.2832; [a.cos() * r[k] as f64, a.sin() * r[k] as f64] }).collect() })
}
/// what the wreck is built from. Materials inside: 10 bare frames and spars, 11 wires, 12 engine
#[derive(Default)]
struct Build { p: Vec<f32>, n: Vec<f32>, c: Vec<u8>, a: Vec<u8>, k: Vec<u8>, ix: Vec<u32>, seed: u64 }
fn line(a: V3, b: V3, m: usize) -> Vec<V3> { (0..=m).map(|i| a + (b - a) * i as f64 / m as f64).collect() }
impl Build {
    /// chance that falls the same way each time: a type of craft always breaks alike
    fn rnd(&mut self) -> f64 { self.seed = self.seed * 16807 % 2147483647; self.seed as f64 / 2147483647. }
    fn vert(&mut self, v: V3, n: V3, m: u8, q: usize, tint: u8) -> u32 { let q = q as u8; self.p.extend(v.f32()); self.n.extend(n.norm().f32()); self.c.extend([m, 0, 220, tint]); self.a.extend([q, q, 0, 0]); self.k.extend([q, 0, 0, 0]); self.p.len() as u32 / 3 - 1 }
    fn tube(&mut self, path: &[V3], mut r: impl FnMut(&mut Self, f64) -> f64, sides: usize, m: u8, q: usize, tint: u8) {
        let mut last = 0; let n = path.len(); for (i, o) in path.iter().enumerate() { let d = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).norm(); let x = d.cross(if d.y.abs() > 0.9 { v3(1., 0., 0.) } else { UP }).norm(); let y = d.cross(x); let rr = r(self, i as f64 / (n - 1) as f64); let ring = self.p.len() as u32 / 3;
            for j in 0..sides { let h = j as f64 / sides as f64 * 6.2832; let e = x * h.cos() + y * h.sin(); self.vert(o.mad(e, rr), e, m, q, tint); } if i > 0 { for j in 0..sides as u32 { let l = (j + 1) % sides as u32; self.ix.extend([last + j, ring + j, last + l, last + l, ring + j, ring + l]); } } last = ring; }
    }
    /// a bulkhead across the hull
    fn plate(&mut self, s: &Section, z: f64, q: usize, sc: f64) {
        let f = v3(0., 0., 1.); let o = self.vert(v3(s.c[0], s.c[1], z), f, 10, q, 200); let n = s.r.len() as u32; for [x, y] in &s.r { self.vert(v3(s.c[0] + x * sc, s.c[1] + y * sc, z), f, 10, q, 200); } for j in 0..n { self.ix.extend([o, o + 1 + j, o + 1 + (j + 1) % n]); }
        for [x, y] in &s.r { self.vert(v3(s.c[0] + x * sc, s.c[1] + y * sc, z - 0.07), v3(*x, *y, 0.), 10, q, 200); } let (a, b) = (o + 1, o + 1 + n); for j in 0..n { let l = (j + 1) % n; self.ix.extend([a + j, b + j, a + l, a + l, b + j, b + l]); }
    }
    fn loom(&mut self, s: &Section, z: f64, dir: f64, q: usize, cnt: usize) {
        for _ in 0..cnt { let [x, y] = s.r[(self.rnd() * s.r.len() as f64) as usize]; let f = 0.15 + 0.6 * self.rnd(); let len = 0.30 + 0.75 * self.rnd(); let mut u = v3(s.c[0] + x * f, s.c[1] + y * f, z); let mut d = v3((self.rnd() - 0.5) * 0.8, (self.rnd() - 0.3) * 0.8, dir).norm(); let mut pts = vec![]; for _ in 0..9 { pts.push(u); u = u.mad(d, len / 8.); d = (d + v3((self.rnd() - 0.5) * 0.9, -0.16 + (self.rnd() - 0.5) * 0.6, (self.rnd() - 0.5) * 0.5)).norm(); } let r = 0.010 + 0.016 * self.rnd(); let tint = (self.rnd() * 255.) as u8; self.tube(&pts, |_, _| r, 5, 11, q, tint); }
    }
    fn any(&mut self) -> V3 { v3(self.rnd() - 0.5, self.rnd() - 0.5, self.rnd() - 0.5) }
    /// a spar that was torn, not sawn: straight where it was held, then kinked, thinning to a ragged point
    fn spar(&mut self, a: V3, e: V3, r: f64, q: usize) {
        let d = e - a; let b = self.any() * (d.len() * 0.75); let m = 8; let pts: Vec<V3> = (0..=m).map(|i| { let t = i as f64 / m as f64; let e = (t - 0.5).max(0.) / 0.5; a.mad(d, t * (1. - 0.18 * e * e)).mad(b, e * e) + self.any() * (r * 0.7 * if e > 0. { 1.6 } else { 0.3 }) }).collect();
        self.tube(&pts, |s, t| r * if t > 0.97 { 0.12 } else if t > 0.84 { 0.55 + 0.5 * s.rnd() } else if t > 0.5 { 0.8 + 0.3 * s.rnd() } else { 1. }, 6, 10, q, 200);
    }
    fn broke(&mut self, h: &Hull, ids: [usize; 2], cut: f64) {
        for (q, dir) in [(ids[0], 1.), (ids[1], -1.)] { let z = cut - dir * 0.40; let Some(s) = section(h, ids, z) else { continue }; self.plate(&s, z, q, 0.95); if let Some(s2) = section(h, ids, z - dir * 0.42) { self.plate(&s2, z - dir * 0.42, q, 0.95); } self.loom(&s, z, dir, q, 9);
            for i in 0..4 { let [x, y] = s.r[((i as f64 + 0.5) / 4. * s.r.len() as f64) as usize]; let far = z + dir * (0.12 + 0.38 * self.rnd()); self.spar(v3(s.c[0] + x * 0.72, s.c[1] + y * 0.72, z - dir * 0.5), v3(s.c[0] + x * 0.70, s.c[1] + y * 0.70, far), 0.024, q); } }
    }
    fn engine(&mut self, x: f64, y: f64, z0: f64, z1: f64, r: f64, q: usize) {
        self.tube(&line(v3(x, y, z0), v3(x, y, z1), 26), |_, t| r * if t < 0.06 { 0.35 + t * 10. } else { (0.80 + 0.20 * sign((t * 58.).sin())) * if t > 0.55 { 1. - (t - 0.55) * 0.5 } else { 1. } }, 14, 12, q, 200);
        for i in 0..6 { let h = i as f64 / 6. * 6.28 + 0.3; let (x, y) = (x + h.cos() * r * 1.12, y + h.sin() * r * 1.12); self.tube(&line(v3(x, y, z0 + 0.3), v3(x, y, z1 - 0.5), 6), |_, _| 0.016, 4, 11, q, 30 + i * 40); }
    }
}
/// the hull cut into its pieces, with what is inside them; cut once for each type and size
pub fn wreck_geometry(g: &mut Gfx, e: &Entry, lod: usize) -> Geo {
    if let Some(q) = e.wrecks[lod].get() { return q; } let h = &e.hulls[lod]; let cuts = &e.parts.cuts; let id = e.ship.id; let mut b = Build { seed: id.len() as u64 * 977, ..Default::default() }; let mut map: HashMap<usize, u32> = HashMap::new();
    let mut put = |b: &mut Build, i: u32, side: usize, w: usize| -> u32 {
        let i = i as usize; let (p0, p1) = (h.part[w], h.part[w + 1]); *map.entry((i * 3 + side) * 256 + p0 as usize * 8 % 256 + (p0 == p1) as usize).or_insert_with(|| { b.p.extend_from_slice(&h.pos[i * 3..i * 3 + 3]); b.n.extend_from_slice(&h.nor[i * 4..i * 4 + 3]); b.c.extend_from_slice(&h.col[i * 4..i * 4 + 4]); b.a.extend_from_slice(&h.part[w..w + 4]); b.k.extend([if side == 2 { p1 } else { p0 }, side as u8, 0, 0]); b.p.len() as u32 / 3 - 1 })
    };
    for t in h.idx.chunks_exact(3) {
        let w = t[0] as usize * 4; let mut add = |b: &mut Build, side: usize| for i in t { let v = put(b, *i, side, w); b.ix.push(v); }; if h.part[w] == h.part[w + 1] { add(&mut b, 0); continue; }
        // near a cut both sides get the triangle, and the shader tears each along its own ragged line
        let (ax, c) = (h.part[w + 2] as usize, cuts[h.part[w + 3] as usize]); let s = [0, 1, 2].map(|j| h.pos[t[j] as usize * 3 + ax] as f64 - c); if s.iter().any(|x| *x < 0.42) { add(&mut b, 1); } if s.iter().any(|x| *x > -0.42) { add(&mut b, 2); }
    }
    let cf = |x: usize, y: usize| e.parts.table.iter().find(|t| t[0] == x && t[1] == y).map(|t| cuts[t[3]]); b.broke(h, [1, 0], cf(1, 0).unwrap_or(0.)); b.broke(h, [0, 2], cf(0, 2).unwrap_or(0.)); for s in 0..2 { if let Some(c) = cf(4 + s, 6 + s) { b.broke(h, [4 + s, 6 + s], c); } }
    for &[x, y, z, r] in e.ship.noz { let pod = x.abs() > match id { "ironwood" => 1., "sable" => 0.55, _ => 0.7 }; let q = if pod { if x > 0. { 7 } else { 6 } } else { 2 }; let c0 = if pod { cf(4, 6) } else { cf(0, 2) }.unwrap_or(0.); b.engine(x, y, c0 - if pod { 0.75 } else { 0.45 }, z - 0.55, r * 0.74, q); }
    for q in [10, 11, 12, 13, 16, 17] { let Some(k) = e.parts.pieces[q] else { continue }; let s = if k.c.x > 0. { 1. } else { -1. }; let x0 = k.c.x - s * k.e.x; for f in [-0.45, 0.05, 0.5] { let z = k.c.z + f * k.e.z; let far = x0 - s * (0.10 + 0.26 * b.rnd()); b.spar(v3(x0 + s * 0.15, k.c.y, z), v3(far, k.c.y, z), 0.022, q); } b.loom(&Section { c: [x0, k.c.y], r: vec![[0.02, 0.02], [-0.02, 0.01]] }, k.c.z, 1., q, 3); }
    for (q, s) in [(14, 1.), (15, -1.)] { if let Some(k) = e.parts.pieces[q] { for f in [-0.3, 0.3] { let z = k.c.z + f * k.e.z; let far = v3(s * (0.08 + 0.24 * b.rnd()), k.c.y + 0.03 * b.rnd(), z); b.spar(v3(-s * 0.4, k.c.y, z), far, 0.022, q); } } }
    let o = g.geo(Shape::new().f("position", 3, &b.p).f("normal", 3, &b.n).raw("color", 4, Kind::U8N, &b.c).raw("aPart", 4, Kind::F16, &whole_bytes(&b.a)).raw("aCk", 4, Kind::F16, &whole_bytes(&b.k)).index(b.ix).flat()); e.wrecks[lod].set(Some(o)); o
}

/// what pulls at the pieces: which way is down and how hard, how much air there is, whether it is water
#[derive(Clone, Copy, Debug)]
pub struct Force { pub dn: V3, pub g: f64, pub air: f64, pub wet: bool }
/// the road under a place: its normal, how high above it, the rail if it is that close (outward) and by how much one is through it
#[derive(Clone, Copy, Debug)]
pub struct Ground { pub n: V3, pub h: f64, pub wall: Option<V3>, pub over: f64 }
/// what the pieces fall on, and what comes of it
pub trait Road {
    /// s: about how far along the road, known better afterwards
    fn ground(&mut self, p: V3, s: &mut f64) -> Option<Ground>;
    /// a piece strikes the road, this fast
    fn clank(&mut self, b: &Body, vn: f64);
    fn scrape(&mut self, p: V3, n: V3, v: V3, k: f64);
}
/// one piece: c its middle in hull space, e half its size, r where it sat, p v w q: where, how fast, how it spins, its attitude; i: how hard it is to turn; heat, ch: how hot and how charred; fire: how well it burns
#[derive(Clone, Debug)]
pub struct Body { pub id: usize, pub c: V3, pub e: V3, pub r: V3, pub p: V3, pub v: V3, pub w: V3, pub q: Q, pub m: f64, pub i: f64, pub free: bool, pub at: f64, pub heat: f64, pub ch: f64, pub fire: f64, clank: f64, rest: f64, pub s: Option<f64>, /** smoke still owed */ pub sm: f64 }
fn heavy(id: usize) -> f64 { match id { 0 => 1., 2 => 0.9, 6 | 7 => 0.8, 1 | 3 | 4 | 5 => 0.5, 8 | 9 => 0.35, _ => 0.16 } }
impl Body {
    /// torn off, with what the wreck gave it on the way
    fn release(&mut self, wp: V3, wv: V3, ww: V3, out: V3, spin: f64) { self.free = true; self.v = wv + ww.cross(self.p - wp) + out; self.w = ww * 0.7 + rv() * (spin / (0.35 + self.m)); self.heat = 1.; }
    /// near: about how far along the road, until the piece knows itself
    fn step(&mut self, dt: f64, f: &Force, road: &mut dyn Road, near: f64) {
        let sp = self.v.len(); let flat = (self.e.x * self.e.z + self.e.y * self.e.x) / (self.m + 0.1); let dr = (if f.wet { 0.022 } else { 0.00022 + 0.0009 * (flat * 0.7).min(1.) }) * f.air; self.v = self.v.mad(f.dn, f.g * dt * if f.wet { 0.35 } else { 1. }) * (1. / (1. + dr * sp * dt)); self.p = self.p.mad(self.v, dt);
        let wl = self.w.len(); if wl > 0. { self.q = (Q::axis(self.w / wl, wl * dt) * self.q).norm(); } self.w *= 1. - (0.12 + if f.wet { 2. } else { 0. }) * dt; if wl > 26. { self.w *= 26. / wl; }
        let g = road.ground(self.p, self.s.get_or_insert(near)); let Some(g) = g else { return }; let n = g.n; let (x, y, z) = (v3(1., 0., 0.).rot(self.q), UP.rot(self.q), v3(0., 0., 1.).rot(self.q)); let (ax, ay, az) = (x.dot(n), y.dot(n), z.dot(n)); let e = self.e; let ext = ax.abs() * e.x + ay.abs() * e.y + az.abs() * e.z;
        if g.h > ext { self.rail(&g); return; } if g.h < -2.5 { return; } self.p = self.p.mad(n, (ext - g.h) * 0.8);
        // the corner that touches. Nearly level edges share the load, so a plate lies down instead of balancing
        let c = |x: f64| -clamp(x * 9., -1., 1.); let rc = x * (c(ax) * e.x) + y * (c(ay) * e.y) + z * (c(az) * e.z); let vc = self.v + self.w.cross(rc); let vn = vc.dot(n);
        if vn < 0. {
            let rn = rc.cross(n); let k = 1. + rn.len2() / self.i; let j = -(1. + if vn < -3. { 0.28 } else { 0. }) * vn / k; self.v = self.v.mad(n, j); self.w = self.w.mad(rn, j / self.i);
            let vt = vc.mad(n, -vn); let l = vt.len(); if l > 0.01 { let vt = vt / l; let rt = rc.cross(vt); let kt = 1. + rt.len2() / self.i; let jt = (l / kt).min(0.42 * j + 6.5 * dt); self.v = self.v.mad(vt, -jt); self.w = self.w.mad(rt, -jt / self.i); }
            if -vn > 2.2 && self.clank <= 0. { self.clank = 0.12; road.clank(self, -vn); } if l > 14. { road.scrape(self.p + rc, n, self.v, (l / 90.).min(1.) * (0.3 + self.m)); }
        }
        self.w *= 1. - 1.6 * dt; if self.v.len2() < 0.5 && self.w.len2() < 0.5 { self.rest += dt; } else { self.rest = 0.; } self.rail(&g);
    }
    fn rail(&mut self, g: &Ground) { let Some(w) = g.wall else { return }; let vo = self.v.dot(w); if vo > 0. { self.v = self.v.mad(w, -vo * 1.35) * 0.94; self.w += rv() * (vo * 0.3); self.p = self.p.mad(w, -g.over); if vo > 3. && self.clank <= 0. { self.clank = 0.15; } } }
}
/// what is left of a craft, or a part of one that flies on
pub struct Wreck {
    mat: Mat, dm: Mat, mesh: Node, sh: Node, /** a few pieces only: the rest of the craft flies on */ pub part: bool, pub big: bool, pub t: f64, life: f64, pub dead: bool, /** the whole of it, while it holds together: place, speed, spin, attitude */ pub p: V3, pub v: V3, pub w: V3, pub q: Q, pub b: Vec<Option<Body>>,
    cc: [f64; NP * 4], cq: [f64; NP * 4], cp: [f64; NP * 4],
    /// for the stage: whose it is, whether that is the player, how far along the road
    pub craft: usize, pub me: bool, pub s: f64, /** seconds until the tanks go */ pub fuse: Option<f64>, pub wet: bool, /** when they went */ pub t1: Option<f64>, /** and what goes off after them */ pub pops: Vec<f64>, pub acc: f64, pub fuel: f64,
}
impl Wreck {
    /// f: the craft that broke; only: a list of pieces if the rest of it flies on
    pub fn new(g: &mut Gfx, p: &Pipeline, lib: &Ships, f: &CraftVisual, only: Option<&[usize]>, lod: usize) -> Wreck {
        let e = &f.e; let mat = craft_material(g, lib, e, &f.pal, f.num, None, true); for (own, l) in [(true, &["uFlap", "uDR", "uDCol", "uDW", "uHit", "uHitN", "uHitS", "uHitC"][..]), (false, &["uSkyV", "uWarm", "uDP", "uDN", "uDT"][..])] { for n in l { let v: Vec<f64> = if own { g.val(f.mat, n) } else { g.val(f.share, n) }.iter().map(|x| *x as f64).collect(); g.put(mat, n, &v); } } g.put1(mat, "uHeat", 1.); let was = g.val(f.mat, "uGone").first().map_or(0, |x| *x as u32);
        let geo = wreck_geometry(g, e, lod); let scene = g.scene; let mesh = g.mesh(scene, geo, mat); let d = g.style(mesh); d.cull = false; d.name = "wreck".into(); let sh = g.mesh(scene, geo, mat); let d = g.style(sh); d.cull = false; d.layers = layer::DYNAMIC; let dm = g.mat("wreck_depth"); let own = g.set_of(mat); g.uses(dm, own); p.caster(g, sh, Some(dm), false);
        let m = &f.m; let q = Q::of(&M4::basis(m.col(0).norm(), m.col(1).norm(), m.col(2).norm())); let o = m.origin(); let c0 = e.parts.pieces[0].map_or(ZERO, |p| p.c); let mut w = Wreck { mat, dm, mesh, sh, part: only.is_some(), big: only.is_none(), t: 0., life: if only.is_some() { 5. } else { 11. }, dead: false, p: (c0 * SCALE).rot(q) + o, v: ZERO, w: ZERO, q, b: vec![], cc: [0.; NP * 4], cq: [0.; NP * 4], cp: [0.; NP * 4], craft: 0, me: false, s: 0., fuse: None, wet: false, t1: None, pops: vec![], acc: 0., fuel: 0. };
        for (id, k) in e.parts.pieces.iter().enumerate() {
            let i = id * 4; w.cq[i + 3] = 1.; w.cp[i + 1] = -500.; w.b.push(k.filter(|_| was >> id & 1 == 0 && only.is_none_or(|l| l.contains(&id))).map(|k| { let e = (k.e * SCALE).max(V3::all(0.03)); w.cc[i..i + 3].copy_from_slice(&k.c.arr()); Body { id, c: k.c, e, r: (k.c - c0) * SCALE, p: (k.c * SCALE).rot(q) + o, v: ZERO, w: ZERO, q, m: heavy(id), i: e.len2() / 2.4 + 0.02, free: false, at: 9., heat: 0., ch: 0., fire: if matches!(id, 2 | 3 | 6..=9) { 1. } else if id == 0 { 0.8 } else { 0. }, clank: 0., rest: 0., s: None, sm: 0. } }));
        }
        w.write(g); w
    }
    pub fn core(&self) -> Option<&Body> { self.b[0].as_ref() }
    /// where it is now: its biggest piece once that is on its own, or the whole
    pub fn heart(&self) -> (V3, V3) { match self.core() { Some(b) if b.free => (b.p, b.v), _ => (self.p, self.v) } }
    /// set the whole thing moving: velocity, spin, and when each piece lets go (seconds)
    pub fn launch(&mut self, v: V3, w: V3, when: &[(usize, f64)]) { self.v = v; self.w = w; for b in self.b.iter_mut().flatten() { b.at = when.iter().find(|x| x.0 == b.id).map_or(9., |x| x.1); } }
    pub fn release(&mut self, id: usize, out: V3, spin: f64) { let (p, v, w) = (self.p, self.v, self.w); if let Some(b) = &mut self.b[id] { b.release(p, v, w, out, spin); } }
    /// throw every piece still attached away from point p
    pub fn blast(&mut self, p: V3, k: f64) {
        let (wp, wv, ww) = (self.p, self.v, self.w); for b in self.b.iter_mut().flatten() { let d = b.p - p; let l = d.len(); let o = d / (l + 0.3) * (k * (0.6 + 0.8 * rnd()) / (0.45 + b.m)) + v3(r1(), 0.5 + rnd(), r1()) * (k * 0.28); if !b.free { b.release(wp, wv, ww, o, 5.); } else if l < 7. { b.v = b.v.mad(o, 0.5); } b.heat = b.heat.max(1.15); b.ch = (b.ch + 0.10 + 0.38 * rnd().powf(1.5) * if b.fire > 0. { 1.5 } else { 1. }).min(1.); }
    }
    pub fn step(&mut self, dt: f64, f: &Force, road: &mut dyn Road) {
        self.t += dt; if self.t > self.life { self.dead = true; }
        if !self.part { self.v = self.v.mad(f.dn, f.g * dt) * (1. - 0.10 * dt); self.p = self.p.mad(self.v, dt); let l = self.w.len(); if l * dt > 0. { self.q = (Q::axis(self.w / l, l * dt) * self.q).norm(); } }
        let (p, v, w, q, t, s) = (self.p, self.v, self.w, self.q, self.t, self.s);
        for b in self.b.iter_mut().flatten() {
            if !b.free { b.p = b.r.rot(q) + p; b.q = q; if t >= b.at { let out = b.r.rot(q).norm() * 3.5 + v3(r1(), rnd(), r1()) * 2.; b.release(p, v, w, out, 3.); } } else if b.rest < 0.5 { b.step(dt, f, road, s); }
            b.heat *= (-dt * if f.wet { 4. } else { 1.05 }).exp(); b.clank = (b.clank - dt).max(0.);
        }
        // while it is still in one piece the body as a whole must not sink through the road
        if !self.part && self.core().is_some_and(|b| !b.free) { let h = road.ground(self.p, &mut self.s); if let Some(h) = h { if h.h < 0.75 * SCALE { self.p = self.p.mad(h.n, 0.75 * SCALE - h.h); let vn = self.v.dot(h.n); if vn < 0. { self.v = self.v.mad(h.n, -vn * 1.35); self.w *= 0.8; road.scrape(self.p.mad(h.n, -0.4), h.n, self.v, 1.); } } } }
    }
    pub fn write(&mut self, g: &mut Gfx) {
        for b in self.b.iter().flatten() { let i = b.id * 4; self.cp[i..i + 4].copy_from_slice(&[b.p.x, b.p.y, b.p.z, 0.02 + b.heat]); self.cq[i..i + 4].copy_from_slice(&[b.q.x, b.q.y, b.q.z, b.q.w]); self.cc[i + 3] = b.ch; }
        g.put(self.mat, "uCp", &self.cp); g.put(self.mat, "uCq", &self.cq); g.put(self.mat, "uCc", &self.cc); g.put1(self.mat, "uFade", sat((self.life - self.t) / 0.8));
    }
    pub fn dispose(self, g: &mut Gfx) { g.remove(self.mesh); g.remove(self.sh); g.drop_mat(self.mat); g.drop_mat(self.dm); }
}
