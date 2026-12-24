//! Sweeps the circuit: running deck, barriers, hull and girder, chunked for culling.
use crate::gfx::*;
use crate::gpu::*;
use crate::load::half_bytes;
use m3::*;
use sim::Track;
use std::f64::consts::PI;

/// per-metre data the shaders need, as a texture one row high: racing-line u, curvature, sky visibility, paved half-width
pub fn track_texture(g: &mut Gfx, track: &Track, line: &sim::Line, sky: impl Fn(f64) -> f64) {
    const N: u32 = 6144; let v = (0..N).flat_map(|i| { let s = i as f64 / N as f64 * track.length; [line.at(s), track.frame(s).k * 100., sky(s), track.paved(s)] }).collect::<Vec<f64>>();
    let t = g.gpu.texture(TexDesc::new(N, 1, Fmt::Rgba16F, Samp::EDGE.wrap_s_only()), Some(&half_bytes(v.into_iter()))); g.pic(SH, "tTrack", t);
}
/// what the shaders know of the circuit
pub fn shared(g: &mut Gfx, track: &Track) {
    for (n, v) in [("uLen", vec![track.length]), ("uStart", vec![track.start]), ("uPace", vec![0.]), ("uTunnel", track.tunnel.to_vec()), ("uTube", track.tube.to_vec()), ("uSea", track.sea.to_vec()), ("uSea2", track.sea2.to_vec()), ("uGap", vec![track.gaps[0].a, track.gaps[0].b]), ("uCork", vec![0.; 2]), ("uLoop", vec![0.; 2]), ("uOn", vec![0.; 4]), ("uPoolS", vec![-9.; 2]), ("uCaveS", vec![-9.; 2]),
        ("uBlob", [0., -999., 0., 0.].repeat(8)), ("uGlow", vec![0.; 32]), ("uGaps", vec![-9e3; 6]), ("uBeamA", [0., -9e3, 0., 1.].repeat(13)), ("uBeamB", [1., -9e3, 0., 0.].repeat(13)), ("uPool", [0., -9e3, 0., 1.].repeat(20)), ("uPadT", vec![-9.; 32])] { g.put(SH, n, &v); }
    let mut p = vec![0.; 128]; for (i, q) in track.pads.iter().enumerate() { p[i * 4] = q[0]; p[i * 4 + 1] = q[1]; } g.put(SH, "uPads", &p); g.put1(SH, "uPadN", track.pads.len() as f64); let mut c = vec![0.; 32]; for (i, q) in track.charge.iter().enumerate() { c[i * 4..i * 4 + 4].copy_from_slice(&q[..4]); } g.put(SH, "uCharge", &c); g.put1(SH, "uChargeN", track.charge.len() as f64);
    // once round the tube where it is widest: across the seam a pad has two halves
    let round = if track.outside { 2. * track.frame((track.tube[1] + track.tube[2]) / 2.).hw } else { 2. * PI * 17. }; g.put1(SH, "uRound", round); g.pic(SH, "tAmb", Tex::WHITE);
}

/// barrier and hull in cross-section, right-hand side: how far from the deck's edge, how high
const BAR: [[f64; 2]; 14] = [[0., 0.], [0.16, 0.10], [0.30, 0.12], [0.34, 0.30], [0.52, 0.98], [0.60, 1.12], [0.76, 1.18], [1.02, 1.16], [1.16, 1.02], [1.42, 0.30], [1.62, -0.35], [1.58, -0.95], [1.10, -1.55], [-0.60, -2.05]];
/// under the asphalt inside the tube there is only a shallow keel, following the curve of the glass: share of the half-width, h, normal along r and u, v
const KEEL: [[f64; 5]; 4] = [[-1., -0.05, -0.9, -0.4, 10.], [-0.42, -2.8, -0.4, -0.9, 11.5], [0.42, -2.8, 0.4, -0.9, 14.], [1., -0.05, 0.9, -0.4, 15.5]];
const B: usize = BAR.len();
const LAT: usize = 20;

