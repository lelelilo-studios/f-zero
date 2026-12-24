//! A bare harness for the picture tests: the world, a camera one can put anywhere, one frame at a time.
use crate::gfx::*;
use crate::gpu::{Fmt, Samp, TexDesc};
use crate::js::*;
use crate::load::*;
use crate::mods::{billows::Billows, fx::{Fx, Flyer, Seen, To}, slip::Hull, submerged::Wet};
use crate::pipeline::*;
use crate::world;
use m3::*;
use crate::mods::craft::Ghost;
use crate::mods::pilot::Mood;
use crate::stage::{Note, Stage};
use sim::{ChaseCam, CineCam, Craft, Ev, Line, Opts, Race, State, Track};
use std::cell::RefCell;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

pub struct Dev { g: Gfx, p: Pipeline, w: Box<dyn World>, t: f64, l: Loader, track: Arc<Track>, line: Arc<Line>, show: Option<Show>, fx: Option<Fx>, fleet: Vec<Dummy>, craft: Vec<sim::Craft>, heads: Option<Billows> }
/// a race on the screen. eye: angle, distance, height, opening, how far ahead, how high it looks, whose craft: a camera that goes with a craft, or else the chase camera. draw: off while one winds on
pub struct Show { stage: Stage, race: Race, chase: ChaseCam, eye: Option<[f64; 7]>, draw: bool, heard: Vec<String> }
thread_local!(static DEV: RefCell<Option<Dev>> = const { RefCell::new(None) });
#[wasm_bindgen]
pub async fn dev(q: String, name: String, w: u32, h: u32) -> Result<(), JsValue> {
    console_panic(); let t0 = now(); let doc = web_sys::window().unwrap().document().unwrap(); let c: web_sys::HtmlCanvasElement = doc.get_element_by_id("c").unwrap().unchecked_into(); c.set_width(w); c.set_height(h); let l = Loader::default();
    let gpu = crate::gpu::open(&c, std::mem::size_of::<crate::frame::U>() as u32, false).await?; let mut g = Gfx::new(gpu); log(&format!("card {} at {:.0} ms", g.gpu.card, now() - t0));
    let r = wait(call1(&web_sys::window().unwrap(), "fetch", &format!("pkg/{name}.shaders").into())).await?; let b = js_sys::Uint8Array::new(&wait(call0(&r, "arrayBuffer")).await?).to_vec(); g.gpu.pack(&inflate(&b)); g.notes = Some(Default::default()); world::defaults(&mut g); world::noise(&mut g); // "high,aniso=1,msaa=1": a tier with something changed, to see what it costs
    let mut parts = q.split(','); let mut k = quality(parts.next().unwrap()); for x in parts { let (n, v) = x.split_once('=').unwrap_or((x, "1")); let v: f64 = v.parse().unwrap_or(1.); match n { "aniso" => k.aniso = v as u8, "msaa" => k.msaa = v as u32, "shadow" => k.shadow = (v as u32, v as u32 / 4), "near" => k.near = v as u32, "refl" => k.refl = v, "scale" => k.scale = v, "lite" => k.lite = v > 0., "foliage" => k.foliage = v, _ => warn(&format!("no {n}")) } } let mut p = Pipeline::new(&mut g, k); p.size(&mut g, w, h);
    let c = sim::CIRCUITS.iter().find(|c| c.id == name).unwrap(); let track = Arc::new(Track::parse(std::str::from_utf8(&l.bytes(if c.dry { "ochra/track.json" } else { "track.json" }, false).await?).unwrap())?); let line = Arc::new(Line::new(&track)); let t1 = now(); let mut w = world::load(&mut g, &mut p, &l, c, &track, &line).await?; w.late(&g, &l).await?; log(&format!("built in {:.0} ms", now() - t1));
    let s = g.scene; p.warm(&mut g, s, false); p.warm(&mut g, s, true); w.rest(&mut g, &mut p); log(&format!("asked for {} pipelines at {:.0} ms", g.gpu.asked, now() - t0)); while !(g.settled() && l.done()) { g.pump(); if let Some(e) = l.failed() { return Err(e.into()); } breath().await; } g.pump(); log(&format!("ready at {:.0} ms", now() - t0)); g.run_bakes();
    DEV.with(|d| *d.borrow_mut() = Some(Dev { g, p, w, t: 0., l, track, line, show: None, fx: None, fleet: vec![], craft: vec![], heads: None })); Ok(())
}
#[wasm_bindgen]
pub fn dev_view(p: &[f64], look: &[f64], fov: f64) { DEV.with(|d| { let mut d = d.borrow_mut(); let d = d.as_mut().unwrap(); d.p.cam.pos = p.into(); d.p.cam.up = UP; d.p.cam.fov = fov; d.p.cam.look_at(look.into()); d.p.first = true; }) }
#[wasm_bindgen]
pub fn dev_frame(dt: f64) { DEV.with(|d| { let mut d = d.borrow_mut(); let Dev { g, p, w, t, .. } = d.as_mut().unwrap(); g.pump(); *t += dt; let f = p.cam.pos; g.stats = Stats::default(); p.render(g, &mut **w, dt, *t, f, 0.); log(&format!("{:?}", g.stats)); }) }
/// a still: the eye at p looking at l, `up` its up, near f, which lies s metres along the road; `n` frames from t on
#[wasm_bindgen]
pub fn dev_still(p: &[f64], l: &[f64], up: &[f64], fov: f64, f: &[f64], s: f64, t: f64, n: u32) { DEV.with(|d| { let mut d = d.borrow_mut(); let d = d.as_mut().unwrap(); let c = &mut d.p.cam; c.pos = p.into(); c.up = up.into(); c.fov = fov; c.look_at(l.into()); d.p.first = true; for i in 0..n { d.g.pump(); d.g.stats = Stats::default(); d.p.render(&mut d.g, &mut *d.w, 1. / 60., t + i as f64 / 60., f.into(), s); } log(&format!("{:?}", d.g.stats)); }) }
/// every mesh of the world in numbers: `Gfx::inventory`
#[wasm_bindgen]
pub fn dev_inventory() -> String { DEV.with(|d| d.borrow_mut().as_mut().unwrap().g.inventory()) }
/// craft, pilots and effects on top of the world, and a race to begin with. Everything is there in full before it returns
#[wasm_bindgen]
pub async fn dev_race() -> Result<(), JsValue> {
    let doc = get(&web_sys::window().unwrap(), "document"); let ff: js_sys::Function = get(&web_sys::window().unwrap(), "FontFace").unchecked_into(); for (n, w, u) in [("Saira X", "700", "SairaExtraCondensed-Bold"), ("Saira S", "600", "SairaSemiCondensed-SemiBold")] { let f = js_sys::Reflect::construct(&ff, &ja![n, format!("url(assets/fonts/{u}.woff2)"), jo! { "weight": w }])?; call1(&get(&doc, "fonts"), "add", &f); }
    let mut d = DEV.with(|d| d.borrow_mut().take()).ok_or("dev() first")?; let r = begin(&mut d).await; DEV.with(|q| *q.borrow_mut() = Some(d)); r?; new_race(0, 5.);
    let mut i = 0; while on(|d, s| { let more = s.stage.rehearse(&mut d.g, &mut d.p, &s.race, i); let r = d.g.scene; d.p.warm(&mut d.g, r, false); d.p.warm(&mut d.g, r, true); more }) { i += 1; breath().await; }
    while !on(|d, _| { d.g.pump(); d.g.settled() }) { breath().await; } on(|d, s| { d.g.pump(); d.g.run_bakes(); s.stage.clear_wrecks(&mut d.g, &mut d.p); }); new_race(0, 5.); Ok(())
}
async fn begin(d: &mut Dev) -> Result<(), String> {
    let t0 = now(); let Dev { g, p, l, track, .. } = d; if g.pic_of(SH, "tN3").is_none() { billows(g); } let stage = Stage::load(g, p, l, track, false, 0).await?; stage.pilots.late(g, l); while !(stage.pilots.complete() && l.done()) { g.pump(); if let Some(e) = l.failed() { return Err(e); } breath().await; }
    let race = Race::new(track, &d.line, Opts::default()); d.show = Some(Show { stage, race, chase: ChaseCam::new(), eye: None, draw: true, heard: vec![] }); log(&format!("stage in {:.0} ms", now() - t0)); Ok(())
}
/// the noise that smoke and fire are made of, for as long as no clouds bring it along
fn billows(g: &mut Gfx) { let n = 64; let t = g.gpu.texture(TexDesc::target(n, n, Fmt::Rgba8, Samp::REPEAT).deep(n), None); let m = g.mat("noise_base"); g.warm_full(m, &Target { clear: None, ..Target::layer(t, 0) }); g.pic(SH, "tN3", t); g.bake_with(move |g| for z in 0..n { g.put1(m, "uZ", (z as f64 + 0.5) / n as f64); if !g.full(m, &Target { clear: None, ..Target::layer(t, z) }) { warn("no noise for the smoke"); } g.submit(); }); }
fn on<R>(f: impl FnOnce(&mut Dev, &mut Show) -> R) -> R { DEV.with(|d| { let mut d = d.borrow_mut(); let d = d.as_mut().unwrap(); let mut s = d.show.take().expect("dev_race() first"); let r = f(d, &mut s); d.show = Some(s); r }) }
#[wasm_bindgen]
pub fn new_race(ship: usize, seed: f64) { on(|d, s| { s.race = Race::new(&d.track, &d.line, Opts { ship, seed: seed as i64, ..Default::default() }); s.race.autopilot(0.96); s.stage.set_race(&mut d.g, &mut d.p, &s.race); }) }
/// let the race run on until t seconds, without pictures
#[wasm_bindgen]
pub fn ff(t: f64) { on(|d, s| { while s.race.time < t { s.race.step(); } s.stage.settle(&mut d.g, &mut s.race); s.chase.reset = true; d.p.first = true; }) }
/// the player's craft to s metres along the road, at speed v
#[wasm_bindgen]
pub fn warp(at: f64, v: f64) { on(|d, s| { let r = &mut s.race; let me = r.player; let c = &mut r.craft[me]; c.reset(&d.track, at, d.line.at(at)); c.vel = c.fwd * v; c.lap = 1; s.stage.prev[me] = (&*c).into(); r.time = 10.; r.state = State::Race; s.stage.fx.reset(&mut d.g); s.chase.reset = true; d.p.first = true; }) }
/// one frame of the race, dt seconds on, as the game would show it
#[wasm_bindgen]
pub fn frame(dt: f64) { on(|d, s| {
    let Dev { g, p, w, track, .. } = d; let Show { stage, race, chase, eye, draw, heard } = s; g.pump(); let me = race.player; stage.tick(race, dt, &mut |_, _| ()); chase.jolt = chase.jolt.max(stage.quake); stage.quake = 0.; stage.see(g, race, &p.cam);
    if let Some(e) = eye { CineCam::orbit(&mut p.cam, &stage.fleet[e[6] as usize].vis, e[0], e[1], e[2], e[3], e[4], e[5]); } else { chase.update(&mut p.cam, track, &race.craft[me], &stage.fleet[me].vis, dt, false, stage.grave.as_ref()); }
    stage.update(g, p, &mut **w, race, dt); for n in stage.notes.drain(..) { if !matches!(n, Note::Clank(..)) { heard.push(format!("{n:?}")); } } let f = &stage.fleet[me]; if *draw { g.stats = Stats::default(); p.render(g, &mut **w, dt, stage.time, f.pos, f.vis.s); }
}) }
#[wasm_bindgen]
pub fn dev_draw(yes: bool) { on(|d, s| { s.draw = yes; d.p.first = true; d.p.static_dirty = true; }) }
/// a camera that goes with a craft: angle, distance, height, opening, ahead, how high it looks, whose; empty: the chase camera
#[wasm_bindgen]
pub fn dev_eye(e: &[f64]) { on(|d, s| { s.eye = e.try_into().ok(); d.p.first = true; }) }
/// chance for everything one sees, from this seed on
#[wasm_bindgen]
pub fn dev_seed(s: u32) { seed(s) }
/// which craft is the player's
#[wasm_bindgen]
pub fn dev_me() -> usize { on(|_, s| s.race.player) }
/// clock of the stage
#[wasm_bindgen]
pub fn dev_time(t: f64) { on(|_, s| s.stage.time = t) }
/// something happens to craft i: "ko", "wreck" as the race does it, "hurt" x of its hull left, "wall" x hard, "pad" "full" "land" … ; or "mood" x
#[wasm_bindgen]
pub fn dev_do(i: usize, what: &str, x: f64) { on(|_, s| {
    let c: &mut Craft = &mut s.race.craft[i]; match what { "ko" | "wreck" => { c.ko_v = c.vel; c.ko_side = if x == 0. { 1. } else { x }; c.hull = 0.; c.dead = 3.4; c.ev.push(if what == "ko" { Ev::Ko(None) } else { Ev::Wreck }); } "hurt" => c.hull = c.spec.hull * x, "wall" => { c.hit_side = 1.; c.ev.push(Ev::Wall(x)); } "land" => c.ev.push(Ev::Land(x)), "pad" => c.ev.push(Ev::Pad(x as usize)), "full" => c.ev.push(Ev::Full), "respawn" => c.ev.push(Ev::Respawn), "hit" => c.hit_side = x, "still" => { c.vel = ZERO; } "mood" => if let Some(p) = &mut s.stage.fleet[i].pilot { p.feel(if x > 0. { Mood::Open } else { Mood::Hurt }, 9.); }, _ => warn(&format!("no {what}")) }
}) }
/// one more wound where it would fall, for pictures of torn hulls: side, z along the craft, how bad, streak, size
#[wasm_bindgen]
pub fn dev_wound(i: usize, side: f64, z: f64, a: f64, streak: f64, r: f64) { on(|_, s| { let f = &mut s.stage.fleet[i]; let p = crate::mods::damage::Damage::at(&f.e, side, z); f.dmg.hit(p, v3(-side * 0.8, -0.55, 0.), a, streak, r); }) }
/// a time trial's ghost of that ship, there from now on: d is s, u, h sampled every `step` seconds, lap how far into it
#[wasm_bindgen]
pub fn dev_ghost(ship: usize, d: &[f64], step: f64, lap: f64) { on(|q, s| { let r = q.g.scene; let mut h = Ghost::new(&mut q.g, &s.stage.ships, r, &sim::SHIPS[ship]); h.update(&mut q.g, d, step, lap, &q.track, &q.p.cam, s.stage.time); q.p.warm(&mut q.g, r, false); }) }
/// how much was drawn in the last frame, and how much was left out because its shader was not there yet
#[wasm_bindgen]
pub fn dev_stats() -> String { on(|d, _| format!("{:?}", d.g.stats)) }
/// what the stage told the shell since the last call
#[wasm_bindgen]
pub fn dev_heard() -> String { on(|_, s| std::mem::take(&mut s.heard).join("\n")) }
/// what the stage tells the world and the picture, one value a line
#[wasm_bindgen]
pub fn dev_shared() -> String { on(|d, s| {
    let g = &d.g; let l = |v: &[f32]| v.iter().map(|x| format!(" {x:.4}")).collect::<String>(); let mut o = String::new(); for n in ["uDk", "uDb", "uWake", "uBird", "uGust", "uEyeP", "uEyeF", "uFlee", "uMe", "uBlob", "uGlow", "uOn", "uPadT", "uPace"] { o += &format!("{n}{}\n", l(g.val(SH, n))); }
    for n in ["uWet", "uKeep"] { o += &format!("{n}{}\n", l(g.val(d.p.comp, n))); } let u = &g.u; o += &format!("uFroth {:.4}\nuCav{}\nuLamp{}\nuLampC{}\n", u.uFroth, l(&u.uCav), l(&u.uLamp), l(&u.uLampC)); let c = &d.p.cam; o += &format!("cam {:.4} {:.4} {:.4} {:.4}\n", c.pos.x, c.pos.y, c.pos.z, c.fov); o + &format!("sun {:.4}\nquake {:.4}\n", d.p.sun_vis, s.stage.quake)
}) }
/// the wrecks in numbers
#[wasm_bindgen]
pub fn dev_wrecks() -> String { on(|_, s| s.stage.told()) }
/// every craft in numbers, one line each: place, axes, and what its shaders are told
#[wasm_bindgen]
pub fn dev_fleet() -> String { on(|d, s| { let g = &d.g; let mut o = String::new(); for f in &s.stage.fleet {
    let mut l: Vec<f64> = f.m.0.to_vec(); for n in ["uFlap", "uHeat", "uEye", "uHitC", "uDR", "uDCol", "uDW"] { l.extend(g.val(f.mat, n).iter().map(|x| *x as f64)); } for n in ["uThr", "uSkyV", "uWarm", "uDP", "uDN", "uDT", "uRing", "uFlame"] { l.extend(g.val(f.share, n).iter().map(|x| *x as f64)); } if let Some(p) = &f.pilot { for n in ["uSway", "uPose", "uAirP", "uFace", "uWet"] { l.extend(g.val(p.vals, n).iter().map(|x| *x as f64)); } } l.extend([f.s_e.flow, f.s_e.magenta, f.num as f64]); l.extend(f.lods.iter().map(|n| g.at(*n).visible as u8 as f64));
    o += &l.iter().map(|x| format!("{x:.5}")).collect::<Vec<_>>().join(" "); o.push('\n'); } o }) }
