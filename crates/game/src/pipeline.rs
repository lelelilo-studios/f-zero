//! From the scene to the picture: shadows, reflection in the sea, the scene in HDR, motion blur, bloom, exposure, grade, smoothing.
use crate::gfx::*;
use crate::gpu::*;
use crate::load::Loader;
use crate::orbit;
use m3::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    pub name: &'static str, /** plainer rock, no supersampling: phones */ pub lite: bool, /** torn hulls shade every piece */ pub wreck: bool, /** clouds from above, and the big cloud: size of the picture they are worked out in, steps along each ray */ pub heaps: (f64, f64), pub cloud: (f64, f64),
    pub scale: f64, pub msaa: u32, pub near: u32, pub refl: f64, pub mb: u32, pub bloom: usize, pub foliage: f64, pub shadow: (u32, u32), pub aniso: u8,
}
pub const QUALITY: [Quality; 4] = [
    Quality { name: "low", lite: true, wreck: false, heaps: (0.34, 26.), cloud: (0.22, 34.), scale: 0.72, msaa: 1, near: 1024, refl: 0.25, mb: 6, bloom: 5, foliage: 0.45, shadow: (4096, 1024), aniso: 4 },
    Quality { name: "medium", lite: false, wreck: false, heaps: (0.40, 36.), cloud: (0.25, 46.), scale: 0.9, msaa: 4, near: 1536, refl: 0.33, mb: 10, bloom: 6, foliage: 0.75, shadow: (8192, 2048), aniso: 8 },
    Quality { name: "high", lite: false, wreck: true, heaps: (0.5, 52.), cloud: (0.34, 60.), scale: 1., msaa: 4, near: 2048, refl: 0.5, mb: 16, bloom: 6, foliage: 1., shadow: (8192, 2048), aniso: 12 },
    Quality { name: "ultra", lite: false, wreck: true, heaps: (0.6, 72.), cloud: (0.4, 76.), scale: 1.25, msaa: 4, near: 3072, refl: 0.6, mb: 16, bloom: 6, foliage: 1.2, shadow: (8192, 3072), aniso: 16 },
];
pub fn quality(n: &str) -> Quality { *QUALITY.iter().find(|q| q.name == n).unwrap_or(&QUALITY[2]) }

