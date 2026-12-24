//! The shallows: the shape of the sea floor (which the sea's shader reads to colour the water), the sand where it comes up for air, and what grows on it.
use super::Paint;
use super::foliage::Plants;
use crate::gfx::*;
use crate::gpu::*;
use crate::pipeline::Pipeline;
use m3::*;
use sim::Track;
use std::collections::HashMap;
use std::f64::consts::PI;

/// metres above the sea, and how far it is to the nearest cliff
pub struct Bed { pub n: usize, /** metres a cell */ pub k: f64, pub x0: f64, pub z0: f64, pub w: f64, pub h: Vec<f32>, shore: Vec<u8> }
impl Bed {
    /// from bed.webp: height above the sea, and how much coral. `shore`: the shore map, for the distance to the rock; both of one size and over the same square `at` (x, z, side)
    pub fn read(g: &mut Gfx, bed: &(u32, u32, Vec<u8>), shore: &(u32, u32, Vec<u8>), at: [f64; 3]) -> Result<Bed, String> {
        let n = bed.0 as usize; if bed.1 != bed.0 || (shore.0, shore.1) != (bed.0, bed.1) { return Err("the sea floor and the shore are not of one size".into()); } let [x0, z0, w] = at;
        let lut: Vec<f32> = (0..256).map(|i| { let e = i as f64 / 255.; (if e < 0.75 { -16. * (1. - e / 0.75).powi(2) } else { 4. * ((e - 0.75) / 0.25).powi(2) }) as f32 }).collect(); let hl: Vec<[u8; 2]> = lut.iter().map(|x| half(*x as f64).to_le_bytes()).collect(); let cl: Vec<[u8; 2]> = (0..256).map(|i| half(i as f64 / 255.).to_le_bytes()).collect();
        let (mut h, mut px) = (Vec::with_capacity(n * n), Vec::with_capacity(n * n * 4)); for q in bed.2.chunks_exact(4) { h.push(lut[q[0] as usize]); px.extend_from_slice(&hl[q[0] as usize]); px.extend_from_slice(&cl[q[1] as usize]); }
        let t = g.gpu.texture(TexDesc::new(n as u32, n as u32, Fmt::Rg16F, Samp::EDGE.aniso(4)).mips(), Some(&px)); g.pic(SH, "tBed", t); g.put(SH, "uBedR", &[x0, z0, 1. / w, 1.]);
        Ok(Bed { n, k: w / n as f64, x0, z0, w, h, shore: shore.2.chunks_exact(4).map(|q| q[0]).collect() })
    }
    fn at(&self, f: impl Fn(usize) -> f64, x: f64, z: f64) -> f64 {
        let n = self.n; let e = n as f64 - 1.001; let (a, b) = (clamp((x - self.x0) / self.k - 0.5, 0., e), clamp((z - self.z0) / self.k - 0.5, 0., e)); let (i, j) = (a as usize, b as usize); let (p, q, o) = (a - i as f64, b - j as f64, j * n + i); lerp(lerp(f(o), f(o + 1), p), lerp(f(o + n), f(o + n + 1), p), q)
    }
    pub fn height(&self, x: f64, z: f64) -> f64 { self.at(|i| self.h[i] as f64, x, z) }
    pub fn rock(&self, x: f64, z: f64) -> f64 { self.at(|i| self.shore[i] as f64 / 255. * 64., x, z) }
}

