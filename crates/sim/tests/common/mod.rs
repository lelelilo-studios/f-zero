//! What the tests share: the two tracks, and the twin of everything in tools/trace.mjs that makes numbers.
#![allow(dead_code)]
use m3::js::{atan2, sin};
use m3::{Cam, Mulberry, V3, clamp, sign};
use sim::race::Craft;
use sim::track::Frame;
use sim::*;
use std::sync::{Arc, OnceLock};

pub fn file(f: &str) -> Vec<u8> { let p = format!("{}/../../{f}", env!("CARGO_MANIFEST_DIR")); std::fs::read(&p).unwrap_or_else(|e| panic!("{p}: {e}")) }
pub struct Place { pub track: Arc<Track>, pub line: Arc<Line> }
fn load(f: &str) -> Place { let track = Track::new(&J::read(&file(f)).unwrap()); let line = Line::new(&track); Place { track: track.into(), line: line.into() } }
pub fn place(name: &str) -> &'static Place { static A: OnceLock<Place> = OnceLock::new(); static B: OnceLock<Place> = OnceLock::new(); if name == "redwake" { B.get_or_init(|| load("assets/ochra/track.json")) } else { A.get_or_init(|| load("assets/track.json")) } }
/// Saltglass Strait
pub fn track() -> &'static Track { &place("saltglass").track }
pub fn race(o: Opts) -> Race { let p = place("saltglass"); Race::new(&p.track, &p.line, o) }

