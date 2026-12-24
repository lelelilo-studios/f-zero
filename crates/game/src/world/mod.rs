//! The two circuits' worlds: what is loaded, what is built from it, and what of it is there to be seen from where.
use crate::gfx::*;
use crate::gpu::*;
use crate::load::*;
use crate::js::*;
use m3::*;
use sim::J;
pub mod redwake;
pub mod saltglass;
pub use crate::pipeline::Here;

/// lattice for value noise: one filtered fetch instead of four hashes, the same field to the eye
pub fn noise(g: &mut Gfx) { let mut a = Mulberry::new(1234567); let b = half_bytes((0..256 * 256).map(|_| a.next())); let t = g.gpu.texture(TexDesc::new(256, 256, Fmt::R16F, Samp::REPEAT), Some(&b)); g.pic(SH, "tNz", t); }
/// sun, sky light and haze, as measured from the sky's photograph. `sun`: what the sun is multiplied by
pub fn light(g: &mut Gfx, sky: &J, sun: [f64; 3]) {
    let d = V3::from(sky["sunDir"].n::<3>()); let k = 1. / 1.333; g.u.uSunDir = d.f32(); g.u.uSunW = [(d.x * k) as f32, (1. - k * k * (1. - d.y * d.y)).sqrt() as f32, (d.z * k) as f32]; let e = sky["sunE"].n::<3>(); g.u.uSunE = [0, 1, 2].map(|i| (e[i] * sun[i]) as f32);
    for i in 0..9 { let v = sky["sh"][i].n::<3>(); g.u.uSH[i] = [v[0] as f32, v[1] as f32, v[2] as f32, 0.]; } g.u.uEnc = [sky["A"].f() as f32, sky["M"].f() as f32];
}
/// the surroundings as mirrors of every roughness see them, and the colours all along the horizon
pub async fn mirrors(g: &mut Gfx, l: &Loader, sky: &J, env: &str, horizon: &str) -> Result<(), String> {
    let (w, h, px) = l.pixels(env).await?; let t = g.gpu.texture(TexDesc::new(w, h, Fmt::Rgba16F, Samp::EDGE), Some(&to_half(&px, sky["A"].f(), sky["M"].f()))); g.pic(SH, "uEnv", t);
    let i = l.picture(horizon, false).await?; let t = g.gpu.later(TexDesc::new(1, 1, Fmt::Rgba8, Samp::EDGE.wrap_s_only())); g.gpu.picture(t, &i, 0); g.pic(SH, "uHorizon", t); let _ = now(); Ok(())
}
/// what the shared block holds before anything is loaded
pub fn defaults(g: &mut Gfx) {
    let u = &mut g.u; u.uMaxL = 6.; u.uSunDir = [0., 1., 0.]; u.uSunE = [4., 3.4, 1.7]; u.uEnc = [24., 96.]; u.uFog = [0.000205, 1. / 170., 1., 0.]; u.uLamp = [0., -1e4, 0., 0.]; u.uLampC = [1., 0.5, 0.2]; u.uSunW = [0., 1., 0.]; u.uClF = 1.; u.uVy = [1500., 5063., 1e5]; u.uSunK = 1.;
    u.uAmb = [[0.5, 0.5, 0.5, 0.]; 4]; u.uAmbF = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.]; u.uDust = [0.6, 0.3, 0.16, 0.]; u.uClipY = -1e4; u.uShadowOn = 1.; u.uRH = 1080.;
    g.put(SH, "uFall", &[0.; 12]); g.put(SH, "uHoleP", &[0.; 8]); g.put(SH, "uHoleA", &[0., 1., 0., 0., 1., 0.]); g.pic(SH, "uClT", Tex::WHITE);
}
/// the world of that circuit
pub async fn load(g: &mut Gfx, p: &mut crate::pipeline::Pipeline, l: &Loader, c: &sim::Circuit, track: &std::sync::Arc<sim::Track>, line: &std::sync::Arc<sim::Line>) -> Result<Box<dyn crate::pipeline::World>, String> {
    if c.dry { return Ok(Box::new(redwake::Redwake::load(g, p, l, track, line).await?)); } Ok(Box::new(saltglass::Saltglass::load(g, p, l, track, line).await?))
}