/// half the side of the square that `far_shallows` pictures, in metres
pub const FAR: f64 = 13000.;
/// the far islands have shallows too. They are seen from above on the way up, and need no more than a soft ring: the outline of the rock, spread by a hundred metres or two.
/// roots: what is rock or land, as it stands when the bakes run; a node in `own` is drawn with a mask of its own
pub fn far_shallows(g: &mut Gfx, roots: &[Node], own: Vec<(Node, Mat)>) {
    const N: u32 = 1024; let d = TexDesc::target(N, N, Fmt::Rg16F, Samp::EDGE); let (a, b, z) = (g.gpu.texture(d, None), g.gpu.texture(d, None), g.gpu.texture(TexDesc::target(N, N, Fmt::Depth, Samp::NEAREST), None)); g.pic(SH, "tFar", a);
    let (one, many) = (g.mat("shoal_height"), g.mat("shoal_height USE_INSTANCING")); let to = Target { color: vec![(a, 0, 0)], depth: Some(z), clear: Some([0.; 4]), clear_depth: true, drop_depth: true, ..Default::default() }; let kind = g.kind(&to);
    let all: Vec<Node> = roots.iter().flat_map(|r| g.family(*r)).filter(|n| g.at(*n).geo.is_some()).collect();
    // each goes back to what it wore as soon as it is drawn
    let dress = move |g: &mut Gfx| -> Vec<(Node, Option<Mat>)> { all.iter().map(|n| { let was = g.at(*n).mat; let m = own.iter().find(|o| o.0 == *n).map(|o| o.1).unwrap_or_else(|| if was.is_some_and(|m| g.mat_name(m).contains("USE_INSTANCING")) { many } else { one }); g.style(*n).mat = Some(m); (*n, was) }).collect() };
    let was = dress(g); for (n, _) in &was { g.warm_one(*n, &[kind], false); } for (n, m) in was { g.style(n).mat = m; }
    let blur = [([1. / N as f64, 0.], 0., a, b), ([0., 1. / N as f64], 1., b, a)].map(|(d, cut, from, to)| { let m = g.mat("shoal_blur"); g.pic(m, "t", from); g.put(m, "d", &d); g.put1(m, "uCut", cut); g.warm_full(m, &Target::to(to)); (m, to) }); let roots = roots.to_vec();
    g.bake_with(move |g| {
        let s = g.scene; g.update_world(s); let was = dress(g); let e = v3(0., 1000., 0.); let q = M4::look(e, ZERO, v3(0., 0., 1.)).pos(e).inv(); let v = g.view(&q, &M4::ortho(-FAR, FAR, FAR, -FAR, 1., 2000.), e, layer::MAIN);
        let mut p = g.pass(&to); for r in &roots { g.draw(&mut p, *r, &v, false); } g.end(p); for (n, m) in was { g.style(n).mat = m; } for (m, t) in blur { g.full(m, &Target::to(t)); }
    });
    g.bake_with(move |g| { g.gpu.drop_tex(b); g.gpu.drop_tex(z); });
}

/// one coconut palm in unit form. Position: x, y, z in the part's own frame; aT: part (0 stem, 1 frond), along, across, which frond
fn palm(fine: bool) -> Shape {
    let (mut p, mut t, mut i) = (vec![], vec![], vec![]); let (rows, sides, nf, seg) = if fine { (9, 7, 21, 7) } else { (3, 4, 13, 3) }; let mut n = 0u32; let mut v = |a: [f64; 3], b: [f64; 4]| { p.extend(a.map(|x| x as f32)); t.extend(b.map(|x| x as f32)); n += 1; n - 1 };
    for a in 0..=rows { for j in 0..sides { let h = a as f64 / rows as f64; let (s, c) = (j as f64 / sides as f64 * 6.2832).sin_cos(); v([c, h, s], [0., h, j as f64 / sides as f64, 0.]); if a < rows { let (q, r) = (a * sides + j, a * sides + (j + 1) % sides); i.extend([q, q + sides, r, r, q + sides, r + sides]); } } }
    for f in 0..nf { for e in [-1., 1.] { let mut b = u32::MAX; for a in 0..=seg { for x in [0., 1.] { let h = a as f64 / seg as f64; b = b.min(v([x * e, h, 0.], [1., h, x * e, (f as f64 + 0.5) / nf as f64])); } } for a in 0..seg { let q = b + a * 2; i.extend(if e > 0. { [q, q + 1, q + 3, q, q + 3, q + 2] } else { [q, q + 3, q + 1, q, q + 2, q + 3] }); } } }
    Shape::new().f("position", 3, &p).f("aT", 4, &t).index(i)
}

/// the palms of one degree of detail, those of them that are in view
struct Grove { node: Node, geo: Geo, p: Vec<f32>, r: Vec<f32> }
/// the sand and the palms, and low scrub for the foliage's batch
pub struct Shoals { pub group: Node, /** x y z height, the way it leans, how far, chance, how broad its crown is */ pub palms: Vec<[f64; 8]>, pub scrub: Plants, groves: [Grove; 2], lite: bool }

