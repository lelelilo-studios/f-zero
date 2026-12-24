//! The city across the strait. Its plan is drawn once, offline (tools/build_city.py): shore, hills, districts, every street and roof. Here the ground is raised from that plan, the towers
//! and all the larger blocks stand up as solids on the very lots they have on it, and the small houses stay what they are from any distance they are ever seen: roofs on the picture.
use super::kit::*;
use super::structs::{B, HARD, Yard, lamp};
use crate::gfx::*;
use crate::gpu::*;
use m3::*;
use sim::J;
use std::collections::HashMap;

/// the plan as numbers: height of the ground, distance to the shore (land above nought), how built-up
struct Plan<'a> { px: &'a [u8], n: usize, m: usize, sq: [f64; 4] }
impl Plan<'_> {
    fn at(&self, ch: usize, f: impl Fn(f64) -> f64, x: f64, z: f64) -> f64 {
        let [x0, z0, w, d] = self.sq; let (n, m) = (self.n, self.m); let (a, b) = (clamp((x - x0) / w * n as f64 - 0.5, 0., n as f64 - 1.001), clamp((z - z0) / d * m as f64 - 0.5, 0., m as f64 - 1.001)); let (i, j) = (a as usize, b as usize); let (p, q, o) = (a - i as f64, b - j as f64, (j * n + i) * 4 + ch);
        let v = |o: usize| f(self.px[o] as f64); lerp(lerp(v(o), v(o + 4), p), lerp(v(o + n * 4), v(o + n * 4 + 4), p), q)
    }
    fn height(&self, x: f64, z: f64) -> f64 { self.at(0, |x| (x / 255.).powi(2) * 256., x, z) }
    fn shore(&self, x: f64, z: f64) -> f64 { self.at(1, |x| (x - 128.) / 2., x, z) }
    fn town(&self, x: f64, z: f64) -> f64 { self.at(2, |x| x / 255., x, z) }
}
fn base64(s: &str) -> Vec<u8> {
    let mut o = Vec::with_capacity(s.len() / 4 * 3); let (mut w, mut n) = (0u32, 0); for c in s.bytes() { let d = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue }; w = w << 6 | d as u32; n += 6; if n >= 8 { n -= 8; o.push((w >> n) as u8); } } o
}