/// how it is at that point of the road: sun on it 0..1, sky above it 0..1, how far inside something 0..1, sand lying on it 0..1
#[derive(Clone, Copy, Default)] pub struct Here { pub sun: f64, pub sky: f64, pub inside: f64, pub sand: f64 }
/// a flame that lights the clouds from within and stirs them: how far along the road, where, its colour and how strong
#[derive(Clone, Copy, Debug, Default)] pub struct Glow { pub s: f64, pub p: V3, pub glow: [f64; 3], pub power: f64 }
pub type Late = std::pin::Pin<Box<dyn Future<Output = Result<(), String>>>>;
/// what the world does at certain moments while a picture is made
pub trait World {
    /// before anything of this picture is worked out, `cam` where it will be taken from: a world too long for one sun map moves `sun_box` here and asks for a new map with `static_dirty`
    fn focus(&mut self, _g: &mut Gfx, _p: &mut Pipeline, _s: f64) {}
    /// the eye is here, `s` metres along the road: what is there to see from here? (-1e9: from nowhere, for the maps)
    fn place(&mut self, _g: &mut Gfx, _p: &mut Pipeline, _s: f64) {}
    /// leave out what this camera cannot see; None: show all
    fn cull(&mut self, _g: &mut Gfx, _cam: Option<&Cam>) {}
    /// the sea's own maps for this moment
    fn sea(&mut self, _g: &mut Gfx, _t: f64) {}
    fn has_sea(&self) -> bool { false }
    /// the big cloud as this camera sees it
    fn clouds(&mut self, _g: &mut Gfx, _cam: &Cam, _mirror: bool, _size: (u32, u32), _scale: f64, _steps: f64) {}
    /// the clouds one looks down on
    fn heaps(&mut self, _g: &mut Gfx, _cam: &Cam, _size: (u32, u32), _q: (f64, f64)) {}
    /// photograph the ground from above, if that is about to be needed and has not been done
    fn capture(&mut self, _g: &mut Gfx, _p: &mut Pipeline) {}
    /// have ready what nothing at the start line needs: the title is up by now
    fn rest(&mut self, _g: &mut Gfx, _p: &mut Pipeline) {}
    /// how it is at that point of the road
    fn here(&self, _s: f64) -> Here { Here { sun: 1., sky: 1., inside: 0., sand: 0. } }
    /// the craft push the cloud aside, and light it
    fn stir(&mut self, _g: &mut Gfx, _dt: f64, _glows: &[Glow]) {}
    /// a new race: what the last one left in the air is gone
    fn heal(&mut self) {}
    /// how thick the cloud is at this height
    fn fog(&self, _y: f64) -> f64 { 0. }
    /// where along the road something stands over it that one hears go by, in order
    fn hoops(&self) -> &[f64] { &[] }
    /// what stirs by itself or because someone goes past
    fn drive(&mut self, _g: &mut Gfx, _race: &sim::Race, _dt: f64, _time: f64) {}
    /// what the title could do without: the ground near the road in full
    fn late(&self, _g: &Gfx, _l: &Loader) -> Late { Box::pin(async { Ok(()) }) }
    /// lightning that has struck since last asked: how far from the camera
    fn strikes(&mut self) -> Vec<f64> { vec![] }
    /// what the title may look at besides the craft: moves cam for shot i, t seconds in; None when there are no more. How long the shot lasts, and where on the road it is, unless beside the leading craft
    fn sight(&self, _i: usize, _t: f64, _cam: &mut Cam, _lead: &sim::Vis) -> Option<(f64, Option<f64>)> { None }
}
/// an explosion's light and the wave it sends through the air
#[derive(Clone, Copy, Debug)]
pub struct Boom { pub t: f64, pub p: V3, pub v: V3, pub k: f64, pub me: bool, pub wet: bool }

pub struct Pipeline {
    pub q: Quality, /** the picture is worked out smaller when the card cannot keep up */ pub dynamic: f64, pub ss: f64, pub w: u32, pub h: u32, pub rw: u32, pub rh: u32,
    pub cam: Cam, /** the eye as the ground sees it: as high up as the road stands for */ pub far: Cam, vcam: Cam,
    pub low: Vec<Node>, pub sky: Option<Node>, pub planet: Option<Node>, pub heaps: Option<Node>,
    pub static_dirty: bool, pub sun_box: Option<[f64; 6]>, pub bounds: [f64; 6],
    pub sun: Tex, near: Tex, mid: Tex, hdr_ms: Tex, pub hdr: Tex, depth: Tex, vel: Tex, tile: Tex, nbr: Tex, mb: Tex, mb2: Tex, ldr: Tex, ldr2: Tex, pub refl: Tex, refl_z: Tex, bl: Vec<Tex>, bu: Vec<Tex>, exp: [Tex; 2], tile_k: f64,
    m_vel: Mat, m_tile: Mat, m_nbr: Mat, m_mb: [Mat; 2], m_down: Vec<Mat>, m_up: Vec<Mat>, m_exp: Mat, /** the grade: uWet and uKeep are the stage's to set */ pub comp: Mat, m_fx: Mat, m_big: Mat, pub depth_mat: Mat, pub depth_inst: Mat,
    prev_vp: M4, pub first: bool, pub exposure: f64, pub fade: f64, pub blur: f64, /** colour fringes, grain, darker corners */ pub lens: [f64; 3], /** menu backing: how much darker from the left, how far; from below, how far */ pub scrim: [f64; 4], pub space: f64, pub fall: f64, pub gleam: f64, pub sun_vis: f64, pub boom: Option<Boom>, ms: u32,
}
const HALF: f64 = 0.5;
/// clip space to picture coordinates
pub const TO_UV: M4 = M4([HALF, 0., 0., 0., 0., HALF, 0., 0., 0., 0., HALF, 0., HALF, HALF, HALF, 1.]);

