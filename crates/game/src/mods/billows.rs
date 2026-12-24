//! The heads of cloud that hang across the Ladder. Each one is in the way until a nose comes within a few lengths of it; then it is thrown aside, rolls over and
//! drifts out in the wake. clouds.rs draws the cloud they belong to; these give it a face one can hit. Everything moves in the vertex shader, from where the craft are.
use crate::gfx::*;
use m3::*;
use sim::Track;
const N: usize = 6;

pub struct Billows { pub mesh: Node, mat: Mat, s0: f64, s1: f64 }
impl Billows {
    /// s0, s1: where along the road the cloud begins and ends; fog: how thick it is at a height. Its lights and its noise (uGl, uGlC, tN3) are found in SH
    pub fn new(g: &mut Gfx, track: &Track, s0: f64, s1: f64, fog: impl Fn(f64) -> f64, fine: f64) -> Billows {
        let mut r = Mulberry::new(77); let mut all: Vec<[f64; 16]> = vec![]; let step = 3.4 - 1.5 * fine; let mut s = s0;
        while s < s1 {
            let f = track.surface(s, 0.); let k = fog(f.p.y); let at = s; s += step; if k < 0.06 || r.next() > k * 1.1 { continue; } let side = if r.next() < 0.5 { -1. } else { 1. }; let u = side * 21. * r.next().powf(0.75); let h = 0.5 + 15. * r.next().powf(1.15);
            all.push([f.p.x, f.p.y, f.p.z, at, f.r.x, f.r.y, f.r.z, u, f.u.x, f.u.y, f.u.z, h, r.next(), r.next(), r.next(), k]);
        }
        all.reverse(); // farthest first: the road is only ever flown one way
        let mut shape = super::fx::quad(); for (j, n) in ["iP", "iR", "iU", "iK"].iter().enumerate() { let v: Vec<f32> = all.iter().flat_map(|q| (0..4).map(move |k| q[j * 4 + k] as f32)).collect(); shape = shape.inst(n, 4, &v); }
        let geo = g.geo(shape); let mat = g.mat("billow"); g.put(mat, "uS", &[-1e5, 0., 0., 0.].repeat(N)); g.put1(mat, "uAt", -1e5); let sc = g.scene; let mesh = g.mesh(sc, geo, mat); let d = g.style(mesh); d.cull = false; d.order = 34; d.name = "billows".into(); d.visible = false; Billows { mesh, mat, s0, s1 }
    }
    /// craft: how far along, how far across, how fast, nearest first; at: where the eye is along the road
    pub fn update(&mut self, g: &mut Gfx, craft: &[[f64; 3]], at: f64) {
        let on = at > self.s0 - 330. && at < self.s1 + 60.; g.show(self.mesh, on); if !on { return; }
        let mut v = [0.; N * 4]; for (i, q) in v.chunks_exact_mut(4).enumerate() { q.copy_from_slice(&craft.get(i).map_or([-1e5, 0., 0., 0.], |c| [c[0], c[1], c[2], 1.])); } g.put(self.mat, "uS", &v); g.put1(self.mat, "uAt", at);
    }
}
