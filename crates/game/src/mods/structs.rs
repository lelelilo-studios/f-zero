//! Everything man-made along the road: pylons, gantries, grandstand and quay, corkscrew cage, tunnel ribs, corner boards, boats, airships, gulls; and, from their own files, the city, the lagoon and what carries the Skyway.
use super::kit::*;
use super::shoals::Bed;
use super::wavewall::WaveWall;
use super::{Paint, city, ladder, lagoon};
use crate::gfx::*;
use crate::gpu::*;
use crate::js::*;
use crate::load::canvas;
use crate::pipeline::Pipeline;
use m3::*;
use sim::{J, Track};
use std::collections::HashMap;
use std::ops::{Index, IndexMut};
use wasm_bindgen::prelude::*;

pub const B: Beam = Beam { up: UP, ch: 0.12, s1: 1. };
pub const HARD: Sweep = Sweep { closed: true, cap: true, smooth: false };
const HOOP: Sweep = Sweep { closed: true, cap: false, smooth: false };
/// c: one of `lc`; p: how bright
pub fn lamp(c: f64, p: f64) -> Col { col(m::LAMP, c, 1., p) }
/// a wall of windows; from 70 on they are city windows
pub fn glass(i: usize) -> Col { col(m::GLASS, i as f64, 1., 0.1) }

