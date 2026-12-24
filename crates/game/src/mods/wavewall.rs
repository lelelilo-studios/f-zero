//! Where a grandstand would be there is a wall of the sea instead: a breaking wave a third of a kilometre long, skinned with eighteen thousand loose plates of
//! mother-of-pearl, each hung from its top edge and free to swing. The wind writes on it all day. Craft going by tear a wake through it, and a gannet, drawn
//! only by plates turned to show their gilded backs, flies along beside whoever comes past.
use super::kit::*;
use super::structs::{B, Road, Yard, lamp};
use crate::gfx::*;
use m3::*;
use sim::Race;
use std::f64::consts::TAU;

const ROWS: usize = 42;
const W: f64 = 0.84;
/// the wave in section: across the road and up, b from 0 at its foot to 1 at the lip
pub fn face(b: f64) -> (f64, f64) { let a = b * 1.72; (27.2 + 20.5 * a.sin(), 0.9 + 21.6 * (1. - a.cos()) / (1. - 1.72f64.cos())) }

/// the wall stands from s0 to s1. x: where along it the bird is, dir: which way it flies, beat: of its wings, open: how far it has unfolded, with: beside the player, or about its own business
pub struct WaveWall { pub node: Node, s0: f64, s1: f64, wake: [[f64; 2]; 6], near: Vec<usize>, x: f64, dir: f64, beat: f64, open: f64, with: bool, eye: [f64; 4] }
impl WaveWall {
    /// a rib every `bay` metres. The node hangs from `parent`
    pub fn new(g: &mut Gfx, parent: Node, road: &Road, y: &mut Yard, s0: f64, s1: f64, bay: f64) -> WaveWall {
        let n = ((s1 - s0) / W).floor() as usize; const N: usize = 200; let mut cum = vec![0.; N + 1]; for i in 1..=N { let (p, q) = (face((i - 1) as f64 / N as f64), face(i as f64 / N as f64)); cum[i] = cum[i - 1] + (q.0 - p.0).hypot(q.1 - p.1); }
        let len = cum[N]; let at = |l: f64| { let mut i = 0; while i < N - 1 && cum[i + 1] < l { i += 1; } (i as f64 + (l - cum[i]) / (cum[i + 1] - cum[i])) / N as f64 }; let h = len / ROWS as f64; let (mut p, mut a, mut d) = (vec![], vec![], vec![]); let mut seed = 7u64;
        for i in 0..n { let s = s0 + (i as f64 + 0.5) * W; let f = road.f(s); for j in 0..ROWS { let l1 = (j + 1) as f64 * h - 0.03; let ((u1, h1), (u0, h0)) = (face(at(l1)), face(at(l1 - h * 0.9))); let q = f.at(u1, h1); let dn = (f.at(u0, h0) - q).norm(); seed = seed * 16807 % 2147483647; p.extend(q.w(seed as f64 / 2147483647.).f32()); a.extend(f.t.w(s).f32()); d.extend(dn.w(l1 - h * 0.5).f32()); } }
        let shape = Shape::new().f("position", 3, &[-0.5, 0., 0., 0.5, 0., 0., 0.5, 1., 0., -0.5, 1., 0.]).f("normal", 3, &[0., 0., 1., 0., 0., 1., 0., 0., 1., 0., 0., 1.]).f("uv", 2, &[0., 0., 1., 0., 1., 1., 0., 1.]).index(vec![0, 1, 2, 0, 2, 3]).inst("iP", 4, &p).inst("iA", 4, &a).inst("iD", 4, &d);
        // the bones behind it: a rib every bay, a rail under every fifth row, a sea-dark membrane so that neither daylight nor black pinholes show between plates
        let deep = mat(m::DEEP); let mut k = y.kit(); let (mut s, mut i) = (s0, 0);
        while s <= s1 + 0.1 {
            if i % 7 == 6 { k = y.kit(); } let f = road.f(s);
            let rib: Vec<Vec<V3>> = (0..=14).map(|j| { let b = j as f64 / 14.; let ((u, h), (u2, h2), (u3, h3)) = (face(b), face((b + 0.01).min(1.)), face((b - 0.01).max(0.))); let l = (u2 - u3).hypot(h2 - h3); let (nu, nh) = ((h2 - h3) / l, -(u2 - u3) / l); let t = 0.45 + 1.1 * (1. - b); [[0.22, 0.35], [0.22, 0.35 + t], [-0.22, 0.35 + t], [-0.22, 0.35]].map(|[w, d]| f.on(u + nu * d, h + nh * d, w)).to_vec() }).collect(); y[k].sweep(&rib, deep, Sweep::default());
            if s + bay <= s1 + 0.1 {
                let f2 = road.f(s + bay); let sheet = [f, f2].map(|q| (0..15).map(|j| { let (u, h) = face(j as f64 / 14.); q.at(u + 0.42, h - 0.30) }).collect::<Vec<_>>()); y[k].sweep(&sheet, deep, Sweep { closed: false, cap: false, smooth: false });
                for b in [0.02, 0.35, 0.68, 0.995] { let (u, h) = face(b); y[k].beam(f.at(u + 0.3, h - 0.2), f2.at(u + 0.3, h - 0.2), 0.26, 0.26, deep, B); } let (u, h) = face(1.); y[k].beam(f.at(u - 0.1, h + 0.30), f2.at(u - 0.1, h + 0.30), 0.12, 0.16, lamp(lc::WHITE, 0.42), B);
            }
            s += bay; i += 1;
        }
        let (geo, m) = (g.geo(shape), g.mat("wavewall")); let node = g.mesh(parent, geo, m); let q = g.style(node); q.cull = false; q.name = "wavewall".into(); q.layers = layer::MAIN | layer::STATIC | layer::REFLECT; // the shadow is that of the membrane behind it
        let mut w = WaveWall { node, s0, s1, wake: [[-1e4, 0.]; 6], near: vec![], x: 300., dir: 1., beat: 0., open: 1., with: false, eye: [0.; 4] }; g.put(SH, "uBird", &[300., 13., 0., 1.]); g.put1(SH, "uGust", 0.5); g.put(SH, "uEyeP", &w.eye); g.put(SH, "uEyeF", &[1., 0., 0.]); w.tell(g); w
    }
    fn tell(&mut self, g: &mut Gfx) { let mut o = [0.; 24]; for (i, w) in self.wake.iter().enumerate() { o[i * 4..i * 4 + 2].copy_from_slice(w); } g.put(SH, "uWake", &o); }
    /// each frame: who is going past, where the bird is, and how hard it blows. time: the stage's clock
    pub fn update(&mut self, g: &mut Gfx, race: &Race, dt: f64, time: f64) {
        let (me, s0, s1) = (race.player, self.s0, self.s1); self.near.clear(); self.near.extend((0..race.craft.len()).filter(|i| { let c = &race.craft[*i]; c.dead <= 0. && c.s > s0 - 60. && c.s < s1 + 160. })); self.near.sort_by_key(|i| *i != me);
        for (i, w) in self.wake.iter_mut().enumerate() { if let Some(c) = self.near.get(i) { let c = &race.craft[*c]; w[0] = c.s; w[1] += (((c.speed - 14.).max(0.) / 130.).min(1.) - w[1]) * damp(6., dt); } else { w[1] *= (-dt * 1.6).exp(); w[0] += 60. * dt; } } self.tell(g);
        let p = &race.craft[me]; let by = p.dead <= 0. && p.speed > 45. && p.s > s0 - 110. && p.s < s1 - 26.; if self.x > s1 - 25. { self.dir = -1.; } if self.x < s0 + 25. { self.dir = 1.; }
        // it folds up where it was and opens again beside the player
        let with = self.with; self.open = sat(self.open + dt * if by == with { 2.6 } else { -5. }); if self.open <= 0. { self.with = by; } let o = self.open * self.open * (3. - 2. * self.open);
        if with { let f = race.track.surface(p.s, p.u * 0.7 + 2.); let l = f.t.x.hypot(f.t.z); g.put(SH, "uEyeF", &[f.t.x / l, 0., f.t.z / l]); self.eye = [f.p.x - f.t.x * 8., f.p.y + 2.4, f.p.z - f.t.z * 8., o.max(0.01)]; } else { self.eye[3] = -o.max(0.01); } g.put(SH, "uEyeP", &self.eye);
        self.x += self.dir * 11. * dt; self.beat = (self.beat + dt * if with { 11. } else { 5.2 }) % TAU; g.put(SH, "uBird", &[self.x, 15. + 1.4 * (self.x * 0.031).sin(), self.beat, self.dir]); g.put1(SH, "uGust", 0.42 + 0.2 * (time * 0.23).sin().powi(2));
    }
}