/// the ground, and what it is drawn with where only its outline counts
pub struct Land { pub node: Node, pub mask: Mat }
/// city: city.json; map: the plan's pixels; tex: the picture of it. The buildings go into the yard
pub fn build(g: &mut Gfx, parent: Node, y: &mut Yard, city: &J, map: &(u32, u32, Vec<u8>), tex: Tex) -> Land {
    let mut rng = Mulberry::new(77); let mut r = || rng.next(); let sq = city["sq"].n::<4>(); let [x0, z0, w, d] = sq; let plan = Plan { px: &map.2, n: map.0 as usize, m: map.1 as usize, sq };
    // ---- the ground
    let land = {
        const S: f64 = 32.; let (nx, nz) = (round(w / S) as usize, round(d / S) as usize); let (mut p, mut n, mut ix) = (vec![], vec![], vec![]); let mut id = vec![u32::MAX; (nx + 1) * (nz + 1)]; let h = |x: f64, z: f64| plan.height(x, z).max(3.4);
        let mut vert = |i: usize, j: usize| { let o = &mut id[j * (nx + 1) + i]; if *o == u32::MAX { let (x, z) = (x0 + i as f64 * S, z0 + j as f64 * S); const E: f64 = 12.; *o = p.len() as u32 / 3; p.extend(v3(x, h(x, z), z).f32()); n.extend(v3(h(x - E, z) - h(x + E, z), 2. * E, h(x, z - E) - h(x, z + E)).norm().f32()); } *o };
        for j in 0..nz { for i in 0..nx { if plan.shore(x0 + (i as f64 + 0.5) * S, z0 + (j as f64 + 0.5) * S) < -S { continue; } let (a, b, c, d) = (vert(i, j), vert(i + 1, j), vert(i + 1, j + 1), vert(i, j + 1)); ix.extend([a, d, b, b, d, c]); } }
        let geo = g.geo(Shape::new().f("position", 3, &p).f("normal", 3, &n).index(ix)); let s = g.set(); let t = g.gpu.texture(TexDesc::new(map.0, map.1, Fmt::Rgba8, Samp::EDGE), Some(&map.2)); g.pic(s, "tPlan", t); g.pic(s, "tCity", tex); g.put(s, "uSq", &[x0, z0, 1. / w, 1. / d]);
        let (mat, mask) = (g.mat("city_land"), g.mat("city_mask")); g.uses(mat, s); g.uses(mask, s); let node = g.mesh(parent, geo, mat); g.style(node).name = "cityland".into(); Land { node, mask }
    };
    let (conc, steel, orange, white, deep) = (mat(m::CONC), mat(m::STEEL), mat(m::ORANGE), mat(m::WHITE), mat(m::DEEP));
    // ---- quays and beaches: where the ground ends, down to the water
    let walls: Vec<Vec<[f64; 3]>> = city["walls"].arr().iter().map(|w| w.arr().iter().map(J::n).collect()).collect(); let mut k = y.town(); let mut n = 0;
    for l in &walls { for e in l.windows(2) {
        let (a, b) = (e[0], e[1]); let (dx, dz) = (b[0] - a[0], b[1] - a[1]); let l = match dx.hypot(dz) { 0. => 1., l => l }; let (mut ox, mut oz) = (-dz / l, dx / l); let (mx, mz) = ((a[0] + b[0]) / 2., (a[1] + b[1]) / 2.); if plan.shore(mx + ox * 8., mz + oz * 8.) > plan.shore(mx - ox * 8., mz - oz * 8.) { ox = -ox; oz = -oz; }
        let built = a[2] != 0. || b[2] != 0.; let f = if built { 0.3 } else { 9. }; y[k].quad([v3(a[0] - ox, 3.5, a[1] - oz), v3(b[0] - ox, 3.5, b[1] - oz), v3(b[0] + ox * f, -1.2, b[1] + oz * f), v3(a[0] + ox * f, -1.2, a[1] + oz * f)], if built { conc } else { mat(m::LAND) }, [0., 0., l, 0., l, 5., 0., 5.], Some(v3(ox * 4.7, if f > 1. { 10. } else { 0.1 }, oz * 4.7).norm()));
        n += 1; if n % 400 == 0 { k = y.town(); }
    } }
    // ---- blocks: every building of more than a few storeys, on its own lot
    let raw = base64(city["solids"].str()); let q: Vec<f64> = raw.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f64).collect(); let mut tiles: HashMap<(i32, i32), usize> = HashMap::new();
    for q in q.chunks_exact(8).take(city["n"].u()) {
        let (x, z, w, d, a, h, c, y0) = (q[0] / 4., q[1] / 4., q[2] / 32., q[3] / 32., q[4] / 8192., q[5] / 32., q[6] as i32, q[7] / 32. - 2.); let k = *tiles.entry((((x - x0) / 1200.).floor() as i32, ((z - z0) / 1200.).floor() as i32)).or_insert_with(|| y.town()); let k = &mut y[k]; let ax = v3(a.cos(), 0., a.sin()); let az = v3(-ax.z, 0., ax.x);
        let g = col(m::CITY, ((c >> 12 & 7) * 4) as f64 + (r() * 4.).floor() + 0.2, 1., (c & 4095) as f64 / 4095.); let y1 = y0 + 2. + h;
        let mut stand = |w: f64, d: f64, ya: f64, yb: f64, ox: f64, oz: f64| { let p = |s: f64, t: f64, y: f64| v3(x, y, z).mad(ax, ox + s * w).mad(az, oz + t * d); for (s, t, u, e, n) in [(-1., 1., 1., 1., az), (1., -1., -1., -1., -az), (1., 1., 1., -1., ax), (-1., -1., -1., 1., -ax)] { k.quad([p(s, t, ya), p(u, e, ya), p(u, e, yb), p(s, t, yb)], g, UV, Some(n)); } k.quad([p(-1., -1., yb), p(-1., 1., yb), p(1., 1., yb), p(1., -1., yb)], g, UV, Some(UP)); };
        stand(w, d, y0, y1, 0., 0.); let s = r(); if h > 16. && s < 0.8 { stand(w * (0.25 + r() * 0.3), d * (0.25 + r() * 0.3), y1, y1 + 2.5 + r() * 2.5, (r() - 0.5) * w * 0.6, (r() - 0.5) * d * 0.6); }
    }
    // ---- towers: podium, shaft with set-backs, a crown that is not just a lid
    let front = |r: &mut dyn FnMut() -> f64| { let i = (r() * 5.).floor() * 4. + (r() * 4.).floor(); col(m::CITY, i + 0.2, 1., r()) }; let mut k = y.town();
    for (i, t) in city["towers"].arr().iter().enumerate() {
        if (i + 1) % 40 == 0 { k = y.town(); } let [x, z, w, dp, yaw, h, _, g0] = t.n::<8>(); let k = &mut y[k]; let ax = v3(yaw.cos(), 0., yaw.sin()); let az = v3(-ax.z, 0., ax.x); let st = r(); let g = front(&mut r); let seg = if h > 95. { 2 + (r() * 2.4) as usize } else { 1 + (r() < 0.3) as usize }; let tp = if st > 0.72 { 0.16 } else { 0.03 }; let (mut y, mut w1, mut d1) = (g0 - 1., w * 0.86, dp * 0.86);
        if h > 80. { k.block(v3(x, y + 7., z), ax * (w * 1.12), v3(0., 15., 0.), az * (dp * 1.12), front(&mut r), 0.03); }
        if st < 0.16 && h > 70. { let q = w1.min(d1); k.lathe(v3(x, y, z), &[[q * 0.5, 0.], [q * 0.5, h * 0.78], [q * 0.46, h * 0.88], [q * 0.34, h * 0.96], [q * 0.30, h]], g, 18, None); y += h; w1 = q * 0.5; d1 = w1; }
        else { for q in 0..seg {
            let hh = h * [&[1.][..], &[0.68, 0.32], &[0.52, 0.30, 0.18], &[0.44, 0.28, 0.17, 0.11]][seg - 1][q]; let ox = if q > 0 { (r() - 0.5) * w1 * 0.16 } else { 0. };
            let ring = |yy: f64, sc: f64| -> Vec<V3> { let q = w1.min(d1) * 0.09; let (hw, hd) = (w1 / 2. * sc, d1 / 2. * sc); [[-hw + q, -hd], [hw - q, -hd], [hw, -hd + q], [hw, hd - q], [hw - q, hd], [-hw + q, hd], [-hw, hd - q], [-hw, -hd + q]].map(|[m, n]| v3(x, yy, z).mad(ax, m + ox).mad(az, n)).to_vec() };
            k.sweep(&[0., 0.5, 1.].map(|t| ring(y + hh * t, 1. - tp * t)), g, HARD); y += hh; w1 *= (1. - tp) * (0.68 + r() * 0.16); d1 *= (1. - tp) * (0.68 + r() * 0.16);
        } }
        k.block(v3(x, y + 2.2, z), ax * (w1 * (0.45 + r() * 0.4)), v3(0., 5., 0.), az * (d1 * (0.4 + r() * 0.45)), steel, 0.04); if r() < 0.5 { k.block(v3(x, y + 1.2, z).mad(ax, w1 * 0.3), ax * (w1 * 0.25), v3(0., 3.4, 0.), az * (d1 * 0.3), steel, 0.04); }
        if h > 128. { k.tube(&[v3(x, y, z), v3(x, y + h * 0.15, z)], 0.7, mat(m::METAL), 6, Some(&[0.9, 0.15])); k.block(v3(x, y + h * 0.15, z), v3(1.8, 0., 0.), v3(0., 1.8, 0.), v3(0., 0., 1.8), lamp(lc::RED, 1.), 0.06); }
    }
    // ---- trees: along the promenade, and ragged stands on the slopes, never in a line
    let mut k = y.town(); let mut n = 0;
    let mut tree = |y: &mut Yard, r: &mut dyn FnMut() -> f64, n: &mut u32, x: f64, z: f64, h: f64, dx: f64, dz: f64| { let y0 = plan.height(x, z).max(3.4) - 1.; let q = [v3(x - dx, y0, z - dz), v3(x + dx, y0, z + dz), v3(x + dx * 0.8, y0 + h, z + dz * 0.8 - 1.5), v3(x - dx * 0.7, y0 + h * (0.75 + r() * 0.3), z - dz * 0.7 - 1.5)]; y[k].quad(q, col(14, 0., 1., r()), UV, Some(v3(0., 0.55, 0.83))); *n += 1; if *n % 1400 == 0 { k = y.town(); } };
    for l in &walls { for e in l.windows(2) {
        let (a, b) = (e[0], e[1]); let l = (b[0] - a[0]).hypot(b[1] - a[1]); if a[1] < -3000. { continue; } let mut t = r() * 7.;
        while t < l {
            if r() >= 0.3 { let (x, z) = (lerp(a[0], b[0], t / l), lerp(a[1], b[1], t / l)); const E: f64 = 14.; let (mut bx, mut bz, mut bd) = (0., 0., -99.); for q in 0..8 { let (s, c) = (q as f64 * 0.785).sin_cos(); let d = plan.shore(x + c * E, z + s * E); if d > bd { (bd, bx, bz) = (d, c, s); } } let (px, pz) = (x + bx * E, z + bz * E); if !(px > -1400. && px < -620. && pz > -2320.) { let (h, dx) = (6. + r() * 5., 2.2 + r() * 1.8); tree(y, &mut r, &mut n, px, pz, h, dx, 0.); } }
            t += 5. + r() * 9.;
        }
    } }
    for _ in 0..24000 { if n >= 6800 { break; } let x = x0 + r() * w; let z = z0 + d * (0.30 + 0.70 * r()); if plan.height(x, z) < 13. || plan.shore(x, z) < 16. || plan.town(x, z) > 0.15 { continue; } let (h, dx, dz) = (7. + r() * 7., 3. + r() * 3.5, (r() - 0.5) * 3.); tree(y, &mut r, &mut n, x, z, h, dx, dz); }
    // ---- the port: cranes on the quay, stacks behind them, ships alongside and out on the roads
    let k = y.town(); let k = &mut y[k]; let tint = [orange, white, deep, deep, steel, conc, col(m::FABRIC, 1., 1., 0.), col(m::FABRIC, 2., 1., 0.)]; let s = orange;
    for i in 0..7 { let (x, z) = (-1330. + i as f64 * 98. + r() * 20., -2124.); for (a, b) in [(-9., -8.), (9., -8.), (-9., 8.), (9., 8.)] { k.beam(v3(x + a, 3.4, z + b), v3(x + a * 0.8, 44., z + b), 1.5, 1.5, s, B); } k.beam(v3(x, 45., z - 30.), v3(x, 45., z + 46.), 5., 3., s, B); k.beam(v3(x, 46., z), v3(x, 66., z), 2., 2., s, B); k.tube(&[v3(x, 65., z), v3(x, 47., z + 42.)], 0.35, s, 5, None); k.tube(&[v3(x, 65., z), v3(x, 47., z - 27.)], 0.35, s, 5, None); }
    let k = y.town(); let k = &mut y[k]; for _ in 0..150 { let x = -1370. + (r() * 7.).floor() * 105. + (r() * 6.).floor() * 14.5; let z = -2150. - (r() * 13.).floor() * 10.5; for j in 0..(1. + r() * 4.) as usize { k.block(v3(x + 7., 4.8 + j as f64 * 2.7, z), v3(12.4, 0., 0.), v3(0., 2.6, 0.), v3(0., 0., 5.), tint[(r() * 8.) as usize], 0.02); } }
    let k = y.town(); let k = &mut y[k];
    for [x, z, a, l] in [[-1130., -2084., 0., 210.], [-820., -2082., 0., 170.], [-420., -1890., 0.5, 150.], [900., -1960., -0.35, 185.], [1750., -1900., 0.9, 130.], [-1990., -1960., -0.6, 160.], [-190., -2990., 1.2, 80.], [60., -3090., 0.3, 70.]] {
        let d = v3(f64::cos(a), 0., f64::sin(a)); let c = v3(-d.z, 0., d.x); let b = l * 0.145; let at = |q: f64, u: f64, y: f64| v3(x, y, z).mad(d, q * l).mad(c, u * b); let h = l * 0.045 + 2.;
        let sec = [[-0.5, 0.82], [-0.42, 1.], [0.30, 1.], [0.42, 0.66], [0.5, 0.04]].map(|[l, w]| vec![at(l, -0.5 * w * 0.8, -1.), at(l, 0.5 * w * 0.8, -1.), at(l, 0.5 * w, h), at(l, -0.5 * w, h)]); k.sweep(&sec, if r() < 0.5 { deep } else { steel }, HARD); k.sweep(&sec.map(|q| q.iter().enumerate().map(|(i, p)| v3(p.x, if i < 2 { h - 0.1 } else { h + 0.5 }, p.z)).collect::<Vec<_>>()), orange, HARD);
        for (q, w, y0, y1, dl, m) in [(-0.40, 0.92, h, h + l * 0.09, 0.07, white), (-0.40, 1.05, h + l * 0.09, h + l * 0.105, 0.045, white), (-0.455, 0.3, h, h + l * 0.12, 0.03, orange)] { k.block(at(q, 0., (y0 + y1) / 2.), d * (dl * l), v3(0., y1 - y0, 0.), c * (w * b), m, 0.02); }
        for i in 0..9 { for j in 0..4 { if r() < 0.85 { let t = v3(0., l * (0.02 + r() * 0.035), 0.); k.block(at(-0.32 + i as f64 * 0.078, (j as f64 - 1.5) * 0.235, h + l * 0.02), d * (l * 0.07), t, c * (b * 0.22), tint[(r() * 8.) as usize], 0.02); } } }
    }
    // ---- the bridge over the river mouth: two masts, a fan of stays each way
    let k = y.town(); let k = &mut y[k]; const Z: f64 = -2262.; let y = |x: f64| 5. + 25. * (1. - ((x + 165.).abs() - 130.).max(0.) / 300.).max(0.).powf(1.4);
    let deck: Vec<Vec<V3>> = (0..61).map(|i| -590. + i as f64 * 14.).take_while(|x| *x <= 262.).map(|x| { let h = y(x); vec![v3(x, h - 2.4, Z - 8.), v3(x, h - 0.6, Z - 12.), v3(x, h + 0.5, Z - 12.), v3(x, h + 0.5, Z + 12.), v3(x, h - 0.6, Z + 12.), v3(x, h - 2.4, Z + 8.)] }).collect(); k.sweep(&deck, conc, HARD); let mut x = -520.; while x < 200. { if f64::abs(x + 165.) > 125. { k.beam(v3(x, 3., Z), v3(x, y(x) - 2.2, Z), 9., 3., conc, B); } x += 42.; }
    for x in [-288., -42.] {
        for e in [-1., 1.] { k.tube(&[v3(x, -3., Z + e * 15.), v3(x, 44., Z + e * 15.), v3(x, 122., Z + e * 1.5)], 2., white, 10, Some(&[2.9, 2.4, 1.5])); } k.beam(v3(x, 24., Z - 15.), v3(x, 24., Z + 15.), 3., 3., white, B); k.block(v3(x, 123., Z), v3(1.4, 0., 0.), v3(0., 3., 0.), v3(0., 0., 1.4), lamp(lc::RED, 1.), 0.06);
        for i in 1..=9 { let i = i as f64; for d in [-1., 1.] { for e in [-1., 1.] { let q = x + d * i * 13.3; k.tube(&[v3(x, 70. + i * 5.4, Z + e * 3.), v3(q, y(q) + 0.5, Z + e * 11.4)], 0.16, white, 4, None); } } }
    }
    land
}
