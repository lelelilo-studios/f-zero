//! Saltglass Strait.
use super::*;
use crate::mods::*;
use crate::orbit::{self, Air};
use crate::pipeline::*;

pub struct Saltglass { base: V3, air: Air }
impl Saltglass {
    pub async fn load(g: &mut Gfx, p: &mut Pipeline, l: &Loader) -> Result<Saltglass, String> {
        let sky = l.json("sky.json").await?; light(g, &sky, [1.03, 0.93, 1.]); mirrors(g, l, &sky, "env.webp", "horizon.png").await?;
        let t = l.tex(g, "sky.jpg", Pic::new(Samp::EDGE.wrap_s_only().aniso(4))); g.pic(SH, "uSkyTex", t); let base = V3::from(g.u.uSunE.map(|x| x as f64)); let air = Air::new(g); p.sky = Some(sky::make(g, "sky")); p.planet = Some(air.mesh);
        Ok(Saltglass { base, air })
    }
}
impl World for Saltglass {
    fn place(&mut self, g: &mut Gfx, p: &mut Pipeline, _s: f64) { let h = orbit::set_altitude(g, self.base, p.cam.pos.y); p.space = g.u.uOrb[1] as f64; if g.u.uOrb[2] > 0.5 { self.air.update(g, h); } }
}
