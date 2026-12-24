//! The circuit as a queryable surface. Everything (physics, AI, meshes, camera) asks this module where the road is, so nothing can disagree about it.
//!
//! Track space: s = metres along the lap, u = metres to the right of centre (measured along the surface), h = metres above the surface.
use crate::json::J;
use m3::js::{atan2, cos, hypot2, round, sin};
use m3::{V3, sat, sign, v3};

const NO: f64 = -1e9;
/// centreline (frame), a place on the road (surface) or the lane a craft rides (ride): point, forward, up, right, and the road's half-width, cup and plan curvature there
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame { pub p: V3, pub t: V3, pub u: V3, pub r: V3, /** ride() only, see there */ pub n0: V3, pub hw: f64, pub cup: f64, pub k: f64, pub m: f64, pub kn: f64 }
impl Default for Frame { fn default() -> Frame { Frame { p: m3::ZERO, t: v3(0., 0., 1.), u: m3::UP, r: v3(1., 0., 0.), n0: m3::UP, hw: 16., cup: 0., k: 0., m: 1., kn: 0. } } }
/// a point in track space
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place { pub s: f64, pub u: f64, pub h: f64 }
/// where the road breaks off, where it goes on, and the metres a second it takes to clear it
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap { pub a: f64, pub b: f64, pub v: f64 }
/// the Skyway: where it starts, its great turn, crest, top, the way over, the pull-out and its end
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky { pub a: f64, pub turn0: f64, pub turn1: f64, pub crest0: f64, pub top: f64, pub over0: f64, pub over1: f64, pub pull: f64, pub b: f64 }

#[derive(Clone, Debug)]
pub struct Track {
    pub name: String, pub world: String, pub length: f64, pub n: usize, pub step: f64, pub start: f64,
    pub gap: [f64; 2], pub gaps: Vec<Gap>, pub tunnel: [f64; 2], pub corkscrew: [f64; 2], pub loop_: [f64; 2], pub sections: Vec<(String, f64)>,
    /// s, u
    pub pads: Vec<[f64; 2]>,
    /// from, to, left edge, right edge
    pub charge: Vec<[f64; 4]>,
    /// where the road closes round into a full circle; outside says that one rides on the outside of it, not in it
    pub tube: [f64; 4], pub outside: bool, pub sea: [f64; 2], pub sea2: [f64; 2], pub sky: Sky,
    /// below this height one has fallen off
    pub floor: f64,
    pub marks: Vec<(String, f64)>,
    /// centre, forward, up, half-width, cup and plan curvature every `step` metres
    pub p: Vec<V3>, pub t: Vec<V3>, pub u: Vec<V3>, pub hw: Vec<f64>, pub cup: Vec<f64>, pub k: Vec<f64>,
}
/// smooth step of something already divided down to 0..1
fn ease(x: f64) -> f64 { let x = sat(x); x * x * (3. - 2. * x) }