impl Pipeline {
    pub fn new(g: &mut Gfx, q: Quality) -> Pipeline {
        let max = g.gpu.max_size; let shadow = |g: &mut Gfx, w: u32, h: u32| g.gpu.texture(TexDesc::target(w.min(max), h.min(max), Fmt::Depth, Samp::SHADOW), None);
        let (sun, near, mid) = (shadow(g, q.shadow.0, q.shadow.1), shadow(g, q.near, q.near), shadow(g, 1024, 1024)); g.pic(SH, "uShadowS", sun); g.pic(SH, "uShadow0", near); g.pic(SH, "uShadow1", mid);
        let half = |g: &mut Gfx| g.gpu.texture(TexDesc::target(1, 1, Fmt::Rgba16F, Samp::EDGE), None);
        let one = |g: &mut Gfx| g.gpu.texture(TexDesc::target(1, 1, Fmt::R16F, Samp::NEAREST), None);
        let exp = [one(g), one(g)];
        let t: Vec<Tex> = (0..12).map(|_| half(g)).collect(); let depth_mat = g.mat("depth"); let depth_inst = g.mat("depth USE_INSTANCING");
        let (vel, tile, nbr, mb0, mb1) = (g.mat("velocity"), g.mat("vel_tile"), g.mat("vel_near"), g.mat("motion_blur"), g.mat("motion_blur"));
        let comp = g.mat("composite"); for (n, v) in [("uCA", &[1.][..]), ("uGrain", &[1.]), ("uVig", &[1.]), ("uSpeed", &[0.]), ("uWet", &[0., 9., 0.]), ("uKeep", &[0.5, 0.27, 0.]), ("uTint", &[1.025, 1., 0.965]), ("uGr", &[1., 1.10, 0.013])] { g.put(comp, n, v); }
        let fx = g.mat("fxaa"); g.put1(fx, "uSharp", 0.22); let m_exp = g.mat("exposure"); let m_big = g.mat("enlarge");
        let (m_down, m_up) = ((0..6).map(|_| g.mat("bloom_down")).collect(), (0..5).map(|_| g.mat("bloom_up")).collect());
        Pipeline { q, dynamic: 1., ss: 1., w: 0, h: 0, rw: 0, rh: 0, cam: Cam::new(75., 16. / 9., 0.5, 42000.), far: Cam::new(75., 1., 0.5, 42000.), vcam: Cam::new(75., 1., 0.5, 42000.), low: vec![], sky: None, planet: None, heaps: None, static_dirty: true, sun_box: None, bounds: [-1500., 1500., -1500., 1500., 0., 190.],
            sun, near, mid, hdr_ms: t[0], hdr: t[1], depth: t[2], vel: t[3], tile: t[4], nbr: t[5], mb: t[6], mb2: t[7], ldr: t[8], ldr2: t[9], refl: t[10], refl_z: t[11], bl: vec![], bu: vec![], exp, tile_k: 32.,
            m_vel: vel, m_tile: tile, m_nbr: nbr, m_mb: [mb0, mb1], m_down, m_up, m_exp, comp, m_fx: fx, m_big, depth_mat, depth_inst, prev_vp: M4::ID, first: true, exposure: 1., fade: 0., blur: 1., lens: [1.; 3], scrim: [0., 1., 0., 1.], space: 0., fall: 0., gleam: 0., sun_vis: 1., boom: None, ms: 0 }
    }
    /// throws a shadow, into the maps its layers name. inst: one of many, placed by its own matrices
    pub fn caster(&self, g: &mut Gfx, n: Node, mat: Option<Mat>, inst: bool) { g.style(n).depth = Some(mat.unwrap_or(if inst { self.depth_inst } else { self.depth_mat })); }

