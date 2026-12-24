//! Going fast under water. A hull at this speed tears a hole in the sea: the water parts at the nose, runs round the craft as a bright glassy skin and falls
//! shut behind it in a boil of bubbles that hang in the wake.
use super::splash::grid;
use crate::gfx::*;
use m3::*;
const N: usize = 8;
const M: u32 = 72;

/// a craft in the water. k 0..1: how fast it goes; run: how far the water has run along it. heat: not water but air that glows, on the way back from space
#[derive(Clone, Copy, Debug, Default)]
pub struct Wet { pub pos: V3, pub right: V3, pub up: V3, pub half: f64, pub k: f64, pub run: f64, pub heat: f64 }

pub struct Submerged { shell: Node, ropes: Node, geo: [Geo; 2], /** place and strength, right and half width, up and run, heat and brightness */ a: [Vec<f32>; 3], d: Vec<f32> }
impl Submerged {
    pub fn new(g: &mut Gfx) -> Submerged {
        let s = g.scene; let add = |g: &mut Gfx, (p, i): (Vec<f32>, Vec<u32>), prog: &str, order: i32, name: &str| {
            let z = [0.; N * 4]; let geo = g.geo(Shape::new().f("position", 3, &p).index(i).live_inst("iA", 4, &z).live_inst("iB", 4, &z).live_inst("iC", 4, &z).live_inst("iD", 2, &z[..N * 2]).count(0));
            let m = g.mat(prog); let n = g.mesh(s, geo, m); let d = g.style(n); d.cull = false; d.order = order; d.name = name.into(); d.rare = true; (n, geo) };
        let (shell, a) = add(g, grid(44, 40), "sub_shell", 37, "cavity");
        // where the pressure falls lowest the water boils: a white rope of bubbles spins off each wing tip, and a softer one out of each pod
        let (mut p, mut ix) = (vec![], vec![]); for j in 0..4 { let b = (p.len() / 3) as u32; for i in 0..=M { let l = (i as f64 / M as f64) as f32; p.extend([-1., l, j as f32, 1., l, j as f32]); } for i in 0..M { let a = b + i * 2; ix.extend([a, a + 1, a + 3, a, a + 3, a + 2]); } }
        let (ropes, b) = add(g, (p, ix), "sub_rope", 38, "ropes"); let v = || Vec::with_capacity(N * 4); Submerged { shell, ropes, geo: [a, b], a: [v(), v(), v()], d: v() }
    }
    /// the craft in the water, at most eight; light: how bright it is down here
    pub fn update(&mut self, g: &mut Gfx, list: &[Wet], light: f64) {
        for v in &mut self.a { v.clear(); } self.d.clear(); let list = &list[..list.len().min(N)];
        for c in list { for (o, (v, w)) in self.a.iter_mut().zip([(c.pos, c.k), (c.right, c.half), (c.up, c.run)]) { o.extend(v.w(w).f32()); } self.d.extend([c.heat as f32, light as f32]); }
        let on = !list.is_empty(); g.show(self.shell, on); g.show(self.ropes, on); for q in self.geo { g.g(q).instances = list.len() as u32; if on { for (n, v) in ["iA", "iB", "iC"].iter().zip(&self.a) { g.rewrite(q, n, 0, v); } g.rewrite(q, "iD", 0, &self.d); } }
    }
}
