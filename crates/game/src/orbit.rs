//! High up: what altitude a piece of road stands for, the air as physics has it, the globe beyond the bay, and the photographs of the ground it is painted with.
use crate::frame::U;
use crate::gfx::*;
use crate::gpu::*;
use crate::pipeline::Pipeline;
use m3::*;

/// from this height (metres of road) on the globe is drawn under and beyond the near sea
pub const AIR: f64 = 350.;
const A: f64 = 4.5;
/// the two pictures of the ground: centre and half the side, in metres
const NEAR: [f64; 3] = [0., 330., 2100.];
const WIDE: [f64; 3] = [0., 400., 13200.];
/// the altitude in metres that a height on the road stands for
pub fn altitude(u: &U, y: f64) -> f64 { let v = u.uVy.map(|x| x as f64); let t = sat((y - v[0]) / (v[1] - v[0])); y + v[2] * ((A * t).exp() - 1. - A * t) / (A.exp() - 1. - A) }
/// y: height of the eye. Sets how high that is (km), how much of the way to space, how much haze to reckon with, and the strength of the sun at that height. base: the sun at sea level
pub fn set_altitude(g: &mut Gfx, base: V3, y: f64) -> f64 {
    g.u.uHaze = [0.32, 0.45, 0.63]; let h = altitude(&g.u, y) / 1000.; let lift = ss(4., 40., h); g.put1(SH, "uUp", 0.17 + 0.24 * lift); let sp = 1. - (-(h - 1.6).max(0.) / 11.).exp();
    g.u.uOrb = [h as f32, sp as f32, if y > AIR { 1. } else { 0. }, ss(0.35, 1.1, h) as f32]; g.u.uSunE = base.lerp(v3(3.8, 3.65, 3.45), 1. - (-(h - 0.8).max(0.) / 6.).exp()).f32(); h
}

pub struct Air { pub mesh: Node, sv: Tex, m_sv: Mat, h0: f64, /** nothing of the real ground is left to see */ pub full: bool, /** the ground has been photographed */ pub ready: bool }
impl Air {
    pub fn new(g: &mut Gfx) -> Air {
        let t = |g: &mut Gfx, w: u32, h: u32| g.gpu.texture(TexDesc::target(w, h, Fmt::Rgba16F, Samp::EDGE), None); let (tr, ms, sv) = (t(g, 256, 64), t(g, 32, 32), t(g, 128, 256)); g.pic(SH, "tTr", tr); g.pic(SH, "tSV", sv);
        let m = g.mat("air_tr"); g.bake(m, Target::to(tr)); let m = g.mat("air_sky"); g.bake(m, Target::to(ms)); let m_sv = g.mat("air_ground"); g.pic(m_sv, "tMS", ms); g.warm_full(m_sv, &Target::to(sv));
        let mat = g.mat("planet"); g.putm(SH, "uVPs", &M4::ID); let geo = g.cover(); let s = g.scene; let mesh = g.mesh(s, geo, mat); let d = g.style(mesh); d.cull = false; d.order = 100; d.layers = layer::LOW; d.visible = false; d.rare = true;
        for (n, v) in [("uAirF", &[0.; 4][..]), ("uSunB", &[1.; 3]), ("uCu", &[0.]), ("uUp", &[0.17])] { g.put(SH, n, v); } for n in ["tGA", "tGB", "tOrbit"] { g.pic(SH, n, Tex::WHITE); } Air { mesh, sv, m_sv, h0: -1., full: false, ready: false }
    }
    /// h: km
    pub fn update(&mut self, g: &mut Gfx, h: f64) {
        g.put1(SH, "uCu", ss(0.38, 0.8, h) * (1. - ss(9., 16., h))); let f = [ss(2.7, 4.4, h), 15. - 7. * ss(0.4, 1.6, h), 30. - 14. * ss(0.4, 1.6, h), 0.]; g.put(SH, "uAirF", &f); self.full = f[0] >= 1.;
        if (h - self.h0).abs() > h * 1e-4 { let e = (g.u.uSunDir[1] as f64).asin() + g.val(SH, "uUp")[0] as f64 - 0.01; g.put(self.m_sv, "uLs", &[e.cos(), e.sin(), 0.]); if g.full(self.m_sv, &Target::to(self.sv)) { self.h0 = h; } }
    }
}