    // ---- shadows
    /// aim the sun's camera at a box: middle, half its width and height as the sun sees them, from where to where in depth. Returns the matrix into the map, and what the shader needs to know of it
    fn aim(&self, g: &Gfx, c: V3, hw: f64, hh: f64, zn: f64, zf: f64, t: Tex, bias: f64, snap: bool) -> (M4, M4, M4, [f32; 4]) {
        let l = V3::from(g.u.uSunDir.map(|x| x as f64)); let r = UP.cross(l).norm(); let u = l.cross(r); let d = g.gpu.texs[t.0 as usize].d; let (tw, th) = (2. * hw / d.w as f64, 2. * hh / d.h as f64); let mut c = c;
        // the map only ever moves by whole texels, or its edges would crawl
        if snap { let (a, b) = (c.dot(r), c.dot(u)); c = c.mad(r, round(a / tw) * tw - a).mad(u, round(b / th) * th - b); }
        let m = M4::basis(r, u, l).pos(c); let view = m.inv(); let proj = M4::ortho(-hw, hw, hh, -hh, zn, zf); (TO_UV * proj * view, view, proj, [1. / d.w as f32, 1. / d.h as f32, tw.max(th) as f32, bias as f32])
    }
    fn map(&self, g: &mut Gfx, t: Tex, view: &M4, proj: &M4, layers: u32) { let v = g.view(view, proj, ZERO, layers); let mut p = g.pass(&Target { depth: Some(t), clear_depth: true, ..Default::default() }); let s = g.scene; g.draw(&mut p, s, &v, true); g.end(p); }
    pub fn shadows(&mut self, g: &mut Gfx, focus: V3) {
        if self.static_dirty {
            let (m, v, p, x) = if let Some([x, y, z, w, h, d]) = self.sun_box { self.aim(g, v3(x, y, z), w, h, -d, d, self.sun, 0.22, true) } else {
                let b = self.bounds; let l = V3::from(g.u.uSunDir.map(|x| x as f64)); let r = UP.cross(l).norm(); let u = l.cross(r); let mut e = [[1e9f64, -1e9]; 3];
                for x in [b[0], b[1]] { for y in [b[4], b[5]] { for z in [b[2], b[3]] { let p = v3(x, y, z); for (q, v) in e.iter_mut().zip([p.dot(r), p.dot(u), p.dot(l)]) { q[0] = q[0].min(v); q[1] = q[1].max(v); } } } }
                let c = ZERO.mad(r, (e[0][0] + e[0][1]) / 2.).mad(u, (e[1][0] + e[1][1]) / 2.).mad(l, e[2][1] + 10.); self.aim(g, c, (e[0][1] - e[0][0]) / 2., (e[1][1] - e[1][0]) / 2., 0., e[2][1] - e[2][0] + 20., self.sun, 0.5, false)
            };
            g.u.uShadowMS = m.f32(); g.u.uShadowTS = x; self.map(g, self.sun, &v, &p, layer::STATIC); self.static_dirty = false;
        }
        let (m, v, p, x) = self.aim(g, focus, 26., 26., -120., 160., self.near, 0.035, true); g.u.uShadowM0 = m.f32(); g.u.uShadowT0 = x; self.map(g, self.near, &v, &p, layer::DYNAMIC | layer::NEARCAST);
        let (m, v, p, x) = self.aim(g, focus, 210., 60., -400., 400., self.mid, 0.15, true); g.u.uShadowM1 = m.f32(); g.u.uShadowT1 = x; self.map(g, self.mid, &v, &p, layer::DYNAMIC);
    }

