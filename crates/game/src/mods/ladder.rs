//! What carries the Skyway. For the first few hundred metres a trestle of splayed towers standing in the sea, with the launch coils round the road; above that nothing
//! could reach, so the road floats: every hundred metres a rib with a lifter on either side, burning quietly downwards. At the very top a ring station with the road
//! running through its eye, held in place by one long cable that goes all the way down to the water.
use super::kit::*;
use super::structs::{B, HARD, Road, Spot, Yard, lamp, leg};
use m3::*;

/// a hoop round the road: centre h above it, radius r, from angle q0 to q1 (0 is to the right, a quarter turn is up). sec: its section, outwards and along
fn arc(k: &mut Kit, f: &Spot, h: f64, r: f64, sec: &[[f64; 2]], m: Col, (q0, q1, n): (f64, f64, usize)) {
    let o = f.at(0., h); let rg: Vec<Vec<V3>> = (0..=n).map(|i| { let (s, c) = lerp(q0, q1, i as f64 / n as f64).sin_cos(); sec.iter().map(|[d, l]| o.mad(f.r, c * (r + d)).mad(f.u, s * (r + d)).mad(f.t, *l)).collect() }).collect(); k.sweep(&rg, m, Sweep { cap: q1 - q0 < 6.2, ..HARD });
}
const ALL: (f64, f64, usize) = (0., TAU, 64);

