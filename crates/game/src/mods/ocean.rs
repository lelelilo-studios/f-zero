//! Spectral ocean. JONSWAP spectrum → inverse FFT on the card → displacement and slope maps in three wavelength bands. Slope variance lost to mip filtering is
//! fed back into roughness, so distant water becomes a glitter path, not noise.
use crate::gfx::*;
use crate::gpu::*;
use crate::load::f32_bytes;
use m3::*;
use std::f64::consts::{PI, TAU};
const N: usize = 256;
/// metres that each map covers
const BANDS: [f64; 3] = [421., 67., 11.3];
/// where each sea comes from (radians), its share of the energy, and its peak against the wind chop's
const SEAS: [[f64; 3]; 3] = [[0.67, 0.50, 1.], [2.35, 0.42, 1.12], [-1.15, 0.30, 0.86]];

fn spectrum() -> Vec<f32> {
    let mut r = Mulberry::new(4242); let mut gauss = || { let a = (-2. * (1. - r.next()).ln()).sqrt(); a * (TAU * r.next()).cos() }; let (g, u10, fetch) = (9.81f64, 4.2f64, 2.4e3f64); let al = 0.076 * (u10 * u10 / (fetch * g)).powf(0.22); let wp = 22. * (g * g / (u10 * fetch)).powf(1. / 3.);
    let mut h0 = vec![0f32; N * N * 3 * 2]; let seas = SEAS.map(|[a, e, p]| (a.cos(), a.sin(), e, wp * p));
    for (c, l) in BANDS.iter().enumerate() {
        let dk = TAU / l; let lo = if c > 0 { TAU / BANDS[c] * 6. } else { 0. }; let hi = if c < 2 { TAU / BANDS[c + 1] * 6. } else { 1e9 }; let half = N as i32 / 2;
        for y in 0..N as i32 { for x in 0..N as i32 {
            let (n, m) = (if x < half { x } else { x - N as i32 }, if y < half { y } else { y - N as i32 }); let (kx, kz) = (n as f64 * dk, m as f64 * dk); let k = kx.hypot(kz); let i = ((c * N + y as usize) * N + x as usize) * 2; let (g1, g2) = (gauss(), gauss()); if k < 1e-6 || k < lo || k >= hi || n.abs() == half || m.abs() == half { continue; }
            let w = (g * k * (1. + k * k * 7.4e-5)).sqrt();
            // sheltered water: a young wind chop, and the same chop coming back off the cliffs and piers from two other quarters. Crossing seas break one
            // another's crests into short facets; a single system, however wide, still rules the water with parallel lines
            let mut s = 0.; for (ca, sa, e, p) in seas { let sp = (w / p).powf(if w < p { 2. } else { -1.1 }).max(0.35); let ct = (kx * ca + kz * sa) / k; let d = if ct > 0. { ct.powf(2. * sp) } else { 0. } * 0.52 + 0.10; s += e * al * g * g / w.powi(5) * (-1.25 * (p / w).powi(4)).exp() * d; }
            s *= (g / (2. * w)) / k * (-k * k * 1.2e-4).exp(); let cs = (kx * -0.35 + kz * 0.94) / k; s += 0.0010 * (-(w - 0.92).powi(2) / 0.012).exp() * if cs > 0. { cs.powi(6) } else { 0. } * (g / (2. * w)) / k; let a = (s / 2.).sqrt() * dk; h0[i] = (g1 * a) as f32; h0[i + 1] = (g2 * a) as f32;
        } }
    }
    let mut a = Vec::with_capacity(N * N * 3 * 4); for c in 0..3 { for y in 0..N { for x in 0..N { let i = (c * N + y) * N + x; let j = (c * N + (N - y) % N) * N + (N - x) % N; a.extend([h0[i * 2], h0[i * 2 + 1], h0[j * 2], -h0[j * 2 + 1]]); } } } a
}

