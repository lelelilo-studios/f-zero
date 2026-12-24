//! A field of fair-weather cloud between one and two kilometres up, in the round. One climbs past it, looks down on it, and later falls back through its gaps.
//! Each heap is a column with a flat base; its height comes from the same map that the globe paints its near clouds with (cu() in its shader), so the one turns into the
//! other as the eye gets too high to tell. Marched once a frame at a fraction of the picture's size and laid over the ground before the high road is drawn: the field keeps
//! three kilometres away from the circuit, so nothing on the road is ever inside it.
use crate::gfx::*;
use crate::gpu::*;
use m3::*;
pub struct Cumulus { pub mesh: Node, mat: Mat, march: Mat, soft: Mat, rt: [Tex; 2], size: (u32, u32) }
impl Cumulus {
    pub fn new(g: &mut Gfx) -> Cumulus {
        let rt = [(); 2].map(|_| g.gpu.texture(TexDesc::target(4, 4, Fmt::Rgba16F, Samp::EDGE), None)); let march = g.mat("cumulus_march"); let soft = g.mat("cumulus_soft"); // the sixteen offsets of the march, averaged
        g.pic(soft, "t", rt[0]); g.put1(march, "uAmt", 1.); let mat = g.mat("cumulus"); g.pic(mat, "tCu", rt[1]); let geo = g.cover(); let s = g.scene; let mesh = g.mesh(s, geo, mat); let d = g.style(mesh); d.name = "cumulus".into(); d.cull = false; d.order = 101; d.layers = layer::LOW; d.visible = false; d.rare = true; Cumulus { mesh, mat, march, soft, rt, size: (4, 4) }
    }
    pub fn warm(&self, g: &mut Gfx) { g.warm_full(self.march, &Target::to(self.rt[0])); g.warm_full(self.soft, &Target::to(self.rt[1])); }
    /// size: that of the picture; how much of it is worked out, and in how many steps
    pub fn render(&mut self, g: &mut Gfx, (w, h): (u32, u32), (scale, steps): (f64, f64)) {
        let amt = g.val(SH, "uCu")[0] as f64; if amt <= 0.003 { g.show(self.mesh, false); return; } let q = ((round(w as f64 * scale) as u32).max(64), (round(h as f64 * scale) as u32).max(36)); if q != self.size { self.size = q; for t in self.rt { g.gpu.remake(t, TexDesc::target(q.0, q.1, Fmt::Rgba16F, Samp::EDGE)); } }
        let m = self.march; g.put1(m, "uN", steps); g.put1(m, "uGrow", 2.6 / steps); g.put1(m, "uAmt", amt); let ok = g.full(m, &Target::to(self.rt[0])); let ok = g.full(self.soft, &Target::to(self.rt[1])) && ok; g.put(self.mat, "uCuP", &[1. / w as f64, 1. / h as f64]); g.show(self.mesh, ok);
    }
}
