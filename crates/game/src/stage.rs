//! Puts a race on screen: owns the fleet's visuals, their light on the deck, and event-driven effects.
use crate::gfx::*;
use crate::load::Loader;
use crate::mods::blast::{Blast, Where};
use crate::mods::craft::{self, CraftVisual, Ships, load_ships, palette_for};
use crate::mods::damage::Damage;
pub use crate::mods::pilot::Mood;
use crate::mods::pilot::{Bail, Down, Medium, Pilots, load_pilots};
use crate::mods::wreck::{Body, Force, Ground, Road, Wreck};
use crate::pipeline::{Boom, Glow, Pipeline, World};
use crate::mods::{billows::Billows, clouds::Clouds, fx::{self, Flyer, Fx, To}, submerged::Wet as Sheath};
use m3::*;
use crate::mods::slip::Hull;
use sim::{Craft, DT, Ev, Race, SCALE, Snap, Track, WreckView};
use std::rc::Rc;
use std::sync::Arc;

/// seconds that the air a craft pushes ahead of it opens the water before the nose gets there: on the road, and falling out of the sky
const LEAD: f64 = 0.07;
const FALL: f64 = 0.055;
const GREY: [f64; 3] = [0.5, 0.5, 0.52];
const SOOT: [f64; 3] = [0.06, 0.06, 0.07];
/// how much is spent on particles and fire
fn fine(tier: &str) -> f64 { match tier { "low" => 0., "medium" => 0.4, "high" => 0.8, "ultra" => 1., _ => 0.5 } }
/// a vector of three numbers that each fall on their own
fn each(f: impl FnMut(usize) -> f64) -> V3 { V3::from(std::array::from_fn::<f64, 3, _>(f)) }
fn r1() -> f64 { rnd() * 2. - 1. }
fn coin() -> f64 { if rnd() < 0.5 { -1. } else { 1. } }
fn or1(x: f64) -> f64 { if x == 0. { 1. } else { x } }

/// what the shell should hear of. Craft are given by their index
#[derive(Clone, Copy, Debug)]
pub enum Note { Ev(usize, Ev), /** a piece of wreckage strikes the road: how far away, how hard */ Clank(f64, f64), /** the tanks of a craft go up, d metres away; high: above the air */ Blow { d: f64, craft: usize, me: bool, wet: bool, high: bool }, /** a pilot is thrown clear */ Bail { p: V3, space: bool, me: bool } }
/// what the stage remembers of each craft from one frame to the next
#[derive(Clone, Copy, Debug)]
struct Own { last_s: Option<f64>, wet_at: f64, run: f64, sub: f64, bub: f64, dust: f64, motes: f64, pad: f64, surge: f64, /** its hull as of the last frame */ seen: f64 }
impl Default for Own { fn default() -> Own { Own { last_s: None, wet_at: -9., run: 0., sub: 0., bub: 0., dust: 0., motes: 0., pad: 0., surge: 0., seen: 1. } } }
/// a pilot in the air: whose wreck it came from, which side of it; pal: a rival who flies along with the player for a moment, on which side
struct Out { b: Bail, s: f64, of: u32, sd: f64, pal: Option<f64> }
struct Wrecked { w: Wreck, id: u32 }
/// a flash that lights everything around, riding along at v and dying over life
#[derive(Clone, Copy)]
struct Lamp { p: V3, v: V3, i: f64, life: f64, t: f64 }

pub struct Stage {
    pub fx: Fx, pub blast: Blast, billows: Option<Billows>, pub fleet: Vec<CraftVisual>, own: Vec<Own>, wrecks: Vec<Wrecked>, bails: Vec<Out>, down: Down, pub ships: Ships, pub pilots: Rc<Pilots>, track: Arc<Track>, dry: bool, /** where the road goes through the surface: in, out, in, out */ skin: Vec<f64>,
    /// the race one step ago; time not yet stepped through
    pub prev: Vec<Snap>, pub acc: f64, pub time: f64, /** for the shell to read and empty after each update */ pub notes: Vec<Note>, /** how hard the camera should be shaken: the shell takes it and sets it to 0 */ pub quake: f64, /** what is left of the player's craft, for the camera */ pub grave: Option<WreckView>, grave_id: Option<u32>, ids: u32,
    /// how near rivals begin to dissolve; is the eye with the player? how much of the rush of air the player wants to see
    pub near_fade: f64, pub riding: bool, pub rush_on: f64,
    rush: f64, rush_c: [f64; 3], air: f64, lamp: Option<Lamp>, blob: [f64; 32], glow: [f64; 32], bed: V3,
    /// the sea: when to boil, how great the last splash was, the lens running wet, froth before the eye, how far one is under
    boil_at: Option<f64>, big_wet: f64, gleam: f64, cam_y: Option<f64>, wet_t: f64, froth_t: f64, froth: f64, sub_t: f64,
    order: Vec<usize>, sheaths: Vec<Sheath>, glows: Vec<Glow>, near: Vec<[f64; 3]>,
}
/// what wrecks fall on: the road of this circuit, with sparks and noise where they strike it. s: how far along; acc: sparks still owed
struct Bed<'a> { tr: &'a Track, fx: &'a mut Fx, notes: &'a mut Vec<Note>, eye: V3, n: &'a mut V3, acc: &'a mut f64, dt: f64 }
impl Road for Bed<'_> {
    fn ground(&mut self, p: V3, s: &mut f64) -> Option<Ground> {
        let tr = self.tr; let o = tr.project(p, *s); *s = o.s; if tr.in_gap(o.s) { return None; } let hw = tr.frame_hw(o.s); let closed = tr.closed(o.s); if o.u.abs() > hw + 1.2 && !closed { return None; } let f = tr.surface(o.s, clamp(o.u, -hw, hw)); *self.n = f.u; let h = (p - f.p).dot(f.u); if h > 30. { return None; }
        let over = o.u.abs() - (hw - 0.9); Some(Ground { n: f.u, h, wall: (over > 0. && h < 1.5 && !closed).then(|| f.r * sign(o.u)), over })
    }
    fn clank(&mut self, b: &Body, vn: f64) {
        let d = self.eye.dist(b.p); if d >= 160. { return; } let n = *self.n; self.fx.sparks(b.p, n, b.v, (round(vn * 1.6 * (0.4 + b.m)) + 3.).min(26.) as usize, 0.55 + b.m * 0.5);
        if b.m > 0.3 { self.fx.lit = 0.5; self.fx.puff(b.p.mad(n, -0.2), b.v * 0.5, 2, 0.55, 0.34, 0.25, 3., 0.6, 2.2); } self.notes.push(Note::Clank(d, (vn / 14.).min(1.) * (0.35 + b.m)));
    }
    fn scrape(&mut self, p: V3, n: V3, v: V3, k: f64) { *self.acc += self.dt * 170. * k; while *self.acc > 1. { *self.acc -= 1.; self.fx.sparks(p, n, v, 1, 0.5 + 0.5 * k); } }
}
/// falling back into the air at the end of space, the nose runs hot: how hot, 0..1
fn heat(tr: &Track, c: &Craft) -> f64 { let q = &tr.sky; let r = |x: f64, y: f64| sat((c.s - x) / (y - x)); r(q.over1 + 250., q.over1 + 900.) * (1. - r(q.over1 + 1500., q.over1 + 2300.)) * (c.speed / 110.).min(1.) }