impl Track {
    /// from the text of a track.json
    pub fn parse(text: &str) -> Result<Track, String> { Ok(Track::new(&J::parse(text)?)) }
    pub fn new(d: &J) -> Track {
        let two = |k: &str| d.opt(k).map_or([NO, NO], J::n); let gap: [f64; 2] = d["gap"].n(); let vs = |k: &str| d[k].arr().chunks_exact(3).map(|c| v3(c[0].f(), c[1].f(), c[2].f())).collect::<Vec<_>>(); let named = |j: &J| j.arr().iter().map(|e| (e[0].str().to_string(), e[1].f())).collect();
        let q = &d["sky"]; let at = |k: &str| q.opt(k).map_or(1e12, J::f); let (length, n) = (d["length"].f(), d["n"].u());
        Track {
            name: d["name"].str().into(), world: d.opt("world").map_or("saltglass", J::str).into(), length, n, step: length / n as f64, start: d["start"].f(), gap,
            gaps: d.opt("gaps").map_or(vec![Gap { a: gap[0], b: gap[1], v: 186. }], |g| g.arr().iter().map(|g| Gap { a: g[0].f(), b: g[1].f(), v: g[2].f() }).collect()),
            tunnel: two("tunnel"), corkscrew: two("corkscrew"), loop_: two("loop"), sections: named(&d["sections"]), pads: d["pads"].arr().iter().map(J::n).collect(), charge: d["charge"].arr().iter().map(J::n).collect(),
            tube: d.opt("tube").or(d.opt("pipe")).map_or([NO; 4], J::n), outside: d.opt("pipe").is_some(), sea: two("sea"), sea2: two("sea2"), sky: Sky { a: at("a"), turn0: at("turn0"), turn1: at("turn1"), crest0: at("crest0"), top: at("top"), over0: at("over0"), over1: at("over1"), pull: at("pull"), b: at("b") },
            floor: d.opt("floor").map_or(1.5, J::f), marks: d["marks"].fields().iter().map(|(k, v)| (k.clone(), v.f())).collect(), p: vs("pos"), t: vs("tan"), u: vs("up"), hw: d["hw"].nums(), cup: d["cup"].nums(), k: d["k"].nums(),
        }
    }
    pub fn mark(&self, k: &str) -> f64 { self.marks.iter().find(|m| m.0 == k).map_or(NO, |m| m.1) }
    pub fn wrap(&self, s: f64) -> f64 { let s = s % self.length; if s < 0. { s + self.length } else { s } }
    /// signed shortest distance a-b around the lap
    pub fn delta(&self, a: f64, b: f64) -> f64 { let l = self.length; let mut d = (a - b) % l; if d > l / 2. { d -= l; } if d < -l / 2. { d += l; } d }
    pub fn in_gap(&self, s: f64) -> bool { self.gaps.iter().any(|g| s > g.a && s < g.b) }
    /// the gap whose lip is nearest to s, looking both ways
    pub fn gap_by(&self, s: f64) -> Gap { let mut b = self.gaps[0]; for g in &self.gaps { if self.delta(g.a, s).abs() < self.delta(b.a, s).abs() { b = *g; } } b }
    /// the glass tube: past here the road has closed into a full circle, there are no rails, and u wraps round
    pub fn closed(&self, s: f64) -> bool { s > self.tube[1] && s < self.tube[2] }
    /// how far the road has curled up into the tube, 0 flat .. 1 closed
    pub fn curl(&self, s: f64) -> f64 { let q = &self.tube; if s <= q[0] || s >= q[3] { return 0.; } let x = s / self.step; let i = x.floor() as usize % self.n; let (t, j) = (x - i as f64, (i + 1) % self.n); f64::min(1., (self.hw[i] * (1. - t) + self.hw[j] * t) * (self.cup[i] * (1. - t) + self.cup[j] * t).abs() / m3::PI) }
    /// the half-width of the asphalt, which in the tube is laid along its floor
    pub fn paved(&self, s: f64) -> f64 { let (q, hw) = (&self.tube, self.frame_hw(s)); if s <= q[0] || s >= q[3] { return hw; } if self.outside { return hw.min(16.); } hw.min(15. + 2. * sat((s - q[1]) / (q[2] - q[1]))) }
    /// the two samples s lies between, and how far along
    fn cell(&self, s: f64) -> (usize, usize, f64) { let x = self.wrap(s) / self.step; let f = x.floor(); let i = f as usize % self.n; (i, if i + 1 == self.n { 0 } else { i + 1 }, x - f) }
    pub fn frame_hw(&self, s: f64) -> f64 { let (i, j, t) = self.cell(s); self.hw[i] * (1. - t) + self.hw[j] * t }
    /// plan curvature of the centreline, + turns left
    pub fn curv(&self, s: f64) -> f64 { let (i, j, t) = self.cell(s); self.k[i] * (1. - t) + self.k[j] * t }
    /// how steeply the road falls (+) or climbs (-) where that is steep enough to matter: 0 on every ordinary slope, 1 straight down
    pub fn steep(&self, t: V3) -> f64 { let g = -t.y; let x = f64::min(1., f64::max(0., (g.abs() - 0.42) / 0.5)); sign(g) * x * x * (3. - 2. * x) }
    /// below the waterline: in the glass of the Undertow, or in the open sea at the foot of the Fall
    pub fn under(&self, s: f64) -> bool { s > self.sea[0] - 90. && s < self.sea[1] + 90. || self.plunge(s) }
    pub fn plunge(&self, s: f64) -> bool { s > self.sea2[0] - 90. && s < self.sea2[1] + 90. }
    /// the Skyway: the launch rail pulls from the foot of the ramp to the top of the great turn, then lets go. 0..1
    pub fn rail(&self, s: f64) -> f64 { let q = &self.sky; ease((s - q.a - 40.) / 420.) * (1. - ease((s - q.turn1 - 150.) / 620.)) }
    /// over the top there is no air to push against. 0..1
    pub fn thin(&self, s: f64) -> f64 { let q = &self.sky; ease((s - q.turn1 - 150.) / 620.) * (1. - ease((s - q.over0 - 300.) / 600.)) }
    pub fn aloft(&self, s: f64) -> bool { s > self.sky.a && s < self.sky.b }
    /// signed way across the road from b to a: in the tube, the short way round
    pub fn across(&self, a: f64, b: f64, s: f64) -> f64 { let mut d = a - b; if self.closed(s) { let w = self.hw[self.cell(s).0] * 2.; d -= round(d / w) * w; } d }
    pub fn in_tunnel(&self, s: f64) -> bool { s > self.tunnel[0] && s < self.tunnel[1] }
    /// which section s is in, counted from 0; its name is sections[i].0
    pub fn section(&self, s: f64) -> usize { self.sections.iter().rposition(|q| s >= q.1).unwrap_or(0) }
    pub fn section_at(&self, s: f64) -> &str { &self.sections[self.section(s)].0 }

