//! A tile of billows, 64 a side: everything that is made of smoke, dust or cloud takes its shape from it. Cells at three scales, and a softer rolling field in the first channel.
use crate::gfx::*;
use crate::gpu::*;
const N: u32 = 64;

/// a volume of w x h x d to be drawn into, slice by slice; `samp` says whether it repeats
pub fn volume(g: &mut Gfx, w: u32, h: u32, d: u32, samp: Samp) -> Tex { g.gpu.texture(TexDesc::target(w, h, Fmt::Rgba8, samp).deep(d), None) }
/// fill the volume once, as soon as the material's shader is built: `uZ` is the middle of each slice, 0..1
pub fn slices(g: &mut Gfx, m: Mat, t: Tex, d: u32) { g.put1(m, "uZ", 0.); g.warm_full(m, &Target::layer(t, 0)); g.bake_with(move |g| for z in 0..d { g.put1(m, "uZ", (z as f64 + 0.5) / d as f64); g.full(m, &Target::layer(t, z)); }); }
/// the tile itself. It is only noted down here; `run_bakes` draws it
pub fn billows(g: &mut Gfx) -> Tex { let t = volume(g, N, N, N, Samp::REPEAT); let m = g.mat("noise_base"); slices(g, m, t, N); t }