    // ---- sizes
    /// change the tier while running; only the big sun map keeps its size
    pub fn set_quality(&mut self, g: &mut Gfx, q: Quality) { if q.near != self.q.near { g.gpu.remake(self.near, TexDesc::target(q.near, q.near, Fmt::Depth, Samp::SHADOW)); } self.q = q; self.static_dirty = true; self.rw = 0; if self.w > 0 { self.alloc(g); } }
    pub fn size(&mut self, g: &mut Gfx, w: u32, h: u32) { self.w = w; self.h = h; g.gpu.screen_size(w, h); self.alloc(g); }
    fn alloc(&mut self, g: &mut Gfx) {
        let q = self.q; let s = q.scale * self.dynamic * if q.lite || self.dynamic < 1. || q.scale > 1. { 1. } else { self.ss }; let (w, h) = ((round(self.w as f64 * s) as u32 & !1).max(320), (round(self.h as f64 * s) as u32 & !1).max(180)); if (self.rw, self.rh, self.ms) == (w, h, q.msaa) { return; }
        (self.rw, self.rh, self.ms) = (w, h, q.msaa); g.u.uRH = h as f32; let half = |w: u32, h: u32| TexDesc::target(w, h, Fmt::Rgba16F, Samp::EDGE); let near = |w: u32, h: u32| TexDesc::target(w, h, Fmt::Rgba16F, Samp::NEAREST);
        let k = (round(h as f64 / 1080. * 32. / 8.) * 8.).max(16.); self.tile_k = k; let (tw, th) = ((w as f64 / k).ceil() as u32, (h as f64 / k).ceil() as u32); let ms = if q.msaa > 1 { (w, h) } else { (1, 1) };
        for (t, d) in [(self.hdr_ms, half(ms.0, ms.1).samples(q.msaa)), (self.hdr, half(w, h)), (self.depth, TexDesc::target(w, h, Fmt::Depth, Samp::NEAREST).samples(q.msaa)), (self.mb, half(w, h)), (self.mb2, half(w, h)), (self.vel, near(w, h)), (self.tile, near(tw, th)), (self.nbr, near(tw, th)), (self.ldr, TexDesc::target(w, h, Fmt::Rgba8, Samp::EDGE)), (self.ldr2, TexDesc::target(w, h, Fmt::Rgba8, Samp::EDGE))] { g.gpu.remake(t, d); }
        let (a, b) = ((round(w as f64 * q.refl) as u32).max(1), (round(h as f64 * q.refl) as u32).max(1)); g.gpu.remake(self.refl, half(a, b).mips()); g.gpu.remake(self.refl_z, TexDesc::target(a, b, Fmt::Depth, Samp::NEAREST));
        for t in self.bl.drain(..).chain(self.bu.drain(..)) { g.gpu.drop_tex(t); } let (mut a, mut b) = (w >> 1, h >> 1); for _ in 0..q.bloom { self.bl.push(g.gpu.texture(half(a, b), None)); self.bu.push(g.gpu.texture(half(a, b), None)); a = (a >> 1).max(2); b = (b >> 1).max(2); }
        let m = if q.msaa > 1 { "velocity MS" } else { "velocity" }; if g.mat_name(self.m_vel) != m { g.reprogram(self.m_vel, m); }
        self.cam.aspect = self.w as f64 / self.h as f64; self.first = true;
    }
    /// a step's picture by name, for the tests
    pub fn step(&self, n: &str) -> Tex { match n { "hdr" => self.hdr, "vel" => self.vel, "mb" => self.mb, "mb2" => self.mb2, "bloom" => self.bu[0], "down" => self.bl[0], "exp" => self.exp[0], "ldr" => self.ldr, "refl" => self.refl, _ => panic!("no step {n}") } }
    fn scene_target(&self) -> Target { if self.ms > 1 { Target { color: vec![(self.hdr_ms, 0, 0)], resolve: Some(self.hdr), depth: Some(self.depth), clear: Some([0.; 4]), clear_depth: true, drop_color: true, ..Default::default() } } else { Target { color: vec![(self.hdr, 0, 0)], depth: Some(self.depth), clear: Some([0.; 4]), clear_depth: true, ..Default::default() } } }
    fn refl_target(&self) -> Target { Target { color: vec![(self.refl, 0, 0)], depth: Some(self.refl_z), clear: Some([0.; 4]), clear_depth: true, drop_depth: true, ..Default::default() } }
    /// have every pipeline built that the scene as it is now will need. rare: those for what the title does not show, or the others
    pub fn warm(&self, g: &mut Gfx, root: Node, rare: bool) {
        let (a, b, z) = (g.kind(&self.scene_target()), g.kind(&self.refl_target()), g.kind(&Target { depth: Some(self.sun), ..Default::default() })); g.update_world(root);
        for n in g.family(root) { let l = g.at(n).layers; if g.at(n).rare != rare { continue; } let mut k = vec![]; if l & (layer::MAIN | layer::LOW) != 0 { k.push(a); } if l & layer::REFLECT != 0 && self.q.refl > 0. { k.push(b); } g.warm_one(n, &k, false); if g.at(n).depth.is_some() { g.warm_one(n, &[z], true); } }
        if !rare { let h = Target::to(self.hdr); let l = Target::to(self.ldr); for m in [self.m_vel, self.m_tile, self.m_nbr, self.m_mb[0], self.m_down[0], self.m_up[0]] { g.warm_full(m, &h); } g.warm_full(self.m_exp, &Target::to(self.exp[0])); for m in [self.comp, self.m_fx] { g.warm_full(m, &l); } for m in [self.m_fx, self.m_big] { g.warm_full(m, &Target::to(Tex::SCREEN)); } }
    }