impl Shoals {
    pub fn new(g: &mut Gfx, pipe: &Pipeline, track: &Track, bed: &Bed, t: &Paint) -> Shoals {
        let scene = g.scene; let group = g.node(scene); let (n, k, x0, z0, h) = (bed.n, bed.k, bed.x0, bed.z0, &bed.h); let (m, s) = (n / 2, k * 2.); let mut rng = Mulberry::new(2024); let mut r = || rng.next(); let sand = g.mat("sand"); g.pic(sand, "tN2", t.scrub_n); g.pic(sand, "tG", t.scrub_d);
        // ---- sand: one sheet per 512 m square, only where the floor comes within reach of the surface
        let hv = |i: isize, j: isize| { let e = n as isize - 2; let q = ((j * 2).clamp(0, e) * n as isize + (i * 2).clamp(0, e)) as usize; (h[q] as f64 + h[q + 1] as f64 + h[q + n] as f64 + h[q + n + 1] as f64) / 4. }; const C: usize = 128; let mut id = vec![u32::MAX; (C + 1) * (C + 1)];
        for cj in (0..m).step_by(C) { for ci in (0..m).step_by(C) {
            id.fill(u32::MAX); let (mut p, mut nn, mut ix) = (vec![], vec![], vec![]);
            let mut vert = |i: usize, j: usize| { let o = &mut id[(j - cj) * (C + 1) + i - ci]; if *o == u32::MAX { *o = p.len() as u32 / 3; let (i, j) = (i as isize, j as isize); let (a, b) = (hv(i - 1, j) - hv(i + 1, j), hv(i, j - 1) - hv(i, j + 1)); let l = hypot3(a, 2. * s, b); p.extend([x0 + (i as f64 + 0.5) * s, hv(i, j), z0 + (j as f64 + 0.5) * s].map(|x| x as f32)); nn.extend([a / l, 2. * s / l, b / l].map(|x| x as f32)); } *o };
            for j in cj..(cj + C).min(m - 1) { for i in ci..(ci + C).min(m - 1) { let q = |a: usize, b: usize| hv(i as isize + a as isize, j as isize + b as isize); let top = q(0, 0).max(q(1, 0)).max(q(0, 1)).max(q(1, 1)); if top < -0.55 { continue; } let (x, z) = (x0 + (i as f64 + 1.) * s, z0 + (j as f64 + 1.) * s); if top < -0.2 && bed.rock(x, z) < 1. { continue; } let (p, q, s, t) = (vert(i, j), vert(i + 1, j), vert(i, j + 1), vert(i + 1, j + 1)); ix.extend([p, s, q, q, s, t]); } }
            if ix.is_empty() { continue; } let geo = g.geo(Shape::new().f("position", 3, &p).f("normal", 3, &nn).index(ix)); let q = g.mesh(group, geo, sand); let d = g.style(q); d.name = "sand".into(); d.layers = layer::MAIN | layer::REFLECT | layer::LOW;
        } }
        // ---- what grows on it. Palms keep their distance from each other, from the cliffs and from the road, and lean out over the water
        let mut cell: HashMap<(i32, i32), u32> = HashMap::new(); let key = |x: f64, z: f64, k: f64| ((x / k).floor() as i32, (z / k).floor() as i32); let mut rc: HashMap<(i32, i32), Vec<V3>> = HashMap::new(); let mut q = 0.; while q < track.length { let p = track.frame(q).p; let (a, b) = key(p.x, p.z, 40.); for i in -1..2 { for j in -1..2 { rc.entry((a + i, b + j)).or_default().push(p); } } q += 10.; }
        let clear = |x: f64, z: f64, top: f64| !rc.get(&key(x, z, 40.)).is_some_and(|l| l.iter().any(|p| (p.x - x).hypot(p.z - z) < 27. && p.y < top + 9.)); let lat = |x: f64, z: f64| (x * 0.031 + 1.3).sin() * (z * 0.027 - 0.7).cos() + 0.6 * (x * 0.011 - z * 0.017).sin(); let (mut palms, mut fp, mut fq): (Vec<[f64; 8]>, Vec<f32>, Vec<f32>) = (vec![], vec![], vec![]);
        for _ in 0..700000 {
            if palms.len() >= 1500 { break; } let i = (r() * n as f64) as usize; let j = (r() * n as f64) as usize; let hh = h[j * n + i] as f64; if hh < 0.95 { continue; } let x = x0 + (i as f64 + r()) * k; let z = z0 + (j as f64 + r()) * k; let rk = bed.rock(x, z); if rk < 4. || r() > 0.36 + 0.7 * lat(x, z) + (hh - 1.) * 0.35 { continue; }
            let near = cell.get(&key(x, z, 6.)).copied().unwrap_or(0); if near > 1 { continue; } let tall = lerp(8., 15.5, r().powf(0.8)); if !clear(x, z, hh + tall) { continue; }
            let (gx, gz) = (bed.height(x + 6., z) - bed.height(x - 6., z), bed.height(x, z + 6.) - bed.height(x, z - 6.)); let gl = gx.hypot(gz); let out = if gl > 0.35 { (-gz).atan2(-gx) + (r() - 0.5) * 1.5 } else { r() * 6.28 }; cell.insert(key(x, z, 6.), near + 1); palms.push([x, bed.height(x, z) - 0.15, z, tall, out, lerp(0.05, 0.34, r().powf(1.6)) * if gl > 0.35 { 1.25 } else { 0.7 }, r(), lerp(0.86, 1.1, r())]);
            for _ in 0..(r() * 3.4) as i32 { let a = r() * 6.28; let e = 1.5 + r() * 5.; let (u, w) = (x + a.cos() * e, z + a.sin() * e); let y = bed.height(u, w); if y < 1.05 || !clear(u, w, y + 6.) { continue; } let tree = r() < 0.16; fp.extend([u, y - 0.25, w, if tree { lerp(0.55, 0.95, r()) } else { lerp(0.45, 0.95, r()) }].map(|x| x as f32)); fq.extend([if tree { (r() * 3.).floor() } else { 4. + (r() * 4.).floor() }, r(), 0.9].map(|x| x as f32)); }
        }
        // scrub thickets behind the beaches, where sand meets rock
        let mut c = 0; for _ in 0..120000 {
            if c >= 1500 { break; } let i = (r() * n as f64) as usize; let j = (r() * n as f64) as usize; let hh = h[j * n + i] as f64; if hh < 1.35 { continue; } let x = x0 + (i as f64 + r()) * k; let z = z0 + (j as f64 + r()) * k; let rk = bed.rock(x, z); if rk > 9. && r() > 0.30 + 0.55 * lat(x + 90., z) || rk < 0.8 || !clear(x, z, hh + 6.) { continue; }
            let tree = rk < 9. && r() < 0.35; fp.extend([x, bed.height(x, z) - 0.3, z, if tree { lerp(0.7, 1.25, r()) } else { lerp(0.55, 1.15, r()) }].map(|x| x as f32)); fq.extend([if tree { (r() * 4.).floor() } else { 4. + (r() * 4.).floor() }, r(), 0.85].map(|x| x as f32)); c += 1;
        }
        // without multisampling a leaf is there or it is not
        let (leaf, shade) = (g.mat(if pipe.q.msaa > 1 { "palm CUT=.06" } else { "palm CUT=.45" }), g.mat("palm_depth")); let p: Vec<f32> = palms.iter().flat_map(|p| [0, 1, 2, 3].map(|i| p[i] as f32)).collect(); let q: Vec<f32> = palms.iter().flat_map(|p| [4, 5, 6, 7].map(|i| p[i] as f32)).collect();
        let groves = [(true, "palms"), (false, "palms_far")].map(|(fine, name)| { let geo = g.geo(palm(fine).live_inst("iP", 4, &p).live_inst("iR", 4, &q)); let node = g.mesh(group, geo, leaf); pipe.caster(g, node, Some(shade), true); let d = g.style(node); d.cull = false; d.name = name.into(); d.order = 3; d.layers = layer::MAIN | layer::STATIC | layer::LOW | if pipe.q.refl > 0.3 { layer::REFLECT } else { 0 }; Grove { node, geo, p: Vec::with_capacity(p.len()), r: Vec::with_capacity(p.len()) } });
        Shoals { group, palms, scrub: Plants { p: fp, q: fq }, groves, lite: pipe.q.lite }
    }
    /// keep only the palms in view, the near ones in full. None: every one, in the light form, for the baked sun shadow
    pub fn cull(&mut self, g: &mut Gfx, cam: Option<&Cam>) {
        for l in &mut self.groves { l.p.clear(); l.r.clear(); } let mut put = |i: usize, p: &[f64; 8]| { let l = &mut self.groves[i]; for k in 0..4 { l.p.push(p[k] as f32); l.r.push(p[k + 4] as f32); } };
        match cam {
            None => for p in &self.palms { put(1, p); },
            Some(c) => {
                let e = c.world.origin(); let back = c.world.col(2); let ch = (((c.fov * PI / 360.).tan() * 1f64.hypot(c.aspect)).atan() + 0.12).cos(); let (reach, step) = if self.lite { (900., 60.) } else { (1700., 130.) };
                for p in &self.palms { let q = v3(p[0] - e.x, p[1] + 6. - e.y, p[2] - e.z); let d = q.len(); if d > reach || d > 30. && -q.dot(back) / d < ch - 14. / d { continue; } put((d >= step) as usize, p); }
            }
        }
        for l in &self.groves { let n = l.p.len() / 4; g.show(l.node, n > 0); if n > 0 { g.rewrite(l.geo, "iP", 0, &l.p); g.rewrite(l.geo, "iR", 0, &l.r); g.g(l.geo).instances = n as u32; } }
    }
}