impl Stage {
    /// ships, pilots and all that a race needs besides the world. dry: a world without a sea. who_first: the pilot in the player's own seat, whose full mesh is loaded at once; call pilots.late() for the others when there is time
    pub async fn load(g: &mut Gfx, p: &mut Pipeline, l: &Loader, track: &Arc<Track>, dry: bool, who_first: usize) -> Result<Stage, String> { let ships = load_ships(g, l).await?; let pilots = load_pilots(g, l, who_first).await?; Ok(Stage::new(g, p, ships, pilots, track, dry)) }
    pub fn new(g: &mut Gfx, p: &mut Pipeline, ships: Ships, pilots: Rc<Pilots>, track: &Arc<Track>, dry: bool) -> Stage {
        let k = fine(p.q.name); let scene = g.scene; for (n, v) in [("uDk", &[M4::ID.0, M4::ID.0].concat()[..]), ("uDb", &[0., 0., 9., 0., 0., 9.])] { g.put(SH, n, v); }
        if !dry { g.put(SH, "uFlee", &[0.; 4]); g.put(SH, "uMe", &[0.; 4]); }
        let mut blob = [0.; 32]; for i in 0..8 { blob[i * 4 + 1] = -999.; }
        Stage {
            fx: Fx::new(g, 200, k), blast: Blast::new(g, scene, k), billows: if dry { None } else { let l = Clouds::span(track); Some(Billows::new(g, track, l.0, l.1, Clouds::fog, k)) }, down: Down::new(g, scene), fleet: vec![], own: vec![], wrecks: vec![], bails: vec![], ships, pilots, track: track.clone(), dry, skin: if dry { vec![] } else { track.sea.iter().chain(&track.sea2).copied().collect() },
            prev: vec![], acc: 0., time: 0., notes: vec![], quake: 0., grave: None, grave_id: None, ids: 0, near_fade: 0., riding: true, rush_on: 1., rush: 0., rush_c: [1., 0.06, 0.42], air: 0., lamp: None, blob, glow: [0.; 32], bed: ZERO,
            boil_at: None, big_wet: 1., gleam: 0., cam_y: None, wet_t: 9., froth_t: 9., froth: 0., sub_t: 0., order: vec![], sheaths: vec![], glows: vec![], near: vec![],
        }
    }
    pub fn set_race(&mut self, g: &mut Gfx, p: &mut Pipeline, race: &Race) {
        self.clear_wrecks(g, p); for f in self.fleet.drain(..) { f.dispose(g, &self.ships); } let mut k = 0; let scene = g.scene;
        for (i, c) in race.craft.iter().enumerate() { let mine = i == race.player; let (pal, num) = palette_for(c.spec, mine, k); if !mine { k += 1; } self.fleet.push(CraftVisual::new(g, &self.ships, scene, c.spec, pal, num, i as f64 * 1.7, Some((&self.pilots, c.pilot)))); }
        self.own = vec![Own::default(); race.craft.len()]; self.prev = race.craft.iter().map(Snap::from).collect(); self.acc = 0.; self.wet_t = 9.; self.fx.reset(g); let me = race.me().spec; let e = self.ships.of(me).clone(); let h = &e.hulls[1]; self.fx.slip.fit(g, &Hull { id: e.ship.id, pos: &h.pos, part: &h.part, col: &h.col, idx: &h.idx, x1: e.parts.skin.x1, z0: e.parts.skin.z0, z1: e.parts.skin.z1, side: [&e.parts.skin.side[0], &e.parts.skin.side[1]] }); g.put(SH, "uPadT", &vec![-1e3; self.track.pads.len()]); g.put(SH, "uOn", &[0.; 4]); self.rush = 0.;
    }
    /// after a jump: nothing glides from where it was, nothing is left in the air
    pub fn settle(&mut self, g: &mut Gfx, race: &mut Race) { for (c, p) in race.craft.iter_mut().zip(&mut self.prev) { *p = Snap::from(&*c); c.ev.clear(); } self.fx.reset(g); self.acc = 0.; }
    /// how far between the last two sim states the picture is: always one step behind, so it moves by exactly the time that passed
    pub fn alpha(&self) -> f64 { sat(self.acc / DT) }
    /// advance the sim by real time dt in fixed steps, leaving a remainder to interpolate. input: called before each step, with whether it is the frame's first. Returns how many there were
    pub fn tick(&mut self, race: &mut Race, dt: f64, input: &mut dyn FnMut(&mut Race, bool)) -> u32 {
        self.acc += dt; let mut n = 0; while self.acc >= DT - 1e-9 && n < 14 { for (c, p) in race.craft.iter().zip(&mut self.prev) { *p = Snap::from(c); } input(race, n == 0); race.step(); self.acc -= DT; n += 1; } if n == 14 { self.acc = 0.; } n
    }
    /// where the player's craft is at this very moment, so that the camera can follow it before the rest is drawn
    pub fn see(&mut self, g: &mut Gfx, race: &Race, cam: &Cam) { let (i, a) = (race.player, self.alpha()); self.fleet[i].update(g, &self.track, &race.craft[i], &self.prev[i], a, 0., self.time, cam); }