pub fn build(y: &mut Yard, road: &Road) {
    let track = road.track; let q = track.sky; let (a, top) = (q.a, q.top); let (white, steel, conc) = (mat(m::WHITE), mat(m::STEEL), mat(m::CONC)); y.tall();
    // ---- the trestle
    let mut s1 = a; while track.frame(s1).p.y < 440. { s1 += 4.; } let mut s = a + 96. - 84.;
    loop {
        s += 84.; if s >= s1 { break; } let k = y.tall(); let f = road.f(s); let r = v3(f.r.x, 0., f.r.z).norm(); let t = v3(-r.z, 0., r.x); let h0 = f.at(0., -4.).y; let hw = f.hw; let sp = 33. + h0 * 0.085; let wd = lerp(1., 1.9, (h0 / 420.).min(1.));
        let head = [-1., 1.].map(|e| f.at(e * (hw + 4.5), -2.6)); let usual = [-1., 1.].map(|e| v3(f.p.x, -8., f.p.z).mad(r, e * sp)); let (Some(l), Some(g)) = (road.footing(head[0], usual[0], -r, t, 3.4 * wd, s), road.footing(head[1], usual[1], r, t, 3.4 * wd, s)) else { continue }; if l.dist(usual[0]) + g.dist(usual[1]) > 16. { continue; } // no tower at all rather than one that reaches across another road: the girder can span the gap
        let foot = [l, g]; let at = |e: usize, q: f64| head[e].lerp(foot[e], q); y[k].beam(f.at(-hw - 6., -4.0), f.at(hw + 6., -4.0), 3.4, 2.6, white, Beam { up: f.u, ch: 0.25, ..B });
        for e in 0..2 {
            let sec = [0., 0.15, 0.35, 0.6, 0.8, 1.].map(|q| leg(at(e, q), r, t, lerp(1.0, 2.0, q) * wd, lerp(1.5, 3.3, q) * wd, 14)); y[k].sweep(&sec, white, SMOOTH);
            let wl = at(e, h0 / (h0 + 8.)); y[k].block(v3(wl.x, -1., wl.z), r * (9. * wd), v3(0., 7., 0.), t * (13. * wd), conc, 0.12); y.foam.push([wl.x, wl.z, 7., 1.2]); let mut h = 60.; while h < h0 - 20. { let p = at(e, 1. - (h + 8.) / (h0 + 8.)); y[k].block(p.mad(r, (e as f64 * 2. - 1.) * 2.1 * wd), v3(1.3, 0., 0.), v3(0., 1.3, 0.), v3(0., 0., 1.3), lamp(lc::RED, 1.), 0.06); h += 90.; }
        }
        let n = round(h0 / 74.).max(1.) as usize; for i in 1..=n {
            let (q0, q1) = ((i as f64 - 1.) / n as f64 * 0.96, i as f64 / n as f64 * 0.96); if q1 * h0 > h0 - 34. && h0 < 60. { continue; } if !road.blocked(at(0, q1), at(1, q1), 1.2 * wd, s) { y[k].beam(at(0, q1), at(1, q1), 1.5 * wd, 2.1 * wd, white, Beam { ch: 0.2, ..B }); }
            if i > 1 || h0 > 90. { for e in 0..2 { let (p, z) = (at(e, q0.max(0.03)), at(1 - e, q1)); if !road.blocked(p, z, 0.6 * wd, s) { y[k].beam(p, z, 0.7 * wd, 0.9 * wd, steel, B); } } }
        }
    }
    // ---- the launch coils: heavy horseshoes open at the bottom, closer together the faster one goes
    let (mut s, mut ds) = (a + 170., 74.);
    while s < q.turn0 + 260. {
        y.hoops.push(s); let f = road.f(s); let r = f.hw + 5.2; let k = y.tall(); let k = &mut y[k]; arc(k, &f, 1.5, r, &[[-0.9, -1.5], [-0.9, 1.5], [0.4, 2.3], [1.5, 1.6], [1.5, -1.6], [0.4, -2.3]], white, (-0.32, PI + 0.32, 40)); arc(k, &f, 1.5, r - 0.95, &[[-0.05, -0.5], [-0.05, 0.5], [0.03, 0.5], [0.03, -0.5]], lamp(lc::CYAN, 0.42), (-0.25, PI + 0.25, 40));
        for _ in 0..2 { arc(k, &f, 1.5, r + 0.9, &[[-0.5, -0.5], [-0.5, 0.5], [1.1, 0.4], [1.1, -0.4]], steel, (0.35, PI - 0.35, 28)); }
        for e in [-1., 1.] {
            k.beam(f.at(e * (f.hw + 1.4), -2.6), f.at(e * r * 0.955, -0.4), 2.4, 1.8, white, Beam { up: f.t, ch: 0.3, ..B }); let (o, ax) = (f.at(e * (r + 1.6), 0.6), Some([f.r, f.t, f.u])); k.lathe(o, &[[0.2, -4.2], [1.3, -3.8], [1.5, -2.6], [1.5, 2.6], [1.3, 3.8], [0.2, 4.2]], white, 18, ax);
            // a domed cap in a thin ring of light
            k.lathe(o, &[[1.25, -3.92], [1.12, -4.14]], steel, 18, ax); k.lathe(o, &[[1.10, -4.17], [0.98, -4.19]], lamp(lc::CYAN, 0.07), 18, ax); k.lathe(o, &[[1.0, -4.20], [0.7, -4.52], [0.05, -4.66]], steel, 18, ax);
        }
        s += ds; ds = f64::max(46., ds * 0.955);
    }
    // ---- ribs and lifters, all the way round and down to the sea
    let mut k = 0; let mut i = 0; let mut s = s1 - 30. - 104.;
    loop {
        s += 104.; if s >= q.pull + 180. { break; } i += 1; if (s - top).abs() < 100. { continue; } if (i - 1) % 5 == 0 { k = y.tall(); } let k = &mut y[k]; let f = road.f(s); let hw = f.hw; k.beam(f.at(-hw - 1.6, -3.7), f.at(hw + 1.6, -3.7), 2.6, 1.7, white, Beam { up: f.u, ch: 0.25, ..B });
        for e in [-1., 1.] {
            let rg = [[1.0, -4.2, 1.35, 0.6], [3.1, -2.2, 1.25, 0.6], [4.0, 1.4, 1.05, 0.5], [3.7, 5.2, 0.75, 0.36], [2.6, 8.6, 0.32, 0.16]].map(|[x, h, w, t]| [[-w, -t], [w, -t], [w * 0.7, t], [-w * 0.7, t]].map(|[l, q]| f.on(e * (hw + x - q), h, l)).to_vec());
            let low = s > q.over1; /* on the way down the fins are cut off at the barrier: nothing passes between the eye and the ground */ k.sweep(&rg[..if low { 3 } else { 5 }], white, HARD); k.beam(f.at(e * (hw + 3.30), if low { -0.6 } else { 1.2 }), f.at(e * (hw + if low { 3.55 } else { 2.35 }), if low { 1.45 } else { 8.3 }), 0.34, 0.16, lamp(lc::WHITE, 0.10), Beam { up: f.t, ..B });
            // the lifter: a slim pod slung out on an arm, its mouth turned to the road's own down
            let (o, ax) = (f.at(e * (hw + 8.6), -4.6), Some([f.r, f.u, f.t])); k.beam(f.at(e * (hw + 0.8), -3.6), f.at(e * (hw + 7.4), -4.2), 1.1, 0.8, steel, Beam { up: f.u, s1: 0.8, ..B }); k.lathe(o, &[[0.05, 3.4], [1.0, 3.1], [1.75, 2.0], [2.0, 0.4], [2.0, -1.6], [1.7, -2.9], [1.5, -3.0], [1.45, -2.2]], white, 18, ax);
            k.lathe(o, &[[2.03, -0.9], [2.08, -0.6], [2.03, -0.3]], mat(m::ORANGE), 18, ax); k.lathe(o, &[[1.45, -2.3], [0.05, -2.1]], lamp(lc::CYAN, 0.9), 18, ax);
        }
    }
    // ---- rings to fall through
    let ring = |k: &mut Kit, f: &Spot, r: f64, sec: [&[[f64; 2]]; 2], light: Col, in_: f64, (w, h): (f64, f64)| { arc(k, f, 4., r, sec[0], white, ALL); arc(k, f, 4., in_, sec[1], light, ALL); for e in [-1., 1.] { k.beam(f.at(e * f.hw * 0.9, -3.), f.at(e * ((r - 0.5).powi(2) - 49.).max(1.).sqrt(), -3.), w, h, white, Beam { up: f.t, ..B }); } };
    let (mut s, mut i) = (q.over1 + 120., 0); while s < q.pull - 100. { y.hoops.push(s); let f = road.f(s); let k = y.tall(); ring(&mut y[k], &f, 31., [&[[-0.6, -0.9], [-0.6, 0.9], [0.7, 0.6], [0.7, -0.6]], &[[-0.06, -0.2], [-0.06, 0.2], [0.02, 0.2], [0.02, -0.2]]], lamp(if i & 1 == 1 { lc::AMBER } else { lc::WHITE }, 0.55), 31. - 0.66, (1.3, 1.0)); s += 330.; i += 1; }
    // ---- the ring at the top
    let f = road.f(top); const RR: f64 = 60.; let c = f.at(0., 7.); let at = |q: f64, r: f64, l: f64| c.mad(f.r, q.cos() * r).mad(f.u, q.sin() * r).mad(f.t, l); let k = y.tall(); let k = &mut y[k];
    let torus = |k: &mut Kit, r: f64, sec: &[[f64; 2]], m: Col, l0: f64| { let rg: Vec<Vec<V3>> = (0..=96).map(|i| { let q = lerp(0., TAU, i as f64 / 96.); sec.iter().map(|[d, l]| at(q, r + d, l + l0)).collect() }).collect(); k.sweep(&rg, m, Sweep { cap: false, ..HARD }); };
    torus(k, RR, &[[-3.4, -4.6], [-4.4, -3.], [-4.4, 3.], [-3.4, 4.6], [3.2, 4.6], [4.4, 3.], [4.4, -3.], [3.2, -4.6]], white, 0.); for l in [-5.6, 5.6] { torus(k, RR, &[[-2., -0.5], [-2., 0.5], [2., 0.5], [2., -0.5]], steel, l); }
    torus(k, RR - 4.46, &[[-0.05, -0.55], [-0.05, 0.55], [0.05, 0.55], [0.05, -0.55]], lamp(lc::WHITE, 0.55), 0.); for l in [-2.2, 2.2] { torus(k, RR - 4.46, &[[-0.05, -0.16], [-0.05, 0.16], [0.05, 0.16], [0.05, -0.16]], lamp(lc::TEAL, 0.5), l); }
    for i in 0..64 { let q = (i as f64 + 0.5) / 64. * 2. * PI; if i % 8 == 0 { continue; } for l in [-4.66, 4.66] { k.block(at(q, RR + 0.4, l), at(q, 1., 0.) - c, (at(q + PI / 2., 1., 0.) - c) * 2.1, f.t * 0.1, lamp(if i * 7 % 5 != 0 { lc::WARM } else { lc::WHITE }, if i * 13 % 4 != 0 { 0.10 } else { 0.02 }), 0.06); } }
    let k = y.tall(); let k = &mut y[k];
    for i in 0..8 { let q = (i as f64 + 0.5) / 8. * 2. * PI; let o = at(q, RR + 7.6, 0.); let out = at(q, 1., 0.) - c; let ax = Some([out, f.t, out.cross(f.t)]); k.lathe(o, &[[0.4, -17.], [2.6, -16.4], [4.3, -14.], [4.6, -13.], [4.6, -4.], [4.9, -3.8], [4.9, 3.8], [4.6, 4.], [4.6, 13.], [4.3, 14.], [2.6, 16.4], [0.4, 17.]], white, 20, ax); for l in [-9., 9.] { k.lathe(o.mad(f.t, l), &[[4.66, -0.5], [4.72, 0.], [4.66, 0.5]], mat(m::ORANGE), 20, ax); } }
    // wings: cells as dark as water, with gold in the seams
    let mut last = 0; for e in [-1., 1.] { for l in [-30., 30.] {
        last = y.tall(); let k = &mut y[last]; let o = at(if e > 0. { 0. } else { PI }, RR + 10., 0.); let x = f.r * e; /* turned a little to whoever comes up the road: edge on they were only lines */ let p = |p: f64, q: f64| o.mad(x, p).mad(f.t, q * 0.94 + l).mad(f.u, q * 0.34); k.beam(o.mad(x, -6.), p(4., 0.), 1.2, 1.2, steel, B); k.beam(p(2., 0.), p(128., 0.), 0.9, 0.9, white, B);
        for s in [-1., 1.] { for i in 0..6 { let (p0, y0, y1) = (7. + i as f64 * 20., s * 1.4, s * 15.5); k.quad([p(p0, y0), p(p0 + 18.8, y0), p(p0 + 18.8, y1), p(p0, y1)], mat(16), [0., 0., 18.8, 0., 18.8, 14.1, 0., 14.1], None); k.beam(p(p0 - 0.3, 0.), p(p0 - 0.3, y1), 0.22, 0.3, steel, B); } }
    } }
    for e in [-1., 1.] { for q in [-0.33, 0.33] { y[last].beam(at(-PI / 2. + e * 0.95 + q * 0.2, RR - 3.5, q * 9.), f.on(e * f.hw * 0.8, -3.6, q * 30.), 1.3, 1.3, white, Beam { ch: 0.2, ..B }); } }
    // the hub under it, where the cable is made fast, and the cable
    let (o, ax) = (at(-PI / 2., RR + 9., 0.), Some([f.r, f.u, f.t])); let k = y.tall(); let k = &mut y[k]; k.lathe(o, &[[0.1, 9.], [5., 8.4], [8.2, 5.], [9., 0.], [8.4, -5.], [5.6, -11.], [2.6, -20.], [1.4, -34.], [0.1, -34.4]], white, 28, ax); k.lathe(o, &[[9.05, -0.6], [9.12, 0.], [9.05, 0.6]], lamp(lc::WARM, 0.5), 28, ax);
    let mut pts = vec![]; let mut h = o.y - 30.; while h > 5. { pts.push(v3(o.x, h, o.z)); h -= if h > 300. { 260. } else { 60. }; } pts.push(v3(o.x, 5., o.z)); let k = y.tall(); y[k].tube(&pts, 0.9, steel, 8, None);
    let k = y.tall(); let k = &mut y[k]; k.lathe(v3(o.x, -9., o.z), &[[24., 0.], [24., 9.5], [22.5, 10.6], [15., 11.2], [12., 17.], [5., 26.], [2.2, 42.], [1.2, 60.]], conc, 36, None); for i in 0..12 { let (s, c) = (i as f64 / 12. * TAU).sin_cos(); k.block(v3(o.x + c * 23.9, 1.1, o.z + s * 23.9), v3(-s * 1.4, 0., c * 1.4), v3(0., 2.6, 0.), v3(c, 0., s), steel, 0.06); } y.foam.push([o.x, o.z, 24., 1.2]);
    // slimmer hoops before and after it, closing in on the big one
    for (ds, r) in [(-320., 25.), (-240., 27.), (-160., 31.), (-80., 37.), (80., 37.), (160., 31.), (240., 27.), (320., 25.)] { y.hoops.push(top + ds); let f = road.f(top + ds); let k = y.tall(); ring(&mut y[k], &f, r, [&[[-0.5, -0.8], [-0.5, 0.8], [0.6, 0.5], [0.6, -0.5]], &[[-0.54, -0.14], [-0.54, 0.14], [-0.60, 0.14], [-0.60, -0.14]]], lamp(lc::WHITE, 0.6), r, (1.2, 1.)); }
}