fn console_panic() { std::panic::set_hook(Box::new(|i| { web_sys::console::error_1(&i.to_string().into()); })); }
/// the mean, least and greatest of each channel, and how many are not numbers: of a step, or of a texture the materials share
#[wasm_bindgen]
pub async fn dev_read(n: String) -> Result<String, JsValue> {
    let r = DEV.with(|d| { let d = d.borrow(); let d = d.as_ref().unwrap(); let t = if let Some(n) = n.strip_prefix('@') { d.g.pic_of(SH, n).expect("no such texture") } else { d.p.step(&n) }; d.g.gpu.read(t) }); let (w, h, v) = r.await?; let c = v.len() / (w * h) as usize; let mut o = format!("{n} {w}x{h}:");
    for k in 0..c { let (mut s, mut a, mut b, mut bad) = (0f64, f32::MAX, f32::MIN, 0); for x in v.iter().skip(k).step_by(c) { if x.is_finite() { s += *x as f64; a = a.min(*x); b = b.max(*x); } else { bad += 1; } } o += &format!(" [{:.4} {a:.4}..{b:.4} bad {bad}]", s / (w * h) as f64); } Ok(o)
}
/// nobody at all, but as the effects see a craft
struct Dummy { root: M4, vis: sim::Vis, at: [V3; 3], n: [f64; 6], aura: Node, mat: Mat, glow: crate::mods::fx::Glow }
impl Flyer for Dummy { fn seen(&mut self) -> Seen<'_> { let n = &self.n; Seen { root: self.root, origin: self.at[0], right: self.at[1], up: self.at[2], vis: &self.vis, hidden: false, drawn: false, thr: n[0], spin_dir: n[1], flame: [n[2], n[3], n[4]], near: n[5], aura: self.aura, aura_mat: self.mat, glow: &mut self.glow } } }
/// one order to the effects, by name; a script gives both versions of the game the same ones
#[wasm_bindgen]
pub fn dev_fx(op: &str, a: &[f64]) { DEV.with(|d| { let mut d = d.borrow_mut(); let Dev { g, p, track, fx, fleet, craft, heads, .. } = d.as_mut().unwrap(); let v = |i: usize| V3::from(&a[i..]); let c = |i: usize| [a[i], a[i + 1], a[i + 2]];
    match op { "seed" => return seed(a[0] as u32), "new" => { *fx = Some(Fx::new(g, a[0] as usize, a[1])); return; } "warm" => { let s = g.scene; for r in [false, true] { p.warm(g, s, r); } return; } "billows" => { let k = |y: f64, a, b| ss(a, b, y); *heads = Some(Billows::new(g, track, a[1], a[2], |y| k(y, 290., 335.) * (1. - k(y, 870., 920.)) * (1. - 0.8 * k(y, 490., 520.) * (1. - k(y, 560., 590.))), a[0])); return; }
        "through" => { let l: Vec<[f64; 3]> = a[1..].chunks_exact(3).map(|q| [q[0], q[1], q[2]]).collect(); heads.as_mut().unwrap().update(g, &l, a[0]); return; } "lights" => { g.put(SH, "uGl", &a[..16]); g.put(SH, "uGlC", &a[16..28]); return; } _ => {} }
    let f = fx.as_mut().unwrap(); match op {
        "t" => f.t = a[0], "lit" => f.lit = a[0], "rush" => f.u_rush = [a[0], a[1], a[2], a[3]], "air" => { f.u_air = a[0]; f.u_run = a[1]; } "mote" => f.u_mote = a[0], "ship" => f.u_ship = M4(a.try_into().unwrap()), "deck" => { g.put(SH, "uDk", &[&a[..16], &a[..16]].concat()); g.put(SH, "uDb", &[&a[16..19], &a[16..19]].concat()); }
        "sparks" => f.sparks(v(0), v(3), v(6), a[9].ceil().max(0.) as usize, a[10]), "ring" => f.ring(v(0), v(3), v(6), a[9], a[10], c(11), a[14], a[15], a[16] > 0.), "burst" => f.burst(v(0), v(3), a[6], a[7], c(8), a[11]), "fire" => f.fire(v(0), v(3), a[6] as usize, a[7], a[8], a[9], a[10]), "debris" => f.debris(v(0), v(3), a[6] as usize, &[c(8), c(11), c(14)], a[7]),
        "motes" => f.motes(v(0), v(3), a[6] as usize, c(7), a[10], a[11], a[12], a[13], (a[14] > 0.).then(|| v(15))), "puff" => f.puff(v(0), v(3), a[6] as usize, a[7], a[8], a[9], a[10], a[11], a[12]), "emit" => f.emit([To::Sp, To::Pf, To::Bu][a[0] as usize], v(1), v(4), a[7], a[8], a[9], a[10], a[11], c(12)),
        "hit" => f.sea.hit(g, a[0], v(1), v(4), a[7], a[8]), "bow" => f.sea.bow(a[0], a[1], a[2]), "sea" => { f.sea.t = a[0]; f.sea.update(g, a[1], a[2]); } "go" => f.dives[a[0] as usize].go(g, a[1], v(2), v(5), a[8]), "dives" => for d in &mut f.dives { d.update(g, a[0]); d.see(g, f.cam_vel, Some(v(1))); },
        "wet" => { let l: Vec<Wet> = a[1..].chunks_exact(13).map(|q| Wet { pos: q.into(), right: q[3..].into(), up: q[6..].into(), half: q[9], k: q[10], run: q[11], heat: q[12] }).collect(); f.sub.update(g, &l, a[0]); } "pop" => f.slip.burst(g, c(0), a[3]), "slip" => f.slip.update(g, a[0], &M4(a[1..17].try_into().unwrap()), a[17] > 0., a[18] > 0., f.u_rush, f.u_air, f.u_run), "reset" => f.reset(g),
        "craft" => { let i = a[0] as usize; if craft.len() <= i { craft.push(sim::Craft::new(track, a[1] as usize, i)); let s = g.scene; let aura = g.node(s); let mat = g.mat("aura"); fleet.push(Dummy { root: M4::ID, vis: sim::Vis::default(), at: [ZERO; 3], n: [0.; 6], aura, mat, glow: crate::mods::fx::Glow::default() }); }
            let (q, e) = (&mut craft[i], &mut fleet[i]); q.is_player = a[2] > 0.; q.dead = a[3]; q.speed = a[4]; q.slip = a[5]; q.ab_l = a[6]; q.ab_r = a[7]; q.air_time = a[8]; q.wet = a[9] > 0.; q.draft = a[10]; q.surge_t = a[11]; q.pad_t = a[12]; q.kick = a[13]; q.charging = a[14]; q.shunt_t = a[15]; q.shunt_dir = a[16]; q.warn_t = a[17]; q.warn_s = a[18]; q.spin_t = a[19]; q.spin_a = a[20]; q.vel = v(21);
            e.n = a[24..30].try_into().unwrap(); e.glow.flow = a[30]; e.glow.hit = a[31]; e.root = M4(a[32..48].try_into().unwrap()); e.at = [v(48), v(51), v(54)]; e.vis.fwd = v(57); e.vis.right = v(60); e.vis.up = v(63); }
        "update" => { let k = &mut p.cam; k.pos = v(2); k.up = v(8); k.fov = a[11]; k.look_at(v(5)); let k = k.clone(); f.update(g, a[0], a[1], fleet, craft, &k); } _ => panic!("no {op}") } }) }
/// the hull the air runs over: x1, z0, z1, then the outline left and right (x, y, z, there or not)
#[wasm_bindgen]
pub fn dev_fit(pos: &[f32], part: &[u8], col: &[u8], idx: &[u32], k: &[f64]) -> Vec<f32> { DEV.with(|d| { let mut d = d.borrow_mut(); let Dev { g, fx, .. } = d.as_mut().unwrap(); let o: Vec<Option<V3>> = k[3..].chunks_exact(4).map(|q| (q[3] > 0.).then(|| q.into())).collect(); let (l, r) = o.split_at(o.len() / 2); let h = Hull { id: "kestrel", pos, part, col, idx, x1: k[0], z0: k[1], z1: k[2], side: [l, r] }; if let Some(f) = fx { f.slip.fit(g, &h); } let (mut a, b) = crate::mods::slip::trace(&h); a.extend(b); a }) }
/// a noise that fills space, from outside: what the clouds will make
#[wasm_bindgen]
pub fn dev_deep(name: &str, n: u32, b: &[u8]) { DEV.with(|d| { let mut d = d.borrow_mut(); let g = &mut d.as_mut().unwrap().g; let t = g.gpu.texture(crate::gpu::TexDesc::new(n, n, crate::gpu::Fmt::Rgba8, crate::gpu::Samp::REPEAT).deep(n), Some(b)); g.pic(SH, name, t); }) }
/// the sound of a race that goes by a script, into any context the page has: one step of the sim, one picture, one call at a time
#[wasm_bindgen]
pub struct DevSound { a: crate::audio::Audio, r: sim::Race, cam: Cam, hoops: Vec<f64> }
#[wasm_bindgen]
impl DevSound {
    #[wasm_bindgen(constructor)]
    pub fn new(track: &str, seed: i32, hoops: Vec<f64>) -> DevSound { let t = std::sync::Arc::new(Track::parse(track).unwrap()); let l = std::sync::Arc::new(Line::new(&t)); DevSound { a: crate::audio::Audio::new(), r: sim::Race::new(&t, &l, sim::Opts { seed: seed as i64, pilot: Some(0), assist: 0.92, ..Default::default() }), cam: Cam::new(75., 16. / 9., 0.3, 9000.), hoops } }
    pub fn ready(&self) -> js_sys::Promise { let a = self.a.clone(); a.cast(self.r.me().pilot); wasm_bindgen_futures::future_to_promise(async move { a.warmed().await; for k in ["title", "race-beat", "race-tune", "rift-beat", "rift-tune", "voice/lumina"] { a.loaded(k).await; } Ok(JsValue::NULL) }) }
    pub fn init(&self, ctx: JsValue) { self.a.init(Some(ctx)); }
    pub fn step(&mut self, a: &[f64]) { let r = &mut self.r; let p = r.player; r.craft[p].inp = sim::Input { thrust: a[0], steer: a[1], ab_l: a[2], ab_r: a[3], surge: a[4] > 0., shunt: a[5], spin: a[6] > 0., ..Default::default() }; r.step(); for i in 0..r.craft.len() { for e in std::mem::take(&mut self.r.craft[i].ev) { self.a.event(&self.r, i, &e, i == p); } } }
    pub fn frame(&mut self, dt: f64, state: u32, a: &[f64]) -> String { use crate::audio::{Now, State::*}; let me = self.r.me(); self.cam.pos = me.pos.mad(me.fwd, -8.).mad(me.up, 3.); self.cam.world = M4::basis(me.right, me.up, -me.fwd); self.a.update(dt, &Now { state: [Title, Garage, Intro, Race, Results, Other][state as usize], race: &self.r, cam: &self.cam, vis: &[], track: &self.r.track, hoops: &self.hoops, glass: Some(a[0]), cloud: a[1], dry: a[2] > 0., inside: a[3], frozen: a[4] > 0., under: a[5], space: a[6] }); format!("{:.4} {:.4} {:.3}", me.s, me.speed, me.hull) }
    pub fn call(&self, n: &str, a: &[f64]) { let q = &self.a; use sim::Ev::*; let (r, p) = (&self.r, self.r.player); match n { "seed" => seed(a[0] as u32), "circuit" => q.circuit(a[0] > 0.), "title" => q.scene(crate::audio::Scene::Title), "toRace" => q.scene(crate::audio::Scene::Race), "music" => q.music("race"), "duck" => q.duck(a[0] > 0.), "ui" => q.ui(["move", "ok", "turn", "back"][a[0] as usize]), "volume" => q.volume(a[0], a[1], a[2]), "blast" => q.blast(a[0], a[1], a[2] > 0., a[3] > 0., a[4] > 0.), "thunder" => q.thunder(a[0]), "eject" => q.eject(a[0], a[1], [None, Some(false), Some(true)][a[2] as usize]), "clank" => q.clank(a[0], a[1]), "hush" => q.hush(a[0]),
        "light" => q.event(r, p, &Light(1), true), "green" => q.event(r, p, &Green, true), "splash" => q.event(r, p, &Splash(a[0] > 0., a[1] > 0.), true), "finishline" => q.event(r, p, &FinishLine(a[0] as usize), true), "kod" => q.event(r, p, &Kod(a[0] as usize), true), "slam" => q.event(r, p, &Slam { who: 0, spin: false, counter: false, side: a[0], dmg: 3. }, true), "slammed" => q.event(r, p, &Slammed { who: 0, spin: false, side: a[0], dmg: 3. }, true), "ko" => q.event(r, p, &Ko(None), true), "wreck" => q.event(r, p, &Wreck, true), "fall" => q.event(r, p, &Fall, true), "tell" => q.event(r, a[1] as usize, &Tell(a[0]), false), "other" => q.event(r, a[0] as usize, &[Wall(20.), Ko(None), Shunt(1.), Spin(1.), Splash(false, false), Pad(0), Surge(true)][a[1] as usize], false), "hi" => q.say(0, "hi", 0.8, crate::audio::Say { force: true, at: 0.06, ..Default::default() }), _ => panic!("no {n}") } }
}