    /// one frame on. The eye is p.cam; events of every craft are turned into pictures, passed on in `notes`, and emptied
    pub fn update(&mut self, g: &mut Gfx, p: &mut Pipeline, w: &mut dyn World, race: &mut Race, dt: f64) {
        self.time += dt; let time = self.time; self.fx.t = time; let tr = self.track.clone(); let al = self.alpha(); let me = race.player; let cam = p.cam.clone(); let mut order = std::mem::take(&mut self.order); order.clear(); order.extend(0..race.craft.len());
        order.sort_by(|&a, &b| (b == me).cmp(&(a == me)).then((cam.pos - race.craft[a].pos).len2().total_cmp(&(cam.pos - race.craft[b].pos).len2())));
        self.sheaths.clear(); w.drive(g, race, dt, time);
        for (k, &i) in order.iter().enumerate() {
            let c = &race.craft[i]; let mine = i == me; let alive = c.dead == 0.; let half = c.spec.half * SCALE;
            let f = &mut self.fleet[i]; f.near = if mine { 0. } else { self.near_fade }; f.update(g, &tr, c, &self.prev[i], al, dt, time, &cam); let v = f.vis; let fr = tr.ride(v.s, v.u); let here = w.here(v.s); f.deck(g, &fr, v.u, here.sky, here.inside * 0.5, here.sun, !tr.in_gap(v.s) && v.h > -3., v.s - tr.tunnel[0]);
            let (pos, o) = (f.pos, f.origin); let sun = here.sun;
            if k < 8 {
                let on = if c.dead > 0. { 0. } else { 1. }; let h = (v.h / SCALE).max(0.3); self.blob[k * 4..k * 4 + 4].copy_from_slice(&[fr.p.x, fr.p.y, fr.p.z, on * (1.5 / (h * h * 0.8 + 0.5)).min(1.)]);
                let m = f.s_e.magenta * 0.9; let q = c.charging * 3.2; let e = on * (0.2 + f.thr * 2.4 + if c.surge_t > 0. { 3.6 } else { 0. } + m * 1.5) / (1. + (h - 1.2).max(0.) * 0.6); let fl = f.flame; self.glow[k * 4..k * 4 + 4].copy_from_slice(&[(fl[0] + (1. - fl[0]) * m) * e + 0.05 * q * on, (fl[1] + (0.06 - fl[1]) * m) * e + q * on, (fl[2] + (0.42 - fl[2]) * m) * e + 0.5 * q * on, 1.]);
            }
            // through the skin of the sea, on the way down or on the way out
            {
                let s1 = c.s + c.speed.max(0.) * if c.speed > 110. && (c.s - tr.sea2[0]).abs() < 80. { FALL } else { LEAD }; let s0 = self.own[i].last_s.unwrap_or(s1); self.own[i].last_s = Some(s1); let q = if alive && (s1 - s0).abs() < 60. && s1 != s0 && time > self.own[i].wet_at + 0.6 { self.skin.iter().position(|x| s0 < *x && s1 >= *x) } else { None };
                if let Some(q) = q { self.own[i].wet_at = time; let great = q == 2 && c.speed > 110.; self.splash(g, race, i, q & 1 == 1, great); self.notes.push(Note::Ev(i, Ev::Splash(q & 1 == 1, great))); }
                let c = &race.craft[i]; let f = &mut self.fleet[i]; if f.drip > 0. && k < 6 && dt > 0. { f.drip -= dt; let n = (dt * if mine { 90. } else { 40. } * f.drip + rnd()).floor().max(0.) as usize; for _ in 0..n { let e = coin(); let at = pos.mad(v.right, e * (0.5 + rnd()) * half).mad(v.fwd, -1.8 - rnd() * 1.6).mad(v.up, 0.1 + rnd() * 0.3); let q = each(|j| c.vel[j] * 0.965 + v.right[j] * e * (1. + rnd() * 3.) + v.up[j] * 2. * rnd()); self.fx.emit(To::Sp, at, q, 0.2 + 0.3 * rnd(), 0.006 + 0.010 * rnd(), 16., 0.3, -1., [1.3, 1.6, 1.7]); } }
            }
            let c = &race.craft[i]; let hidden = self.fleet[i].hidden; let own = &mut self.own[i];
            // under water: the skin of air round the hull, and the bubbles it leaves hanging in the wake
            if c.wet && alive && !hidden && c.pos.y < -0.8 {
                own.run = (own.run + (7. + c.speed * 0.07) * dt) % 4096.; own.sub = (own.sub + dt * 3.5).min(1.); let kk = sat((c.speed - 45.) / 130.) * own.sub; if kk > 0.02 && k < 8 { self.sheaths.push(Sheath { pos: o, right: v.right, up: v.up, half, k: if mine { kk } else { kk * 0.55 }, run: own.run, heat: 0. }); }
                if k < 6 && dt > 0. { own.bub += dt * if mine { 430. } else { 120. } * (0.25 + kk); while own.bub > 1. { own.bub -= 1.; let e = coin(); let a = rnd().powf(0.7); let l = rnd(); let at = o.mad(v.right, e * (half * (0.55 + 0.75 * a))).mad(v.fwd, 1.2 - 5.5 * l).mad(v.up, -0.35 + 1.15 * rnd() * (1.2 - a)); let out = 1.2 + 4.5 * rnd(); let q = 0.90 + 0.085 * rnd(); let to = each(|j| c.vel[j] * q + v.right[j] * e * out + v.up[j] * (0.4 + 2.2 * rnd())); self.fx.emit(To::Bu, at, to, 0.45 + 0.75 * rnd(), 0.014 + 0.060 * rnd().powi(3), -2.2, 0.55, -1., [0.55 + 0.45 * rnd(), 1.25, 0.]); } }
            } else { own.sub = 0.; let h = if c.dead > 0. || hidden || !self.riding { 0. } else { heat(&tr, c) }; if h > 0.02 && self.sheaths.len() < 8 { own.run = (own.run + 9. * dt) % 4096.; self.sheaths.push(Sheath { pos: o, right: v.right, up: v.up, half, k: 0.35, run: own.run, heat: h }); } }
            if !c.ev.is_empty() { let mut l = std::mem::take(&mut race.craft[i].ev); for e in l.drain(..) { self.event(g, p, race, i, e); self.notes.push(Note::Ev(i, e)); } race.craft[i].ev = l; } let c = &race.craft[i]; self.own[i].seen = c.hull / c.spec.hull; let fx = &mut self.fx;
            if c.scrape > 0.3 && c.speed > 20. && alive { let s = c.scrape_side; let at = pos.mad(v.right, s * 2.3 * SCALE).mad(v.fwd, (-1. + rnd() * 3.) * SCALE); fx.sparks(at, v.right * -s, c.vel, (dt * 420. * (c.speed / 120.).min(1.)).ceil().min(14.) as usize, 0.8); }
            if c.scrape > 0.3 && alive && dt > 0. { let e = c.scrape_side; let f = &mut self.fleet[i]; let at = Damage::at(&f.e, e, 1.1 + clamp(-v.head * e * 26., -1.6, 1.6)); f.dmg.hit(at, v3(-e, 0., 0.), dt * 0.42 * (c.speed / 90.).min(1.), 1.9, 0.50); }
            if k < 8 { self.smoulder(c, i, dt); } let fx = &mut self.fx;
            // spray torn off damp deck near the water
            if k < 4 && c.grounded && c.speed > 90. && !self.dry && c.pos.y < 27. && c.pos.y > 1. && !tr.closed(c.s) && rnd() < dt * 90. { fx.lit = sun; fx.puff(pos.mad(v.fwd, -3.5).mad(v.up, -0.65).mad(v.right, (rnd() - 0.5) * 2.2), c.vel * 0.62, 1, 0.30, 0.05, 0., 3., 0.5, 2.2); }
            // on a dry world it is sand that the air under a craft throws up: a low skirt off both sides that rolls up and hangs behind, thick where the road is drifted over
            if self.dry && k < 6 && c.grounded && c.speed > 45. && alive && dt > 0. && !hidden {
                let sd = w.here(c.s).sand * (0.35 + 0.65 * (c.u.abs() / (tr.paved(c.s) * 0.8)).min(1.)) * (c.speed / 150.).min(1.); let own = &mut self.own[i]; own.dust += dt * if mine { 74. } else { 34. } * (sd - 0.10).max(0.) * if c.scrape > 0.1 { 2. } else { 1. }; fx.lit = 0.35 + 0.65 * sun;
                while own.dust > 1. { own.dust -= 1.; let e = coin(); let q = rnd(); let at = pos.mad(v.fwd, -2.6 - 1.6 * rnd()).mad(v.up, -0.62).mad(v.right, e * (0.7 + 1.1 * q)); let to = each(|j| c.vel[j] * (0.30 + 0.22 * rnd()) + v.right[j] * e * (3. + 7. * q) + v.up[j] * (0.8 + 1.6 * rnd())); fx.puff(at, to, 1, 0.36 + 0.30 * q, 0.075 + 0.10 * sd, 0., 1.4, 0.85, 1.7); }
            }
            // charge lifts off the coils and climbs round the hull
            if k < 5 && c.charging > 0.3 && alive { let own = &mut self.own[i]; own.motes += dt * 95.; while own.motes > 1. { own.motes -= 1.; let a = rnd() * 6.28; let w = half * (1. + 0.5 * rnd()); fx.motes(pos.mad(v.right, a.cos() * w).mad(v.fwd, (rnd() - 0.3) * 5.).mad(v.up, -0.55), c.vel * 0.985, 1, [2.5, 26., 13.], 1.6, 0.42, 0.017, 0., Some(v.up)); } }
        }
        g.put(SH, "uBlob", &self.blob); g.put(SH, "uGlow", &self.glow);
        let c = &race.craft[me]; let gone = c.dead > 0.; let (pos, origin, hidden) = { let f = &self.fleet[me]; (f.pos, f.origin, f.hidden) };
        {
            g.put(SH, "uOn", &[c.s, c.u, if gone { 0. } else { c.charging }, 0.]); let re = if gone { 0. } else { heat(&tr, c) }; let w = if c.surge_t > 0. { 0.85 } else if c.pad_t > 0.2 { 1. } else { (if c.kick > 0.3 { 0.45 } else { 0f64 }).max(re * 0.82) };
            if c.pad_t > 0.2 { self.rush_c = [1., 0.07, 0.42]; } else if c.surge_t > 0. { self.rush_c = [0.45, 0.75, 1.]; } else if c.kick > 0.3 { self.rush_c = [1., 0.55, 0.18]; } else if re > 0.02 { self.rush_c = [1., 0.30, 0.06]; } let r = damp(if w > self.rush { 14. } else { 3.2 }, dt); self.rush += (if gone { 0. } else { w } - self.rush) * r;
            let on = if self.riding { self.rush_on } else { 0. }; let q = self.rush_c; self.fx.u_rush = [q[0], q[1], q[2], self.rush * on];
            // the harder it pulls, and the faster it goes, the more of the air shows; every craft under a burst glows along its edges
            for (i, c) in race.craft.iter().enumerate() {
                let f = &mut self.fleet[i]; let gone = c.dead > 0.; let re = if gone { 0. } else { heat(&tr, c) }; let w = if gone { 0. } else if c.pad_t > 0.2 { 1. } else if c.surge_t > 0. { 0.85 } else { (if c.kick > 0.3 { 0.5 } else { 0f64 }).max(re * 0.95) }; let r = damp(if w > f.s_e.flow { 16. } else { 3.4 }, dt); f.s_e.flow += (w * on - f.s_e.flow) * r;
                if w != 0. { f.s_e.flow_c = if c.pad_t > 0.2 { [1., 0.10, 0.46] } else if c.surge_t > 0. { [0.30, 0.66, 1.] } else if re > 0.05 { [1., 0.34, 0.09] } else { [1., 0.58, 0.22] }; }
                if re > 0.1 && on != 0. { let n = f.pos.mad(f.vis.fwd, 2.6 * SCALE + 0.6); if rnd() < re * dt * if i == me { 150. } else { 40. } { self.fx.motes(n, c.vel * 0.72, 1, [34., 11., 2.2], 7., 0.5, 0.022, 0., None); } if i == me && rnd() < dt * 60. * re { self.fx.burst(n, c.vel, 1.1 + 0.5 * rnd(), 0.09, [1., 0.42, 0.14], 0.5 * re); } }
                let own = &mut self.own[i]; let st = if c.pad_t > own.pad + 0.1 { 1. } else if c.surge_t > own.surge + 0.1 { 0.9 } else { 0. }; own.pad = c.pad_t; own.surge = c.surge_t; if st > 0. && i == me && on != 0. { self.fx.slip.burst(g, f.s_e.flow_c, st); }
            }
            let f = &self.fleet[me]; let pull = if gone { 0. } else { (if c.wet { 0.3 } else { 1. }) * sat((c.speed - 70.) / 90.) * (0.35 + 0.65 * f.thr.min(1.)) } + self.rush * 0.4; self.air += (pull - self.air) * damp(5., dt); self.fx.u_air = self.air * on * if hidden { 0. } else { 1. }; self.fx.u_run += (16. + c.speed * 0.30 + self.rush * 26.) * dt;
            let v = &f.vis; let d = if c.speed < 20. { v.fwd } else { v.vel.norm().lerp(v.fwd, 0.5) }.norm(); let x = d.cross(v.up).norm(); let y = x.cross(d); self.fx.u_ship = M4::basis(x, y, d).pos(origin); let (rush, air, run) = (self.fx.u_rush, self.fx.u_air, self.fx.u_run); self.fx.slip.update(g, dt, &f.m, on > 0. && !hidden && !gone, c.wet, rush, air, run);
        }
        self.fx.sub.update(g, &self.sheaths, 0.85); if !self.dry { g.put(SH, "uFlee", &[c.pos.x, c.pos.y, c.pos.z, if c.wet { 24. * (c.speed / 150.).min(1.) } else { 0. }]); } if self.boil_at.is_some_and(|t| time >= t) { self.boil_at = None; if !gone && c.wet { self.boil(c, me); } }
        { let under = if cam.pos.y < -0.5 && tr.under(c.s) { 1. } else { 0. }; self.sub_t += (under - self.sub_t) * damp(8., dt); }
        // the smoke and the flames have to know the road at the player, and at the last wreck
        {
            let a = deck_at(&tr, c.s + 6.); let w = self.wrecks.iter().rfind(|w| !w.w.part).or(self.wrecks.last()); let b = w.map_or(a, |w| { let w = &w.w; let at = if w.part { w.p } else { w.heart().0 }; deck_at(&tr, tr.project(at, w.core().and_then(|b| b.s).unwrap_or(w.s)).s) }); let mut m = [0.; 32]; m[..16].copy_from_slice(&a.0.0); m[16..].copy_from_slice(&b.0.0); g.put(SH, "uDk", &m); g.put(SH, "uDb", &[a.1.x, a.1.y, a.1.z, b.1.x, b.1.y, b.1.z]);
        }
        {
            self.gleam *= (-dt * 1.5).exp(); p.gleam += (self.gleam - p.gleam) * damp(14., dt); self.fx.sea.t = time; if !self.dry { let on = cam.pos.y > 0. && pos.y < 1. && (c.s - tr.sea2[0]).abs() < 70.; let q = if on { pos } else { g.val(SH, "uMe").get(..3).map_or(ZERO, |v| v3(v[0] as f64, v[1] as f64, v[2] as f64)) }; g.put(SH, "uMe", &[q.x, q.y, q.z, if on { ((1. - q.y) / 1.4).min(1.) } else { 0. }]); }
            let cv = self.fx.cam_vel; for d in &mut self.fx.dives { d.update(g, time); d.see(g, cv, Some(pos)); } self.fx.sea.update(g, dt, c.speed); let y = cam.pos.y; let y0 = self.cam_y.unwrap_or(y); self.cam_y = Some(y); let far = self.skin.iter().map(|x| (c.s - x).abs()).fold(f64::INFINITY, f64::min) > 120.;
            if !far && dt > 0. && y * y0 <= 0. && (y - y0).abs() < 20. && self.riding { self.wet_t = 0.; } else { self.wet_t += dt; }
            // the water ahead is full of air from the moment the eye drops into the spray, not only once it is under
            let great = self.big_wet > 1.; let top = if great { 3.2 } else { 0. }; if !far && dt > 0. && y < top && y0 >= top && y0 - y < 20. { self.froth_t = 0.; self.froth = if great { 0.40 } else { 0.20 }; } else { self.froth_t += dt; } let fr = if y < top && self.froth_t < 2.5 { self.froth * (-self.froth_t * 8.6).exp() } else { 0. }; g.u.uFroth = fr as f32;
            let q = if gone { ZERO } else { pos }; g.u.uCav = q.w(if !gone && fr > 0. && !far { 1. } else { 0. }).f32();
            if gone { let k = g.val(p.comp, "uKeep"); let k = [k[0] as f64, k[1] as f64, 0.]; g.put(p.comp, "uKeep", &k); } else { let v = (q - cam.pos).rot(cam.q.inv()); let t = (cam.fov * PI / 360.).tan() * (-v.z).max(0.5); g.put(p.comp, "uKeep", &[0.5 + v.x / (t * cam.aspect) * 0.5, 0.5 + v.y / t * 0.5, if v.z < 0. { 1.35 / t } else { 0. }]); }
            let l = 0.95 * self.big_wet; g.put(p.comp, "uWet", &[if self.wet_t < l { (1. - self.wet_t / l).powf(1.3) } else { 0. }, self.wet_t / self.big_wet, self.sub_t]);
        }
        self.glows.clear(); self.near.clear(); for &i in &order { let (c, f) = (&race.craft[i], &self.fleet[i]); if c.dead == 0. { let (m, e) = (f.s_e.magenta, f.flame); self.glows.push(Glow { s: c.s, p: f.pos.mad(f.vis.fwd, -5.), glow: [e[0] + (1. - e[0]) * m, e[1] + (0.1 - e[1]) * m, e[2] + (0.5 - e[2]) * m], power: 5. + f.thr * 16. + if c.surge_t > 0. { 22. } else { 0. } + m * 26. }); } if !(c.dead > 0.) && self.near.len() < 6 { self.near.push([c.s, c.u, c.speed]); } }
        w.stir(g, dt, &self.glows); if let Some(b) = &mut self.billows { b.update(g, &self.near, c.s); }
        match self.lamp { Some(f) if time - f.t >= 0. && time - f.t < f.life => { let a = time - f.t; g.u.uLamp = f.p.mad(f.v, a).w(f.i * (1. - a / f.life).powi(2) * (0.8 + 0.2 * (time * 71.).sin())).f32(); } _ => g.u.uLamp[3] = 0. }
        self.blast.begin(); self.minds(g, p, race, dt); self.ruin(g, p, dt); self.blast.update(g, time); let here = w.here(race.craft[me].s); p.sun_vis = here.sun; self.fx.u_mote = 1. - here.inside * 0.7; self.fx.update(g, dt, time, &mut self.fleet, &race.craft, &cam); g.put1(SH, "uPace", (self.fx.cam_vel.len() / 150.).min(1.));
        self.grave = self.grave_id.and_then(|id| self.wrecks.iter().find(|w| w.id == id)).map(|w| { let w = &w.w; WreckView { p: w.heart().0, s: w.s, t: w.t, blown: w.t1, ko_side: race.craft[w.craft].ko_side } }); self.order = order;
    }
    /// a craft goes through the surface: on the way in or out; great: out of the sky, into the open sea
    fn splash(&mut self, g: &mut Gfx, race: &Race, i: usize, out: bool, great: bool) {
        let c = &race.craft[i]; let v = self.fleet[i].vis; let me = i == race.player; let half = c.spec.half * SCALE; let fx = &mut self.fx; let flat = |mut p: V3| { p.y = 0.; p }; let mut p = flat(self.fleet[i].pos.mad(c.vel, LEAD)); let k = (0.35 + c.speed / 230.).min(1.); let d = c.vel.norm(); let big = if !great { 0. } else if me { 4.2 } else { 3. }; fx.lit = if out { 0.30 } else { 0.16 };
        if great { p = flat(p.mad(c.vel, FALL - LEAD)); fx.dives[if me { 0 } else { 1 }].go(g, self.time, p, d, if me { 1. } else { 0.7 }); if me { self.boil_at = Some(self.time + FALL + 0.05); } } fx.sea.hit(g, self.time, p, d, k * if me { 1. } else { 0.85 }, big); if me { self.big_wet = if great { 2.2 } else { 1. }; self.gleam = if great { 0.06 } else { 0.1 }; }
        if great { fx.lit = 0.5; } // plunge.rs throws the water, the ocean shader leaves the hole and the foam
        // drops thrown wide of the hull; they keep nearly all of its speed, so they hang beside it before they fall behind
        for j in 0..if me { 110 } else { 40 } { let e = if j & 1 == 1 { 1. } else { -1. }; let a = rnd(); let o = 3. + 15. * rnd().powf(1.6); let at = v3(p.x + v.right.x * e * 1.3 + r1() * 0.4, p.y + 0.1, p.z + v.right.z * e * 1.3 + r1() * 0.4); let q = c.vel * (0.80 + 0.16 * a) + v.right * (e * o) + v3(0., 1. + 7. * rnd(), 0.); fx.emit(To::Sp, at, q, 0.25 + 0.45 * rnd(), 0.006 + 0.016 * rnd().powi(3), 20., 0.5, -1., [1.5, 1.8, 1.9]); }
        if out || !me { for e in [-1., 1.] { fx.puff(p.mad(v.right, e * 2.2), c.vel * 0.72 + v.right * (e * 9.), 4, 0.7, 0.45, 0., 4., 0.45, 2.2); } } let q = if great { (2, 1.4, 0.25, 0.6) } else { (6, 2.6, 0.55, 1.3) }; fx.puff(p, c.vel * 0.16, q.0, q.1, q.2, 0., 6., q.3, 2.2);
        // under: air dragged down with it boils up on both sides. Out: water still pouring off the hull
        for j in 0..if me { 34 } else { 12 } { let e = if j & 1 == 1 { 1. } else { -1. }; let at = p.mad(v.right, e * (1.1 + rnd() * 1.6)); let q = each(|j| c.vel[j] * (0.90 + 0.085 * rnd()) + v.right[j] * e * (1. + 4. * rnd())); let (a, b, l) = if out { (0.16, 0.5, 0.5) } else { (0.24, 0.8, 0.8) }; fx.puff(at, q, 1, a, b, 0., 1.2, l, 2.2); }
        if me { fx.sea.bow(k * if out { 0.72 } else { 1. }, half, LEAD); self.quake = self.quake.max(0.55 * k); } self.fleet[i].drip = if out { 1.5 } else { 0.8 };
    }
    /// just under the surface after the fall: the air that was dragged down with the player bursts into bubbles all round
    fn boil(&mut self, c: &Craft, i: usize) {
        let f = &self.fleet[i]; let (v, o) = (f.vis, f.origin); let fx = &mut self.fx;
        for _ in 0..420 { let a = rnd() * 6.283; let r = 1.5 + 7.5 * rnd().powf(0.8); let l = -7. + 34. * rnd(); let q = 0.80 + 0.17 * rnd(); let at = o.mad(v.right, a.cos() * r).mad(v.up, a.sin().abs() * r * 0.75 - 0.3).mad(v.fwd, l); let to = each(|j| c.vel[j] * q + v.right[j] * r1() * 5. + v.up[j] * r1() * 4.); fx.emit(To::Bu, at, to, 0.35 + 0.9 * rnd(), 0.02 + 0.16 * rnd().powi(3), -2.4, 0.6, -1., [0.7 + 0.4 * rnd(), 1.35, 0.]); }
        fx.lit = 0.5; for _ in 0..16 { let a = rnd() * 6.283; let r = 4. + 5. * rnd(); let at = o.mad(v.right, a.cos() * r).mad(v.up, a.sin() * r * 0.6 + 1.).mad(v.fwd, 6. + 20. * rnd()); fx.puff(at, each(|j| c.vel[j] * (0.72 + 0.2 * rnd())), 1, 1.8, 0.34, 0., 3., 0.8, 2.2); }
    }
    /// a blow leaves its mark where it fell, and may cost the craft a piece
    fn wound(&mut self, g: &mut Gfx, p: &mut Pipeline, race: &Race, i: usize, e: Ev) {
        let c = &race.craft[i]; let v = self.fleet[i].vis; let h = c.hull / c.spec.hull; let lost = (self.own[i].seen - h).max(0.); let fatal = matches!(e, Ev::Ko(_) | Ev::Wreck); let (mut side, mut x) = (0., 0.); let z;
        let by = match e { Ev::Slam { who, .. } | Ev::Slammed { who, .. } => Some(who), Ev::Bump(_) => { let mut b = (9., None); for (j, q) in race.craft.iter().enumerate() { if j != i && q.dead == 0. { let d = q.pos.dist(c.pos); if d < b.0 { b = (d, Some(j)); } } } b.1 } _ => None };
        if let Some(o) = by { let d = (race.craft[o].pos - c.pos) / SCALE; x = d.dot(v.right); z = -d.dot(v.fwd); if x.abs() / c.spec.half > z.abs() / 4.2 * 0.8 { side = or1(sign(x)); } } else { side = if fatal { -c.ko_side } else { or1(c.hit_side) }; z = clamp(-v.head * side * 40., -2.6, 2.4) * 2. + (rnd() - 0.5) * 1.4; }
        let f = &mut self.fleet[i]; let end = if z > 0. { 1. } else { -1. }; let (mut at, n) = if side != 0. { (Damage::at(&f.e, side, clamp(z * 0.45 + 1.15, -2.4, 2.7)), v3(-side * 0.8, -0.55, 0.)) } else { (Damage::tip(&f.e, end, x * 0.55), v3(0., -0.1, -end)) }; if side != 0. { at.x -= side * 0.06; }
        let slam = matches!(e, Ev::Slam { .. }); let hard = if slam { 0.16 } else { (0.10 + lost * 5.2 + if fatal { 0.6 } else { 0. }).min(1.) }; if lost < 0.004 && !slam && !matches!(e, Ev::Ko(_)) { return; } f.dmg.hit(at, n, hard, if matches!(e, Ev::Wall(_)) { 0.8 } else { 0.15 }, 0.60 + hard * 0.40);
        if fatal || hard < 0.15 { return; } let fe = f.e.clone(); let Some(id) = f.dmg.shed(&fe, at, h) else { return }; let col = f.cols[0]; let k = self.wreck(g, p, race, i, Some(&[id])); let w = &mut self.wrecks[k].w; let Some(b) = &w.b[id] else { return }; let (bp, dir) = (b.p, b.r.rot(w.q).norm()); w.v = c.vel; w.w = ZERO; w.release(id, dir * (5. + 4. * rnd()) + v.up * (5. + 4. * rnd()), 5.);
        self.fx.sparks(bp, v.up, c.vel, 26, 1.1); self.fx.debris(bp, c.vel, 4, &[col, GREY, SOOT], 7.);
    }
    /// smoke, sparks and in the end flames, out of the worst of the wounds
    fn smoulder(&mut self, c: &Craft, i: usize, dt: f64) {
        let f = &self.fleet[i]; let h = c.hull / c.spec.hull; let Some(w) = f.dmg.worst() else { return }; if c.dead != 0. || dt <= 0. || h > 0.62 || w.a < 0.3 { return; } let p = w.p.at(&f.m); let k = ((0.62 - h) / 0.5).min(1.) * w.a; let fx = &mut self.fx;
        if c.wet { if rnd() < dt * 60. * k { fx.emit(To::Bu, p, each(|j| c.vel[j] * 0.9 + (rnd() - 0.5) * 4.), 0.8, 0.05, -2., 0.5, -1., [0.8, 1.2, 0.]); } return; }
        if rnd() < dt * 46. * k { fx.lit = 0.5; fx.puff(p, c.vel * 0.95, 1, 0.20 + 0.22 * k, 0.42 + 0.35 * k, 0.60 + 0.35 * k, 1.4, 0.55, 0.75); } if h < 0.34 && rnd() < dt * 9. { fx.sparks(p, f.vis.up, c.vel, (5. + 9. * rnd()).ceil() as usize, 0.55); } if h < 0.24 && rnd() < dt * 34. { fx.fire(p, c.vel * 0.86, 1, 0.42, 0.26, 0.40, 1.); }
    }
    /// only: these pieces, the craft flies on without them. Returns where in `wrecks` it is
    fn wreck(&mut self, g: &mut Gfx, p: &Pipeline, race: &Race, i: usize, only: Option<&[usize]>) -> usize {
        if only.is_some() && self.wrecks.iter().filter(|w| w.w.part).count() > 5 { if let Some(w) = self.wrecks.iter_mut().find(|w| w.w.part) { w.w.dead = true; } } let me = i == race.player; let mut w = Wreck::new(g, p, &self.ships, &self.fleet[i], only, if me && p.q.wreck { 0 } else { 1 }); w.craft = i; w.s = race.craft[i].s; w.me = me; self.ids += 1; self.wrecks.push(Wrecked { w, id: self.ids }); self.wrecks.len() - 1
    }
    /// one wreck of every hull, for the boot: the geometry is cut and the shaders are built now instead of at the first knock-out. One type of craft each call; false when there are no more. `warm` the scene after it and before `clear_wrecks`
    pub fn rehearse(&mut self, g: &mut Gfx, p: &mut Pipeline, race: &Race, i: usize) -> bool {
        if i == 0 { let o = self.fleet[0].pos; for d in &mut self.fx.dives { d.go(g, self.time, o, v3(1., 0., 0.), 1.); }
            // and somebody under a chute and somebody in a bubble, or the first chute would open unseen
            if let Some(q) = &self.fleet[0].pilot { let (n, share) = (q.index, self.fleet[0].share); for m in [Medium::Air, Medium::Space] { let b = Bail::new(g, g.scene, &self.pilots, n, share, o, Q::of(&M4::ID), ZERO, m, false); self.bails.push(Out { b, s: 0., of: u32::MAX, sd: 1., pal: None }); } } }
        let new = |j: usize| !race.craft[..j].iter().any(|c| c.ship == race.craft[j].ship); let Some(j) = (0..race.craft.len()).filter(|j| new(*j)).nth(i) else { return false }; self.wreck(g, p, race, j, None); if j != race.player { self.wreck(g, p, race, j, Some(&[2])); } true
    }
    /// for the tests: every wreck piece by piece and every pilot in the air, in numbers
    #[cfg(feature = "tools")]
    pub fn told(&self) -> String {
        let mut o = String::new(); for w in &self.wrecks { let w = &w.w; o += &format!("w {} {} {:.5} {:.5}", w.craft, w.part as u8, w.t, w.t1.unwrap_or(-1.)); for b in w.b.iter().flatten() { o += &format!(" | {} {} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4}", b.id, b.free as u8, b.p.x, b.p.y, b.p.z, b.q.x, b.q.y, b.q.z, b.q.w, b.heat, b.ch); } o.push('\n'); }
        for b in &self.bails { let b = &b.b; o += &format!("b {} {:.5} | 0 0 {:.4} {:.4} {:.4} {:.4} {:.4} {:.4}\n", b.me as u8, b.t, b.p.x, b.p.y, b.p.z, b.v.x, b.v.y, b.v.z); } o
    }
    pub fn clear_wrecks(&mut self, g: &mut Gfx, p: &mut Pipeline) { for b in self.bails.drain(..) { b.b.dispose(g); } self.blast.reset(g); p.boom = None; for w in self.wrecks.drain(..) { w.w.dispose(g); } for d in &mut self.fx.dives { d.reset(g); } self.grave = None; self.grave_id = None; }
    /// a craft is finished: what was struck goes first, the body rolls on, and when the tanks go the rest lets go of itself
    fn break_up(&mut self, g: &mut Gfx, p: &mut Pipeline, race: &Race, i: usize, fuse: f64) {
        let c = &race.craft[i]; let k = self.wreck(g, p, race, i, None); let f = &mut self.fleet[i]; let v = f.vis; let sd = or1(c.ko_side); let q = if sd > 0. { 0 } else { 1 }; f.hidden = false; let (o, cols) = (f.origin, f.cols); let w = &mut self.wrecks[k]; let id = w.id; let w = &mut w.w;
        w.launch((c.ko_v * 0.97).mad(v.right, sd * 6.).mad(v.up, 5.5), v.fwd * (-sd * 6.5) + v.up * (-sd * 1.8) + v.right * -1.4, &[(12 + q, 0.), (16 + q, 0.02), (18 + q, 0.05), (4 + q, 0.10), (14 + q, 0.16), (22 + q, 0.16), (1, 0.22), (8 + q, 0.28), (20, 0.30)]); w.fuse = Some(fuse); w.wet = c.wet; if w.me { self.grave_id = Some(id); }
        self.bail(g, race, k, o, c.wet, o.y > 700.); self.fx.debris(o, c.ko_v, 12, &[cols[0], cols[1], cols[2], GREY, SOOT], 9.); self.flash_at(g, o, c.ko_v, 260., 0.22, [1., 0.62, 0.30]); self.shake_at(p, o, 0.9);
    }
    /// while the fuse burns the coils let go: lightning over the hull and down to the road, more of it by the moment, and in the last instant everything is drawn inwards
    fn overload(&mut self, g: &mut Gfx, w: &mut Wreck, k: f64, dt: f64) {
        let up = self.fleet[w.craft].vis.up; let on: Vec<usize> = w.b.iter().flatten().filter(|b| !b.free).map(|b| b.id).collect(); if on.is_empty() { return; } let at = |w: &Wreck| -> V3 { match &w.b[on[(rnd() * on.len() as f64) as usize]] { Some(b) => v3(r1() * b.e.x, (r1() * 0.5 + 0.6) * b.e.y, r1() * b.e.z).rot(b.q) + b.p, None => w.p } }; let fx = &mut self.fx;
        for _ in 0..round(if w.me { 2. } else { 1. } + 9. * k * k) as usize {
            let a = at(w); let down = rnd() < 0.24 + 0.2 * k; let mut b = at(w); if down { b = a.mad(up, -0.2 - (a.y - w.p.y).max(0.)) + v3((rnd() - 0.5) * 5., 0., (rnd() - 0.5) * 5.); let o = self.track.project(b, w.s); let f = self.track.surface(o.s, o.u); if b.dist(f.p) < 5. { b = f.p; if rnd() < 0.4 { fx.sparks(b, up, w.v, 5, 0.8); } } } self.blast.zap(a, b, (0.35 + 0.9 * k) * (0.4 + 0.6 * rnd()));
        }
        for i in on { if let Some(b) = &mut w.b[i] { b.heat = b.heat.max(1.7 * k * k); } }
        if k > 0.55 && !w.wet { for _ in 0..(dt * 900.).ceil() as usize { let a = rnd() * 6.283; let z = r1(); let q = (1. - z * z).sqrt(); let r = 3.5 + 3. * rnd(); let l = 0.13; let d = v3(a.cos() * q, z, a.sin() * q); fx.emit(To::Sp, w.p.mad(d, r), w.v.mad(d, -r / l), l, 0.02, 0., 0., 0., [7., 12., 20.]); } } self.flash_at(g, w.p, w.v, (60. + 260. * k * k) * (0.35 + 0.65 * rnd()), 0.07, [0.48, 0.70, 1.]);
    }
    /// the seat goes first: the pilot is thrown clear in a burst of its own stuffing
    fn bail(&mut self, g: &mut Gfx, race: &Race, k: usize, at: V3, wet: bool, space: bool) {
        let Wrecked { w, id } = &self.wrecks[k]; let (me, c, id) = (w.me, &race.craft[w.craft], *id); let f = &self.fleet[w.craft]; let Some(q) = &f.pilot else { return }; let v = f.vis; let up = v.up; let sd = or1(c.ko_side); let o = at.mad(up, 1.4);
        let vel = (w.v * if space { 0.985 } else if me || wet { 1. } else { 1.13 }).mad(up, if space { 5. } else if wet { 6. } else if me { 13. } else { 17. }).mad(v.right, -sd * (3. + 2. * rnd())); let mode = if wet { Medium::Water } else if space { Medium::Space } else { Medium::Air }; let scene = g.scene;
        let b = Bail::new(g, scene, &self.pilots, q.index, f.share, o, Q::of(&M4::basis(v.right, v.up, -v.fwd)), vel, mode, me); let p = race.me(); let d = self.track.delta(c.s, p.s); let pal = !me && mode == Medium::Air && !(p.dead > 0.) && d > -4. && d < 55. && !self.bails.iter().any(|q| q.pal.is_some() && q.b.t < 1.8);
        self.bails.push(Out { b, s: w.s, of: id, sd: -sd, pal: pal.then_some(if c.u < p.u { -1. } else { 1. }) }); if self.bails.len() > 4 { self.bails.remove(0).b.dispose(g); } if !wet { self.down.burst(g, self.time, o, vel, if me { 70 } else { 40 }, 13.); } self.notes.push(Note::Bail { p: o, space: mode == Medium::Space, me });
    }
    /// The thrown pilot gets its moment. Your own waits beside the wreck, then swings in close before the lens, chute and all, to show it is fine; a rival you have just passed flies along with you for a second, waving. Where it should be and how fast
    fn escort(&self, cam: &Cam, race: &Race, o: &Out) -> Option<(V3, V3)> {
        let b = &o.b; let lens = |d: f64, x: f64, y: f64| v3(x, y, -d).rot(cam.q) + cam.pos; let narrow = (cam.aspect / 1.2).min(1.);
        if let (true, Some(w)) = (b.me && self.grave_id == Some(o.of), self.wrecks.iter().find(|w| w.id == o.of)) {
            let (p, v) = w.w.heart(); let fr = self.track.surface(self.track.wrap(w.w.s), 0.); let f = if v.len() < 3. { fr.t } else { v }.norm(); let r = f.cross(fr.u); let p = p.mad(fr.u, 4.6 + 1.2 * b.t.min(1.)).mad(r, o.sd * 4.4).mad(f, -1.); let k = ss(0.42, 0.95, b.t);
            return Some((if k > 0. { p.lerp(lens(4.7 + 1.2 * ss(2.3, 3.2, b.t), o.sd * 1.45 * narrow, -0.05 + 0.10 * (b.t * 2.6).sin()), k) } else { p }, v));
        }
        let c = race.me(); if let (Some(sx), true) = (o.pal, !(c.dead > 0.) && b.t > 0.22 && b.t < 1.75) { let k = ss(0.22, 0.55, b.t); let out = ss(1.3, 1.75, b.t); return Some((b.p.lerp(lens(7.4 - 1.2 * out, sx * (2.7 + 3.4 * out) * narrow, 1.05 + 0.8 * out), k), c.vel)); } None
    }
    /// what the pilots make of it all: a look over the shoulder at whoever is behind, a glance at whoever is alongside, joy, fright
    fn minds(&mut self, g: &mut Gfx, p: &Pipeline, race: &Race, dt: f64) {
        let tr = self.track.clone(); let me = race.me(); let or = |k: f64| if rnd() < k { Mood::Open } else { Mood::Worry };
        if dt > 0. { for (i, c) in race.craft.iter().enumerate() {
            let f = &mut self.fleet[i]; if c.dead > 0. { continue; } f.cheer = c.finished && c.place <= 3; let Some(q) = &mut f.pilot else { continue }; if q.look_t > -1.2 { continue; } let mut best = None; let mut bd = 9.; for (j, o) in race.craft.iter().enumerate() { if j != i && !(o.dead > 0.) { let d = tr.delta(o.s, c.s).abs(); let a = d + (o.u - c.u).abs() * 0.4; if a < bd && d < 5.5 { bd = a; best = Some(o); } } }
            if let (Some(o), true) = (best, rnd() < dt * 1.6) { q.glance(-sign(o.u - c.u) * 1.15, 0.55 + 0.5 * rnd()); if rnd() < 0.4 { q.feel(or(0.5), 0.9); } } else if i != race.player && !(me.dead > 0.) { let d = tr.delta(c.s, me.s); if d > 5. && d < 42. && rnd() < dt * 0.22 { q.glance(if c.u > me.u { 2.35 } else { -2.35 }, 1. + 0.5 * rnd()); q.feel(or(0.6), 1.4); } }
        } }
        let mut l = std::mem::take(&mut self.bails); let mut i = 0; while i < l.len() { let by = self.escort(&p.cam, race, &l[i]); let s = l[i].s; let ground = |p: V3| { let o = tr.project(p, s); if o.u.abs() > tr.frame_hw(o.s) || tr.in_gap(o.s) { return None; } Some(tr.surface(o.s, o.u).p.y) }; if l[i].b.update(g, dt, &p.cam, ground, by, (p.rw, p.rh)) { i += 1; } else { l.remove(i).b.dispose(g); } } self.bails = l; self.down.update(g, self.time);
    }
    /// every wreck on the road, one frame on
    fn ruin(&mut self, g: &mut Gfx, p: &mut Pipeline, dt: f64) {
        if !(dt > 0.) || self.wrecks.is_empty() { return; } let tr = self.track.clone(); let eye = p.cam.pos; let mut l = std::mem::take(&mut self.wrecks);
        for q in &mut l {
            let w = &mut q.w; let y = w.p.y; let space = sat((y - 700.) / 300.); let wet = y < -1. && tr.under(w.s);
            // where the road stands on end or on its head, the field that holds craft to it holds what is left of them too
            let uy = tr.surface(tr.wrap(w.s), 0.).u; let kf = sat((0.86 - uy.y) / 0.3); let force = Force { dn: v3(-uy.x * kf, -(1. - kf) - uy.y * kf, -uy.z * kf).norm(), g: 17. * (1. - if kf > 0.5 { 0.55 } else { 0.92 } * space), air: 1. - space, wet };
            let n = (dt * 120.).ceil().max(1.); let h = dt / n; let mut acc = w.acc; { let mut bed = Bed { tr: &tr, fx: &mut self.fx, notes: &mut self.notes, eye, n: &mut self.bed, acc: &mut acc, dt: h }; for _ in 0..n as usize { w.step(h, &force, &mut bed); } } w.acc = acc; let known = w.core().map_or_else(|| w.b.iter().flatten().next().and_then(|b| b.s), |b| b.s.or_else(|| w.b.iter().flatten().next().and_then(|b| b.s))); w.s = known.unwrap_or(w.s);
            if let Some(f) = w.fuse {
                if w.t < f { self.overload(g, w, w.t / f, dt); } else {
                    w.fuse = None; let at = w.p; w.blast(at.mad(w.v, -0.012), if wet { 7. } else { 21. }); self.blow(g, p, at, w.v, w.craft, 1., wet, w.me); self.notes.push(Note::Blow { d: eye.dist(at), craft: w.craft, me: w.me, wet: w.wet, high: w.p.y > 700. }); w.pops = if wet { vec![] } else { vec![0.16 + 0.1 * rnd(), 0.42 + 0.2 * rnd()] }; w.t1 = Some(w.t);
                }
            }
            let since = w.t1.map(|t| w.t - t); let n = self.bed;
            if let (Some(a), Some(&t)) = (since, w.pops.first()) { if a > t { w.pops.remove(0); let k = if rnd() < 0.5 { 6 } else { 7 }; if let Some((bp, bv)) = w.b[k].as_ref().or(w.b[2].as_ref()).map(|b| (b.p, b.v)) { let fx = &mut self.fx; fx.fire(bp, bv * 0.9, 4, 1.7, 0.7, 0.9, 5.); fx.burst(bp, bv, 3.4, 0.10, [1., 0.62, 0.30], 0.55); fx.sparks(bp, n, bv, 40, 1.6); self.flash_at(g, bp, bv, 200., 0.25, [1., 0.5, 0.2]); w.blast(bp, 4.); self.shake_at(p, bp, 0.5); } } }
            let fx = &mut self.fx;
            // fuel that was thrown on the road burns where it fell, long after the craft has gone by
            if w.big && !wet && space < 0.5 && since.is_some_and(|a| a < 0.75) { w.fuel += dt * 46.; while w.fuel > 1. { w.fuel -= 1.; let Some(b) = &w.b[[0, 2, 6, 7][(rnd() * 4.) as usize]] else { continue }; if !b.free { continue; } let o = tr.project(b.p, b.s.unwrap_or(w.s)); if o.u.abs() > tr.frame_hw(o.s) || tr.in_gap(o.s) { continue; } let q = tr.surface(o.s, o.u); fx.fire(q.p.mad(n, 0.35), ZERO, 1, 0.9 + 0.7 * rnd(), 1.5, 0.55, 0.8); } }
            // what burns, burns as it goes; what is only hot, smokes
            for b in w.b.iter_mut().flatten() {
                if !b.free || (b.p - eye).len2() >= 36000. { continue; } let v = b.v; let sp = v.len(); if wet { if rnd() < dt * 40. * (0.3 + b.m) { fx.emit(To::Bu, b.p, each(|j| v[j] * 0.8 + (rnd() - 0.5) * 3.), 0.7 + 0.6 * rnd(), 0.03 + 0.08 * rnd().powi(2), -3., 0.6, -1., [0.8, 1.2, 0.]); } continue; }
                let f = b.fire * (b.heat * 1.25).min(1.); if f > 0.12 && rnd() < dt * (12. + sp * 0.22) * f { fx.fire(b.p, v * 0.72, 1, 0.55 + 0.75 * b.m, 0.42, 0.62, 1.2); }
                b.sm += dt * (4. + (14. + sp * 0.34) * b.fire * (b.heat + 0.22).min(1.) + sp * 0.10 * b.heat.min(1.)) * if w.part { 0.5 } else if since.is_some() && b.m > 0.4 { 1.9 } else { 1. }; while b.sm > 1. { b.sm -= 1.; fx.lit = 0.45; fx.puff(b.p.mad(v, -rnd() * dt), v * 0.80, 1, 0.26 + 0.55 * b.m, 0.40 + 0.30 * b.heat.min(1.), 0.92, 1., 0.75 + 0.8 * b.m, 1.1); }
            }
            w.write(g); if w.big && w.t > 4. && w.p.dist(eye) > 420. { w.dead = true; }
        }
        let mut i = 0; while i < l.len() { if l[i].w.dead { let q = l.remove(i); if self.grave_id == Some(q.id) { self.grave_id = None; } q.w.dispose(g); } else { i += 1; } } self.wrecks = l;
    }
    /// the tanks go: a flash, fire that rolls up into its own smoke, a wave through the air. The player's own is seen in slow motion: what dazzles must be over sooner
    fn blow(&mut self, g: &mut Gfx, pipe: &mut Pipeline, p: V3, v: V3, i: usize, k: f64, wet: bool, me: bool) {
        let vis = self.fleet[i].vis; let up = vis.up; let cols = self.fleet[i].cols; self.shake_at(pipe, p, 1.5); let t = self.time;
        if wet {
            self.fx.burst(p, v, 7. * k, 0.14, [1., 0.8, 0.6], 1.2); self.flash_at(g, p, v, 500., 0.3, [1., 0.7, 0.45]); let vd = v * 0.985; self.blast.go(g, t, p, vd, up, 7.8 * k, 2.8, 14, Where::Water); pipe.boom = Some(Boom { t, p, v: vd, k, me, wet: true }); let fx = &mut self.fx;
            for _ in 0..160 { let a = rnd() * 6.28; let b = r1(); let r = (1. - b * b).sqrt(); let s = 2. + 13. * rnd(); fx.emit(To::Bu, p, v * 0.9 + v3(a.cos() * r, b, a.sin() * r) * s, 0.8 + 1.2 * rnd(), 0.04 + 0.22 * rnd().powi(2), -4., 1.4, -1., [0.9, 1.3, 0.]); } fx.lit = 1.; fx.puff(p, v * 0.93, 7, 1.7, 0.30, -1., 7., 1.2, 0.9); return;
        }
        let q = &self.track.sky; let vac = vis.s > q.crest0 - 2600. && vis.s < q.over1; let vd = v * 0.97; self.fx.burst(p, v, if me { 7. } else { 9. } * k, if me { 0.035 } else { 0.085 }, [1., 0.58, 0.26], 0.95); self.blast.go(g, t, p, vd, up, 7.4 * k, if vac { 1.1 } else { 2.2 }, if vac { 22 } else { 16 }, if vac { Where::Space } else { Where::Air }); pipe.boom = Some(Boom { t, p, v: vd, k, me, wet: false });
        self.fx.ring(p, up, v, 27. * k, 0.30, [1., 0.80, 0.60], 0.42, 0., true); self.flash_at(g, p, v, 900. * k, 0.95, [1., 0.46, 0.16]); self.fx.debris(p, v, 30, &[cols[0], cols[1], cols[2], GREY, SOOT], 17.); self.fx.sparks(p, up, v, 170, 2.9);
    }
    fn flash_at(&mut self, g: &mut Gfx, p: V3, v: V3, i: f64, life: f64, col: [f64; 3]) { let t = self.time; if self.lamp.is_some_and(|f| t - f.t < f.life && f.i * (1. - (t - f.t) / f.life) > i) { return; } self.lamp = Some(Lamp { p, v, i, life, t }); g.u.uLampC = col.map(|x| x as f32); }
    fn shake_at(&mut self, pipe: &Pipeline, p: V3, k: f64) { let d = pipe.cam.pos.dist(p); self.quake = self.quake.max(k / (1. + (d / 26.).powi(2))); }
    fn event(&mut self, g: &mut Gfx, pipe: &mut Pipeline, race: &Race, i: usize, ev: Ev) {
        let c = &race.craft[i]; let f = &mut self.fleet[i]; let (p, v, origin) = (f.pos, f.vis, f.origin); let half = c.spec.half * SCALE;
        if let Some(q) = &mut f.pilot {
            let near = pipe.cam.pos.dist(p) < 80.;
            match ev {
                Ev::Slammed { .. } | Ev::Wall(_) | Ev::Bump(_) => { let (hurt, hard) = match ev { Ev::Wall(x) => (x > 9., x > 16.), Ev::Bump(x) => (x > 7., x > 16.), _ => (true, true) }; if hurt { let s = or1(c.hit_side); q.feel(Mood::Hurt, 0.75); q.kick(-s * 3.4, -0.6, 1.6); if near && hard { self.down.burst(g, self.time, origin.mad(v.up, 1.2), v.vel * 2.3, 7, 3.5); } } }
                Ev::Slam { .. } => { q.feel(Mood::Open, 1.1); q.kick(0., 0., -1.2); } Ev::Pad(_) | Ev::Surge(_) => { q.feel(Mood::Open, 0.9); q.kick(0., 2.6, 0.8); } Ev::Land(x) => q.kick(0., -0.5, 1.2 + 2.6 * x), Ev::Spin(_) => q.feel(Mood::Open, 0.6), _ => {}
            }
        }
        if matches!(ev, Ev::Wall(_) | Ev::Bump(_) | Ev::Slam { .. } | Ev::Slammed { .. } | Ev::Ko(_) | Ev::Wreck) { self.wound(g, pipe, race, i, ev); } let fx = &mut self.fx; let f = &mut self.fleet[i];
        match ev {
            Ev::Pad(n) => {
                let mut l: Vec<f64> = g.val(SH, "uPadT").iter().map(|x| *x as f64).collect(); if n < l.len() { l[n] = self.time; g.put(SH, "uPadT", &l); } f.s_e.pad = 1.; fx.ring(p, v.fwd, c.vel * 0.80, 7., 0.42, [1., 0.08, 0.45], 4.2, 0., true); fx.ring(p, v.fwd, c.vel * 0.9, 4., 0.30, [1., 0.5, 0.7], 2.6, 0.05, true);
                for x in [-0.8, 0., 0.8] { fx.motes(p.mad(v.right, x * half).mad(v.fwd, 0.5), c.vel * 0.93, if c.is_player { 14 } else { 6 }, [30., 3., 14.], 4.5, 0.26, 0.022, 6., Some(v.up)); } if c.is_player { fx.burst(p.mad(v.fwd, -3.), c.vel, 2.4, 0.20, [1., 0.16, 0.5], 1.6); }
            }
            Ev::Full => { fx.ring(p, v.up, c.vel, 5.5, 0.5, [0.1, 1., 0.55], 3., 0., false); fx.motes(p, c.vel, 30, [4., 30., 16.], 5., 0.6, 0.02, 0., Some(v.up)); }
            Ev::Shunt(s) => { let q = p.mad(v.right, -s * half * 0.9); let me = c.is_player; fx.motes(q, c.vel * 0.96 - v.right * (s * 26.), 26, if me { [34., 15., 3.] } else { [34., 7., 3.] }, 6., 0.32, 0.026, 0., None); fx.burst(q, c.vel + v.right * (s * 12.), 1.3, 0.16, if me { [1., 0.5, 0.12] } else { [1., 0.2, 0.08] }, 2.4); }
            Ev::Spin(d) => { f.spin_dir = d; fx.motes(p, c.vel, 36, if c.is_player { [8., 24., 34.] } else { [34., 9., 4.] }, 11., 0.34, 0.024, 0., None); }
            Ev::Slam { who, spin, counter, side, .. } => {
                let o = &race.craft[who]; let q = (origin + (o.pos - c.pos) * 0.5).mad(v.up, 0.15); let w = (c.vel + o.vel) * 0.5; fx.burst(q, w, 4.4, 0.24, [1., 0.74, 0.42], 4.4); fx.ring(q, if spin { v.up } else { v.right }, w, 4.6, 0.30, if counter { [0.4, 0.85, 1.] } else { [1., 0.6, 0.22] }, 2.6, 0., true); self.flash_at(g, q, w, 190., 0.20, if counter { [0.4, 0.8, 1.] } else { [1., 0.62, 0.30] });
                let fx = &mut self.fx; fx.sparks(q, v.right * side + v.up * 0.5, c.vel, 80, 1.5); fx.debris(q, c.vel, 5, &[[0.55, 0.55, 0.57], [0.08, 0.08, 0.09]], 9.); self.shake_at(pipe, q, 0.55);
            }
            Ev::Slammed { who, .. } => { f.s_e.hit = 1.; f.s_e.hs = if (race.craft[who].pos - c.pos).dot(v.right) < 0. { -1. } else { 1. }; }
            Ev::Ko(_) => { fx.burst(p, c.ko_v, 4.2, 0.09, [1., 0.50, 0.20], 1.); fx.fire(p, c.ko_v, 4, 1.3, 0.5, 0.8, 5.); fx.lit = 0.5; fx.puff(p, c.ko_v * 0.9, 5, 0.8, 0.6, 0.92, 4., 1.1, 0.9); fx.sparks(p, v.up, c.ko_v, 60, 1.8); self.break_up(g, pipe, race, i, if i == race.player { 0.46 } else { 0.30 }); }
            Ev::Wall(x) => { let s = or1(c.hit_side); fx.sparks(p.mad(v.right, s * 1.5), v.right * -s, c.vel, (14. + x * 3.).min(90.).ceil() as usize, 1.1); if x > 12. { fx.puff(p.mad(v.right, s * 1.3), c.vel * 0.6, 4, 0.8, 0.4, 0.6, 3., 0.8, 2.2); } }
            Ev::Bump(x) if x > 3. => fx.sparks(p.mad(v.right, c.hit_side * 1.35), v.up, c.vel, (6. + x * 2.).min(40.).ceil() as usize, 0.8),
            Ev::Land(x) => { let q = p.mad(v.up, -0.58); for s in [-1., 1.] { fx.sparks(q.mad(v.right, s * 0.9), v.up, c.vel, round(12. + x * 36.) as usize, 0.7); } fx.puff(q, c.vel * 0.5, 7, 1.1, 0.3 * x, 0., 7., 0.8, 2.2); }
            Ev::Wreck => self.break_up(g, pipe, race, i, 0.34), Ev::Respawn => f.dmg.heal(), _ => {}
        }
    }
}
/// how the road lies around a place, for the smoke and the flames, so that they thin out above it: its axes there, and how it bends up and aside and how wide it is
fn deck_at(tr: &Track, at: f64) -> (M4, V3) { let s = tr.wrap(at); let a = tr.surface(s, 0.); let d = tr.surface(tr.wrap(s + 24.), 0.).p - a.p; let z = d.dot(a.t).powi(2) + 1.; (M4::basis(a.r, a.u, a.t).pos(a.p), v3(d.dot(a.u) / z, d.dot(a.r) / z, a.hw)) }
impl Flyer for CraftVisual {
    fn seen(&mut self) -> fx::Seen<'_> { let drawn = self.drawn; fx::Seen { root: self.m, origin: self.origin, right: self.right, up: self.up, vis: &self.vis, hidden: self.hidden, drawn, thr: self.thr, spin_dir: self.spin_dir, flame: self.flame, near: self.near, aura: self.aura, aura_mat: self.aura_mat, glow: &mut self.s_e } }
}
/// time-trial ghost of the best lap
pub struct Ghost(craft::Ghost);
impl Ghost {
    pub fn new(g: &mut Gfx, p: &Pipeline, s: &Stage, ship: usize) -> Ghost { let r = g.scene; let o = craft::Ghost::new(g, &s.ships, r, &sim::SHIPS[ship]); p.warm(g, o.mesh, false); Ghost(o) }
    pub fn update(&mut self, g: &mut Gfx, d: &[f64], step: f64, lap: f64, t: &Track, cam: &Cam, time: f64) { self.0.update(g, d, step, lap, t, cam, time); }
    pub fn hide(&self, g: &mut Gfx) { g.show(self.0.mesh, false); }
    pub fn remove(self, g: &mut Gfx) { self.0.dispose(g); }
}
impl Stage {
    pub fn feel(&mut self, i: usize, m: Mood, t: f64) { if let Some(p) = self.fleet.get_mut(i).and_then(|f| f.pilot.as_mut()) { p.feel(m, t); } }
}