pub struct Ocean { pub mesh: Node, pub mat: Mat, /** the same, but it leaves word of how much of each place is water */ pub solid: Mat, spec: Mat, fft: [Mat; 2], out: Mat, a: [Tex; 2], b: [Tex; 2], maps: [[Tex; 2]; 3] }
fn both(t: [Tex; 2]) -> Target { Target { color: vec![(t[0], 0, 0), (t[1], 0, 0)], clear: Some([0.; 4]), ..Default::default() } }
impl Ocean {
    pub fn new(g: &mut Gfx) -> Ocean {
        let h = N as u32; let mk = |g: &mut Gfx| [(); 2].map(|_| g.gpu.texture(TexDesc::target(h, h * 3, Fmt::Rgba32F, Samp::NEAREST), None)); let (a, b) = (mk(g), mk(g)); let maps = [(); 3].map(|_| [(); 2].map(|_| g.gpu.texture(TexDesc::target(h, h, Fmt::Rgba16F, Samp::REPEAT.aniso(12)).mips(), None)));
        let t = g.gpu.texture(TexDesc::new(h, h * 3, Fmt::Rgba32F, Samp::NEAREST), Some(&f32_bytes(&spectrum()))); let spec = g.mat("sea_spec"); g.pic(spec, "tH", t); let fft = [a, b].map(|t| { let m = g.mat("sea_fft"); g.pic(m, "a", t[0]); g.pic(m, "b", t[1]); m }); let out = g.mat("sea_out"); g.pic(out, "a", a[0]); g.pic(out, "b", a[1]);
        g.warm_full(spec, &both(a)); g.warm_full(fft[0], &both(b)); g.warm_full(out, &both(maps[0]));
        // a round sheet centred on the eye, dense near, reaching the horizon
        let (segs, rings) = (300u32, 190u32); let mut p: Vec<f32> = vec![]; let mut idx = vec![]; for r in 0..=rings { let q = r as f64 / rings as f64; let d = if r == 0 { 0. } else { 6. * 6500f64.powf(q.powf(1.05)) }; for s in 0..segs { let (sn, cs) = (s as f64 / segs as f64 * PI * 2.).sin_cos(); p.extend([(cs * d) as f32, 0., (sn * d) as f32]); } }
        for r in 0..rings { for s in 0..segs { let (a, b) = (r * segs + s, r * segs + (s + 1) % segs); idx.extend([a, b, a + segs, b, b + segs, a + segs]); } } let geo = g.geo(Shape::new().f("position", 3, &p).index(idx));
        let mat = g.mat("ocean"); for (i, m) in maps.iter().enumerate() { g.pic(mat, &format!("D{i}"), m[0]); g.pic(mat, &format!("G{i}"), m[1]); } g.put(mat, "uMe", &[0.; 4]); g.put(mat, "uCentre", &[0.; 2]);
        for (n, v) in [("uRamp", vec![0., 1e5, 1., 0., 0., 1e5, 1., 0.]), ("uRampB", vec![1.; 4]), ("uShoreR", vec![0., 0., 1., 0.]), ("uBedR", vec![0., 0., 1., 0.]), ("uHit", [0., 0., -1e4, 0.].repeat(8))] { if g.val(SH, n).is_empty() { g.put(SH, n, &v); } } for n in ["tShore", "tBed", "tFar"] { if g.pic_of(SH, n).is_none() { g.pic(SH, n, Tex::WHITE); } }
        let solid = g.mat_with("ocean", |s| s.blend = Some([ONE, ONE_MINUS_SRC_ALPHA, ONE, ONE_MINUS_SRC_ALPHA])); let own = g.set_of(mat); g.uses(solid, own); let s = g.scene; let mesh = g.mesh(s, geo, mat); let d = g.style(mesh); d.cull = false; d.order = 5; d.name = "ocean".into(); d.layers = layer::MAIN | layer::LOW; Ocean { mesh, mat, solid, spec, fft, out, a, b, maps }
    }
    /// the waves as they are t seconds in
    pub fn update(&mut self, g: &mut Gfx, t: f64) {
        g.put1(self.spec, "t", t % 3600.); let (a, b) = (both(self.a), both(self.b)); g.full(self.spec, &a); let mut k = 0; // sixteen passes: an even number, so what comes out lies where the first one read
        for v in 0..2 { let mut s = 2; while s <= N { let m = self.fft[k]; g.put1(m, "S", s as f64); g.put1(m, "V", v as f64); g.full(m, if k == 0 { &b } else { &a }); k = 1 - k; s *= 2; } }
        for (c, m) in self.maps.into_iter().enumerate() { g.put1(self.out, "c", c as f64); g.full(self.out, &both(m)); g.mips(m[0]); g.mips(m[1]); } let c = g.u.uCam; self.centre(g, round(c[0] as f64 / 2.) * 2., round(c[2] as f64 / 2.) * 2.);
    }
    pub fn centre(&self, g: &mut Gfx, x: f64, z: f64) { g.put(self.mat, "uCentre", &[x, z]); }
}
