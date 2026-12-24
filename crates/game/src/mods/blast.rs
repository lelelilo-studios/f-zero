//! The moment a craft's tanks and coils let go. A ball of fire with real depth, walked through step by step like the clouds: it bursts out fast, slows
//! against the air, folds into its own soot and is left behind by the wreck that flies out of it. Burning lumps are thrown clear and draw arcs of smoke.
//! Before that, for as long as the fuse lasts, the coils discharge: lightning crawls over the hull and jumps to the road.
use crate::gfx::*;
use m3::*;

const NB: usize = 3;
const NS: usize = 48;
const K: usize = 26;
const NA: usize = 16;
const KA: usize = 13;
/// in air, under water, where it is a cave of boiling foam, or in space, where nothing holds it back
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Where { #[default] Air, Water, Space }
#[derive(Clone, Copy, Default)]
struct Ball { t0: f64, life: f64, p: V3, v: V3, up: V3, r: f64, seed: f64, kind: Where }
pub struct Blast { b: [Ball; NB], i: usize, si: usize, vals: Set, ball: Node, arcs: Node, iu: Vec<f32>, iv: Vec<f32>, arc_geo: Geo, bolt: Node, bolt_mat: Mat, bolt_geo: Geo, ip: Vec<f32>, iq: Vec<f32>, zn: usize }
fn strip(n: usize, k: usize) -> Shape { let mut p = vec![]; let mut ix = vec![]; for i in 0..=k { let y = (i as f64 / k as f64) as f32; p.extend([-1., y, 0., 1., y, 0.]); } for i in 0..k as u32 { let q = i * 2; ix.extend([q, q + 1, q + 3, q, q + 3, q + 2]); } Shape::new().f("position", 3, &p).index(ix).count(n as u32) }
impl Blast {
    /// fine: 0..1, how many steps a ray may take. How high above the road a place is, the shaders learn from uDk and uDb, the noise is tN3: both shared by all
    pub fn new(g: &mut Gfx, scene: Node, fine: f64) -> Blast {
        let slabs = if fine > 0.7 { 6 } else { 4 }; let vals = g.set(); g.put(vals, "uA", &[0., 0., 0., -1.].repeat(NB)); g.put(vals, "uB", &[0., 0., 0., 1.].repeat(NB)); g.put(vals, "uC", &[0., 0., 0., 1.].repeat(NB)); g.put(vals, "uW", &[0., 1., 0., 0.].repeat(NB));
        let mut add = |g: &mut Gfx, geo: Geo, mat: Mat, order: i32, name: &str| { let n = g.mesh(scene, geo, mat); let d = g.style(n); d.cull = false; d.order = order; d.name = name.into(); d.rare = true; d.visible = false; n };
        // the ball: slabs of it from back to front, so that wreckage in the middle of it is half hidden, as it should be
        let geo = g.geo(Shape::new().f("position", 3, &[-1., -1., 0., 1., -1., 0., 1., 1., 0., -1., 1., 0.]).index(vec![0, 1, 2, 0, 2, 3]).count((NB * slabs) as u32)); let m = g.mat(if fine > 0.7 { "blast_ball SLABS=6 STEPS=10" } else { "blast_ball SLABS=4 STEPS=7" }); g.uses(m, vals); let ball = add(g, geo, m, 41, "fireball");
        // burning lumps thrown clear, each with the smoke it has left on the way
        let iu = vec![0f32; NS * 4]; let mut iv = vec![0f32; NS * 4]; for i in 0..NS { iv[i * 4] = -1.; } let arc_geo = g.geo(strip(NS, K).live_inst("iU", 4, &iu).live_inst("iV", 4, &iv)); let m = g.mat("blast_arc"); g.uses(m, vals); let arcs = add(g, arc_geo, m, 40, "streamers");
        // lightning
        let ip = vec![0f32; NA * 4]; let bolt_geo = g.geo(strip(0, KA).live_inst("iP", 4, &ip).live_inst("iQ", 4, &ip)); let bolt_mat = g.mat("blast_bolt"); g.put1(bolt_mat, "uTick", 0.); g.put(bolt_mat, "uLc", &[0.45, 0.72, 1.]); let bolt = add(g, bolt_geo, bolt_mat, 44, "bolts");
        Blast { b: [Ball { t0: -99., life: 1., r: 1., ..Default::default() }; NB], i: 0, si: 0, vals, ball, arcs, iu, iv, arc_geo, bolt, bolt_mat, bolt_geo, iq: ip.clone(), ip, zn: 0 }
    }
    /// p, v: where and how fast; up: away from the road; r: how big; k: how many lumps fly
    pub fn go(&mut self, g: &mut Gfx, t: f64, p: V3, v: V3, up: V3, r: f64, life: f64, k: usize, kind: Where) {
        self.i = (self.i + 1) % NB; let i = self.i; self.b[i] = Ball { t0: t, life, p, v, up, r, kind, seed: rnd() };
        for n in 0..NS { if (self.iv[n * 4] as f64 - i as f64).abs() < 0.1 { self.iv[n * 4] = -1.; } } let f = v.norm(); let side = f.cross(up).norm();
        for n in 0..k { self.si = (self.si + 1) % NS; let j = self.si * 4; let a = (n as f64 + 0.8 * rnd()) / k as f64 * 6.2832; let e = 0.18 + 0.95 * rnd(); let s = (15. + 21. * rnd()) * (r / 7.).sqrt(); let d = (f * (a.sin() * e.cos()) + side * (a.cos() * e.cos()) + up * (e.sin() * 0.95)) * s; self.iu[j..j + 4].copy_from_slice(&d.w(rnd()).f32()); self.iv[j..j + 4].copy_from_slice(&v4(i as f64, life * (0.55 + 0.45 * rnd()), 0.085 + 0.15 * rnd().powf(1.6), 0.).f32()); }
        g.rewrite(self.arc_geo, "iU", 0, &self.iu); g.rewrite(self.arc_geo, "iV", 0, &self.iv);
    }
    /// lightning for this frame, one bolt per call: from a to b, brightness k
    pub fn zap(&mut self, a: V3, b: V3, k: f64) { let n = self.zn; if n >= NA { return; } self.ip[n * 4..n * 4 + 4].copy_from_slice(&a.w(k).f32()); self.iq[n * 4..n * 4 + 4].copy_from_slice(&b.w(n as f64 * 0.137).f32()); self.zn = n + 1; }
    /// before the zaps of a frame
    pub fn begin(&mut self) { self.zn = 0; }
    pub fn update(&mut self, g: &mut Gfx, t: f64) {
        let mut on = false; let mut o = [[0.; NB * 4]; 4];
        for (i, b) in self.b.iter().enumerate() {
            let i = i * 4; let a = t - b.t0; if a < 0. || a > b.life { o[0][i + 3] = -1.; o[2][i + 1] = 1.; o[2][i + 2] = 1.; o[3][i + 1] = 1.; continue; } on = true; let sp = b.v.len(); let dr = match b.kind { Where::Water => 0.8, Where::Space => 0.02, Where::Air => 0.62 }; let s = (1. - (-dr * a).exp()) / dr;
            let r = match b.kind { Where::Space => b.r * (0.3 + 2.1 * (1. - (-a * 3.2).exp())), Where::Water => b.r * (0.2 + 0.8 * (a * 6.5).min(1.75).sin().powf(0.8) * if a > 0.27 { 0.90 + 0.10 * (-(a - 0.27) * 5.).exp() * ((a - 0.27) * 21.).cos() } else { 1. }) + a * 1.4, Where::Air => b.r * (0.26 + 0.74 * (1. - (-a * 8.5).exp())) + a * 1.9 };
            for (k, v) in [(b.p + b.v * s + b.up * (a * a * 0.9)).w(a), (b.v / (sp + 0.01)).w(b.seed), v4(a / b.life, r, 1. + (sp * 0.0042).min(0.55) * (a * 5.).min(1.), 0.), b.up.w(match b.kind { Where::Air => 0., Where::Water => 1., Where::Space => 2. })].into_iter().enumerate() { o[k][i..i + 4].copy_from_slice(&[v.x, v.y, v.z, v.w]); }
        }
        for (n, v) in ["uA", "uB", "uC", "uW"].into_iter().zip(&o) { g.put(self.vals, n, v); } let on = on && g.pic_of(SH, "tN3").is_some(); g.show(self.ball, on); g.show(self.arcs, on);
        let z = self.zn; g.g(self.bolt_geo).instances = z as u32; g.show(self.bolt, z > 0); if z > 0 { g.rewrite(self.bolt_geo, "iP", 0, &self.ip); g.rewrite(self.bolt_geo, "iQ", 0, &self.iq); g.put1(self.bolt_mat, "uTick", (t * 34.).floor() % 97.); }
    }
    pub fn reset(&mut self, g: &mut Gfx) { for b in &mut self.b { b.t0 = -99.; } self.zn = 0; self.update(g, 1e9); }
}