/// a place on the road and which way is forward, right and up there; half the road's width and how it bends
#[derive(Clone, Copy)]
pub struct Spot { pub p: V3, pub t: V3, pub r: V3, pub u: V3, pub hw: f64, pub k: f64 }
impl Spot {
    /// a metres to the right, h up
    pub fn at(&self, a: f64, h: f64) -> V3 { self.p.mad(self.r, a).mad(self.u, h) }
    /// …and l forward
    pub fn on(&self, a: f64, h: f64, l: f64) -> V3 { self.at(a, h).mad(self.t, l) }
}
/// the road as the builders see it: where it is, and where it is in the way
pub struct Road<'a> { pub track: &'a Track, near: HashMap<(i32, i32), Vec<(Spot, f64)>> }
const CELL: f64 = 40.;
fn cell(x: f64, z: f64) -> (i32, i32) { ((x / CELL).floor() as i32, (z / CELL).floor() as i32) }
impl<'a> Road<'a> {
    pub fn new(track: &'a Track) -> Road<'a> {
        let mut o = Road { track, near: HashMap::new() }; let mut q = 0.; while q < track.length { let f = o.f(q); for i in [-1., 0., 1.] { for j in [-1., 0., 1.] { o.near.entry(cell(f.p.x + i * CELL, f.p.z + j * CELL)).or_default().push((f, q)); } } q += 5.; } o
    }
    pub fn f(&self, s: f64) -> Spot { self.fu(s, 0.) }
    /// u metres to the right, along the surface
    pub fn fu(&self, s: f64, u: f64) -> Spot { let f = self.track.surface(s, u); Spot { p: f.p, t: f.t, r: f.r, u: f.u, hw: f.hw, k: f.k } }
    /// the same without the road's bank and slope
    pub fn flat(&self, s: f64) -> Spot { let f = self.f(s); let r = v3(f.r.x, 0., f.r.z).norm(); Spot { r, u: UP, t: UP.cross(r), ..f } }
    /// where one road passes over another the legs have to stand clear of the lower one: how far out, or 0 for the usual stance
    fn over(&self, p: V3, s: f64) -> f64 { let t = self.track; let mut q = 0.; while q < t.length { let f = t.frame(q); if f.p.y < p.y - 9. && (f.p.x - p.x).hypot(f.p.z - p.z) < 24. && t.delta(q, s).abs() > 90. { return f.hw + 9.; } q += 6.; } 0. }
    /// does a strut from a to b, that thick, get in the way of any road but the one it carries (at own)? The air over a road is kept free for the craft, and the girder below it for the road
    pub fn blocked(&self, a: V3, b: V3, rad: f64, own: f64) -> bool {
        let n = (a.dist(b) / 2.).ceil() as usize; (0..=n).any(|i| { let p = a.lerp(b, i as f64 / n.max(1) as f64); self.near.get(&cell(p.x, p.z)).is_some_and(|l| l.iter().any(|(g, s)| { if self.track.delta(*s, own).abs() < 160. { return false; } let d = p - g.p; let h = d.dot(g.u); d.dot(g.t).abs() < 3.2 && d.dot(g.r).abs() < g.hw + 2.6 + rad && h > -5.5 - rad && h < 15. + rad })) })
    }
    /// the foot nearest to the usual one from which a leg can go up without touching another road; None if there is none
    pub fn footing(&self, head: V3, foot: V3, out: V3, along: V3, rad: f64, own: f64) -> Option<V3> {
        let (mut best, mut bc) = (None, 1e9); for i in -16..=30 { for j in -9..=9 { let (i, j) = (i as f64, j as f64); let c = i.abs() * if i < 0. { 1.5 } else { 1. } + j.abs() * 1.3; if c >= bc { continue; } let q = foot.mad(out, i * 3.).mad(along, j * 5.); if !self.blocked(head, q, rad, own) { best = Some(q); bc = c; } } } best
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Part { Shore, Tall, Town }
/// what has been built so far, a mesh each: `let k = y.kit(); y[k].beam(..)`
#[derive(Default)]
pub struct Yard { kits: Vec<(Kit, Part)>, /** x, z, radius, strength: where the sea breaks on something */ pub foam: Vec<[f64; 4]>, /** what one hears going by overhead, by its place on the road */ pub hoops: Vec<f64> }
impl Yard {
    fn add(&mut self, p: Part) -> usize { self.kits.push((Kit::new(), p)); self.kits.len() - 1 }
    pub fn kit(&mut self) -> usize { self.add(Part::Shore) }
    /// belongs to the Skyway, and is seen from high up
    pub fn tall(&mut self) -> usize { self.add(Part::Tall) }
    /// so far off that it throws no shadow
    pub fn town(&mut self) -> usize { self.add(Part::Town) }
}
impl Index<usize> for Yard { type Output = Kit; fn index(&self, i: usize) -> &Kit { &self.kits[i].0 } }
impl IndexMut<usize> for Yard { fn index_mut(&mut self, i: usize) -> &mut Kit { &mut self.kits[i].0 } }
/// a leg's cross-section: something between a circle and a square, w and d from its middle to its edge along x and z
pub fn leg(o: V3, x: V3, z: V3, w: f64, d: f64, n: usize) -> Vec<V3> { (0..n).map(|j| { let (s, c) = (j as f64 / n as f64 * TAU).sin_cos(); let g = (c.powi(4) + s.powi(4)).powf(-0.25); o.mad(x, c * g * w).mad(z, s * g * d) }).collect() }
fn cube(k: &mut Kit, c: V3, e: f64, m: Col) { k.block(c, v3(e, 0., 0.), v3(0., e, 0.), v3(0., 0., e), m, 0.06); }

/// a gantry over the road, h metres up, with a board to either side. big: the one at the start
fn arch(k: &mut Kit, f: &Spot, h: f64, banner: usize, big: bool) {
    let (w, t) = (f.hw + 2.6, f.t); const N: usize = 22; let of = |a: f64, b: f64| if big { a } else { b }; let pts: Vec<V3> = (0..=N).map(|i| { let x = i as f64 / N as f64 * 2. - 1.; f.at(x * w, h + 1.7 * (1. - x * x)) }).collect(); let white = mat(m::WHITE);
    let sec = |o: V3, w: f64, d: f64, up: V3| -> Vec<V3> { const C: f64 = 0.16; [[-w + C, -d], [w - C, -d], [w, -d + C], [w, d - C], [w - C, d], [-w + C, d], [-w, d - C], [-w, -d + C]].map(|[a, b]| o.mad(t, a).mad(up, b)).to_vec() };
    let bow: Vec<Vec<V3>> = pts.iter().enumerate().map(|(i, p)| { let d = (pts[(i + 1).min(N)] - pts[i.saturating_sub(1)]).norm(); let mut up = t.cross(d).norm(); if up.dot(f.u) < 0. { up = -up; } sec(*p, of(1.9, 1.15), of(0.75, 0.55), up) }).collect(); k.sweep(&bow, white, HARD);
    for e in [-1., 1.] { let (a, b, m) = (f.at(e * w, h + 0.4), f.at(e * (f.hw + 1.1), -2.4), f.at(e * (w + 0.5), 4.2)); k.sweep(&[sec(b, 1.7, 0.5, f.r), sec(m, 1.25, 0.5, f.r), sec(a, of(1.8, 1.05), 0.55, f.r)], white, HARD); for q in [-1., 1.] { k.beam(m.mad(t, q * 1.1).mad(f.r, -e * 0.53).mad(f.u, -2.4), a.mad(t, q * 0.92).mad(f.r, -e * 0.58), 0.09, 0.09, lamp(if e < 0. { lc::CYAN } else { lc::AMBER }, 0.6), Beam { up: f.r, ..B }); } }
    let (ph, pw, c) = (of(2.1, 1.25), of(13.5, 9.5), f.at(0., h - of(0., 0.2)));
    for q in [-1., 1.] { let p = c.mad(t, q * of(2.25, 1.32)); k.block(p, f.r * (pw * 2. + 0.5), f.u * (ph * 2. + 0.4), t * 0.5, mat(m::STEEL), 0.06); let (i, mode) = (if q < 0. { banner } else { (banner + 3) % 8 }, if !big { 2. } else if q < 0. { 3. } else { 4. }); k.panel(p.mad(t, q * 0.27), f.r * (pw * -q), f.u * ph, col(m::SCREEN, i as f64, 1., mode / 255.), [0., 0., pw * 2., 0., pw * 2., ph * 2., 0., ph * 2.]); }
    for i in (2..N - 1).step_by(3) { k.block(pts[i].mad(f.u, -0.62).mad(t, -0.9), f.r * 0.7, f.u * 0.16, t * 0.34, lamp(lc::WHITE, 0.5), 0.06); }
}
/// a ship's hull and the axes to build on it: d forward, x to the side; its size
struct Hull { c: V3, d: V3, x: V3, l: f64, b: f64, h: f64 }
impl Hull {
    fn new(y: &mut Yard, k: usize, c: V3, yaw: f64, [l, b, h]: [f64; 3], m: Col) -> Hull {
        let d = v3(yaw.cos(), 0., yaw.sin()); let x = v3(-d.z, 0., d.x); let rg = [[-0.5, 0.82, 0.85], [-0.35, 0.98, 0.8], [0., 1., 0.82], [0.25, 0.86, 0.92], [0.42, 0.42, 1.12], [0.5, 0.04, 1.28]].map(|[q, w, e]| [[-0.5, 1.], [-0.52, 0.72], [-0.36, -0.3], [0., -0.55], [0.36, -0.3], [0.52, 0.72], [0.5, 1.]].map(|[i, j]| c.mad(d, q * l + if j > 0.6 && q > 0.4 { 1.2 } else { 0. }).mad(x, i * w * b).mad(UP, j * e * h)).to_vec());
        y[k].sweep(&rg, m, HARD); y.foam.push([c.x, c.z, (b * 0.6).min(6.), 0.8]); Hull { c, d, x, l, b, h }
    }
    fn at(&self, l: f64, w: f64, h: f64) -> V3 { self.c.mad(self.d, l * self.l).mad(self.x, w * self.b).mad(UP, h * self.h) }
}
fn yacht(y: &mut Yard, k: usize, [x, z, yaw, s]: [f64; 4]) {
    let white = mat(m::WHITE); let b = Hull::new(y, k, v3(x, 0., z), yaw, [30. * s, 6.6 * s, 2.6 * s], white); let k = &mut y[k];
    for (l0, l1, w, h0, h1, m, sl) in [(-0.36, 0.24, 0.42, 0.9, 1.7, glass(45), 0.05), (-0.40, 0.22, 0.47, 1.7, 1.86, white, 0.), (-0.28, 0.10, 0.36, 1.86, 2.55, glass(50), 0.06), (-0.33, 0.09, 0.40, 2.55, 2.70, white, 0.)] { k.sweep(&[(l0, 0.), (l1, sl)].map(|(l, q)| vec![b.at(l, -w, h0), b.at(l - q, -w * 0.9, h1), b.at(l - q, w * 0.9, h1), b.at(l, w, h0)]), m, HARD); } k.tube(&[b.at(-0.10, 0., 2.7), b.at(-0.13, 0., 4.2)], 0.1 * s, white, 6, None);
}
fn junk(y: &mut Yard, k: usize, [x, z, yaw, s, tint]: [f64; 5]) {
    let wood = mat(m::TIMBER); let b = Hull::new(y, k, v3(x, 0., z), yaw, [24. * s, 6.2 * s, 2.5 * s], wood); let k = &mut y[k]; k.sweep(&[-0.46, -0.10].map(|l| vec![b.at(l, -0.42, 0.85), b.at(l, -0.40, 1.75), b.at(l, 0.40, 1.75), b.at(l, 0.42, 0.85)]), wood, HARD); k.sweep(&[-0.48, -0.08].map(|l| vec![b.at(l, -0.47, 1.72), b.at(l, 0., 2.15), b.at(l, 0.47, 1.72)]), wood, HARD);
    for (m, h, w, rake) in [(-0.18, 7.2, 0.34, 0.02), (0.14, 8.6, 0.40, -0.02), (0.40, 5.2, 0.24, -0.05)] {
        k.tube(&[b.at(m, 0., 0.6), b.at(m + rake, 0., h + 0.5)], 0.16 * s, wood, 6, Some(&[0.2 * s, 0.09 * s])); const N: usize = 7;
        let g: Vec<Vec<V3>> = (0..=N).map(|i| { let t = i as f64 / N as f64; let w0 = w * (0.55 + 0.45 * ((t * 0.85 + 0.15) * PI).sin()) * (1. - t * 0.35); let y = lerp(1.9, h, t); (0..7).map(|j| { let q = j as f64 / 6.; b.at(m + rake * t + (q - 0.28) * w0 * 1.2, (q * PI).sin() * 0.12 + 0.03, y + q * t * 0.9 - (1. - q) * 0.1) }).collect() }).collect();
        let id: Vec<Vec<u32>> = g.iter().enumerate().map(|(i, r)| r.iter().enumerate().map(|(j, p)| k.vert(*p, b.x, j as f64 / 6., i as f64, col(m::FABRIC, tint, 1., 0.))).collect()).collect(); for i in 0..N { for j in 0..6 { k.i.extend([id[i][j], id[i][j + 1], id[i + 1][j + 1], id[i][j], id[i + 1][j + 1], id[i + 1][j]]); } } for r in &g { k.tube(&[r[0], r[3], r[6]].map(|p| p.mad(b.x, -0.05)), 0.05 * s, wood, 4, None); }
    }
}

/// what stands along the first circuit
pub struct Structs { pub group: Node, /** what holds up the Skyway */ pub tall: Node, pub foam: Vec<[f64; 4]>, /** in order along the road */ pub hoops: Vec<f64>, pub wall: WaveWall, pub land: city::Land }
impl Structs {
    /// city: city.json, the pixels of its plan, the picture of it
    pub async fn new(g: &mut Gfx, pipe: &Pipeline, track: &Track, bed: &Bed, palms: &[[f64; 8]], t: &Paint, city: (&J, &(u32, u32, Vec<u8>), Tex)) -> Structs {
        let scene = g.scene; let (group, tall) = (g.node(scene), g.node(scene)); g.style(group).name = "structures".into(); g.style(tall).name = "ladder".into(); let mut yard = Yard::default(); let y = &mut yard; let road = &Road::new(track); let (l, sk, tb, lq, cave) = (track.length, &track.sky, track.tube, track.loop_, track.tunnel); let hw = |s: f64| track.frame(s).hw;
        let cork = |s: f64| s > track.corkscrew[0] - 40. && s < track.corkscrew[1] + 40.; let tun = |s: f64| s > cave[0] - 30. && s < cave[1] + 26.; let gap = |s: f64| s > track.gap[0] - 14. && s < track.gap[1] + 14.; let quay = |s: f64| s > 40. && s < 575.; let tube = |s: f64| s > tb[0] - 8. && s < tb[3] + 8.; let halo = |s: f64| s > lq[0] + 26. && s < lq[1] - 26.;
        let (conc, white, steel, metal, orange) = (mat(m::CONC), mat(m::WHITE), mat(m::STEEL), mat(m::METAL), mat(m::ORANGE)); let along = |s: f64, end: f64, by: f64| (0..).map(move |i| s + i as f64 * by).take_while(move |s| *s < end);
        // ---- pylons: splayed twin legs, saddle under the girder
        let (mut k, mut i) = (y.kit(), 0);
        for s in along(610., l + 30., 92.) {
            if s > sk.a + 60. && s < sk.b || tun(s) || gap(s) || cork(s) || halo(s) || quay(track.wrap(s)) || tube(s) && road.f(s).at(0., -4.).y < 9. { continue; } i += 1; if i % 14 == 0 { k = y.kit(); } let f = road.f(s); if f.u.y < 0.7 { continue; }
            let g = road.flat(s); let top = f.at(0., -3.6); let ov = road.over(top, s); let (w, sp) = if ov > 0. { (ov / 0.8, ov + 1.) } else { (track.paved(s) * 0.46, (5. + top.y * 0.13).min(16.)) }; let cap = [-1., 1.].map(|e| f.at(e * w * 1.05, -3.45)); y[k].beam(cap[0].lerp(cap[1], -0.08), cap[0].lerp(cap[1], 1.08), 3.4, 2.2, conc, Beam { up: f.u, ch: 0.22, ..B });
            let feet = [-1., 1.].map(|e| {
                let a = f.at(e * w * 0.8, -4.2); let b = road.footing(a, v3(g.p.x, -7., g.p.z).mad(g.r, e * sp), g.r * e, g.t, 2.6, s)?; y[k].sweep(&[0f64, 0.15, 0.35, 0.6, 0.85, 1.].map(|q| leg(a.lerp(b, q), g.r, g.t, lerp(1.15, 2.5, q.powf(1.3)), lerp(1.5, 3.2, q.powf(1.3)), 12)), conc, SMOOTH);
                let wl = a.lerp(b, (a.y - 0.2) / (a.y - b.y)); y[k].block(v3(wl.x, -1.3, wl.z), g.r * 7.4, v3(0., 6.6, 0.), g.t * 9.4, conc, 0.10); y[k].block(v3(wl.x, 2.5, wl.z), g.r * 5.8, v3(0., 1.1, 0.), g.t * 7.6, conc, 0.2); y.foam.push([wl.x, wl.z, 4.6, 1.25]); cube(&mut y[k], a.lerp(b, (a.y - 6.5) / (a.y - b.y)).mad(g.r, e * 2.6), 0.5, lamp(lc::AMBER, 0.3)); Some(b)
            });
            if let (true, [Some(l), Some(r)]) = (top.y > 34., feet) { for q in [0.46, 0.3, 0.62, 0.2, 0.76] { let (a, b) = (f.at(-w * 0.8, -4.2).lerp(l, q), f.at(w * 0.8, -4.2).lerp(r, q)); if road.blocked(a, b, 2., s) { continue; } y[k].beam(a, b, 2.2, 3.0, conc, Beam { ch: 0.2, ..B }); break; } }
        }
        // ---- rhythm blades along both barriers
        let (mut k, mut i) = (y.kit(), 0);
        for s in along(24., l, 48.) {
            if s > sk.a + 150. && s < sk.b || gap(s) || cork(s) || tun(s) || s > tb[0] + 40. && s < tb[3] - 30. { continue; } i += 1; if i % 40 == 0 { k = y.kit(); }
            for e in [-1., 1.] { let g = road.fu(s, e * hw(s)); let (b, t) = (g.at(e * 1.02, 1.05), g.on(e * 1.85, 4.3, 0.5)); let sec = |o: V3, w: f64, d: f64| [[-w, -d], [w, -d * 0.2], [w, d * 0.2], [-w, d]].map(|[a, c]| o.mad(g.t, a).mad(g.r, c)).to_vec(); y[k].sweep(&[sec(b, 0.55, 0.12), sec(t, 0.26, 0.05)], white, HARD); y[k].beam(b.lerp(t, 0.10).mad(g.t, -0.56), b.lerp(t, 0.96).mad(g.t, -0.32), 0.07, 0.10, lamp(if e < 0. { lc::CYAN } else { lc::AMBER }, 0.55), Beam { up: g.r, ..B }); }
        }
        // ---- corner boards on the outside of every real bend
        let k = y.kit(); let k = &mut y[k]; let mut last = -99.;
        for s in along(0., l, 6.) {
            let kk = track.frame(s).k; if kk.abs() < 0.0024 || s > sk.a && s < sk.b || s - last < 42. || tun(s) || gap(s) || cork(s) || tube(s) || s > lq[0] - 30. && s < lq[1] + 30. { continue; } last = s;
            let e = kk.signum(); let g = road.fu(s, e * hw(s)); let hx = ((g.r * (e * 0.80)).mad(g.t, 0.60) * e).norm(); let hy = g.u; let c = g.at(e * 3.4, 3.7); let n = hx.cross(hy).norm(); k.block(c, hx * 5.5, hy * 2.3, n * 0.34, steel, 0.06);
            let f = if n.dot(g.t) < 0. { 1. } else { -1. }; k.panel(c.mad(n, f * 0.19), hx * (2.62 * f), hy * 1.02, col(m::SCREEN, 0., 1., if e > 0. { 0. } else { 1. } / 255.), [0., 0., 5.24, 0., 5.24, 2.04, 0., 2.04]);
            // the back is what one sees of them on the way out: an enamelled sheet in a pressed frame, with ribs, and an orange foot
            let mut back = |x: f64, y: f64, d: f64, [w, h, t]: [f64; 3], m: Col| k.block(c.mad(hx, x).mad(hy, y).mad(n, -f * d), hx * w, hy * h, n * t, m, 0.06); back(0., 0.14, 0.19, [5.24, 1.76, 0.05], white); back(0., -0.90, 0.19, [5.24, 0.30, 0.05], orange); for x in [-2.62, -1.31, 0., 1.31, 2.62] { back(x, 0., 0.25, [0.12, 2.24, 0.15], metal); } for y in [1.10, -0.70, -1.10] { back(0., y, 0.24, [5.4, 0.11, 0.12], metal); }
            for q in [-1.6, 1.6] { k.beam(c.mad(hx, q).mad(hy, -1.1).mad(n, -f * 0.22), g.at(e * 1.3, 0.9).mad(hx, q * 0.4), 0.22, 0.30, steel, B); }
        }
        // ---- arches
        let k = y.kit(); for (s, b) in [(1290., 0), (tb[0] - 34., 2), (cave[0] + 1077., 3), (cave[0] + 2142., 5), (cave[0] + 2944., 6), (lq[0] - 190., 4), (l - 605., 1)] { arch(&mut y[k], &road.f(s), 12.5, b, false); }
        let k = y.kit(); let k = &mut y[k]; let f = road.f(track.start + 9.); arch(k, &f, 14.2, 0, true); for i in 0..5 { for q in [0., 1.] { let c = f.on((i as f64 - 2.) * 1.9, 10.9 - q * 0.95, -2.3); k.block(c, f.r * 1.7, f.u * 0.9, f.t * 0.7, steel, 0.06); k.lathe(c.mad(f.t, -0.36), &[[0.32, 0.], [0.30, 0.04], [0.02, 0.09]], col(m::START, i as f64, 1., 0.), 14, Some([f.r, -f.t, f.u])); } }
        k.beam(f.on(-4.6, 11.7, -2.3), f.on(4.6, 11.7, -2.3), 0.3, 0.4, steel, B); for e in [-1., 1.] { k.beam(f.on(e * 3.6, 11.7, -2.3), f.on(e * 3.6, 13.2, -2.0), 0.2, 0.2, steel, B); }
        // ---- the wave wall, under a membrane roof
        let (s0, s1, bay) = (128., 488., 18.); let wall = WaveWall::new(g, group, road, y, s0, s1, bay); let mut k = 0;
        for b in 0..round((s1 - s0) / bay) as usize {
            if b % 7 == 0 { k = y.kit(); } let k = &mut y[k]; let a = s0 + b as f64 * bay; let (f, f2) = (road.f(a), road.f(a + bay)); let c = col(m::CONC, 0., 0.9, 0.); const BASE: f64 = -19.5;
            k.beam(f.at(53., BASE), f.at(50.5, 24.5), 1.0, 1.6, c, Beam { up: f.t, ch: 0.2, ..B }); k.beam(f.at(33., BASE), f.at(41.8, 5.0), 0.9, 1.4, c, Beam { up: f.t, ..B }); k.beam(f.at(42., BASE), f.at(48.2, 12.5), 0.9, 1.3, c, Beam { up: f.t, ..B }); k.beam(f.at(27.2, BASE), f.at(27.2, -0.4), 0.9, 0.9, c, B); k.beam(f.at(27., -0.9), f.at(52.5, -0.9), 0.8, 1.0, c, B); k.beam(f.at(52., 24.2), f.at(24.5, 27.4), 0.5, 1.0, white, Beam { up: f.u, s1: 0.45, ..B });
            k.tube(&[f.at(51., 24.), f.at(49.5, 34.5)], 0.28, white, 8, None); k.tube(&[f.at(49.5, 34.2), f.at(27., 27.4)], 0.07, metal, 8, None); k.tube(&[f.at(49.5, 34.2), f.at(55.5, 16.)], 0.07, metal, 8, None);
            const N: usize = 8; let g: Vec<Vec<V3>> = (0..=N).map(|i| { let x = i as f64 / N as f64; (0..=N).map(|j| { let y = j as f64 / N as f64; f.p.lerp(f2.p, x).mad(f.r, lerp(52., 24.6, y)).mad(f.u, lerp(24.8, 27.9, y) + (x * PI).sin() * lerp(1.0, 2.5, y)) }).collect() }).collect();
            let id: Vec<Vec<u32>> = (0..=N).map(|i| (0..=N).map(|j| { let mut n = (g[i][(j + 1).min(N)] - g[i][j.saturating_sub(1)]).cross(g[(i + 1).min(N)][j] - g[i.saturating_sub(1)][j]).norm(); if n.y < 0. { n = -n; } k.vert(g[i][j], n, i as f64 / N as f64, j as f64 / N as f64, mat(m::FABRIC)) }).collect()).collect(); for i in 0..N { for j in 0..N { k.i.extend([id[i][j], id[i + 1][j], id[i + 1][j + 1], id[i][j], id[i + 1][j + 1], id[i][j + 1]]); } }
            k.panel(f.at(26.62, 0.5).lerp(f2.at(26.62, 0.5), 0.5), (f2.p - f.p) * -0.5, f.u * 0.7, col(m::PRINT, (b * 3 % 8) as f64, 1., 0.), UV); k.beam(f.at(24.4, 27.6), f2.at(24.4, 27.6), 0.16, 0.2, lamp(lc::WARM, 0.5), B);
        }
        // ---- the quay itself, with its lanterns, terminal and tower
        let kq = y.kit(); let st: Vec<Spot> = (0..27).map(|i| road.flat(46. + i as f64 * 20.)).collect(); let on = |f: &Spot, u: f64, y: f64| v3(f.p.x, y, f.p.z).mad(f.r, u); let deck: Vec<Vec<V3>> = st.iter().map(|f| [[-74., 2.6], [-74., 5.6], [-73.4, 6.2], [77.4, 6.2], [78., 5.6], [78., 2.6]].map(|[u, y]| on(f, u, y)).to_vec()).collect(); y[kq].sweep(&deck, conc, HARD);
        for (i, f) in st.iter().enumerate() {
            let q = |u: f64, h: f64| on(f, u, h); for u in [-72., -52., 56., 76.] { y[kq].tube(&[q(u, 3.), q(u, -5.)], 0.9, conc, 10, None); if f64::abs(u) > 60. { let p = q(u, 0.); y.foam.push([p.x, p.z, 1.4, 0.8]); } } let k = &mut y[kq];
            for u in [-71.5, 75.5] { k.tube(&[q(u, 6.2), q(u, 12.6)], 0.13, steel, 8, Some(&[0.17, 0.09])); k.lathe(q(u, 12.5), &[[0.05, 0.], [0.34, 0.12], [0.52, 0.5], [0.52, 0.9], [0.34, 1.28], [0.06, 1.38]], lamp(lc::WARM, 0.75), 12, None); k.lathe(q(u, 13.8), &[[0.62, 0.], [0.5, 0.1], [0.05, 0.3]], steel, 12, None); }
            if i % 2 == 0 { if i > 1 { for e in [-1., 1.] { k.beam(road.f(46. + i as f64 * 20.).at(e * 8., -3.4), q(e * 8., 6.), 2.2, 2.6, conc, Beam { ch: 0.25, ..B }); } } for e in [-1., 1.] { k.block(q(if e > 0. { 77.9 } else { -73.9 }, 3.9), v3(0.5, 0., 0.), v3(0., 3., 0.), v3(0., 0., 0.9), steel, 0.06); } }
        }
        // terminal: glass storeys between white slabs
        let k = &mut y[kq];
        for fl in 0..6 {
            let q = fl as f64; let (y, a, b, u0, u1) = (6.2 + q * 4.4, 208. + q * 5., 432. - q * 9., -30.5 - q * 0.4, -58. + q * 1.6); const N: usize = 11; let at = |i: usize| lerp(a, b, i as f64 / N as f64);
            let rg: Vec<Vec<V3>> = (0..=N).map(|i| { let f = road.flat(at(i)); vec![on(&f, u0, y), on(&f, u0, y + 4.1), on(&f, u1, y + 4.1), on(&f, u1, y)] }).collect(); let sl: Vec<Vec<V3>> = (0..=N).map(|i| { let f = road.flat(at(i) + if i == 0 { -4. } else if i == N { 4. } else { 0. }); [[u0 + 2.6, 4.05], [u0 + 3.1, 4.25], [u0 + 3.1, 4.5], [u1 - 2.4, 4.5], [u1 - 2.4, 4.05]].map(|[u, h]| on(&f, u, y + h)).to_vec() }).collect(); k.sweep(&rg, glass(40 + fl), HARD); k.sweep(&sl, white, HARD);
            if fl == 5 { let ra: Vec<Spot> = (0..=90).map(|i| road.flat(lerp(a + 1., b - 1., i as f64 / 90.))).collect(); let u = u0 + 2.75; for (i, f) in ra.iter().enumerate() { if let Some(n) = ra.get(i + 1) { k.quad([on(f, u, y + 4.58), on(n, u, y + 4.58), on(n, u, y + 5.46), on(f, u, y + 5.46)], glass(69), UV, None); } k.beam(on(f, u, y + 4.5), on(f, u, y + 5.56), 0.05, 0.07, steel, B); } let p: Vec<V3> = ra.iter().map(|f| on(f, u, y + 5.56)).collect(); k.tube(&p, 0.035, metal, 6, None); }
        }
        // what stands on its roof: solar rows, plant, cooling, a skylight and a landing pad; on the terraces at both ends hedges and parasols
        {
            let top = 6.2 + 5. * 4.4 + 4.5; let at = |s: f64, u: f64, h: f64| on(&road.flat(s), u, top + h); let cells = col(16, 1., 1., 0.); let hedge = col(14, 0., 1., 0.4); let cloth = mat(m::FABRIC);
            let edge: Vec<Vec<V3>> = (0..=10).map(|i| { let s = lerp(229.6, 390.4, i as f64 / 10.); [[-51.7, 0.], [-51.7, 1.], [-52.2, 1.], [-52.2, 0.]].map(|[u, h]| at(s, u, h)).to_vec() }).collect(); k.sweep(&edge, white, HARD);
            for i in 0..16 { let s = 238. + i as f64 * 5.; for (u0, u1) in [(-33.4, -40.4), (-41.8, -48.8)] { let (a, b, c, d) = (at(s, u0, 0.45), at(s, u1, 0.45), at(s + 3.1, u1, 1.65), at(s + 3.1, u0, 1.65)); k.quad([a, b, c, d], cells, [0., 0., 7., 0., 7., 3.3, 0., 3.3], None); k.quad([d, c, b, a].map(|p| p.mad(UP, -0.08)), steel, UV, None); for u in [u0 - 0.5, u1 + 0.5] { k.beam(at(s + 2.7, u, 0.), at(s + 2.7, u, 1.5), 0.12, 0.12, metal, B); } } }
            for (s, u, x, z, h, c) in [(326., -45., 7., 9., 3.4, white), (326., -36.4, 4.6, 5., 2.5, conc), (341., -47.6, 5., 6., 4.6, conc)] { let f = road.flat(s); let p = at(s, u, h / 2.); k.block(p, f.r * x, UP * h, f.t * z, c, 0.12); k.block(p.mad(UP, h / 2. + 0.12), f.r * (x + 0.5), UP * 0.24, f.t * (z + 0.5), white, 0.05); for q in 0..6 { k.block(p.mad(f.r, x / 2. + 0.03).mad(UP, -0.5 + q as f64 * 0.24), f.r * 0.08, UP * 0.12, f.t * (z * 0.6), steel, 0.01); } }
            for i in 0..8 { let (s, u) = (333.4 + (i / 4) as f64 * 3.4, -34. - (i % 4) as f64 * 3.2); let f = road.flat(s); k.block(at(s, u, 0.85), f.r * 2.5, UP * 1.5, f.t * 2.6, metal, 0.08); k.lathe(at(s, u, 1.6), &[[1.05, 0.], [1.05, 0.42], [0.9, 0.42], [0.9, 0.1], [0.05, 0.1]], steel, 14, None); }
            for u in [-50.2, -50.9] { let p: Vec<V3> = (0..=12).map(|i| at(lerp(240., 338., i as f64 / 12.), u, 0.45)).collect(); k.tube(&p, 0.24, metal, 8, None); }
            { let r = |u: f64, h: f64| [345., 358.].map(|s| at(s, u, h)); let (l, t, e) = (r(-34., 0.5), r(-38.5, 2.2), r(-43., 0.5)); for (p, q) in [(l, t), (t, e)] { k.quad([p[0], q[0], q[1], p[1]], glass(47), UV, None); k.quad([p[1], q[1], q[0], p[0]], glass(47), UV, None); } for i in 0..=6 { let w = i as f64 / 6.; let m = |p: [V3; 2]| p[0].lerp(p[1], w); k.beam(m(l), m(t), 0.14, 0.14, white, B); k.beam(m(t), m(e), 0.14, 0.14, white, B); } }
            let c = at(375., -41., 0.); k.lathe(c, &[[9.4, 0.], [9.9, 0.7], [9.9, 0.95], [9.4, 1.], [0.05, 1.]], steel, 40, None); k.lathe(c, &[[8.5, 1.02], [8.5, 1.05], [7.9, 1.05], [7.9, 1.02]], orange, 40, None); { let f = road.flat(375.); for q in [-1., 1.] { k.block(c.mad(f.r, q * 1.9).mad(UP, 1.04), f.r * 0.8, UP * 0.05, f.t * 6., white, 0.01); } k.block(c.mad(UP, 1.04), f.r * 3., UP * 0.05, f.t * 0.8, white, 0.01); for i in 0..10 { let (y, x) = (i as f64 / 10. * TAU).sin_cos(); k.lathe(c + f.r * (x * 9.2) + f.t * (y * 9.2) + UP * 1., &[[0.14, 0.], [0.14, 0.16], [0.02, 0.2]], lamp(lc::TEAL, 0.5), 6, None); } }
            for (s, h) in [(320., 9.), (362., 12.)] { k.tube(&[at(s, -50., 0.), at(s, -50., h)], 0.09, steel, 6, Some(&[0.14, 0.04])); for q in [0.55, 0.8] { let f = road.flat(s); k.beam(at(s, -50., h * q).mad(f.r, -0.9), at(s, -50., h * q).mad(f.r, 0.9), 0.05, 0.05, steel, B); } }
            for fl in 0..5 { let q = fl as f64; let (y, u0, u1) = (6.2 + q * 4.4 + 4.5, -30.5 - q * 0.4, -58. + q * 1.6); for (s, rim, wide) in [(206.6 + q * 5., 204.9 + q * 5., 5.), (431.6 - q * 9., 435. - q * 9., 9.)] {
                let f = road.flat(rim); let mid = on(&f, (u0 + u1) / 2., y); let len = (u0 - u1) * 0.94; k.block(mid.mad(UP, 0.3), f.r * len, UP * 0.6, f.t * 0.9, conc, 0.06); k.block(mid.mad(UP, 0.95), f.r * (len - 0.3), UP * 0.8, f.t * 0.75, hedge, 0.2);
                for i in 0..5 { let u = lerp(u0 - 3., u1 + 3., i as f64 / 4.); let p = on(&road.flat(s), u, y); k.tube(&[p, p.mad(UP, 2.7)], 0.05, metal, 5, None); k.lathe(p, &[[1.6, 2.15], [0.8, 2.52], [0.05, 2.75]], if (i + fl) % 3 == 0 { orange } else { cloth }, 8, None); if wide > 6. { let g = road.flat(s); for e in [-1., 1.] { k.block(p.mad(g.r, e * 1.1).mad(UP, 0.3), g.r * 0.7, UP * 0.18, g.t * 1.9, white, 0.04); } } }
            } }
        }
        let c = on(&road.flat(506.), -46., 6.); k.lathe(c, &[[6.5, 0.], [4.6, 8.], [3.3, 22.], [2.9, 40.], [3.4, 50.], [5.2, 53.]], conc, 24, None); k.lathe(c, &[[5.2, 53.], [11.5, 56.2], [12.3, 57.2], [12.3, 57.6]], white, 40, None); k.lathe(c, &[[11.4, 57.6], [12.8, 62.4]], glass(61), 40, None); k.lathe(c, &[[13.4, 62.4], [13.6, 63.], [12.6, 63.9], [8., 65.2], [2., 66.]], white, 40, None);
        k.lathe(c, &[[13.45, 62.62], [13.62, 62.72], [13.62, 62.86], [13.45, 62.96]], lamp(lc::TEAL, 0.6), 40, None); k.tube(&[c.mad(UP, 65.5), c.mad(UP, 88.)], 0.3, white, 8, Some(&[0.42, 0.10])); k.lathe(c.mad(UP, 88.), &[[0.05, 0.], [0.3, 0.2], [0.3, 0.6], [0.05, 0.8]], lamp(lc::RED, 1.), 8, None);
        // ---- corkscrew cage
        let k = y.kit(); let mut tie: [Vec<V3>; 4] = Default::default();
        for i in 0..=22 {
            let s = lerp(track.corkscrew[0] - 22., track.corkscrew[1] + 22., i as f64 / 22.); let f = road.f(s); let (r, c, g) = (f.hw + 6.4, f.at(0., 1.5), road.flat(s)); let big = i % 2 == 0; const N: usize = 56; let at = |an: f64, rr: f64, l: f64| c.mad(g.r, an.cos() * rr).mad(UP, an.sin() * rr).mad(f.t, l); let an = |j: usize| j as f64 / N as f64 * TAU; let (w, d) = if big { (0.8, 1.0) } else { (0.45, 0.6) };
            let rg: Vec<Vec<V3>> = (0..=N).map(|j| { let a = an(j); vec![at(a, r - d, -w), at(a, r - d, w), at(a, r - d * 0.5, w * 1.35), at(a, r + d * 0.6, w), at(a, r + d * 0.6, -w), at(a, r - d * 0.5, -w * 1.35)] }).collect(); y[k].sweep(&rg, white, HOOP); let d = d + 0.02; let lr: Vec<Vec<V3>> = (0..=N).map(|j| { let a = an(j); vec![at(a, r - d, -0.16), at(a, r - d, 0.16), at(a, r - d - 0.07, 0.16), at(a, r - d - 0.07, -0.16)] }).collect(); y[k].sweep(&lr, if big { lamp(lc::WHITE, 0.42) } else { lamp(lc::TEAL, 0.5) }, HOOP);
            for (q, t) in tie.iter_mut().enumerate() { t.push(at(PI / 4. + q as f64 * PI / 2., r + 0.7, 0.)); } if big { let lo = at(-PI / 2., r + 0.4, 0.); for e in [-1., 1.] { let (top, bt) = (at(-PI / 2. + e * 0.38, r + 0.3, 0.), v3(lo.x, -7., lo.z).mad(g.r, e * 11.)); y[k].tube(&[top, top.lerp(bt, 0.5), bt], 1.3, conc, 12, Some(&[1.1, 1.5, 2.3])); y.foam.push([bt.x, bt.z, 2.6, 0.8]); } }
        }
        for t in &tie { y[k].tube(t, 0.34, white, 8, None); }
        // ---- hoops that carry the glass of the tube, outside it; a lamp thread on every other one
        let mut k = y.kit();
        for (i, s) in along(tb[0] + 36., tb[3] - 24., 24.).enumerate() {
            if i % 16 == 15 { k = y.kit(); } let hw = hw(s); let n = round(lerp(16., 60., track.curl(s))) as usize; let big = i % 4 == 0; if big { y.hoops.push(s); } let (w, d0, d1) = if big { (0.42, -0.16, -1.15) } else { (0.20, -0.16, -0.62) }; let sp: Vec<Spot> = (0..=n).map(|j| road.fu(s, lerp(-hw - 0.2, hw + 0.2, j as f64 / n as f64))).collect(); let ring = |q: [[f64; 2]; 4]| -> Vec<Vec<V3>> { sp.iter().map(|f| q.map(|[a, h]| f.on(0., h, a)).to_vec()).collect() };
            y[k].sweep(&ring([[-w, d0], [w, d0], [w * 1.2, d1], [-w * 1.2, d1]]), col(m::WHITE, 0., 0.9, 0.), HOOP); if big { y[k].sweep(&ring([[-0.09, d0 + 0.06], [0.09, d0 + 0.06], [0.09, d0 - 0.02], [-0.09, d0 - 0.02]]), lamp(lc::WHITE, 0.05), HOOP); }
        }
        // collar where hull turns to glass, at both ends
        for s in [tb[0] + 1., tb[3] - 1.] { let hw = hw(s); let rg: Vec<Vec<V3>> = (0..=24).map(|j| { let f = road.fu(s, lerp(-hw - 1.4, hw + 1.4, j as f64 / 24.)); [[-1.6, -0.25], [1.6, -0.25], [1.9, -4.4], [-1.9, -4.4]].map(|[a, h]| f.on(0., h, a)).to_vec() }).collect(); y[k].sweep(&rg, white, HARD); }
        // ---- the Halo: the loop hangs from a wheel of cables; two legs carry the hub down between the way in and the way out
        let k = y.kit(); let k = &mut y[k]; let [a, b] = lq; let tp = road.f((a + b) / 2.); let cn = tp.at(0., 74.); let x = v3(tp.r.x, 0., tp.r.z).norm(); let fw = UP.cross(x).norm(); let ax = Some([fw, x, UP]); const RG: f64 = 15.; let rim = |an: f64, r: f64, l: f64| cn.mad(fw, an.cos() * r).mad(UP, an.sin() * r).mad(x, l);
        k.lathe(cn, &[[0.05, -9.4], [2.2, -9.2], [2.9, -8.2], [2.9, -5.4], [3.7, -4.6], [3.7, 4.6], [2.9, 5.4], [2.9, 8.2], [2.2, 9.2], [0.05, 9.4]], white, 32, ax);
        for e in [-1., 1.] {
            k.lathe(cn.mad(x, e * 9.45), &[[2.0, -0.05 * e], [1.9, 0.06 * e], [0.02, 0.06 * e]], lamp(lc::WARM, 0.35), 28, ax); let ring = |q: [[f64; 2]; 4]| -> Vec<Vec<V3>> { (0..=72).map(|i| q.map(|[r, l]| rim(i as f64 / 72. * TAU, r, e * 7. + l)).to_vec()).collect() };
            k.sweep(&ring([[RG - 0.7, -0.8], [RG + 0.7, -0.8], [RG + 0.7, 0.8], [RG - 0.7, 0.8]]), white, HOOP); k.sweep(&ring([[RG - 0.76, -0.22], [RG - 0.76, 0.22], [RG - 0.70, 0.22], [RG - 0.70, -0.22]]), lamp(lc::WHITE, 0.34), HOOP); for i in 0..10 { let an = i as f64 / 10. * TAU + 0.3; k.beam(rim(an, 2.6, e * 7.), rim(an, RG, e * 7.), 0.7, 0.5, white, Beam { up: x, ..B }); }
        }
        // cables from each rim to the rail on its side of the road
        let k = y.kit(); let k = &mut y[k]; for s in along(a + 92., b - 90., 13.5) { for e in [-1., 1.] { let p = road.fu(s, e * hw(s)).at(e * 0.9, 1.0); let d = p - cn; let d = d.mad(x, -d.dot(x)).norm(); k.tube(&[p, cn.mad(x, e * 7.).mad(d, RG + 0.4)], 0.085, metal, 5, None); cube(k, p, 0.55, steel); } }
        // legs: slim inverted V in the plane of the wheel, feet in the sea
        let k = y.kit(); let foot = |e: f64| v3(cn.x, -7., cn.z).mad(fw, e * 47.);
        for e in [-1., 1.] { let bt = foot(e); y[k].sweep(&[0., 0.2, 0.4, 0.6, 0.8, 1.].map(|q| leg(cn.lerp(bt, q), x, fw, lerp(1.7, 2.3, q), lerp(1.9, 4.2, q), 16)), white, SMOOTH); let wl = cn.lerp(bt, cn.y / (cn.y + 7.)); y[k].block(v3(wl.x, -1., wl.z), x * 10., v3(0., 7., 0.), fw * 17., conc, 0.12); y.foam.push([wl.x, wl.z, 8., 1.2]); for q in [0.22, 0.42, 0.62] { cube(&mut y[k], cn.lerp(bt, q).mad(fw, e * (lerp(1.9, 4.2, q) + 0.1)), 1.2, lamp(lc::RED, 0.7)); } }
        y[k].beam(cn.lerp(foot(1.), 0.60), cn.lerp(foot(-1.), 0.60), 2.0, 2.6, white, Beam { ch: 0.2, ..B });
        // a spine truss on the back of the road, the way a roller-coaster carries its track
        let mut k = y.kit(); let n = round((b - a - 90.) / 12.) as usize; let (mut sp, mut l2): (Vec<V3>, [Vec<V3>; 2]) = (vec![], Default::default());
        for i in 0..=n {
            let t = i as f64 / n as f64; let f = road.f(lerp(a + 45., b - 45., t)); let dp = -4.2 - 5.2 * (PI * t).sin().max(0.).sqrt(); if i == round(n as f64 / 2.) as usize { k = y.kit(); } let k = &mut y[k]; sp.push(f.at(0., dp)); for (e, l) in [-1., 1.].into_iter().zip(&mut l2) { l.push(f.at(e * f.hw * 0.74, -2.7)); }
            if i > 0 { for l in &l2 { k.tube(&[sp[i - 1], l[i]], 0.26, white, 6, None); k.tube(&[l[i - 1], sp[i]], 0.26, white, 6, None); } } k.tube(&[l2[0][i], l2[1][i]], 0.30, white, 6, None); k.block(f.at(0., dp - 0.95), f.r * 0.7, f.u * 0.3, f.t * 0.7, lamp(if i & 1 == 1 { lc::AMBER } else { lc::WHITE }, 0.6), 0.06);
        }
        let k = y.kit(); y[k].tube(&sp, 0.85, orange, 12, None); for l in &l2 { y[k].tube(l, 0.34, white, 8, None); }
        // ---- tunnel ribs: lamps sit exactly where the deck shader expects their light
        let k = y.kit(); let k = &mut y[k]; let [t0, t1] = cave;
        for s in along(t0, t1 + 4., 24.) {
            let f = road.f(s); const N: usize = 28; let (a, b) = (road.fu(s, -f.hw).at(-1.7, 0.5), road.fu(s, f.hw).at(1.7, 0.5)); let (mid, ax) = ((a + b) * 0.5, (b - a) * 0.5); let mut up = ax.cross(f.t).norm(); if up.dot(f.u) < 0. { up = -up; } let sec = |o: V3, y: V3, w: f64, d: f64| [[-w, -d], [w, -d], [w * 1.1, d], [-w * 1.1, d]].map(|[a, b]| o.mad(f.t, a).mad(y, b)).to_vec();
            let pts: Vec<V3> = (0..=N).map(|i| { let (sn, cx) = (PI * (1. - i as f64 / N as f64)).sin_cos(); mid.mad(ax, cx.signum() * cx.abs().powf(0.62)).mad(up, sn.max(0.).powf(0.62) * 13.6) }).collect(); let o = mid.mad(up, 3.);
            let (rg, lr): (Vec<_>, Vec<_>) = pts.iter().enumerate().map(|(i, p)| { let mut y = f.t.cross(pts[(i + 1).min(N)] - pts[i.saturating_sub(1)]).norm(); if y.dot(*p - o) < 0. { y = -y; } (sec(*p, y, 0.5, 0.42), sec(p.mad(y, -0.46), y, 0.17, 0.05)) }).unzip(); k.sweep(&rg, col(m::STEEL, 0., 0.8, 0.), HARD); k.sweep(&lr[3..lr.len() - 3], lamp(lc::WARM, 0.62), HARD);
        }
        for e in [-1., 1.] { for h in [2.2, 2.6, 3.05] { let p: Vec<V3> = along(t0 - 6., t1 + 6., 8.).map(|s| road.fu(s, e * hw(s)).at(e * 1.75, h + 0.12 * (s * 0.26).sin().powi(2))).collect(); k.tube(&p, if h > 3. { 0.10 } else { 0.07 }, col(m::STEEL, 0., 0.7, 0.), 6, None); } }
        // ---- launch ramp markers at the leap
        let k = y.kit(); let k = &mut y[k]; for (s, lean) in [(track.gap[0] - 4., 5.), (track.gap[1] + 4., -5.)] { for e in [-1., 1.] { let g = road.fu(s, e * hw(s)); let (a, b) = (g.at(e * 1.4, 0.8), g.on(e * 4.2, 13.5, lean)); k.beam(a, b, 1.5, 0.6, orange, Beam { up: g.r, s1: 0.35, ..B }); k.beam(a.mad(g.t, -0.8), b.mad(g.t, -0.3), 0.12, 0.12, lamp(lc::AMBER, 0.8), Beam { up: g.r, ..B }); } }
        let land = city::build(g, group, y, city.0, city.1, city.2);
        // ---- boats
        let k = y.kit(); let low: Vec<V3> = along(0., l, 14.).map(|s| track.frame(s).p).filter(|p| p.y < 260.).collect(); let clear = |x: f64, z: f64| !low.iter().any(|p| (p.x - x).hypot(p.z - z) < 48.);
        for q in [[330., 760., 0.5, 1.2], [60., 1180., 1.9, 1.5], [-40., 640., 2.6, 1.0], [260., 1420., 0.9, 1.3], [-420., 1500., 1.4, 1.2], [860., 1300., 0.2, 1.4], [-700., 900., 1.1, 1.1], [820., 760., 2.2, 1.0]] { if clear(q[0], q[1]) { yacht(y, k, q); } }
        for q in [[180., 980., 0.7, 1.2, 1.], [-120., 1000., 2.1, 1.1, 2.], [380., 1160., 1.3, 1.0, 1.], [-560., 620., 0.4, 1.25, 2.], [30., 300., 1.6, 1.0, 2.], [760., 1500., 2.7, 1.1, 1.], [-880., 1750., 0.6, 1.2, 2.]] { if clear(q[0], q[1]) { junk(y, k, q); } }
        for q in [[-60., -1290., 0.15, 1.], [40., -1330., 0.05, 1.3], [150., -1300., -0.1, 0.9], [260., -1380., 0.2, 1.5], [-160., -1400., 0.3, 1.1], [380., -1330., 2.9, 0.9], [470., -1250., 2.2, 1.0]] { yacht(y, k, q); }
        for q in [[770., -960., 0.8, 1.2, 1.], [820., -420., 1.4, 1., 2.], [140., -300., 0.4, 1.1, 1.], [-180., -120., 2.4, 1.25, 2.], [250., 250., 1.0, 1.05, 1.], [-760., -160., 1.9, 1.2, 1.], [-60., 420., 0.2, 1.1, 2.], [-830., -700., 1.2, 1.0, 2.], [40., -860., 0.5, 1.15, 1.]] { junk(y, k, q); } for q in [[-120., -640., 1.0, 1.4], [-700., 260., 2.0, 1.2], [90., 560., 0.3, 1.1], [860., 120., 1.3, 1.6]] { yacht(y, k, q); }
        ladder::build(y, road); y.hoops.sort_by(f64::total_cmp); lagoon::build(y, track, bed, palms);
        // ---- airships
        for (c, d) in [(v3(330., 190., -900.), v3(0.96, 0., 0.28)), (v3(-20., 214., 640.), v3(-0.30, 0., -0.95))] {
            let k = y.kit(); let k = &mut y[k]; let d = d.norm(); let x = v3(-d.z, 0., d.x); let pr: Vec<[f64; 2]> = (0..=28).map(|i| { let t = i as f64 / 28.; [(t * PI).sin().max(0.).powf(0.72) * 11. * (1. - 0.25 * t * t) + 0.02, (t - 0.42) * 86.] }).collect(); k.lathe(c, &pr, col(m::WHITE, 1., 1., 0.), 28, Some([x, d, UP]));
            for i in 0..4 { let (sn, cs) = (PI / 4. + i as f64 * PI / 2.).sin_cos(); let n = (x * cs).mad(UP, sn); let th = n.cross(d) * 0.25; let fin = |th: V3| [[28., 5.], [46., 3.], [48., 14.], [37., 14.]].map(|[l, h]| c.mad(d, l).mad(n, h) + th).to_vec(); k.sweep(&[fin(th), fin(-th)], orange, HARD); }
            k.beam(c.mad(d, -12.).mad(UP, -11.4), c.mad(d, 6.).mad(UP, -11.6), 3.2, 2.8, glass(45), Beam { ch: 0.3, ..B }); for e in [-1., 1.] { k.panel(c.mad(d, -2.).mad(x, e * 10.9), d * (e * 15.), v3(0., 3.4, 0.), mat(m::PRINT), UV); }
        }
        // ---- material. What the start lamps show is said by the game: `uLights`, how many of the five are lit and whether they are green
        let title = title(g).await; let mat = g.mat("structs"); g.pic(mat, "tConc", t.conc_d); g.pic(mat, "tConcN", t.conc_n); g.pic(mat, "tTitle", title); g.put(SH, "uLights", &[0., 0.]);
        for (i, (k, part)) in std::mem::take(&mut y.kits).into_iter().enumerate() {
            if k.count == 0 { continue; } let (up, name, layers) = match part { Part::Shore => (group, "struct", layer::STATIC | layer::LOW), Part::Tall => (tall, "struct", layer::STATIC), Part::Town => (group, "town", layer::LOW) }; let n = k.mesh(g, up, mat, &format!("{name}{i}")); g.style(n).layers = layer::MAIN | layer::REFLECT | layers; if part != Part::Town { pipe.caster(g, n, None, false); }
        }
        g.style(land.node).layers = layer::MAIN | layer::REFLECT | layer::LOW; g.style(wall.node).layers |= layer::LOW;
        // ---- gulls
        let mut rng = Mulberry::new(41); let mut r = || rng.next(); let (mut gi, mut gj) = (vec![], vec![]); let fl = [[430., 70., 1700.], [-250., 120., 1300.], [-430., 150., 330.], [300., 60., -1000.], [620., 95., -350.], [120., 60., 1020.], [-420., 120., 800.], [-520., 70., -300.], [-300., 60., -1230.]];
        for i in 0..160 { let c = fl[i % fl.len()]; gi.extend([c[0] + (r() - 0.5) * 90., c[1] + (r() - 0.5) * 50., c[2] + (r() - 0.5) * 90., r()].map(|x| x as f32)); gj.extend([22. + r() * 70., (0.10 + r() * 0.16) * if r() < 0.5 { -1. } else { 1. }, r() * 6.28, 0.8 + r() * 0.5].map(|x| x as f32)); }
        let geo = g.geo(Shape::new().f("position", 3, &[0., 0., -0.28, -0.62, 0., -0.10, -0.55, 0., 0.16, 0., 0., 0.22, -1.35, 0., 0.20, 0.62, 0., -0.10, 0.55, 0., 0.16, 1.35, 0., 0.20, 0., 0.05, -0.45, 0.06, 0., 0.1, -0.06, 0., 0.1, 0., 0.02, 0.52]).index(vec![0, 1, 2, 0, 2, 3, 1, 4, 2, 0, 6, 5, 0, 3, 6, 5, 6, 7, 8, 9, 10, 9, 11, 10]).inst("iP", 4, &gi).inst("iQ", 4, &gj)); let gm = g.mat("gulls"); let n = g.mesh(group, geo, gm); let d = g.style(n); d.cull = false; d.name = "gulls".into(); d.layers = layer::MAIN | layer::LOW;
        Structs { group, tall, foam: yard.foam, hoops: yard.hoops, wall, land }
    }
}
/// what the big board at the start says, set in the game's own type
async fn title(g: &mut Gfx) -> Tex {
    let c = canvas(1024, 160); let x = call1(&c, "getContext", &"2d".into()); let doc: JsValue = web_sys::window().unwrap().document().unwrap().into(); let _ = wait(call1(&get(&doc, "fonts"), "load", &"700 100px \"Saira X\"".into())).await; set(&x, "fillStyle", &"#04090c".into()); let _ = js_sys::Reflect::apply(&get(&x, "fillRect").unchecked_into::<js_sys::Function>(), &x, &ja![0, 0, 1024, 160]); set(&x, "textBaseline", &"middle".into());
    // as large as it fits into w pixels
    for (s, color, at, y, w, px, gap) in [("OVERTIDE", "#fff", 28., 86., 540., 150., 10), ("SALTGLASS", "#ffb35c", 606., 47., 396., 80., 8), ("STRAIT", "#ffb35c", 606., 119., 396., 80., 8)] {
        set(&x, "fillStyle", &color.into()); set(&x, "letterSpacing", &format!("{gap}px").into()); let mut z = px; loop { set(&x, "font", &format!("700 {z}px \"Saira X\"").into()); z -= 2.; if z <= 12. || num(&call1(&x, "measureText", &s.into()), "width") <= w { break; } } call3(&x, "fillText", &s.into(), &JsValue::from(at), &JsValue::from(y));
    }
    let t = g.gpu.later(TexDesc::new(1024, 160, Fmt::Rgba8, Samp::EDGE.aniso(8)).mips()); g.gpu.picture(t, &c, 0); t
}