/// one piece of the road, of its hull, or of the glass. lod: from which index, how many, near, farther and far
pub struct Piece { pub node: Node, pub kind: &'static str, pub s: [f64; 2], pub lod: Option<[(u32, u32); 3]> }
pub struct TrackMesh { pub group: Node, pub pieces: Vec<Piece>, pub deck: Mat, pub shell: Mat, pub glass: Option<Mat> }
#[derive(Default)]
struct Part { p: Vec<f32>, n: Vec<f32>, t: Vec<f32>, su: Vec<f32>, i: Vec<u32> }
impl Part { fn vert(&mut self, p: V3, n: V3, t: V3, su: &[f64]) { self.p.extend(p.f32()); self.n.extend(n.f32()); self.t.extend(t.f32()); self.su.extend(su.iter().map(|x| *x as f32)); } fn shape(self, k: u8) -> Shape { Shape::new().f("position", 3, &self.p).f("normal", 3, &self.n).f("aT", 3, &self.t).f("aSU", k, &self.su).index(self.i) } }
/// two triangles between points a and b of one ring and the same two of the next
fn band(i: &mut Vec<u32>, ra: usize, rc: usize, a: usize, b: usize, flip: bool) { let [a, b, c, d] = [ra + a, ra + b, rc + a, rc + b].map(|x| x as u32); if flip { i.extend([a, c, b, b, c, d]) } else { i.extend([a, b, c, b, d, c]) } }
/// the hull between two rings
fn hull(i: &mut Vec<u32>, ra: usize, rc: usize, tube: bool, keel: bool) { let mut q = |a, b, f| band(i, ra, rc, a, b, f); for k in 0..B - 1 { q(k, k + 1, true); q(B + k, B + k + 1, false); } let g = 2 * B; if !keel { return; } q(g, g + 1, true); q(g + 1, g + 2, true); q(g + 2, g + 3, true); if tube { q(B - 1, 0, true); q(2 * B - 1, B, false); } else { q(B - 1, g, true); q(g + 3, 2 * B - 1, true); } }

pub fn build(g: &mut Gfx, track: &Track) -> TrackMesh {
    let scene = g.scene; let group = g.node(scene); g.style(group).name = "track".into(); let (deck, shell) = (g.mat("deck"), g.mat("shell")); let glass = if track.outside { Some(g.mat("pipe")) } else if track.tube[1] > 0. { Some(g.mat("glass_tube")) } else { None };
    let (n, step) = (track.n, track.step); let zone = |s: f64| s > track.tube[0] && s < track.tube[3]; let solid = |i: usize| !track.in_gap(i as f64 * step); let mut pieces = vec![];
    for c0 in (0..n).step_by(180) {
        let c1 = (c0 + 180).min(n); let (mut d, mut h) = (Part::default(), Part::default()); let (mut row, mut srow) = (0usize, 0usize); let (mut prev, mut prev_sh, mut prev_zn, mut plain, mut rw, mut rz) = (false, false, false, true, 0, false);
        for i in c0..=c1 {
            let s = i as f64 * step; if !solid(i % n) { prev = false; prev_sh = false; plain = false; continue; }
            let f0 = track.frame(s); let (hw, pw, zn) = (f0.hw, track.paved(s), zone(s)); let fold = if zn { sat((track.curl(s) - 0.72) / 0.28) } else { 0. }; let bk = 1. - 0.78 * fold; row += 1;
            for j in 0..=LAT { let u = (j as f64 / LAT as f64 * 2. - 1.) * pw; let f = track.surface(s, u); d.vert(f.p, f.u, f.t, &[s, u]); }
            if prev { for j in 0..LAT { band(&mut d.i, (row - 2) * (LAT + 1), (row - 1) * (LAT + 1), j, j + 1, false); } }
            // on the back of the pipe there is nothing under the road but the pipe
            if track.outside && track.closed(s) { prev = true; plain = false; prev_sh = false; continue; }
            // shells: left (-1) and right, then the girder underneath
            srow += 1; let mut ring: Vec<V3> = vec![];
            for sd in [-1., 1.] { let f = track.surface(s, sd * hw); let mut v = 0.; for k in 0..B { let (du, dh) = (BAR[k][0] * bk, BAR[k][1] * bk); if k > 0 { v += (BAR[k][0] - BAR[k - 1][0]).hypot(BAR[k][1] - BAR[k - 1][1]); } let (a, b) = (BAR[k.saturating_sub(1)], BAR[(k + 1).min(B - 1)]); let (tx, ty) = (b[0] - a[0], b[1] - a[1]); let l = tx.hypot(ty); let p = f.p.mad(f.r, du * sd).mad(f.u, dh); ring.push(p); h.vert(p, f.r * (-ty / l * sd) + f.u * (tx / l), f0.t, &[s, v, sd, 0.]); } }
            if zn { for [q, dh, nr, nh, v] in KEEL { let f = track.surface(s, q * (pw + 0.3)); let p = f.p.mad(f.u, dh); ring.push(p); h.vert(p, f.r * nr + f.u * nh, f0.t, &[s, v, 0., 0.]); } }
            else { let f = track.surface(s, 0.); let w = hw * 0.46; for [u, dh, nr, nh, v] in [[-w, -2.3, -0.8, -0.6, 10.], [-w * 0.8, -3.7, -0.7, -0.7, 11.5], [w * 0.8, -3.7, 0.7, -0.7, 14.], [w, -2.3, 0.8, -0.6, 15.5]] { let p = f.p.mad(f.r, u).mad(f.u, dh); ring.push(p); h.vert(p, f.r * nr + f.u * nh, f0.t, &[s, v, 0., 0.]); } }
            let w = ring.len(); let c = (srow - 1) * w; if i > c0 && zn != rz { plain = false; } rw = w; rz = zn; if prev && prev_sh { hull(&mut h.i, c - w, c, zn, zn == prev_zn); }
            // end caps only where the deck really stops (either lip of the leap); the section is a shallow U, so it has to be cut into triangles properly
            for (stop, flip) in [(!solid((i + n - 1) % n), false), (!solid((i + 1) % n), true)] { if !stop { continue; } let f = track.surface(s, 0.); let cap: Vec<usize> = (0..B).chain(2 * B..2 * B + 4).chain((0..B).map(|k| 2 * B - 1 - k)).collect(); let pts: Vec<V2> = cap.iter().map(|k| { let q = ring[*k] - f.p; v2(q.dot(f0.r), q.dot(f0.u)) }).collect(); for [x, y, z] in cut(&pts) { let [x, y, z] = [x, y, z].map(|k| (c + cap[k]) as u32); if flip { h.i.extend([x, z, y]) } else { h.i.extend([x, y, z]) } } }
            prev = true; prev_sh = true; prev_zn = zn;
        }
        // from far away one ring in four, or in twelve, is enough: the same corners, fewer faces, kept behind the full set in the same index
        let thin = |st: usize, lat: usize| { let (mut a, mut b) = (vec![], vec![]); let m = c1 - c0; for r in (0..m).step_by(st) { let e = (r + st).min(m); for j in (0..LAT).step_by(lat) { band(&mut a, r * (LAT + 1), e * (LAT + 1), j, j + lat, false); } hull(&mut b, r * rw, e * rw, rz, true); } [a, b] };
        let far = plain.then(|| [thin(4, 1), thin(12, if rz { 1 } else { 5 })]); let s = [c0 as f64 * step, c1 as f64 * step];
        for (w, (mut part, mat, kind, k)) in [(d, deck, "deck", 2), (h, shell, "shell", 4)].into_iter().enumerate() {
            if part.i.is_empty() { continue; } let lod = far.as_ref().map(|f| { let (a, b, c) = (part.i.len() as u32, f[0][w].len() as u32, f[1][w].len() as u32); part.i.extend(&f[0][w]); part.i.extend(&f[1][w]); [(0, a), (a, b), (a + b, c)] });
            let mut sh = part.shape(k); if let Some(l) = lod { sh = sh.range(l[0].0, l[0].1); } let geo = g.geo(sh); let node = g.mesh(group, geo, mat); g.style(node).name = kind.into(); pieces.push(Piece { node, kind, s, lod });
        }
    }
    // the glass: two leaves that grow out of the asphalt's edges, curl up and meet overhead
    if let Some(glass) = glass {
        const NW: usize = 26; let (i0, i1) = ((track.tube[0] / step).ceil() as usize, (track.tube[3] / step).floor() as usize); let depth = (!track.outside).then(|| g.mat("plate_depth"));
        for c0 in (i0..i1).step_by(60) {
            let c1 = (c0 + 60).min(i1); let mut q = Part::default(); let w = 2 * (NW + 1);
            for (r, i) in (c0..=c1).enumerate() { let s = i as f64 * step; let (hw, pw) = (track.frame(s).hw, track.paved(s)); for sd in [-1., 1.] { for j in 0..=NW { let u = sd * (pw + (hw - pw) * j as f64 / NW as f64); let f = track.surface(s, u); q.vert(f.p, f.u, f.t, &[s, u]); } } if r > 0 { for o in [0, NW + 1] { for j in 0..NW { band(&mut q.i, (r - 1) * w + o, r * w + o, j, j + 1, false); } } } }
            let geo = g.geo(q.shape(2)); let node = g.mesh(group, geo, glass); let kind = if track.outside { "pipe" } else { "glass" }; g.style(node).name = kind.into(); let s = [c0 as f64 * step, c1 as f64 * step]; pieces.push(Piece { node, kind, s, lod: None });
            if let Some(m) = depth { g.style(node).order = 20; let n = g.mesh(group, geo, m); let d = g.style(n); d.name = "glass".into(); d.order = -1; pieces.push(Piece { node: n, kind: "glass", s, lod: None }); }
        }
    }
    TrackMesh { group, pieces, deck, shell, glass }
}
/// a simple outline cut into triangles, ear by ear
pub fn cut(p: &[V2]) -> Vec<[usize; 3]> {
    let cr = |a: V2, b: V2, c: V2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x); let area: f64 = (0..p.len()).map(|i| { let q = p[(i + 1) % p.len()]; p[i].x * q.y - q.x * p[i].y }).sum(); let mut l: Vec<usize> = (0..p.len()).collect(); if area < 0. { l.reverse(); } let mut o = vec![]; let mut stuck = 0; let mut i = 0;
    while l.len() > 2 { let n = l.len(); let (a, b, c) = (l[(i + n - 1) % n], l[i % n], l[(i + 1) % n]); let w = cr(p[a], p[b], p[c]); let ear = w > 0. && l.iter().all(|k| *k == a || *k == b || *k == c || !(cr(p[a], p[b], p[*k]) >= 0. && cr(p[b], p[c], p[*k]) >= 0. && cr(p[c], p[a], p[*k]) >= 0. && (p[*k] - p[a]).len2() > 1e-12 && (p[*k] - p[c]).len2() > 1e-12)); if ear || stuck > n { if w.abs() > 1e-12 { o.push([a, b, c]); } l.remove(i % n); stuck = 0; if i > 0 { i -= 1; } } else { stuck += 1; i = (i + 1) % n; } } o
}