struct Driver { launch: usize, fight: bool, moves: bool, wild: bool, falls: bool, smooth: bool, weak: f64, frail: Vec<f64>, r: Mulberry, n: u32, q: std::collections::VecDeque<[f64; 5]>, k: [f64; 5], w: f64, next: f64, wait: f64, swerve: f64, side: f64 }
impl Driver {
    fn new(o: &J) -> Driver { let mut r = Mulberry::new(o["seed"].f() as i64 * 7 + 1); let next = 6. + r.next() * 4.; let swerve = 12. + r.next() * 6.; Driver { launch: o["launch"].u(), fight: o["fight"].b(), moves: o["moves"].b(), wild: o["wild"].b(), falls: o["falls"].b(), smooth: o["ship"].u() & 1 == 1, weak: o.opt("weak").map_or(1e9, J::f), frail: o["frail"].nums(), r, n: 0, q: Default::default(), k: [0., 0., 1., 0., 0.], w: 0., next, wait: 0., swerve, side: 1. } }
    fn drive(&mut self, r: &mut Race) {
        let (t, line, now, p) = (r.track.clone(), r.line.clone(), r.time, r.player); if now > self.weak { self.weak += 25.; for (i, c) in r.craft.iter_mut().enumerate() { if i != p { c.hull = c.hull.min(9.); } } } if now > *self.frail.first().unwrap_or(&1e9) { self.frail.remove(0); let me = r.me_mut(); me.hull = 4.; me.inp.surge = true; }
        if r.auto.is_some() { return; } let me = r.me(); let mut i = me.inp;
        if self.n % 4 == 0 {
            let v = f64::max(30., me.speed); let la = 14. + v * 0.42; let (x, z) = me.aim(&t, me.s + la, line.at(me.s + la) * 0.62); self.w = self.w * 0.6 + me.yaw_rate * 0.4; let e = atan2(x, z) - self.w * 0.144 - sin(me.slip) * 0.28; let kk = t.frame(me.s + v * 0.55).k; let bend = kk.abs() * v;
            let yes = |b: bool| b as u8 as f64; self.q.push_back([if self.smooth { clamp(e * 9., -1., 1.) } else if e < -0.035 { -1. } else if e > 0.035 { 1. } else { 0. }, if bend > 0.72 && e * -sign(kk) > -0.03 { -sign(kk) } else { 0. }, yes(bend <= 1.12), yes(bend > 1.35), yes(kk.abs() < 0.0015 && me.hull > 52. && now > 5.)]); if self.q.len() > 4 { self.k = self.q.pop_front().unwrap(); }
        } self.n += 1;
        let yes = |b: bool| b as u8 as f64; let [st, ab, th, br, su] = self.k; i.steer = st; i.thrust = if now < [-1.1, -3.5, 0.][self.launch] { 0. } else { th }; i.brake = yes(br > 0. && me.grounded); i.ab_r = yes(ab > 0.); i.ab_l = yes(ab < 0.); i.pitch = if me.air_time > 0.1 && me.air_time < 0.5 { 1. } else if self.wild && me.air_time >= 0.5 { -1. } else { 0. }; if su > 0. && now > self.wait { i.surge = true; self.wait = now + 4.; }
        if self.wild && now > self.swerve { i.steer = self.side; if now > self.swerve + 0.9 { self.swerve = now + 6. + self.r.next() * 8.; self.side = -self.side; } }
        if self.falls && me.lap == 1 && me.grounded { for g in &t.gaps { let d = t.delta(g.a, me.s); if d > 0. && d < 420. { i.thrust = yes(me.speed < 60.); i.brake = yes(me.speed > 70.); i.surge = false; } } }
        if self.fight && me.shunt_cool <= 0. && now > 8. && r.craft.iter().enumerate().any(|(j, c)| j != p && c.dead == 0. && t.delta(c.s, me.s).abs() < 4. && t.across(c.u, me.u, me.s).abs() < 6.5) { i.attack = true; }
        if self.moves && now > self.next { let x = self.r.next(); if x < 0.25 { i.shunt = -1.; } else if x < 0.5 { i.shunt = 1.; } else if x < 0.7 { i.spin = true; } else { i.attack = true; } self.next = now + 3. + self.r.next() * 6.; }
        r.me_mut().inp = i;
    }
}
pub const EVENTS: [&str; 26] = ["launch", "tier", "slipkick", "dive", "breach", "wall", "pad", "strip", "full", "fall", "surge", "deny", "shunt", "spin", "clean", "land", "ko", "kod", "wreck", "respawn", "tell", "lap", "finish", "bump", "slam", "slammed"];
/// the event's place in EVENTS and what it carries
pub fn numbers(e: &Ev) -> (usize, Vec<f64>) {
    let b = |b: bool| b as u8 as f64; match *e {
        Ev::Launch(x) => (0, vec![x as f64]), Ev::Tier(x) => (1, vec![x as f64]), Ev::Slipkick(x) => (2, vec![x]), Ev::Dive(x) => (3, vec![x]), Ev::Breach(x) => (4, vec![x]), Ev::Wall(x) => (5, vec![x]), Ev::Pad(x) => (6, vec![x as f64]), Ev::Strip(x) => (7, vec![b(x)]), Ev::Full => (8, vec![]), Ev::Fall => (9, vec![]), Ev::Surge(x) => (10, vec![b(x)]), Ev::Deny => (11, vec![]), Ev::Shunt(x) => (12, vec![x]), Ev::Spin(x) => (13, vec![x]), Ev::Clean => (14, vec![]), Ev::Land(x) => (15, vec![x]),
        Ev::Ko(x) => (16, vec![x.map_or(-1., |x| x as f64)]), Ev::Kod(x) => (17, vec![x as f64]), Ev::Wreck => (18, vec![]), Ev::Respawn => (19, vec![]), Ev::Tell(x) => (20, vec![x]), Ev::Lap(x) => (21, vec![x as f64]), Ev::Finish => (22, vec![]), Ev::Bump(x) => (23, vec![x]), Ev::Slam { who, spin, counter, side, dmg } => (24, vec![who as f64, b(spin), b(counter), side, dmg]), Ev::Slammed { who, spin, side, dmg } => (25, vec![who as f64, b(spin), side, dmg]),
        Ev::Splash(..) | Ev::Light(_) | Ev::Green | Ev::FinishLine(_) => unreachable!("not the sim's"),
    }
}
fn sample(c: &Craft, o: &mut Vec<f64>) {
    let b = |b: bool| b as u8 as f64; o.extend([c.s, c.u, c.h, c.speed, c.hull, c.head, c.vh, c.steer, c.steer_v, c.slip, c.yaw_rate, c.charge, c.push, c.kick, c.kick_pow, c.surge_t, c.pad_t, c.link_t, c.draft, c.prog, c.lap as f64, c.place as f64, c.dead, c.shunt_t, c.shunt_cool, c.spin_t, c.spin_a, c.stun_t, c.warn_t, c.thrust_vis, c.pitch, c.hit, c.hit_side, c.scrape, c.charging, c.land_q, c.air_time, c.wrong, c.finish_time, c.lap_start, c.kos as f64]);
    for v in [c.pos, c.vel, c.fwd, c.up, c.right, c.ko_v] { o.extend(v.arr()); } o.extend([b(c.grounded), b(c.finished), b(c.out), b(c.wet), c.tune, c.scrape_side, c.ko_side, c.warn_s, c.cool0, c.inp.steer, c.inp.thrust, c.inp.brake, c.inp.ab_l, c.inp.ab_r, c.inp.pitch]);
}
/// Everything a run gives, as one list of numbers, and where in it each record begins. mark is called every five seconds
pub struct Run { pub out: Vec<f64>, pub at: Vec<usize>, pub race: Race }
struct Steps<'a> { run: Run, d: Driver, n: usize, mark: &'a mut dyn FnMut(&[f64]) }
impl Steps<'_> {
    fn step(&mut self) {
        let Run { out, at, race } = &mut self.run; self.d.drive(race); race.step(); self.n += 1;
        for i in 0..race.craft.len() { for e in std::mem::take(&mut race.craft[i].ev) { let (k, v) = numbers(&e); at.push(out.len()); out.extend([1., self.n as f64, i as f64, k as f64, v.len() as f64]); out.extend(v); } }
        if self.n % 30 == 0 { at.push(out.len()); out.extend([0., self.n as f64]); for c in &race.craft { sample(c, out); } } if self.n % 600 == 0 { (self.mark)(out); }
    }
}
pub fn play(o: &J, mark: &mut dyn FnMut(&[f64])) -> Run {
    let pl = place(o["track"].str()); let tr = &*pl.track; let mut race = Race::new(&pl.track, &pl.line, Opts { ship: o["ship"].u(), pilot: None, laps: o["laps"].u(), field: 12, level: o["level"].u(), seed: o["seed"].f() as i64, assist: o.opt("assist").map_or(0.55, J::f), solo: o["solo"].b() });
    if let Some(a) = o.opt("auto") { race.autopilot(a.f()); } let mut q = Steps { run: Run { out: vec![], at: vec![], race }, d: Driver::new(o), n: 0, mark }; let end = o["secs"].u() * 120; if !o["cam"].b() { while q.n < end { q.step(); } return q.run; }
    let (mut chase, mut cam, mut r) = (ChaseCam::new(), Cam::new(60., 1.6, 0.1, 100.), Mulberry::new(4711)); let (mut acc, mut pv, mut w, mut fr) = (0., None, None::<WreckView>, 0usize);
    while q.n < end {
        let dt = 1. / 144. + r.next() * (1. / 30. - 1. / 144.); acc += dt; while acc >= DT - 1e-9 { pv = Some(Snap::from(q.run.race.me())); q.step(); acc -= DT; } let frame = fr; fr += 1; let Some(pv) = &pv else { continue }; let me = q.run.race.me(); let vis = Vis::between(tr, pv, me, clamp(acc / DT, 0., 1.));
        if !(me.dead > 0. && me.hull == 0.) { w = None; } else { let w = w.get_or_insert(WreckView { p: me.pos, s: me.s, t: 0., blown: None, ko_side: 0. }); w.p += me.ko_v * (dt * 0.8); w.t += dt; w.ko_side = me.ko_side; if w.t > 0.46 && w.blown.is_none() { w.blown = Some(w.t); } }
        if frame % 1500 == 1499 { chase.mode = (chase.mode + 1) % 3; chase.reset = frame % 3000 == 2999; } if frame % 400 == 399 { chase.jolt = chase.jolt.max(0.5); } chase.update(&mut cam, tr, me, &vis, dt, frame % 97 < 9, w.as_ref());
        let Run { out, at, .. } = &mut q.run; let mut put = |v: &[V3], fov: Option<f64>, c: &Cam| { at.push(out.len()); out.extend([2., frame as f64]); for v in v { out.extend(v.arr()); } out.extend(fov); out.extend([c.q.x, c.q.y, c.q.z, c.q.w].map(|x| m3::js::round(x * 1e9))); };
        if frame % 10 == 0 { put(&[chase.pos, chase.look, chase.up], Some(cam.fov), &cam); } if frame % 100 == 0 { CineCam::orbit(&mut cam, &vis, frame as f64 * 0.01, 8.6, 1.5, 46., 0.8, 0.5); put(&[cam.pos, cam.up], None, &cam); CineCam::side(&mut cam, tr, vis.s + 40., -9., 3., vis.pos, 40., 0.3); put(&[cam.pos, cam.up], None, &cam); }
    }
    q.run
}
/// the road at n random places, in, on and off it: 70 numbers each
pub fn places(name: &str, n: usize) -> Vec<f64> {
    let t = &*place(name).track; let (mut r, mut out) = (Mulberry::new(77), vec![]); let b = |b: bool| b as u8 as f64; for _ in 0..n {
        let s = (r.next() * 3. - 1.) * t.length; let (w, hw) = (t.wrap(s), t.frame_hw(s)); let u = (r.next() - 0.5) * 2.3 * hw; let h = r.next() * 6. - 2.; let (f, g, q) = (t.frame(s), t.surface(s, u), t.ride(w, u)); let v = t.project(g.p + g.u * h, w + r.next() * 12. - 6.);
        let mut all = |f: &Frame| { for v in [f.p, f.t, f.u, f.r] { out.extend(v.arr()); } out.extend([f.hw, f.cup, f.k]); }; all(&f); all(&g); all(&q);
        out.extend(q.n0.arr()); out.extend([q.m, q.kn, v.s, v.u, v.h, w, hw, t.delta(s, u * 900.), b(t.in_gap(w)), t.gap_by(s).a, b(t.closed(w)), t.curl(w), t.paved(w), t.steep(q.t), b(t.under(w)), b(t.plunge(w)), t.rail(w), t.thin(w), b(t.aloft(w)), t.across(u, -h * 9., w), b(t.in_tunnel(w)), t.section(w) as f64, t.curv(s)]);
    } out
}
pub fn line(name: &str) -> Vec<f64> { let p = place(name); let l = &p.line; let mut out = vec![l.n as f64, l.h]; out.extend(&l.u); out.extend(&l.k); for v in &l.v { out.extend(v); } let mut s = -900.; while s < p.track.length * 1.2 { out.push(l.at(s)); s += 777.7; } out }
/// FNV-1a over the halves of the numbers' bits, from x
pub fn hash(a: &[f64], x: u32) -> u32 { a.iter().fold(x, |x, v| { let b = (v + 0.).to_bits(); ((x ^ b as u32).wrapping_mul(16777619) ^ (b >> 32) as u32).wrapping_mul(16777619) }) }
pub const HASH: u32 = -2128831035i32 as u32;
/// the hashes of a mesh listed as [file, off, len, nv, ni, n16, w, pos, nor, col, idx] against what comes out here
pub fn mesh(m: &J) -> Result<(), String> {
    fn h(a: impl Iterator<Item = i32>) -> u32 { a.fold(HASH, |x, v| (x ^ v as u32).wrapping_mul(16777619)) }
    let b = file(m[0].str()); let (off, len, nv, ni) = (m[1].u(), m[2].u(), m[3].u(), m[4].u()); let d = mesh::decode(nv, ni, m[5].b(), m[6].b(), &inflate::inflate(&b[off..off + len], nv * 13 + ni * 3)?).ok_or("too short")?;
    let nor = match &d.nor { mesh::Normals::I8(n) => h(n.iter().map(|&x| x as i32)), mesh::Normals::I16(n) => h(n.iter().map(|&x| x as i32)) }; let got = [h(d.pos.iter().map(|&x| x as i32)), nor, h(d.col.iter().map(|&x| x as i32)), h(d.idx.iter().map(|&x| x as i32))];
    for (i, g) in got.into_iter().enumerate() { if g as f64 != m[7 + i].f() { return Err(format!("{} differs", ["pos", "nor", "col", "idx"][i])); } } if d.idx.iter().max() != Some(&(nv as u32 - 1)) { return Err("not every vertex is used".into()); } Ok(())
}
