//! The cloud the Ladder climbs through. A real volume: its shape and the way light soaks into it are baked once into two small 3-D maps, then every frame a
//! low-resolution pass walks through it and keeps how much light and how much veil there is at four distances. Every material asks for its own share
//! (veil() in the shared shader code), so road, craft, sparks and sky all sit properly inside the cloud. Craft push it aside: each piece of the road carries a
//! tunnel that opens ahead of a nose, billows out behind it, curls and slowly closes.
use crate::gfx::*;
use crate::pipeline::Glow;
use crate::gpu::*;
use crate::load::half_bytes;
use m3::*;
use sim::Track;
const NT: u32 = 64;
const VX: u32 = 128;
const VY: u32 = 72;
const Y0: f64 = 262.;
const YH: f64 = 752.;
const HALF: f64 = 760.;
const LEGS: usize = 256;

/// a 3-D map filled slice by slice
pub fn slices(g: &mut Gfx, prog: &str, t: Tex, d: u32, f: impl FnOnce(&mut Gfx, Mat)) { let m = g.mat(prog); f(g, m); g.warm_full(m, &Target::layer(t, 0)); g.bake_with(move |g| for z in 0..d { g.put1(m, "uZ", (z as f64 + 0.5) / d as f64); g.full(m, &Target::layer(t, z)); }); }
/// a tile of billows, 64 a side: everything here that is made of smoke, dust or cloud takes its shape from it
pub fn billow_noise(g: &mut Gfx) -> Tex { let n = g.gpu.texture(TexDesc::target(NT, NT, Fmt::Rgba8, Samp::REPEAT).deep(NT), None); slices(g, "noise_base", n, NT, |_, _| ()); n }

/// a craft as the cloud knows it: how far along the road, where its light sits, the colour and strength of it
#[derive(Clone, Copy, PartialEq)]
enum Eye { Main, Mirror, Above }
struct Walk { size: (u32, u32), m: [Tex; 4], p: Tex }