    /// centreline frame at s. Cubic for position so the ride is free of 2 m facets.
    pub fn frame(&self, s: f64) -> Frame {
        let (i, j, t) = self.cell(s); let (h, t2) = (self.step, t * t); let t3 = t2 * t; let (a, b, c, d, w) = (2. * t3 - 3. * t2 + 1., (t3 - 2. * t2 + t) * h, -2. * t3 + 3. * t2, (t3 - t2) * h, 1. - t);
        let p = self.p[i] * a + self.t[i] * b + self.p[j] * c + self.t[j] * d; let mut f = self.t[i] * w + self.t[j] * t; let mut u = self.u[i] * w + self.u[j] * t;
        f *= 1. / f.len(); u -= f * f.dot(u); u *= 1. / u.len();
        Frame { p, t: f, u, r: f.cross(u), n0: m3::UP, hw: self.hw[i] * w + self.hw[j] * t, cup: self.cup[i] * w + self.cup[j] * t, k: self.k[i] * w + self.k[j] * t, m: 1., kn: 0. }
    }
    /// surface frame at (s,u): cross-section is an arc of curvature cup
    pub fn surface(&self, s: f64, u: f64) -> Frame {
        let mut o = self.frame(s); let c = o.cup; if c.abs() < 1e-5 { o.p += o.r * u; return o; }
        let a = u * c; let (sn, cs, r, v) = (sin(a), cos(a), o.r, o.u); o.p += r * sn / c + v * (1. - cs) / c; o.r = r * cs + v * sn; o.u = v * cs - r * sn; o
    }
    /// The road as a craft rides it at (s,u). Where the road twists, the lane beside the centreline climbs or dives while the centreline does not, so here t and u are the lane's own
    /// direction and normal. n0: normal across the road (project() measures h along it), m: metres of lane per metre of s, kn: how sharply the lane curves up (+) or falls away (-).
    pub fn ride(&self, s: f64, u: f64) -> Frame {
        let (mut da, mut db) = (4., 4.); for g in &self.gaps { if s <= g.a && s + db > g.a { db = f64::max(0.5, g.a - s); } if s >= g.b && s - da < g.b { da = f64::max(0.5, s - g.b); } }          // never feel across the lip of the leap
        let (a, b, mut o) = (self.surface(s - da, u).p, self.surface(s + db, u).p, self.surface(s, u)); o.n0 = o.u; let kn = (((b - o.p) / db - (o.p - a) / da) * 2. / (da + db)).dot(o.u);
        let mut t = (b - a) / (da + db); let m = t.len(); t = t / m; let mut n = o.u; n -= t * t.dot(n); n = n / n.len(); o.t = t; o.u = n; o.r = t.cross(n); o.m = m; o.kn = kn / (m * m); o
    }
    /// a world point in track space; hint keeps the search for s local
    pub fn project(&self, q: V3, hint: f64) -> Place {
        let mut s = hint; for _ in 0..4 {
            let f = self.frame(s); let d = q - f.p; let (along, lat) = (d.dot(f.t), d.dot(f.r));
            let ds = along / f64::max(0.35, 1. + f.k * lat); s += ds; if ds.abs() < 0.002 { break; }          // +k turns left, so the right side is the long way round
        }
        let f = self.frame(s); let d = q - f.p; let (a, b, c) = (d.dot(f.r), d.dot(f.u), f.cup); let s = self.wrap(s);
        if c.abs() < 1e-5 { Place { s, u: a, h: b } }
        else if c < 0. { let r = -1. / c; let q = r + b; Place { s, u: atan2(a, q) * r, h: hypot2(a, q) - r } }          // on the outside of a pipe the middle of the circle is below
        else { let r = 1. / c; let q = r - b; Place { s, u: atan2(a, q) * r, h: r - hypot2(a, q) } }
    }
}
