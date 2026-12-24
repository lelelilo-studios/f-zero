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

pub struct Air { pub mesh: Node, base: V3, copy: Mat, shots: [Tex; 2], sv: Tex, m_sv: Mat, h0: f64, /** nothing of the real ground is left to see */ pub full: bool, /** the ground has been photographed */ pub ready: bool }
impl Air {
    pub fn new(g: &mut Gfx) -> Air {
        let t = |g: &mut Gfx, w: u32, h: u32| g.gpu.texture(TexDesc::target(w, h, Fmt::Rgba16F, Samp::EDGE), None); let (tr, ms, sv) = (t(g, 256, 64), t(g, 32, 32), t(g, 128, 256)); g.pic(SH, "tTr", tr); g.pic(SH, "tSV", sv);
        let m = g.mat("air_tr"); g.bake(m, Target::to(tr)); let m = g.mat("air_sky"); g.bake(m, Target::to(ms)); let m_sv = g.mat("air_ground"); g.pic(m_sv, "tMS", ms); g.warm_full(m_sv, &Target::to(sv));
        let mat = g.mat("planet"); g.putm(SH, "uVPs", &M4::ID); let geo = g.cover(); let s = g.scene; let mesh = g.mesh(s, geo, mat); let d = g.style(mesh); d.cull = false; d.order = 100; d.layers = layer::LOW; d.visible = false; d.rare = true; d.name = "globe".into(); let copy = g.mat("blit_flip"); let shots = [(); 2].map(|_| g.gpu.later(TexDesc::target(1, 1, Fmt::Srgb8, Samp::EDGE.aniso(8)).mips())); let base = V3::from(g.u.uSunE.map(|x| x as f64)); g.put3(SH, "uSunB", base);
        for (n, v) in [("uAirF", &[0.; 4][..]), ("uCu", &[0.]), ("uUp", &[0.17])] { g.put(SH, n, v); } for n in ["tGA", "tGB", "tOrbit"] { g.pic(SH, n, Tex::WHITE); } Air { mesh, base, copy, shots, sv, m_sv, h0: -1., full: false, ready: false }
    }
    /// h: km
    pub fn update(&mut self, g: &mut Gfx, h: f64) {
        g.put1(SH, "uCu", ss(0.38, 0.8, h) * (1. - ss(9., 16., h))); let f = [ss(2.7, 4.4, h), 15. - 7. * ss(0.4, 1.6, h), 30. - 14. * ss(0.4, 1.6, h), 0.]; g.put(SH, "uAirF", &f); self.full = f[0] >= 1.;
        if (h - self.h0).abs() > h * 1e-4 { let e = (g.u.uSunDir[1] as f64).asin() + g.val(SH, "uUp")[0] as f64 - 0.01; g.put(self.m_sv, "uLs", &[e.cos(), e.sin(), 0.]); if g.full(self.m_sv, &Target::to(self.sv)) { self.h0 = h; } }
    }
    /// what the photographs are taken through: four samples a point, or, where nothing else is drawn with four, twice the size each way
    fn plate(&self, g: &mut Gfx, p: &Pipeline, make: bool) -> (Target, Vec<Tex>, u32, u32) {
        let size = if p.q.lite { 1024 } else { 2048 }; let (n, ms) = if p.q.msaa > 1 { (size, p.q.msaa) } else { (size * 2, 1) }; let k = if make { n } else { 4 }; let d = TexDesc::target(k, k, Fmt::Rgba16F, Samp::EDGE); let z = g.gpu.texture(TexDesc::target(k, k, Fmt::Depth, Samp::NEAREST).samples(ms), None); let c = g.gpu.texture(d, None);
        let t = Target { color: vec![(c, 0, 0)], depth: Some(z), clear: Some([0., 0., 0., 1.]), clear_depth: true, drop_depth: true, ..Default::default() }; if ms > 1 { let m = g.gpu.texture(d.samples(ms), None); (Target { color: vec![(m, 0, 0)], resolve: Some(c), drop_color: true, ..t }, vec![c, z, m], n, size) } else { (t, vec![c, z], n, size) }
    }
    /// have the shaders for the photographs built. sea: the ocean
    pub fn warm(&self, g: &mut Gfx, p: &Pipeline, sea: (Node, Mat)) { let (t, l, ..) = self.plate(g, p, false); let k = g.kind(&t); for n in &p.low { for n in g.family(*n) { if g.at(n).layers & layer::LOW != 0 { let keep = g.at(n).mat; if n == sea.0 { g.style(n).mat = Some(sea.1); } g.warm_one(n, &[k], false); g.style(n).mat = keep; } } } for t in l { g.gpu.drop_tex(t); } let s = self.shots[0]; if g.gpu.texs[s.0 as usize].d.w > 1 { return; } g.gpu.remake(s, TexDesc::target(4, 4, Fmt::Srgb8, Samp::EDGE.aniso(8)).mips()); g.warm_full(self.copy, &Target::to(s)); }
    /// photograph the ground from straight above, once: islands, sand, road and sea as they are drawn, without haze. sea: the ocean, and a skin for it that writes how much of a place is water
    pub fn capture(&mut self, g: &mut Gfx, p: &mut Pipeline, sea: &mut crate::mods::ocean::Ocean) {
        let seen: Vec<bool> = p.low.iter().map(|n| g.at(*n).visible).collect(); for n in &p.low { g.show(*n, true); } if let Some(h) = p.heaps { g.show(h, false); } let sky = p.sky.map(|n| { let v = g.at(n).visible; g.show(n, false); v }); g.show(self.mesh, false);
        let (keep, on, bounds, skipped) = (g.u, g.val(SH, "uReflOn").first().copied().unwrap_or(0.) as f64, p.bounds, g.stats.skipped); let own = g.at(sea.mesh).mat; g.style(sea.mesh).mat = Some(sea.solid); g.put1(SH, "uReflOn", 0.); g.u.uFog[2] = 0.; g.u.uOrb = [0.; 4]; g.u.uDive = 0.; g.u.uClR[2] = 0.; g.u.uSunE = self.base.f32();
        let (t, l, n, size) = self.plate(g, p, true); let root = g.scene;
        for (i, [x, z, h]) in [NEAR, WIDE].into_iter().enumerate() {
            let mut c = Cam::new(50., 1., 10., 41000.); c.up = v3(0., 0., 1.); c.pos = v3(x, 40000., z); c.look_at(v3(x, 0., z)); c.place(); c.proj = M4::ortho(-h, h, h, -h, 10., 41000.);
            p.bounds = [x - h, x + h, z - h, z + h, 0., 235.]; p.static_dirty = true; p.shadows(g, v3(x, 0., z)); g.u.uCam = c.pos.f32(); g.u.uRH = n as f32; sea.centre(g, x, z); let v = g.view(&c.inv, &c.proj, c.pos, layer::LOW); let mut q = g.pass(&t); g.draw(&mut q, root, &v, false); g.end(q);
            let s = self.shots[i]; g.gpu.remake(s, TexDesc::target(size, size, Fmt::Srgb8, Samp::EDGE.aniso(8)).mips()); g.pic(self.copy, "t", l[0]); g.full(self.copy, &Target::to(s)); g.mips(s); g.pic(SH, ["tGA", "tGB"][i], s); g.submit(); g.begin();
        }
        for t in l { g.gpu.drop_tex(t); } let m = (g.u.uShadowMS, g.u.uShadowTS); g.u = keep; (g.u.uShadowMS, g.u.uShadowTS) = m; g.put1(SH, "uReflOn", on); p.bounds = bounds; p.static_dirty = true; g.style(sea.mesh).mat = own; if let (Some(n), Some(v)) = (p.sky, sky) { g.show(n, v); } for (n, v) in p.low.iter().zip(seen) { g.show(*n, v); } self.ready = g.stats.skipped == skipped;
    }
}