pub struct Clouds { pub n3: Tex, /** where the road goes in and comes out, metres along it */ pub s0: f64, pub s1: f64, /** it has drifted off */ pub away: bool, c: V3, leg: Vec<[f64; 3]>, age: Vec<f64>, open: Tex, half: Vec<f64>, march: Mat, pack: Mat, walk: [Walk; 3], lo: V3, hi: V3 }
impl Clouds {
    /// where the road is at each height: x, z, metres along it
    fn legs(track: &Track) -> Vec<[f64; 3]> { let (a, turn1) = (track.sky.a, track.sky.turn1); let mut s = a; (0..LEGS).map(|i| { let y = Y0 + (i as f64 + 0.5) / LEGS as f64 * YH; while s < turn1 && track.frame(s).p.y < y { s += 2.; } let f = track.frame(s).p; [f.x, f.z, s] }).collect() }
    /// where along the road the cloud begins and ends
    pub fn span(track: &Track) -> (f64, f64) { let l = Self::legs(track); (l[0][2], l[LEGS - 1][2]) }
    pub fn new(g: &mut Gfx, track: &Track) -> Clouds {
        // ---- where the road is at each height, and how far along it. (The map has room for a second road through the cloud; it is parked out of the way.)
        let leg = Self::legs(track);
        let l = leg[LEGS - 1]; let c = v3((leg[0][0] + l[0]) / 2., Y0 + YH / 2., (leg[0][1] + l[1]) / 2.); let d = TexDesc::new(LEGS as u32, 1, Fmt::Rgba16F, Samp::EDGE);
        let n3 = billow_noise(g); g.pic(SH, "tN3", n3); let march = g.mat("cloud_march"); let t = g.gpu.texture(d, Some(&half_bytes(leg.iter().flat_map(|q| [q[0] - c.x, q[1] - c.z, 3e4, 3e4])))); g.pic(march, "tLeg", t); let half = vec![0.; LEGS * 4]; let open = g.gpu.texture(d, Some(&half_bytes(half.iter().copied()))); g.pic(march, "tOpen", open);
        g.put3(march, "uC", c); g.put(SH, "uGl", &[0.; 16]); g.put(SH, "uGlC", &[0.; 12]); let vol = Self::bake(g, n3); g.pic(march, "tVol", vol); let pack = g.mat("cloud_soft"); g.put1(pack, "uSoft", 1.);
        let mk = |g: &mut Gfx| { let t = |g: &mut Gfx| g.gpu.texture(TexDesc::target(4, 4, Fmt::Rgba16F, Samp::EDGE), None); Walk { size: (4, 4), m: [(); 4].map(|_| t(g)), p: t(g) } }; let walk = [(); 3].map(|_| mk(g)); g.warm_full(march, &Self::four(&walk[0])); g.warm_full(pack, &Target::to(walk[0].p));
        let h = v3(HALF, YH / 2., HALF); Clouds { n3, s0: leg[0][2], s1: l[2], away: false, c, leg, age: vec![99.; LEGS], open, half, march, pack, walk, lo: c - h, hi: c + h }
    }
    fn four(w: &Walk) -> Target { Target { color: w.m.map(|t| (t, 0, 0)).to_vec(), clear: Some([0.; 4]), ..Default::default() } }
    fn bake(g: &mut Gfx, n3: Tex) -> Tex {
        // ---- shape: a crowd of domes on a flat base, thickest round the road, split by a canyon a third of the way up where the sun gets in
        let mut r = Mulberry::new(41); let mut r = || r.next(); let mut sp: Vec<[f64; 4]> = vec![];
        for [x, z, rr, y0, top] in [[30., 210., 185., 262., 760.], [-10., -40., 190., 262., 930.], [-60., -270., 175., 262., 960.], [-250., 90., 165., 262., 690.], [250., 20., 165., 262., 740.], [170., -330., 150., 262., 640.], [-290., -230., 150., 262., 640.], [-420., 220., 125., 262., 470.], [405., 230., 130., 262., 480.], [410., -230., 125., 262., 500.], [130., 420., 130., 262., 450.], [-150., 430., 115., 262., 430.], [-80., -500., 125., 262., 520.], [110., -140., 145., 560., 940.], [-170., -90., 140., 560., 880.]] {
            let (mut y, mut q) = (y0 + rr * 0.55, rr); while y < top && sp.len() < 96 { let a = r(); let b = r(); sp.push([x + (a - 0.5) * q * 0.7, y, z + (b - 0.5) * q * 0.7, q]); y += q * 0.78; q *= 0.80 + r() * 0.10; }
        }
        // its children, drifting off by themselves
        for (x, y, z, rr, n) in [(600., 372., -430., 66., 5), (-585., 452., 360., 60., 5), (560., 560., 330., 44., 4), (-600., 640., -240., 40., 4), (300., 420., 640., 50., 4)] { for i in 0..n { if sp.len() >= 96 { break; } let a = r() * 6.28; let k = if i > 0 { 0.5 + r() * 0.7 } else { 0. }; let dy = r(); let s = if i > 0 { 0.42 + r() * 0.3 } else { 1. }; sp.push([x + a.cos() * rr * k, y + if i > 0 { (dy - 0.35) * rr * 0.5 } else { 0. }, z + a.sin() * rr * k * 0.8, rr * s]); } }
        sp.resize(96, [0., -1e4, 0., 1.]); let d = |s| TexDesc::target(VX, VY, Fmt::Rgba8, s).deep(VX); let v0 = g.gpu.texture(d(Samp::EDGE), None); let v1 = g.gpu.texture(d(Samp::EDGE), None); slices(g, "noise3", v0, VX, |g, m| { g.pic(m, "tN", n3); g.put(m, "SP", &sp.concat()); });
        // ---- light: how much sun and how much open sky reaches each point through the rest of the cloud
        let sun = g.u.uSunDir.map(|x| x as f64); slices(g, "noise_mip", v1, VX, |g, m| { g.pic(m, "tV", v0); g.put(m, "uL", &sun); }); g.bake_with(move |g| { g.submit(); g.gpu.drop_tex(v0); }); v1
    }
    /// craft: nearest the player first
    pub fn step(&mut self, g: &mut Gfx, dt: f64, craft: &[Glow]) {
        let any = craft.iter().any(|c| c.s > self.s0 - 320. && c.s < self.s1 + 320.);
        for i in 0..LEGS {
            let s = self.leg[i][2]; let mut t = self.age[i] + dt; let mut r = 0f64; if any { for c in craft { let ds = s - c.s; if ds > 0. && ds < 260. { r = r.max(23. * (-ds / 46.).exp() * ((260. - ds) / 60.).min(1.)); /* it gives way late, close to the nose */ } else if ds <= 0. && ds > -40. { t = t.min(-ds / 200.); } } }
            self.age[i] = t; if t < 13. { r = r.max((22. + 24. * (1. - (-t * 1.7).exp())) * (1. - ss(3.5, 12.5, t))); } self.half[i * 4] = r; self.half[i * 4 + 1] = if t < 13. { (t * 0.9).min(1.) * (-t * 0.22).exp() } else { 0. };
        }
        g.gpu.write(self.open, 0, &half_bytes(self.half.iter().copied())); let (mut a, mut b) = ([0.; 16], [0.; 12]); for (k, c) in craft.iter().take(4).enumerate() { a[k * 4..k * 4 + 4].copy_from_slice(&[c.p.x, c.p.y, c.p.z, c.power]); b[k * 3..k * 3 + 3].copy_from_slice(&c.glow); } g.put(SH, "uGl", &a); g.put(SH, "uGlC", &b);
    }
    /// how deep inside the cloud the road is at height y, 0..1
    pub fn fog(y: f64) -> f64 { ss(290., 335., y) * (1. - ss(870., 920., y)) * (1. - 0.8 * ss(490., 520., y) * (1. - ss(560., 590., y))) }
    pub fn reset(&mut self) { self.age.fill(99.); }
    fn off(&self, p: V3) -> f64 { p.dist(p.max(self.lo).min(self.hi)) }
    /// walk the cloud for this camera. size: that of the picture that will ask for it
    pub fn render(&mut self, g: &mut Gfx, cam: &Cam, mirror: bool, (w, h): (u32, u32), mut scale: f64, mut steps: f64) {
        let p = cam.pos; let far = self.off(p); if !mirror { g.u.uSunK = if far > 60. { 1. } else { 1. - 0.82 * ss(190., 285., p.y) * (1. - ss(865., 925., p.y)) } as f32; }
        let vp = cam.vp(); let thin = 1. - sat((p.y - 14e3) / 16e3); let seen = Frustum::of(&vp).0.iter().all(|q| q.x * if q.x > 0. { self.hi.x } else { self.lo.x } + q.y * if q.y > 0. { self.hi.y } else { self.lo.y } + q.z * if q.z > 0. { self.hi.z } else { self.lo.z } + q.w >= 0.);
        g.u.uClR[2] = 0.; if self.away || thin <= 0. || p.y < -1.5 && !mirror || !seen { return; }
        // seen from outside it is a thing with an edge, and gets the sharper picture; far off it covers a small part of the picture, so it can have every pixel of it
        let near = (far - 1.).max(0.); let high = p.y > Y0 + YH; let out = !mirror && near > 20.; if out { scale = if near > 2200. { 1. } else { (scale * if high { 1.7 } else { 1.35 }).min(0.66) }; steps = round(steps * if high { 1.35 } else { 1.2 }); }
        let (a, b) = ((round(w as f64 * scale) as u32).max(64), (round(h as f64 * scale) as u32).max(36)); let q = &mut self.walk[if out { Eye::Above } else if mirror { Eye::Mirror } else { Eye::Main } as usize]; if q.size != (a, b) { q.size = (a, b); let d = |w, h| TexDesc::target(w, h, Fmt::Rgba16F, Samp::EDGE); for t in q.m { g.gpu.remake(t, d(a, b)); } g.gpu.remake(q.p, d(a * 2, b * 2)); }
        // a long way off the grain that hides the steps is not needed, and nor is the blur that hides the grain
        let m = self.march; let grain = if out { 1. - 0.75 * (near / 1600.).min(1.) } else { 1. }; g.u.uClD = [near, near + 46., near + 130., near + 420.].map(|x| x as f32);
        for (n, v) in [("uOut", if out { 1. } else { 0. }), ("uGrain", grain), ("uSteps", steps), ("uThin", thin), ("uFar", if out { if high { 11. } else { 14. } } else if near > 60. { 21. } else { 26. }), ("uIn", if mirror { 0. } else { Self::fog(p.y) * (-near / 60.).exp() })] { g.put1(m, n, v); }
        g.put(m, "uPx", &[1. / a as f64, 1. / b as f64]); g.putm(m, "uInv", &vp.inv()); g.put1(self.pack, "uSoft", grain); let ok = g.full(m, &Self::four(q)); for (n, t) in ["a", "b", "c", "d"].iter().zip(q.m) { g.pic(self.pack, n, t); } let ok = g.full(self.pack, &Target::to(q.p)) && ok;
        g.u.uClF = (near + 1500.) as f32; g.pic(SH, "uClT", q.p); g.u.uClR = [1. / w as f32, 1. / h as f32, if ok { 1. } else { 0. }]; g.u.uClE = [1. / a as f32, 1. / b as f32];
    }
}
