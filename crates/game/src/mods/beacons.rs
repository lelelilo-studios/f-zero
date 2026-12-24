//! Light standing up off the road beside every boost pad and charging strip. A plate lying flat is a sliver at 900 km/h; these can be read from far off, and they answer when a craft goes through.
use crate::gfx::*;
use sim::Track;
use sim::race::PAD;
#[derive(Default)]
struct Walls { p: Vec<f32>, a: Vec<f32>, b: Vec<f32>, i: Vec<u32> }
impl Walls {
    /// a wall of light along the road from s0 to s1 at lateral u. kind 0 pad, 1 strip; id into uPadT
    fn add(&mut self, t: &Track, [s0, s1]: [f64; 2], u: f64, h: f64, kind: f64, id: f64, side: f64, step: f64) {
        let n = ((s1 - s0) / step).ceil().max(2.) as u32; let b = (self.p.len() / 3) as u32;
        for i in 0..=n { let s = s0 + (s1 - s0) * i as f64 / n as f64; let f = t.surface(t.wrap(s), u); for e in [0., 1.] { self.p.extend(f.p.mad(f.u, 0.04 + h * e).mad(f.r, side * 0.5 * e).f32()); self.a.extend([s - s0, h * e, s1 - s0, h].map(|x| x as f32)); self.b.extend([kind, id, s, side].map(|x| x as f32)); } }
        for i in 0..n { let a = b + i * 2; self.i.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]); }
    }
}
pub fn build(g: &mut Gfx, t: &Track) -> Node {
    let mut w = Walls::default(); for (i, [s, u]) in t.pads.iter().enumerate() { for e in [-1., 1.] { w.add(t, [s - PAD[0], s + PAD[0]], u + e * PAD[1], 2.5, 0., i as f64, e, 2.); } } for [a, b, u0, u1] in &t.charge { w.add(t, [*a, *b], *u0, 2.3, 1., 0., -1., 4.); w.add(t, [*a, *b], *u1, 2.3, 1., 0., 1., 4.); }
    let geo = g.geo(Shape::new().f("position", 3, &w.p).f("aA", 4, &w.a).f("aB", 4, &w.b).index(w.i)); let m = g.mat("beacon"); let s = g.scene; let n = g.mesh(s, geo, m); let d = g.style(n); d.cull = false; d.order = 18; d.name = "beacons".into(); n
}