    // ---- one picture
    fn reflection(&mut self, g: &mut Gfx, world: &mut dyn World) {
        let y = self.cam.world.0[13]; let on = 1. - sat((self.cam.pos.y - orbit::AIR + 90.) / 80.); g.put1(SH, "uReflOn", 0.); if g.u.uOrb[2] > 0.5 || on <= 0. || y < 0.5 { return; }
        let f = |v: V3| v3(v.x, -v.y, v.z); let (p, d, u) = (f(self.cam.world.origin()), f(self.cam.fwd()), f(self.cam.world.col(1))); let mut v = self.vcam.clone(); v.pos = p; v.up = u; v.look_at(p + d); v.proj = self.cam.proj; v.proj_inv = self.cam.proj_inv; v.place(); self.vcam = v.clone();
        let s = g.gpu.texs[self.refl.0 as usize].d; world.clouds(g, &v, true, (s.w, s.h), 0.3, 26.); let keep = g.u; g.u.uCam = p.f32(); g.u.uRefl = 1.; g.u.uClipY = -0.4; let w = g.view(&v.inv, &v.proj, p, layer::REFLECT);
        let mut q = g.pass(&self.refl_target()); let sc = g.scene; g.draw(&mut q, sc, &w, false); g.end(q); g.u = keep; g.mips(self.refl); g.putm(SH, "uReflM", &(TO_UV * v.vp())); g.pic(SH, "tRefl", self.refl); g.put1(SH, "uReflOn", on);
    }
    /// dt: since the last picture; t: the world's clock; focus: what the sharp shadow map is centred on; at: metres along the road
    pub fn render(&mut self, g: &mut Gfx, world: &mut dyn World, dt: f64, t: f64, focus: V3, at: f64) {
        self.alloc(g); g.begin(); self.cam.project(); self.cam.place(); let cam = self.cam.clone(); let eye = cam.pos; g.u.uTime = t as f32; g.u.uCam = eye.f32(); let root = g.scene; world.focus(g, self, at); g.update_world(root); if self.static_dirty { world.place(g, self, -1e9); }
        // the eye as the ground sees it: the same place on the map, but as high up as this piece of road stands for
        let vy = orbit::altitude(&g.u, eye.y); let mut far = cam.clone(); if eye.y > 430. && self.planet.is_some() { far.near = ((eye.y - 420.) * 0.7).min(300.); far.project(); } far.world.0[13] = vy; far.pos = v3(eye.x, vy, eye.z); far.inv = far.world.inv(); self.far = far.clone();
        let map = self.static_dirty; if map { world.cull(g, None); g.update_world(root); } self.shadows(g, focus); if map { g.submit(); } /* what is swapped for a coarser or finer mesh below may stand elsewhere, and the card sees a thing's last place in all that is handed over at once */ world.capture(g, self); world.cull(g, Some(&far)); world.place(g, self, at); world.sea(g, t); g.update_world(root); if world.has_sea() && self.q.refl > 0. { self.reflection(g, world); }
        let vp = cam.vp(); let ivp = vp.inv(); { let mut v = far.inv; v = v.pos(ZERO); g.putm(SH, "uRay", &(cam.proj * v).inv()); }
        world.clouds(g, &far, false, (self.rw, self.rh), self.q.cloud.0, self.q.cloud.1); let tg = self.scene_target();
        if g.u.uOrb[2] > 0.5 {
            // high up: first the world below, from as high as the road stands for; then, over it, what is near
            let on: Vec<bool> = self.low.iter().map(|n| g.at(*n).visible).collect(); g.putm(SH, "uVPs", &far.vp()); let near = g.u.uCam; g.u.uCam = far.pos.f32(); world.heaps(g, &far, (self.rw, self.rh), self.q.heaps); let v = g.view(&far.inv, &far.proj, far.pos, layer::LOW);
            if let Some(p) = self.planet { g.show(p, true); } let mut q = g.pass(&Target { resolve: None, drop_color: false, drop_depth: true, ..tg.clone() }); g.draw(&mut q, root, &v, false); g.end(q); if let Some(p) = self.planet { g.show(p, false); }
            g.u.uCam = near; g.u.uSink = 1.; for n in &self.low { g.show(*n, false); } if let Some(s) = self.sky { g.show(s, false); } let v = g.view(&cam.inv, &cam.proj, eye, layer::MAIN); let mut q = g.pass(&Target { clear: None, ..tg }); g.draw(&mut q, root, &v, false); g.end(q);
            if let Some(s) = self.sky { g.show(s, true); } for (n, o) in self.low.iter().zip(on) { g.show(*n, o); } g.u.uSink = 0.;
        } else { let v = g.view(&cam.inv, &cam.proj, eye, layer::MAIN); let mut q = g.pass(&tg); g.draw(&mut q, root, &v, false); g.end(q); }
        self.post(g, dt, t, &vp, &ivp); g.submit();
    }
    fn post(&mut self, g: &mut Gfx, dt: f64, t: f64, vp: &M4, ivp: &M4) {
        let px = [1. / self.rw as f64, 1. / self.rh as f64]; let mut src = self.hdr; if self.first { self.prev_vp = *vp; } let dim = |g: &Gfx, t: Tex| { let d = g.gpu.texs[t.0 as usize].d; [1. / d.w as f64, 1. / d.h as f64] };
        if self.q.mb > 0 && self.blur > 0. {
            let (v, k) = (self.m_vel, self.tile_k); g.pic(v, "tC", self.hdr); g.pic(v, "tD", self.depth); g.putm(v, "uInv", ivp); g.putm(v, "uPrev", &self.prev_vp); g.put(v, "uPx", &px); let wet = g.val(self.comp, "uWet")[2] as f64;
            g.put1(v, "uAmt", self.blur * 0.5 * (1. - 0.5 * wet) * ((1. / 60.) / dt.max(1. / 400.)).min(2.2)); g.put1(v, "uMax", (k * 1.6).min(self.q.mb as f64 * 4.6 + 6.)); let mut ok = g.full(v, &Target::to(self.vel));
            g.pic(self.m_tile, "t", self.vel); g.put1(self.m_tile, "uK", k); ok &= g.full(self.m_tile, &Target::to(self.tile)); g.pic(self.m_nbr, "t", self.tile); ok &= g.full(self.m_nbr, &Target::to(self.nbr));
            for (i, (m, from, to)) in [(self.m_mb[0], self.hdr, self.mb), (self.m_mb[1], self.mb, self.mb2)].into_iter().enumerate() { g.pic(m, "tC", from); g.pic(m, "tV", self.vel); g.pic(m, "tN", self.nbr); g.put(m, "uPx", &px); g.put1(m, "uN", self.q.mb as f64); g.put1(m, "uK", k); g.put1(m, "uFill", i as f64); ok &= g.full(m, &Target::to(to)); } if ok { src = self.mb2; }
        }
        self.prev_vp = *vp;
        let mut s = src; for i in 0..self.bl.len() { let (m, b) = (self.m_down[i], self.bl[i]); g.pic(m, "t", s); let d = dim(g, s); g.put(m, "uPx", &d); g.put1(m, "uFirst", if i == 0 { 1. } else { 0. }); g.full(m, &Target::to(b)); s = b; }
        let mut up = *self.bl.last().unwrap(); for i in (0..self.bl.len() - 1).rev() { let m = self.m_up[i]; g.pic(m, "t", up); g.pic(m, "u", self.bl[i]); let d = dim(g, up); g.put(m, "uPx", &d); g.put1(m, "uW", 1.); g.full(m, &Target::to(self.bu[i])); up = self.bu[i]; }
        { let m = self.m_exp; g.pic(m, "t", self.bl[3.min(self.bl.len() - 1)]); g.pic(m, "p", self.exp[0]); g.put1(m, "uDt", dt); g.put1(m, "uFirst", if self.first { 1. } else { 0. }); g.put(m, "uKey", &[0.46, 0.61, (4.5 - 1.3 * g.u.uOrb[3] as f64 - 2.1 * self.space) * (1. - 0.45 * self.fall)]); g.full(m, &Target::to(self.exp[1])); self.exp.swap(0, 1); }
        let c = self.comp; g.pic(c, "tC", src); g.pic(c, "tB", up); g.pic(c, "tE", self.exp[0]); g.put(c, "uPx", &px); g.put1(c, "uT", t); g.put1(c, "uBias", self.exposure * (1. + self.gleam)); g.put1(c, "uFade", self.fade); g.put1(c, "uCA", self.lens[0]); g.put1(c, "uGrain", self.lens[1]); g.put1(c, "uVig", self.lens[2]); g.put(c, "uScr", &self.scrim);
        let (mut boom, mut glare, mut flash) = ([0.; 4], [1., 0.72, 0.45, 0.], [0.; 3]); let eye = V3::from(g.u.uCam.map(|x| x as f64));
        if let Some(b) = self.boom { let a = t - b.t; if (0. ..0.6).contains(&a) {
            let q = b.p.mad(b.v, (1. - (-0.62 * a).exp()) / 0.62); let d = q.dist(eye).max(1.); let w = 1. / (1. + (d / 45.).powi(2)); let z = q.at(vp); let f = if z.z < 1. { 1. } else { 0. }; let r = (3. + 175. * a) / d * self.cam.proj.0[5] * 0.5;
            boom = [z.x * 0.5 + 0.5, z.y * 0.5 + 0.5, r, f * b.k * (1. - a / 0.42).max(0.).powf(1.5) * sat((1.9 - r) / 0.5) * (w * 2.).min(1.)]; glare[3] = f * b.k * (-a * if b.me { 26. } else { 15. }).exp() * (1. - a / if b.me { 0.07 } else { 0.13 }).max(0.) * (0.35 + w);
            let h = b.k * w * (-a * if b.me { 80. } else { 36. }).exp() * if b.me { 0.50 } else { 0.36 }; if b.wet { flash = [h * 0.30, h * 0.62, h * 0.66]; glare = [0.5, 0.95, 1., glare[3] * 0.5]; boom[3] *= 1.5; } else { flash = [h, h * 0.86, h * 0.66]; }
        } }
        g.put(c, "uBoom", &boom); g.put(c, "uGlare", &glare); g.put(c, "uFlash", &flash); let sd = V3::from(g.u.uSunDir.map(|x| x as f64)); let l = (sd * 1e4 + eye).at(vp); let fw = self.cam.fwd().dot(sd); g.put(c, "uSun", &[l.x * 0.5 + 0.5, l.y * 0.5 + 0.5, if fw > 0. { self.sun_vis * (1. - l.x.abs().max(l.y.abs()) * 0.75).max(0.) } else { 0. }]);
        g.full(c, &Target::to(self.ldr)); let f = self.m_fx; g.pic(f, "t", self.ldr); g.put(f, "uPx", &px); g.put1(f, "uStar", if self.q.msaa > 1 && g.u.uOrb[1] > 0.3 { 1. } else { 0. });
        if (self.rw as f64) < self.w as f64 * 0.98 { g.full(f, &Target::to(self.ldr2)); g.pic(self.m_big, "t", self.ldr2); g.full(self.m_big, &Target::to(Tex::SCREEN)); } else { g.full(f, &Target::to(Tex::SCREEN)); } self.first = false;
    }
}
