//! Waterfalls off the tall faces the road goes past. The rock itself decides where the water runs: each fall is traced down the outline of the real mesh, leaving it wherever it leans back.
use crate::gfx::*;
use sim::J;

/// rock, direction it faces, width at the lip
const SITES: [(&str, f64, f64); 3] = [("needle3", 4.45, 6.5), ("leapB", 0.26, 6.5), ("needle7", 4.71, 4.6)];
/// foam: x, z, radius, strength: where the sea is white from it
pub struct Falls { pub group: Node, pub foam: Vec<[f64; 4]> }

/// cuts: how far the rock reaches at each height, along each fall (tools/slice.mjs)
pub fn build(g: &mut Gfx, cuts: &J) -> Falls {
    let (mut p, mut f, mut k, mut idx, mut foam, mut wet) = (vec![], vec![], vec![], vec![], vec![], vec![]); let mut mist: Vec<[f64; 7]> = vec![];
    for (name, az, w0) in SITES {
        let Some(c) = cuts.opt(name) else { continue }; let [cx, cz] = c["c"].n::<2>(); let r = c["r"].nums(); let step = c["step"].f(); let d = [az.cos(), az.sin()]; let a = [-d[1], d[0]];
        let mut q = r.len() - 1; while q > 0 && r[q] < 0. { q -= 1; } while q > 8 && r[q] < r[q - 6].max(r[q - 3]) - 3.5 { q -= 1; } let lip = q as f64 * step; let rock = |y: f64| { let x = (y / step).max(0.); let i = (r.len() - 2).min(x as usize); r[i] + (r[i + 1] - r[i]) * (x - i as f64) };
        // follow a parcel of water down
        let mut line: Vec<[f64; 4]> = vec![]; let (mut x, mut y, mut vx, mut vy, mut t, mut on) = (r[q] - 3., lip + 1.2, 2.6f64, -0.5f64, 0., 1.); let h = 1. / 60.;
        for n in 0..4000 {
            if y <= -0.6 { break; } if n % 6 == 0 && (!line.is_empty() || vy < -2.2 * vx) { line.push([x, y, t, on]); } // seen from where it turns down
            vy -= 9.8 * h * if on > 0. { 0.75 } else { 1. }; vx *= 1. - 0.10 * h; let v = vx.hypot(vy); if v > 34. { vx *= 34. / v; vy *= 34. / v; } x += vx * h; y += vy * h; t += h; let w = rock(y) + 0.7;
            if x <= w { if on == 0. && vy < -14. && y > 4. { mist.push([cx + d[0] * w, y, cz + d[1] * w, 5. + w0 * 0.5, 0.55, d[0], d[1]]); } if w - x > 0.05 { vy *= 0.93; } x = w; vx = (vx * 0.9).max(0.8); on = 1.; } else if x > w + 0.8 { on = 0.; }
        }
        line.push([x, y, t, on]); let (bx, bz) = (cx + d[0] * x, cz + d[1] * x); const COLS: usize = 8;
        for l in 0..3 {
            let b = (p.len() / 3) as u32; let seed = name.len() as f64 * 3.1 + l as f64 * 17.3 + az;
            for (j, [lx, ly, lt, lo]) in line.iter().enumerate() {
                let e = (1. - ly.max(0.) / lip).max(0.); let wd = w0 * if l == 2 { 1.1 + 3.2 * e } else { [0.9, 0.75][l] * (0.62 + 2.1 * e.powf(0.8)) } * 0.5; let out = [0., 0.7 + 1.4 * e, 1.6 + 3. * e][l];
                for i in 0..=COLS { let s = i as f64 / COLS as f64 * 2. - 1.; let q = lx + out * (1. - s * s) + (1. - s * s) * 0.5; p.extend([cx + d[0] * q + a[0] * s * wd, *ly, cz + d[1] * q + a[1] * s * wd].map(|x| x as f32)); f.extend([s, *lt, wd, e].map(|x| x as f32)); k.extend([l as f32, seed as f32, *lo as f32]); }
                if j > 0 { let c = COLS as u32 + 1; for i in 0..COLS as u32 { let q = b + (j as u32 - 1) * c + i; idx.extend([q, q + 1, q + c + 1, q, q + c + 1, q + c]); } }
            }
        }
        for i in 0..9 { let (sn, cs) = (i as f64 / 9. * 6.283).sin_cos(); mist.push([bx + d[0] * 3. + cs * w0 * 1.1, 2. + (i % 3) as f64 * 3.2, bz + d[1] * 3. + sn * w0 * 1.1, 7. + w0 * (0.9 + (i % 4) as f64 * 0.35), 0.8, d[0], d[1]]); }
        foam.push([bx + d[0] * 2., bz + d[1] * 2., w0 * 0.9, 1.]); wet.extend([cx, cz, az, lip]);
    }
    wet.resize(12, 0.); g.put(SH, "uFall", &wet); let scene = g.scene; let group = g.node(scene); let (water, fog) = (g.mat("fall_water"), g.mat("fall_mist"));
    // the pattern is laid out in seconds of fall, not metres: lumps leave the lip close together and draw apart on the way down, as they do
    let a = g.geo(Shape::new().f("position", 3, &p).f("aF", 4, &f).f("aK", 3, &k).index(idx)); let quad = Shape::new().f("position", 3, &[-1., -1., 0., 1., -1., 0., 1., 1., 0., -1., 1., 0.]).index(vec![0, 1, 2, 0, 2, 3]);
    let ip: Vec<f32> = mist.iter().flat_map(|m| [m[0], m[1], m[2], m[3]].map(|x| x as f32)).collect(); let id: Vec<f32> = mist.iter().enumerate().flat_map(|(i, m)| [m[4], m[5], m[6], i as f64 * 0.377 % 1.].map(|x| x as f32)).collect(); let b = g.geo(quad.inst("iP", 4, &ip).inst("iD", 4, &id));
    for (geo, mat, name, order) in [(a, water, "falls", 32), (b, fog, "mist", 33)] { let n = g.mesh(group, geo, mat); let d = g.style(n); d.cull = false; d.order = order; d.name = name.into(); d.layers = layer::MAIN | layer::REFLECT | layer::LOW; }
    Falls { group, foam }
}
