//! The race. Fixed 120 Hz, deterministic. Craft refer to each other by their place in Race::craft.
use crate::pilots::{PILOTS, pilot_for};
use crate::ships::{SCALE, SHIPS, Ship};
use crate::track::{Frame, Place, Track};
use m3::js::{asin, atan2, cos, exp, hypot2, hypot3, pow, round, sin};
use m3::{Mulberry, V3, ZERO, clamp, lerp, sign, v3};
use std::cmp::Ordering::Equal;
use std::sync::Arc;

pub const DT: f64 = 1. / 120.;
/// metres a second to what the dial shows
pub const KMH: f64 = 5.6;
pub const PAD: [f64; 2] = [7., 4.4];
const HOVER: f64 = 0.74;
const HALF_W: f64 = 2.35 * SCALE;
const LEN: f64 = 8.4 * SCALE;
const GRAV: f64 = 40.;
/// suspension frequency, rad/s
const W: f64 = 17.;

/// JS Math.sign(x) || 1
fn side_of(x: f64) -> f64 { let s = sign(x); if s == 0. { 1. } else { s } }
fn norm(v: V3) -> V3 { let l = hypot3(v.x, v.y, v.z); v / if l == 0. { 1. } else { l } }
fn rot(v: V3, k: V3, a: f64) -> V3 { let (c, s) = (cos(a), sin(a)); v * c + k.cross(v) * s + k * (v.dot(k) * (1. - c)) }
/// run a timer down
fn tick(t: &mut f64, dt: f64) { if *t > 0. { *t -= dt; } }

/// What happens to a craft, for whoever draws, sounds and announces it: read craft.ev and empty it. Craft are given by their index in Race::craft, sides as -1 left, 1 right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// the start: 1 well timed, -1 flooded, 0 neither
    Launch(i32),
    /// the slide has charged to half (1), to the full (2)
    Tier(i32),
    /// let go of a slide, with this much charge 0..1
    Slipkick(f64),
    /// into the sea, and out of it, at this speed
    Dive(f64), Breach(f64),
    /// met the rail, this fast
    Wall(f64),
    /// over track.pads[i]
    Pad(usize),
    /// on to a charging strip, or off it
    Strip(bool),
    /// the strip has filled the hull
    Full,
    Fall,
    /// chained to a pad, a kick or a landing?
    Surge(bool),
    /// not enough hull to surge
    Deny,
    /// a ram, to that side; a spin, that way round
    Shunt(f64), Spin(f64),
    /// a clean landing (followed by its Land), and how hard any landing was 0..1
    Clean, Land(f64),
    /// knocked out, and by whom; and for them, whom they knocked out
    Ko(Option<usize>), Kod(usize),
    /// broke up on a rail
    Wreck,
    Respawn,
    /// a rival on that side is about to ram the player (the rival's event)
    Tell(f64),
    /// begins that lap
    Lap(usize),
    Finish,
    Bump(f64),
    /// struck someone. counter: turned their own ram back on them; side: the way they were thrown; dmg: hull they lost, rounded
    Slam { who: usize, spin: bool, counter: bool, side: f64, dmg: f64 },
    /// was struck and is still flying
    Slammed { who: usize, spin: bool, side: f64, dmg: f64 },
    /// The sim never sends the rest. They are for the stage and the shell, which pass theirs down the same road: through the skin of the sea (out?, the great plunge?), a start lamp, all of them, the player over the line in that place
    Splash(bool, bool), Light(i32), Green, FinishLine(usize),
}

/// the controls of one craft. surge, shunt, spin and attack are one-shot and cleared once heard
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input { pub steer: f64, pub thrust: f64, pub brake: f64, pub ab_l: f64, pub ab_r: f64, pub surge: bool, /** -1, 0 or 1 */ pub shunt: f64, pub spin: bool, /** ram or spin, whichever fits */ pub attack: bool, /** in the air: + lifts the nose */ pub pitch: f64 }

/// an attack: seconds live, seconds before the next, hull taken, sideways throw of the victim, reach beyond the hull; dv: how hard it throws the craft itself
#[derive(Debug, PartialEq)]
pub struct Move { pub t: f64, pub cool: f64, pub dv: f64, pub dmg: f64, pub push: f64, pub reach: f64, pub spin: bool }
pub static RAM: Move = Move { t: 0.32, cool: 1.0, dv: 36., dmg: 30., push: 20., reach: 1.06, spin: false };
pub static SPIN: Move = Move { t: 0.72, cool: 1.7, dv: 0., dmg: 24., push: 17., reach: 1.42, spin: true };

#[derive(Clone, Debug)]
pub struct Craft {
    /// grid number, 0 at the front; the same as its index unless someone has rearranged the field
    pub id: usize, pub spec: &'static Ship, /** which of SHIPS */ pub ship: usize, pub is_player: bool, pub name: &'static str, /** which of PILOTS */ pub pilot: usize, pub livery: usize,
    pub pos: V3, pub vel: V3, pub fwd: V3, pub up: V3, pub right: V3, pub inp: Input,
    /// the road under it
    pub sf: Frame,
    pub s: f64, pub u: f64, pub h: f64, pub vh: f64, /** heading against the lane, + right */ pub head: f64, pub yaw_rate: f64, pub speed: f64, pub grounded: bool, pub air_time: f64, pub steer: f64, pub steer_v: f64, pub slip: f64,
    pub charge: f64, pub kick: f64, pub kick_pow: f64, pub surge_t: f64, pub pad_t: f64, pub pad_cool: f64, /** the last pad, if any */ pub pad_at: Option<usize>, pub link_t: f64, pub hull: f64, pub draft: f64,
    pub shunt_t: f64, pub shunt_cool: f64, pub shunt_dir: f64, /** what shunt_cool started from */ pub cool0: f64, pub spin_t: f64, pub spin_a: f64, /** whom this attack has hit, one bit each */ pub struck: u64, pub stun_t: f64, pub foe: Option<usize>, pub foe_t: f64,
    /// about to ram: how much longer the tell lasts, and the side
    pub warn_t: f64, pub warn_s: f64,
    pub pitch: f64, pub lap: usize, /** metres since the start line, laps and all */ pub prog: f64, pub place: usize, pub finished: bool, pub finish_time: f64, pub lap_start: f64, pub laps: Vec<f64>,
    /// seconds until it is back, 1e9 for good
    pub dead: f64, /** knocked out of the race */ pub out: bool, pub kos: u32, /** velocity when it was knocked out, and the side it was hit from */ pub ko_v: V3, pub ko_side: f64, hull_next: f64, last_safe: f64, pub invuln: f64,
    pub scrape: f64, pub scrape_side: f64, pub hit: f64, pub hit_side: f64, pub land_q: f64, pub charging: f64, on_strip: bool, pub stall: f64, pub ab_l: f64, pub ab_r: f64, pub slide: f64, /** speed still owed */ pub push: f64, bump_t: f64, away_t: f64, away: f64, lift_t: f64, pub thrust_vis: f64, /** seconds it has been going the wrong way */ pub wrong: f64, pub wet: bool,
    /// engine tune, by which rivals pace themselves; 0 is unset
    pub tune: f64,
    d_up: V3, d_fw: V3, pub ev: Vec<Ev>,
}

impl Craft {
    pub fn new(tr: &Track, ship: usize, id: usize) -> Craft {
        let spec = &SHIPS[ship]; let mut c = Craft {
            id, spec, ship, is_player: false, name: spec.name, pilot: 0, livery: 0, pos: ZERO, vel: ZERO, fwd: v3(0., 0., 1.), up: m3::UP, right: v3(1., 0., 0.), inp: Input::default(), sf: Frame::default(),
            s: 0., u: 0., h: HOVER, vh: 0., head: 0., yaw_rate: 0., speed: 0., grounded: true, air_time: 0., steer: 0., steer_v: 0., slip: 0., charge: 0., kick: 0., kick_pow: 0., surge_t: 0., pad_t: 0., pad_cool: 0., pad_at: None, link_t: 0., hull: spec.hull, draft: 0.,
            shunt_t: 0., shunt_cool: 0., shunt_dir: 0., cool0: 0., spin_t: 0., spin_a: 0., struck: 0, stun_t: 0., foe: None, foe_t: 0., warn_t: 0., warn_s: 0., pitch: 0., lap: 0, prog: 0., place: 0, finished: false, finish_time: 0., lap_start: 0., laps: vec![],
            dead: 0., out: false, kos: 0, ko_v: ZERO, ko_side: 0., hull_next: 0., last_safe: 0., invuln: 0., scrape: 0., scrape_side: 0., hit: 0., hit_side: 0., land_q: 0., charging: 0., on_strip: false, stall: 0., ab_l: 0., ab_r: 0., slide: 0., push: 0., bump_t: 0., away_t: 0., away: 0., lift_t: 0., thrust_vis: 0., wrong: 0., wet: false, tune: 0.,
            d_up: ZERO, d_fw: ZERO, ev: vec![],
        }; c.reset(tr, 0., 0.); c
    }
    /// stand it on the road at (s, u), as new. Who it is, its engine, its controls and its tally of knock-outs stay
    pub fn reset(&mut self, tr: &Track, s: f64, u: f64) {
        let f = tr.ride(s, u); let pos = f.p + f.n0 * HOVER; let wet = pos.y < -1.5 && tr.under(s);
        *self = Craft {
            pos, vel: ZERO, fwd: f.t, up: f.u, right: f.r, sf: f, s, u, h: HOVER, vh: 0., head: 0., yaw_rate: 0., speed: 0., grounded: true, air_time: 0., steer: 0., steer_v: 0., slip: 0., charge: 0., kick: 0., kick_pow: 0., surge_t: 0., pad_t: 0., pad_cool: 0., pad_at: None, link_t: 0., hull: self.spec.hull, draft: 0.,
            shunt_t: 0., shunt_cool: 0., shunt_dir: 0., spin_t: 0., spin_a: 0., struck: 0, stun_t: 0., foe: None, foe_t: 0., warn_t: 0., pitch: 0., lap: 0, prog: 0., finished: false, finish_time: 0., lap_start: 0., laps: vec![], dead: 0., last_safe: s, invuln: 0., scrape: 0., hit: 0., hit_side: 0., land_q: 0., charging: 0., stall: 0.,
            ab_l: 0., ab_r: 0., slide: 0., push: 0., bump_t: 0., away_t: 0., away: 0., lift_t: 0., thrust_vis: 0., wrong: 0., wet, d_up: ZERO, d_fw: ZERO, ev: vec![],
            // these stay
            id: self.id, spec: self.spec, ship: self.ship, is_player: self.is_player, name: self.name, pilot: self.pilot, livery: self.livery, inp: self.inp, cool0: self.cool0, warn_s: self.warn_s, place: self.place, out: self.out, kos: self.kos, ko_v: self.ko_v, ko_side: self.ko_side, hull_next: self.hull_next, scrape_side: self.scrape_side, on_strip: self.on_strip, tune: self.tune,
        };
    }
    fn emit(&mut self, e: Ev) { self.ev.push(e); }
    /// speed boost sources share this: owe the craft some forward speed, paid out as a shove over a tenth of a second or so, and lift the ceiling for t seconds
    fn kick_by(&mut self, dv: f64, t: f64) { self.push += dv; self.kick = self.kick.max(t); }
    /// where a point on the road lies as a driver sees it, with the road unrolled flat: metres right of the nose, metres ahead
    pub fn aim(&self, tr: &Track, s: f64, u: f64) -> (f64, f64) {
        let l = tr.delta(s, self.s); let n = 8; let h = l / n as f64; let (mut a, mut x, mut z) = (0., 0., 0.); for i in 0..n { let k = tr.curv(self.s + (i as f64 + 0.5) * h) * h; a += k / 2.; x -= sin(a) * h; z += cos(a) * h; a += k / 2.; }
        x += u * cos(a) - self.u; z += u * sin(a); let (c, q) = (cos(self.head), sin(self.head)); (x * c - z * q, x * q + z * c)
    }

    /// One step of craft i. It is handed the whole field because a foe that rammed it into the rail is paid for the knock-out
    pub fn step(all: &mut [Craft], i: usize, track: &Track, dt: f64, assist: f64) {
        let mut me = &mut all[i]; let spec = me.spec;
        if me.dead > 0. { me.dead -= dt; if me.dead <= 0. { me.respawn(track); } return; }
        for t in [&mut me.kick, &mut me.surge_t, &mut me.pad_t, &mut me.pad_cool, &mut me.link_t, &mut me.shunt_t, &mut me.shunt_cool, &mut me.spin_t, &mut me.stun_t, &mut me.foe_t, &mut me.warn_t, &mut me.invuln] { tick(t, dt); }
        me.hit *= exp(-6. * dt); me.bump_t -= dt; me.away_t -= dt; me.lift_t -= dt; me.land_q *= exp(-3. * dt); me.scrape *= exp(-14. * dt);
        let q: Place = track.project(me.pos, me.s); me.prog += track.delta(q.s, me.s); me.s = q.s; me.u = q.u; me.h = q.h;
        me.sf = track.ride(me.s, me.u); let ring = track.closed(me.s); let lim = if ring { 1e9 } else { me.sf.hw - HALF_W }; let was_g = me.grounded;
        let over = !track.in_gap(me.s) && me.u.abs() < me.sf.hw + 1.5 && me.h > -2.5; me.grounded = over && (was_g || me.h < HOVER + 0.25);
        let v = hypot3(me.vel.x, me.vel.y, me.vel.z); me.speed = v;
        // ---- controls: the wheel follows the thumb along an S-curve, about a quarter of a second to full lock and no overshoot
        { let st = me.inp.steer; let x = me.steer - st; let w = if st.abs() < me.steer.abs() || st * me.steer < 0. { 26. } else { 23. }; let (c, d) = (me.steer_v + w * x, exp(-w * dt)); me.steer = st + (x + c * dt) * d; me.steer_v = (me.steer_v - c * w * dt) * d; }
        me.ab_l += (me.inp.ab_l - me.ab_l) * (1. - exp(-14. * dt)); me.ab_r += (me.inp.ab_r - me.ab_r) * (1. - exp(-14. * dt));
        let hs = f64::min(1., v / 165.); let ab = me.ab_r - me.ab_l; let ab_sum = me.ab_l.max(me.ab_r); me.slide += (ab_sum - me.slide) * (1. - exp(-(if ab_sum > me.slide { 14. } else { 5. }) * dt));
        let mut yaw = me.steer * lerp(1.75, 0.66, hs) * spec.turn * (if v < 12. { v / 12. } else { 1. }) + ab * lerp(0.95, 0.52, hs) * spec.turn * (if v < 25. { v / 25. } else { 1. });
        let vmax_b = 168. * spec.top * (1. + 0.06 * me.draft) * (if me.tune == 0. { 1. } else { me.tune }); let g = if me.grounded { track.steep(me.sf.t) } else { 0. }; let wet = me.pos.y < -1.5 && track.under(me.s); let high = track.aloft(me.s); let rail = if high { track.rail(me.s) } else { 0. };
        let lift = (1. + (if g > 0. { 0.62 } else { 0.02 }) * g + (if high { 0.74 * rail + 0.16 * track.thin(me.s) } else { 0. }) - 0.035 * (wet as u8 as f64)) * (if me.surge_t > 0. { 1.34 * (0.94 + 0.06 * spec.surge) * (if me.link_t > 0. { 1.06 } else { 1. }) } else if me.pad_t > 0. { 1.34 } else if me.kick > 0. { 1.16 } else { 1. });
        let vmax = vmax_b * lift; let th = me.inp.thrust * (if me.stall > 0. { 0.25 } else { 1. }); tick(&mut me.stall, dt);
        me.thrust_vis += ((if me.surge_t > 0. { 1.8 } else if me.pad_t > 0. || me.kick > 0. { 1.4 } else { th }) - me.thrust_vis) * (1. - exp(-10. * dt));
        if me.grounded {
            // ==== On the road the craft lives in road coordinates: metres along, metres across, height above, heading against the lane. The road can roll,
            // twist and dive as it likes and the craft goes with it; only bends have to be driven.
            if !was_g { me.touch(); }
            me.air_time = 0.; me.pitch *= exp(-7. * dt); me.last_safe = me.s; let f = me.sf;
            let hd = me.head; if assist > 0. { yaw += -f.k * v * assist * clamp(1. - hd.abs() * 1.5, 0., 1.) - hd * assist * 2.1 * (1. - f64::min(1., me.inp.steer.abs() * 1.6)); }
            if ring { if yaw * hd > 0. { yaw *= clamp((1.0 - hd.abs()) / 0.45, 0., 1.); } if hd.abs() > 0.95 { yaw -= sign(hd) * (hd.abs() - 0.95) * 8.; } }              // no rail to lean on in the tube: full lock winds round it in a corkscrew instead of turning back
            me.yaw_rate = yaw; let mut psi = hd + yaw * dt; let (c, z) = (cos(psi), sin(psi)); let (mut a, mut b, mut vh) = (me.vel.dot(f.t), me.vel.dot(f.r), me.vel.dot(f.u)); let (mut vf, mut vl) = (a * c + b * z, b * c - a * z);
            let slip = atan2(vl, f64::max(8., vf.abs())); me.slip = slip;
            { // grip bends the velocity toward the nose; sliding bleeds speed
                let g = lerp(9.5, 3.6, me.slide) * spec.grip * (if me.shunt_t > 0. { 0.25 } else if me.stun_t > 0. { 0.3 } else { 1. }); let nl = vl * exp(-g * dt); let nv = f64::max(0., vf * vf + vl * vl - nl * nl).sqrt() * side_of(vf); vf = lerp(vf, nv, 0.93); vl = nl;
                vf -= vf * sin(slip).abs() * dt * 0.42 + vf * ab_sum * dt * 0.055; }
            // slip-kick charge
            if ab_sum > 0.5 && v > 80. && slip.abs() > 0.07 && sign(slip) == -sign(ab) { let c0 = me.charge; me.charge = f64::min(1., me.charge + dt * (0.45 + slip.abs() * 2.6)); if c0 < 0.5 && me.charge >= 0.5 { me.emit(Ev::Tier(1)); } if c0 < 1. && me.charge >= 1. { me.emit(Ev::Tier(2)); } }
            else if ab_sum < 0.35 && me.charge > 0. {
                if me.charge > 0.3 { me.kick_pow = me.charge; me.push += 14. + 28. * me.charge * spec.surge; me.kick = me.kick.max(0.45 + 0.8 * me.charge); me.emit(Ev::Slipkick(me.charge)); }
                me.charge = 0.;
            }
            // ---- straight down the road is a fall, and the sea takes back what the fall gave
            vf += ((if g > 0. { 30. } else { 5. }) * g + 58. * rail * f64::max(0., 1. - vf / (vmax_b * 1.8))) * dt;
            if wet && !me.wet && v > 60. { me.emit(Ev::Dive(v)); me.push -= v * 0.10 * clamp((v - 170.) / 100., 0., 1.); } else if !wet && me.wet && v > 60. { me.emit(Ev::Breach(v)); } if wet { vf -= f64::max(0., vf - 200.) * 0.9 * dt; } me.wet = wet;
            (vf, vl) = me.engine(dt, vf, vl, vmax, th, v);
            a = vf * c - vl * z; b = vf * z + vl * c;
            // ---- air cushion: with assist on, the rail pushes back before you reach it
            if assist > 0. && me.shunt_t <= 0. { let (e, sd) = (lim - me.u.abs(), sign(me.u)); if e < 3. { let g = (1. - f64::max(0., e) / 3.) * f64::min(1., assist * 1.35); let o = z * sd; b -= sd * (f64::max(0., b * sd) * 6.5 + 9.) * g * dt; if o > 0. { psi -= sd * f64::min(o, o * 4.2 * g * dt); } } }
            // ---- suspension: a stiff spring on height above the road, pressed into dips and light over crests
            vh += (W * W * (HOVER - me.h) - 1.8 * W * vh - clamp(f.kn * a * a, -70., 70.) * 0.5) * dt; let mut h = me.h + vh * dt; if h < 0.14 { h = 0.14; vh = f64::max(0., vh); }
            // ---- move along the road
            let ds = a * dt / f.m; let mut u = me.u + b * dt;
            // ---- the tube: nothing holds a craft to the ceiling but speed, so hands off it settles slowly back towards the floor, faster as the way out comes near
            let tb = &track.tube; let funnel = me.s > tb[2] && me.s < tb[3];
            if ring { let w = f.hw; let near = clamp((me.s - tb[2] + 420.) / 420., 0., 1.); u -= sin(u * f.cup.abs()) * lerp(2.2, 13., near * near) * (1. - 0.6 * me.inp.steer.abs()) * dt; if u > w { u -= 2. * w; } else if u < -w { u += 2. * w; } }
            let turn = f.k * ds; let (ct, st) = (cos(turn), sin(turn)); let a1 = a * ct - b * st; b = a * st + b * ct; a = a1; psi += turn;
            // ---- rails
            if u.abs() > lim && funnel {          // the walls uncurl under anyone still high on them and carry them down: a ride, not a crash
                let side = sign(u); let dn = (track.frame(me.s + 2.).hw - f.hw) / 2. * a; u = side * lim; b = side * f64::min(b * side, dn);
            } else if u.abs() > lim {
                let side = sign(u); let vo = b * side; u = side * lim;
                if vo > 0. {
                    if vo > 5. && me.foe_t > 0. { let foe = me.foe; Craft::strike(all, i, foe, 12., 0.); me = &mut all[i]; me.foe_t = 0.; if me.dead > 0. { return; } }          // rammed into the rail: that counts too
                    b -= side * vo * (if vo > 6. { 1.26 } else { 1.02 }); let loss = 1. - clamp(vo * (if me.is_player && assist > 0. { 0.0036 } else { 0.0046 }), 0., 0.22); a *= loss; b *= loss;
                    if vo > 5. { me.damage(f64::max(0., vo - 4.) * 0.17 / spec.mass.sqrt()); me.hit = f64::min(1., vo / 34.); me.hit_side = side; me.charge = 0.; me.emit(Ev::Wall(vo)); let o = sin(psi) * side; if o > 0. { psi -= side * f64::min(o * 0.75, 0.5); } }
                }
                me.scrape = 1.; me.scrape_side = side; me.damage(3.2 * dt); a *= 1. - 0.16 * dt; b *= 1. - 0.16 * dt; if assist > 0. || !me.is_player { let o = sin(psi) * side; if o > 0. { psi -= side * o * dt * 5.; } }
            }
            if me.dead > 0. { return; }
            me.s = track.wrap(me.s + ds); me.prog += ds; me.u = u; me.h = h; me.vh = vh; me.head = psi; me.sf = track.ride(me.s, u); let f = me.sf; let (c, z) = (cos(psi), sin(psi)); let k = exp(-11. * dt); me.d_fw *= k; me.d_up *= k;
            me.pos = f.p + f.n0 * h; me.vel = f.t * a + f.r * b + f.u * vh; me.fwd = norm(f.t * c + f.r * z + me.d_fw); me.up = f.u + me.d_up; let d = me.up.dot(me.fwd); me.up = norm(me.up - me.fwd * d); me.right = me.fwd.cross(me.up);
            // ---- track furniture
            if me.pad_cool <= 0. { for (i, &[s, u]) in track.pads.iter().enumerate() { if track.delta(me.s, s).abs() < PAD[0] + 1. + v * dt && track.across(me.u, u, s).abs() < PAD[1] + HALF_W * 0.8 { me.pad_t = 1.25; me.pad_cool = 0.5; me.pad_at = Some(i); me.kick_by(clamp(244. - vf, 12., 44.), 0.3); me.emit(Ev::Pad(i)); break; } } }
            let on = track.charge.iter().any(|&[a, b, u0, u1]| me.s > a && me.s < b && me.u > u0 - HALF_W * 0.8 && me.u < u1 + HALF_W * 0.8);
            me.charging += (on as u8 as f64 - me.charging) * (1. - exp(-(if on { 16. } else { 7. }) * dt)); if on != me.on_strip { me.emit(Ev::Strip(on)); } me.on_strip = on; if on && me.hull < spec.hull { me.hull = f64::min(spec.hull, me.hull + 36. * dt); if me.hull >= spec.hull { me.emit(Ev::Full); } }
        } else {
            // ==== In the air it is a glider in world space
            me.air_time += dt; yaw *= 0.45; me.yaw_rate = yaw; me.pitch += clamp(clamp(me.inp.pitch, -1., 1.) * 0.42 - me.pitch, -dt * 1.9, dt * 1.9); let f = me.sf;
            let k = 1. - exp(-2.2 * dt); me.up = norm(me.up + (m3::UP - me.up) * k);
            let w = rot(me.fwd, me.up, -yaw * dt); me.fwd = norm(w - me.up * w.dot(me.up)); me.right = me.fwd.cross(me.up);
            let (vf, vl, vu) = (me.vel.dot(me.fwd), me.vel.dot(me.right), me.vel.dot(me.up)); me.slip = atan2(vl, f64::max(8., vf.abs())); let (vf, vl) = me.engine(dt, vf, vl, vmax, th, v);
            me.vel = me.fwd * vf + me.right * vl + me.up * vu;
            let g = GRAV * (1. - 0.34 * f64::max(0., me.pitch / 0.42)) * (1. + 0.42 * f64::max(0., -me.pitch / 0.42)); me.vel.y -= g * dt; let nose = if me.pitch < 0. { -me.pitch * 16. } else { -me.pitch * 20. };
            me.vel += me.fwd * nose * dt; me.pos += me.vel * dt;
            if !track.in_gap(me.s) && me.h > -2.5 && me.h < 7. && me.u.abs() > lim {      // shepherd it back between the rails, don't punish
                let side = sign(me.u); let (pen, vo) = (me.u.abs() - lim, me.vel.dot(f.r) * side); me.pos -= f.r * side * pen; if vo > 0. { me.vel -= f.r * side * vo * 1.05; } me.vel *= 1. - 0.16 * dt;
            }
            me.head = atan2(me.fwd.dot(f.r), me.fwd.dot(f.t)); me.vh = me.vel.dot(f.u); me.charging *= exp(-8. * dt); me.charge *= exp(-2. * dt);
        }
        if me.draft > 0.3 { me.hull = f64::min(spec.hull, me.hull + 1.6 * me.draft * dt); }
        if me.h < -14. || me.pos.y < track.floor && !track.under(me.s) { me.emit(Ev::Fall); me.wreck(2.0, 0.8); }
        if me.spin_t > 0. { me.spin_a = 1. - me.spin_t / SPIN.t; } me.wrong = if me.fwd.dot(me.sf.t) < -0.3 && v > 10. { me.wrong + dt } else { 0. };
    }
    /// thrust, drag, brakes and the driver's one-shot moves, in craft axes
    fn engine(&mut self, dt: f64, mut vf: f64, mut vl: f64, vmax: f64, th: f64, v: f64) -> (f64, f64) {
        let spec = self.spec; let shove = self.push * (1. - exp(-13. * dt)); self.push -= shove; vf += shove;
        if vf < vmax { vf += th * (if self.surge_t > 0. { 88. } else { 54. * spec.accel }) * (1. - pow(f64::max(0., vf) / vmax, 2.4)) * dt; } else { vf -= (vf - vmax) * 0.85 * dt; }
        vf -= vf * 0.012 * dt + (1. - th) * vf * 0.16 * dt + self.inp.brake * (if vf > 0. { 62. } else { 0. }) * dt;
        if self.inp.brake > 0. && vf < 1. && vf > -12. && th == 0. { vf -= 14. * dt; }
        if self.inp.surge && self.surge_t < 0.15 && v > 20. {
            let link = self.pad_t > 0.55 || self.kick > 0.5; let cost = if link { 6.5 } else { 11. };
            if self.hull > cost + 2. { self.hull -= cost; self.surge_t = 1.25; self.link_t = if link { 1.25 } else { 0. }; self.push += if link { 26. } else { 17. }; self.emit(Ev::Surge(link)); }
            else { self.emit(Ev::Deny); }
        }
        self.inp.surge = false;
        // ---- attack: a ram throws the craft sideways, a spin sweeps everything around it. Both cost a little speed and leave it open for a moment after
        if self.shunt_cool <= 0. && v > 30. && self.stun_t <= 0. {
            if self.inp.shunt != 0. { self.shunt_t = RAM.t; self.shunt_cool = RAM.cool; self.cool0 = RAM.cool; self.shunt_dir = sign(self.inp.shunt); self.struck = 0; vf *= 0.985; self.emit(Ev::Shunt(self.shunt_dir)); }
            else if self.inp.spin { self.spin_t = SPIN.t; self.shunt_cool = SPIN.cool; self.cool0 = SPIN.cool; self.spin_a = 0.; self.struck = 0; self.emit(Ev::Spin(if self.steer < 0. { -1. } else { 1. })); }
        }
        if self.shunt_t > RAM.t - 0.1 { vl += self.shunt_dir * RAM.dv / 0.1 * dt; }               // the jets push for a tenth of a second: a shove, not a teleport
        if self.spin_t > 0. { vf -= vf * 0.055 * dt; } self.inp.spin = false;
        self.inp.shunt = 0.; (vf, vl)
    }
    /// wheels down: score the landing, take up a heading on the road, and let the eye catch up
    fn touch(&mut self) {
        let f = self.sf; self.land(self.vel.dot(f.u)); self.head = atan2(self.fwd.dot(f.r), self.fwd.dot(f.t)); let (c, z) = (cos(self.head), sin(self.head));
        self.d_up = self.up - f.u; self.d_fw = self.fwd - f.t * c - f.r * z; let vn = self.vel.dot(f.u); if vn < -22. { self.vel -= f.u * (vn + 22.); }
    }
    fn land(&mut self, vn: f64) {
        if self.air_time < 0.22 { return; }
        // clean if the nose follows the flight path on contact
        let v = f64::max(20., self.speed); let slope = asin(clamp(-vn / v, -1., 1.)); let want = -slope; let err = (self.pitch - clamp(want * 1.4, -0.42, 0.05)).abs();
        if err < 0.13 && self.air_time > 0.5 { self.kick = 0.8; self.push += 18.; self.emit(Ev::Clean); }
        else if -vn > 16. { let l = clamp((-vn - 16.) * 0.006 + err * 0.10, 0., 0.16); self.vel *= 1. - l; self.damage((-vn - 16.) * 0.22); }
        self.land_q = clamp(-vn / 34., 0.25, 1.); self.emit(Ev::Land(self.land_q));
    }
    /// the attack under way
    pub fn armed(&self) -> Option<&'static Move> { if self.shunt_t > 0. { Some(&RAM) } else if self.spin_t > 0. { Some(&SPIN) } else { None } }
    /// A blow from another craft: hull lost, shoved off line, grip gone for a moment. The last of the hull is a knock-out, and for a rival that is the end of the race. False if it did not count
    pub fn strike(all: &mut [Craft], i: usize, by: Option<usize>, dmg: f64, push: f64) -> bool {
        let mass = by.map_or(1., |b| all[b].spec.mass); let c = &mut all[i];
        if c.finished || c.invuln > 0. || c.dead > 0. { return false; } c.hull -= dmg * (mass / c.spec.mass).sqrt(); c.stun_t = c.stun_t.max(if push != 0. { 0.45 } else { 0. }); if push != 0. { c.vel += c.sf.r * push / c.spec.mass; } c.hit = 1.; c.charge = 0.;
        if c.hull > 0. { c.foe = by; c.foe_t = 1.1; return true; } c.hull = 0.; c.ko_v = c.vel; c.ko_side = side_of(push); c.emit(Ev::Ko(by));
        if let Some(b) = by { let b = &mut all[b]; b.kos += 1; b.hull = f64::min(b.spec.hull, b.hull + b.spec.hull * 0.35); b.emit(Ev::Kod(i)); }
        let c = &mut all[i]; if c.is_player { c.wreck(2.0, 0.62); } else { c.out = true; c.wreck(1e9, 0.); } true
    }
    fn damage(&mut self, x: f64) { if self.finished || self.invuln > 0. || self.dead > 0. { return; } self.hull -= x * (if self.is_player { 1. } else { 0.55 }); if self.hull <= 0. { self.hull = 0.; self.ko_v = self.vel; self.ko_side = -(if self.scrape > 0.3 { self.scrape_side } else { side_of(self.hit_side) }); self.emit(Ev::Wreck); self.wreck(2.0, 0.62); } }
    fn wreck(&mut self, t: f64, frac: f64) { self.dead = t; self.hull_next = self.hull.max(self.spec.hull * frac); self.vel = ZERO; }
    fn respawn(&mut self, tr: &Track) {
        let mut s = self.last_safe; for g in &tr.gaps { if s > g.a - 260. && s < g.b + 30. { s = g.b + 45.; } }
        let k = Craft { laps: std::mem::take(&mut self.laps), ev: std::mem::take(&mut self.ev), prog: self.prog + tr.delta(s, self.s), ..self.clone() }; self.reset(tr, s, 0.);
        self.lap = k.lap; self.prog = k.prog; self.laps = k.laps; self.lap_start = k.lap_start; self.finished = k.finished; self.finish_time = k.finish_time; self.hull = k.hull_next; self.ev = k.ev; self.invuln = 1.6; self.vel = self.fwd * 60.; self.emit(Ev::Respawn);
    }
}

/// minimum-curvature line inside the rails, plus the speed each corner will take
#[derive(Clone, Debug)]
pub struct Line { pub n: usize, /** metres between samples */ pub h: f64, pub u: Vec<f64>, pub k: Vec<f64>, /** for each of SHIPS, the speed each metre of the line will bear, braking zones included */ pub v: [Vec<f64>; 4] }
impl Line {
    pub fn new(tr: &Track) -> Line { Line::within(tr, 3.8) }
    pub fn within(tr: &Track, margin: f64) -> Line {
        let n = round(tr.length / 8.) as usize; let h = tr.length / n as f64; let f: Vec<Frame> = (0..n).map(|i| tr.frame(i as f64 * h)).collect(); let [w0, .., w3] = tr.tube; let mut u = vec![0.; n];
        let lim: Vec<f64> = f.iter().enumerate().map(|(i, f)| { let s = i as f64 * h; f64::max(1., if s > w0 - 40. && s < w3 + 40. { f64::min(6., f.hw - margin) } else { f.hw - margin }) }).collect();
        for d in [16, 8, 4, 2, 1] { for _ in 0..220 { for i in 0..n {
            let (p, q) = ((i + n - d) % n, (i + d) % n); let (a, b, f) = (f[p].p + f[p].r * u[p], f[q].p + f[q].r * u[q], &f[i]); let m = (a + b) / 2. - f.p;
            u[i] = clamp(lerp(u[i], m.dot(f.r), 0.5), -lim[i], lim[i]);
        } } }
        let k: Vec<f64> = (0..n).map(|i| { let du = (u[(i + 1) % n] - 2. * u[i] + u[(i + n - 1) % n]) / (h * h); f[i].k / (1. + f[i].k * u[i]) - du }).collect(); let v = std::array::from_fn(|i| speeds(&k, h, &SHIPS[i])); Line { n, h, u, k, v }
    }
    /// where the line runs at s
    pub fn at(&self, s: f64) -> f64 { self.of(&self.u, s) }
    /// any of the lists here, at s
    pub fn of(&self, a: &[f64], s: f64) -> f64 { let n = self.n as f64; let x = ((s / self.h) % n + n) % n; let i = x as usize; let t = x - i as f64; a[i] * (1. - t) + a[if i + 1 == self.n { 0 } else { i + 1 }] * t }
}
fn yaw_max(v: f64, turn: f64) -> f64 { (lerp(1.75, 0.66, f64::min(1., v / 165.)) + 0.42 * lerp(0.95, 0.52, f64::min(1., v / 165.))) * turn }
fn speeds(k: &[f64], h: f64, spec: &Ship) -> Vec<f64> {
    let n = k.len(); let mut v: Vec<f64> = (0..n).map(|i| { let mut c = 0.; for j in 0..5 { c += k[(i + n + j - 2) % n].abs() / 5.; } let mut v = 360.; while v > 40. && c * v > yaw_max(v, spec.turn) * (0.76 + 0.10 * spec.grip) { v -= 2.; } v }).collect();
    for _ in 0..2 { for i in (0..n).rev() { let q = v[(i + 1) % n]; v[i] = v[i].min((q * q + 2. * 48. * h).sqrt()); } } v
}

const REFLEX: f64 = 0.11;
/// One of the three fields. lead, tail: engine tune of the quickest and slowest; spot, step: where the quickest wants to be, in metres ahead of the player, and how far apart the rest line up behind;
/// push, ease: how much harder or softer than its own pace a rival will go to be there; fade: how much of that ground it gives up over the last lap
#[derive(Clone, Copy, Debug)]
pub struct Pace { pub lead: f64, pub tail: f64, pub spot: f64, pub step: f64, pub push: f64, pub ease: f64, pub fade: f64 }
pub static PACE: [Pace; 3] = [Pace { lead: 0.945, tail: 0.905, spot: 45., step: 15., push: 0.080, ease: 0.050, fade: 60. }, Pace { lead: 0.985, tail: 0.950, spot: 75., step: 16., push: 0.070, ease: 0.058, fade: 50. }, Pace { lead: 1.030, tail: 0.985, spot: 140., step: 20., push: 0.052, ease: 0.045, fade: 0. }];

/// what a pilot can see besides the other craft
struct Scene<'a> { track: &'a Track, line: &'a Line, player: usize, level: usize, time: f64, laps: usize }
/// whoever steers craft c when no person does
#[derive(Clone, Debug)]
pub struct Pilot {
    /// index into Race::craft
    pub c: usize, pub skill: f64, r: Mulberry, bias: f64, wander: f64, off: f64, surge_wait: f64, ab: f64, wall: f64, /** how quick to pick a fight, 0..1 */ pub hot: f64, strike_wait: f64, /** about to ram them */ pub mark: Option<usize>, tell: f64,
    /// engine tune when nothing presses, and the place it wants in the pack, in metres ahead of the player
    pub base: f64, pub spot: f64, rub: f64, dev: Option<f64>,
}
impl Pilot {
    pub fn new(c: usize, skill: f64, seed: i64) -> Pilot {
        let mut r = Mulberry::new(seed); let bias = (r.next() - 0.5) * 13.; let surge_wait = 2. + r.next() * 8.; let wall = if r.next() < 0.45 { 0. } else { (r.next() - 0.5) * 80. }; let hot = r.next(); let strike_wait = 8. + r.next() * 10.;
        Pilot { c, skill, r, bias, wander: 0., off: 0., surge_wait, ab: 0., wall, hot, strike_wait, mark: None, tell: 0., base: 1., spot: 0., rub: 0., dev: None }
    }
    fn think(&mut self, dt: f64, w: &Scene, craft: &mut [Craft]) {
        let (t, l, c) = (w.track, w.line, &craft[self.c]); let mut inp = c.inp; let v = f64::max(20., c.speed);
        self.wander += (self.r.next() - 0.5) * dt * 6.; self.wander *= exp(-dt * 0.5);
        // look for traffic and pick a side
        let (mut want, mut shy, mut jam) = (0f64, 0f64, 0f64); for (i, o) in craft.iter().enumerate() { if i != self.c && o.dead == 0. {
            let (d, du) = (t.delta(o.s, c.s), t.across(o.u, c.u, c.s)); let side = if du > 0. || (du == 0. && o.id > c.id) { 1. } else { -1. }; let room = (c.spec.half + o.spec.half) * SCALE + 1.3 - du.abs();
            { let cl = c.speed - o.speed; if d > 3. && cl > 1. && room > 1. && d < 6.4 + cl * 0.42 { jam = jam.max(f64::min(1., cl / 12.)); } }        // about to climb its exhaust: lift
            if room > 0. && d > -7. && d < 7.5 + f64::max(0., c.speed - o.speed) * 0.45 { shy -= side * room * (if d < -5. { 0.5 } else { 1. }); }      // elbow room: a reflex, straight to the wheel
            if d > 2. && d < 12. + v * 0.22 && du.abs() < 4.4 { let close = c.speed - o.speed + 6.; if close > 0. { want += (if du > 0. { -1. } else { 1. }) * (4.9 - du.abs()) * 1.2; } } else if d.abs() < 9. && du.abs() < 4.6 { want += (if du > 0. { -1. } else { 1. }) * 3.4; }
        } }
        // the hot-headed ones go looking for the player: they close to striking distance and sit there until the moment comes
        { let o = &craft[w.player]; if w.player != self.c && o.dead == 0. && self.hot > [0.62, 0.38, 0.2][w.level] && self.strike_wait < 1.2 && w.time > 9. { let (d, du) = (t.delta(o.s, c.s), t.across(o.u, c.u, c.s)); if d.abs() < 9. && du.abs() > 5.2 && du.abs() < 17. { want += sign(du) * f64::min(8., du.abs() - 4.6); } } }
        if c.away_t > 0. { shy += c.away * 1.5; } if c.lift_t > 0. { jam = jam.max(0.7); }          // touched someone: give them room before racing them again
        self.off += (clamp(want, -9., 9.) - self.off) * (1. - exp(-dt * 3.));
        let keen = clamp(self.skill + self.rub * 7., 0., 1.);          // pressed hard, a driver brakes later and spends hull on surges it would otherwise save
        let la = 12. + v * lerp(0.40, 0.33, self.skill); let sa = c.s + la; let lim = t.frame_hw(sa) - 3.2;
        let mut u = l.at(sa) * lerp(0.72, 1., self.skill) + self.bias * (1. - self.skill * 0.35) + self.wander * (1.4 - self.skill) + self.off;
        if w.time < 5. { u = lerp(c.u, u, clamp(w.time / 5., 0., 1.)); }
        // detour over pads and the charge strip when it pays
        for &[s, pu] in &t.pads { let d = t.delta(s, c.s); if d > 0. && d < 150. && (pu - u).abs() < 9. + self.skill * 5. { u = lerp(u, pu, 0.85); } }
        if c.hull < c.spec.hull * 0.72 { for &[a, b, u0, u1] in &t.charge { let d = t.delta(a, c.s); if (d > 0. && d < 220.) || (c.s > a && c.s < b) { u = (u0 + u1) / 2.; } } }
        let tb = &t.tube; let tin = clamp((sa - tb[1]) / 160., 0., 1.) * clamp((tb[2] - 330. - sa) / 160., 0., 1.); if tin > 0. && self.wall != 0. { u = lerp(u, self.wall, tin); }          // some of them like the walls
        let gd = t.delta(sa, t.gap_by(sa).a); if gd > -170. && gd < 330. { u = clamp(u, -6.5, 6.5); }          // take the leap down the middle
        let base = l.at(sa); let want2 = u - base; let dev = self.dev.unwrap_or(want2); let most = (if sa > tb[1] - 60. && sa < tb[3] { 30. } else { 9. }) * dt; let dev = dev + clamp(want2 - dev, -most, most); self.dev = Some(dev); u = clamp(base + dev, -lim, lim);
        let (x, z) = c.aim(t, sa, u); let err = atan2(x, f64::max(1., z)); let kreq = 2. * sin(err) / f64::max(6., hypot2(x, z)); let yreq = kreq * v - sin(c.slip) * 0.6 + clamp(shy, -2.2, 2.2) * REFLEX * clamp((lim - c.u * sign(shy) - 0.3) / 2.6, 0., 1.);
        let ymax = lerp(1.75, 0.66, f64::min(1., v / 165.)) * c.spec.turn; let st = clamp(yreq / ymax, -1.4, 1.4);
        inp.steer = clamp(st, -1., 1.);
        let kahead = l.of(&l.k, c.s + v * 0.35).abs(); let need = kahead * v / ymax;
        self.ab = if st.abs() > 1.02 || (need > 0.98 && st.abs() > 0.6) { f64::min(1., self.ab + dt * 6.) } else { f64::max(0., self.ab - dt * 7.) };
        let on = self.ab > 0.4; inp.ab_r = (on && st > 0.) as u8 as f64; inp.ab_l = (on && st < 0.) as u8 as f64;
        let far = l.of(&l.k, c.s + v * 0.9).abs() * v / ymax; let vt = l.of(&l.v[c.ship], c.s + v * 0.12) * lerp(0.90, 1.0, keen); let ex = v / vt; inp.thrust = if ex > 1.03 { 0. } else if ex > 0.99 { 0.5 } else { 1. }; inp.brake = if ex > 1.09 { 1. } else if ex > 1.04 { 0.45 } else { 0. };
        if jam > 0. { inp.thrust *= 1. - jam; if jam > 0.8 { inp.brake = inp.brake.max(0.35); } }
        let gn = t.gap_by(c.s + 100.); let run = t.delta(gn.a, c.s); if run > 0. && run < 330. { inp.thrust = 1.; inp.brake = 0.; if run < 260. && v < gn.v && c.surge_t <= 0. && c.hull > 24. && c.grounded { inp.surge = true; } }   // a slow craft spends a surge rather than fall short
        inp.pitch = if c.grounded { 0. } else if c.air_time < 0.45 { 0.3 } else { -0.75 };
        self.surge_wait -= dt; let reserve = c.spec.hull * lerp(0.62, 0.34, keen);
        if self.surge_wait < 0. && c.hull > reserve && need < 0.5 && far < 0.62 && w.time > 4. && !t.in_gap(c.s + v * 0.8) { inp.surge = true; self.surge_wait = lerp(9., 3.4, keen) + self.r.next() * 5.; }
        let prog = c.prog; craft[self.c].inp = inp; self.fight(dt, w, craft, v);
        // pacing: every rival has a pace of its own and a place in the pack it races for, some lengths ahead of the player or behind. Within limits it lifts or digs in to
        // hold it, on engine tune only: never on grip, never by jumping. Out of reach of those limits the better driver simply gets away
        let g = &PACE[w.level]; craft[self.c].tune = if w.player != self.c {
            let l = t.length; let end = clamp((prog - (w.laps as f64 - 1.) * l) / l * 1.6 - 0.5, 0., 1.); let err = craft[w.player].prog + self.spot - g.fade * end - prog; let k = clamp(err / 2700., -g.ease, g.push); self.rub += (k - self.rub) * (1. - exp(-dt * 0.8)); self.base * (1. + self.rub * clamp(w.time / 8., 0., 1.))
        } else { self.base };
    }
    /// pick on whoever is alongside: a short tell (the wing lamps flash), then the ram. How often, and how hard, goes with the level
    fn fight(&mut self, dt: f64, w: &Scene, craft: &mut [Craft], v: f64) {
        let (t, me, p) = (w.track, self.c, w.player); let c = &craft[me]; self.strike_wait -= dt;
        if let Some(mark) = self.mark {
            let m = &craft[mark]; let (d, du) = (t.delta(m.s, c.s), t.across(m.u, c.u, c.s)); self.tell -= dt; if m.dead != 0. || d.abs() > 7.5 || du.abs() > 9. { self.mark = None; craft[me].warn_t = 0.; self.strike_wait = 2.; return; }
            if self.tell <= 0. {
                let side = side_of(du); let o = &craft[p]; let pu = t.across(o.u, c.u, c.s) * side; if p != mark && p != me && t.delta(o.s, c.s).abs() < 9. && pu > -1. && pu < 10. { self.mark = None; craft[me].warn_t = 0.; self.strike_wait = 1.; return; }          // the player has come between: nobody hits them without a warning
                craft[me].inp.shunt = side; self.mark = None; self.strike_wait = lerp([18., 10., 6.][w.level], [10., 5.5, 3.][w.level], self.hot) * (0.7 + 0.6 * self.r.next());
            }
            return;
        }
        if self.strike_wait > 0. || w.time < 9. || c.finished || !c.grounded || v < 90. || t.curv(c.s + 60.).abs() > 0.0045 || t.gaps.iter().any(|g| { let d = t.delta(g.a, c.s); d < 420. && d > -200. }) { return; }
        for (i, o) in craft.iter().enumerate() { if i != me && o.dead == 0. && o.invuln <= 0. {
            let (d, du) = (t.delta(o.s, c.s).abs(), t.across(o.u, c.u, c.s).abs());
            if d < 4.5 && du > 2.2 && du < 7.5 && (o.is_player || self.r.next() < 0.25) {
                let (side, tell) = (side_of(t.across(o.u, c.u, c.s)), if o.is_player { Some(sign(t.across(c.u, o.u, c.s))) } else { None }); self.mark = Some(i); self.tell = 0.42; let c = &mut craft[me]; c.warn_t = 0.5; c.warn_s = side; if let Some(s) = tell { c.emit(Ev::Tell(s)); } return;
            }
        } }
        self.strike_wait = 0.15;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Opts { /** which of SHIPS and of PILOTS (None: whoever the ship belongs to) */ pub ship: usize, pub pilot: Option<usize>, pub laps: usize, pub field: usize, /** 0..2 */ pub level: usize, pub seed: i64, /** steering help, 0..1 */ pub assist: f64, /** time trial */ pub solo: bool }
impl Default for Opts { fn default() -> Opts { Opts { ship: 0, pilot: None, laps: 3, field: 12, level: 1, seed: 7, assist: 0.55, solo: false } } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Grid, Race, /** the player has finished, and is driven on */ Done }
#[derive(Clone, Debug)]
pub struct Race {
    pub track: Arc<Track>, pub line: Arc<Line>, pub laps: usize, pub level: usize, /** seconds since the start, which is 3.6 s off to begin with */ pub time: f64, pub state: State, pub assist: f64,
    pub craft: Vec<Craft>, /** index of the player's craft */ pub player: usize, pub pilots: Vec<Pilot>, /** flies the player's craft when set */ pub auto: Option<Pilot>,
    /// craft in race order, first to last
    pub order: Vec<usize>, launch: f64,
}
impl Race {
    /// the line is the same for every race on a track: work it out once with Line::new and hand it in
    pub fn new(track: &Arc<Track>, line: &Arc<Line>, o: Opts) -> Race {
        let Opts { ship, pilot, laps, field, level, seed, assist, solo } = o; let mut r = Mulberry::new(seed); let n = if solo { 1 } else { field };
        let player = if solo { 0 } else { (n - 1).saturating_sub(if level == 0 { 3 } else { 0 }) }; let (lo, hi, g) = ([0.05, 0.20, 0.55][level], [0.78, 0.94, 1.][level], &PACE[level]);
        let me = pilot.unwrap_or_else(|| pilot_for(SHIPS[ship].id)); let cast: Vec<usize> = (0..PILOTS.len()).filter(|&i| i != me).collect(); // everyone who is not at your controls races against you
        let (mut craft, mut pilots) = (vec![], Vec::<Pilot>::new()); for i in 0..n {
            let mine = i == player; let mut c = Craft::new(track, if mine { ship } else { (i * 3 + 1 + (seed % 4) as usize) % 4 }, i); let s = track.wrap(track.start - 16. - i as f64 * 11.); c.reset(track, s, [-7.5, 2.5, -2.5, 7.5][i % 4]); c.prog = track.delta(s, track.start);      // four files, so a good launch has clear road ahead of it
            if mine { c.is_player = true; c.name = "You"; c.pilot = me; } else { c.pilot = cast[pilots.len() % cast.len()]; c.name = PILOTS[c.pilot].name; c.livery = 1 + i % 7; let sk = lerp(hi, lo, (i as f64 / f64::max(1., n as f64 - 1.)) * 0.85 + r.next() * 0.15); pilots.push(Pilot::new(i, sk, seed * 131 + i as i64 * 17)); } craft.push(c);
        }
        let mut by: Vec<usize> = (0..pilots.len()).collect(); by.sort_by(|&a, &b| pilots[b].skill.partial_cmp(&pilots[a].skill).unwrap_or(Equal)); let last = by.len() as f64 - 1.; for (i, &p) in by.iter().enumerate() { pilots[p].base = lerp(g.lead, g.tail, if last > 0. { i as f64 / last } else { 0. }); pilots[p].spot = g.spot - i as f64 * g.step; }
        let mut r = Race { track: track.clone(), line: line.clone(), laps, level, time: -3.6, state: State::Grid, assist, craft, player, pilots, auto: None, order: (0..n).collect(), launch: 0. }; r.rank(); r
    }
    pub fn me(&self) -> &Craft { &self.craft[self.player] }
    pub fn me_mut(&mut self) -> &mut Craft { &mut self.craft[self.player] }
    /// let a pilot of that skill (.96 is a good one) fly the player's craft
    pub fn autopilot(&mut self, skill: f64) { self.auto = Some(Pilot::new(self.player, skill, 99)); }
    /// One step of DT: set the player's inp before it, read and empty every craft's ev some time after it
    pub fn step(&mut self) { self.step_by(DT); }
    pub fn step_by(&mut self, dt: f64) {
        self.time += dt; let (auto, p) = (self.auto.is_some(), self.player);
        if self.state == State::Grid {
            if !auto { if self.craft[p].inp.thrust > 0.5 { self.launch += dt; } else { self.launch = 0.; } }
            if self.time >= 0. { self.state = State::Race; let (l, c) = (self.launch, &mut self.craft[p]); if auto || (l > 0.3 && l < 1.42) { c.kick_by(34., 1.1); c.emit(Ev::Launch(1)); } else if l > 2.2 { c.stall = 1.1; c.emit(Ev::Launch(-1)); } else { c.emit(Ev::Launch(0)); } }
            else { for c in &mut self.craft { c.thrust_vis += ((if c.is_player { c.inp.thrust } else { 0.5 + 0.4 * sin(self.time * 7. + c.id as f64) }) * 0.8 - c.thrust_vis) * 0.06; c.inp.surge = false; c.inp.shunt = 0.; c.inp.spin = false; } return; }
        }
        if self.craft[p].inp.attack { let d = self.pick_side(p); let i = &mut self.craft[p].inp; i.attack = false; if d != 0. { i.shunt = d; } else { i.spin = true; } }
        { let w = Scene { track: &self.track, line: &self.line, player: p, level: self.level, time: self.time, laps: self.laps }; for q in self.pilots.iter_mut().chain(&mut self.auto) { q.think(dt, &w, &mut self.craft); } }
        for i in 0..self.craft.len() { let assist = if self.craft[i].is_player && !auto { self.assist } else { 0. }; Craft::step(&mut self.craft, i, &self.track, dt, assist); }
        self.contacts(); self.draft(dt);
        for (i, c) in self.craft.iter_mut().enumerate() {
            let lap = (c.prog / self.track.length).floor() + 1.; if lap <= c.lap as f64 { continue; } let lap = lap as usize;
            if c.lap > 0 { c.laps.push(self.time - c.lap_start); c.emit(Ev::Lap(lap)); } c.lap = lap; c.lap_start = self.time;
            if lap > self.laps && !c.finished { c.finished = true; c.finish_time = self.time; c.emit(Ev::Finish); if i == p && self.auto.is_none() { self.auto = Some(Pilot { base: 0.8, ..Pilot::new(p, 0.8, 5) }); self.state = State::Done; } }
        }
        self.rank();
    }
    pub fn rank(&mut self) {
        let c = &mut self.craft; self.order.sort_by(|&a, &b| { let (a, b) = (&c[a], &c[b]); if a.finished && b.finished { a.finish_time.partial_cmp(&b.finish_time).unwrap_or(Equal) } else { b.finished.cmp(&a.finished).then(a.out.cmp(&b.out)).then(b.prog.partial_cmp(&a.prog).unwrap_or(Equal)) } });
        for (i, &k) in self.order.iter().enumerate() { c[k].place = i + 1; }
    }
    fn draft(&mut self, dt: f64) {
        for i in 0..self.craft.len() {
            let c = &self.craft[i]; let mut d = 0f64; for (j, o) in self.craft.iter().enumerate() { if j != i && o.dead == 0. { let (ds, du) = (self.track.delta(o.s, c.s), self.track.across(o.u, c.u, c.s).abs()); if ds > 6. && ds < 70. && du < 3.6 && o.speed > 90. { d = d.max((1. - (ds - 6.) / 64.) * (1. - du / 3.6) * 1.5); } } }
            let c = &mut self.craft[i]; c.draft += (f64::min(1., d) - c.draft) * (1. - exp(-dt * 3.5));
        }
    }
    fn contacts(&mut self) {
        let tr = &self.track; for i in 0..self.craft.len() { for j in i + 1..self.craft.len() {
            let (a, b) = (&self.craft[i], &self.craft[j]); if a.dead != 0. || b.dead != 0. { continue; } let ds = tr.delta(b.s, a.s); if ds.abs() > LEN * 1.5 { continue; }
            let w = (a.spec.half + b.spec.half) * SCALE + 0.1; let (du, dh) = (tr.across(b.u, a.u, a.s), b.h - a.h); if dh.abs() > 1.7 { continue; }
            if a.armed().is_some() || b.armed().is_some() { attack(&mut self.craft, self.level, i, j, ds, du, w); }
            let Ok([a, b]) = self.craft.get_disjoint_mut([i, j]) else { continue }; if a.dead != 0. || b.dead != 0. || ds.abs() > LEN || du.abs() > w { continue; }
            let (nx, ny) = (ds / LEN, du / w); let d = pow(pow(nx.abs(), 6.) + pow(ny.abs(), 6.), 1. / 6.); if d >= 1. { continue; }       // rounded box the size of the hulls, so wings never slide through each other
            let side = ny.abs() > nx.abs() * 0.72; let (ma, mb) = (a.spec.mass, b.spec.mass); let wa = mb / (ma + mb); let wb = 1. - wa;
            let (ax, bx) = if side { (a.sf.r, b.sf.r) } else { (a.sf.t, b.sf.t) }; let sg = side_of(if side { du } else { ds }); let pen = (1. - d) * (if side { w } else { LEN }) * 0.6;
            a.pos -= ax * sg * pen * wa; b.pos += bx * sg * pen * wb;
            let rv = (a.vel.dot(ax) - b.vel.dot(bx)) * sg; if rv <= 0. { continue; }
            let push = f64::max(rv * (if side { 1.35 } else { 1.1 }), rv + (if side { 3.4 } else { 4.5 })); let firm = |c: &Craft| if c.armed().is_some() { 0.35 } else { 1. };
            a.vel -= ax * sg * push * wa * firm(a); b.vel += bx * sg * push * wb * firm(b);
            if side { if !a.is_player { a.away_t = 0.55; a.away = -sg; } if !b.is_player { b.away_t = 0.55; b.away = sg; } } else { let q = if ds > 0. { &mut *a } else { &mut *b }; if !q.is_player { q.lift_t = 0.3; } }
            let imp = f64::min(30., rv);
            if imp > 2.5 && a.armed().is_none() && b.armed().is_none() && (a.bump_t <= 0. || b.bump_t <= 0.) { a.bump_t = 0.35; b.bump_t = 0.35; a.damage(imp * 0.10 * wa * 2.); b.damage(imp * 0.10 * wb * 2.);
                a.hit = a.hit.max(imp / 40.); b.hit = b.hit.max(imp / 40.); a.hit_side = if side { sg } else { 0. }; b.hit_side = if side { -sg } else { 0. }; a.emit(Ev::Bump(imp)); b.emit(Ev::Bump(imp)); }
        } }
    }
    /// one button to attack with: which side of craft i is there someone to ram? 0 when they are on both, close behind, or nowhere near: then a spin is the better move
    pub fn pick_side(&self, i: usize) -> f64 {
        let c = &self.craft[i]; if c.inp.steer.abs() > 0.45 { return sign(c.inp.steer); } let (mut l, mut r) = (false, false); for (j, o) in self.craft.iter().enumerate() { if j != i && o.dead == 0. { let (d, du) = (self.track.delta(o.s, c.s), self.track.across(o.u, c.u, c.s)); if d.abs() < 8. && du.abs() > 1.2 && du.abs() < 9.5 { if du > 0. { r = true; } else { l = true; } } } }
        match (l, r) { (false, true) => 1., (true, false) => -1., _ => 0. }
    }
}
/// settle who struck whom. A ram only counts on the side it is thrown; a spin reaches all round, and turns a ram back on whoever threw it
fn attack(craft: &mut [Craft], level: usize, i: usize, j: usize, ds: f64, du: f64, w: f64) {
    let lands = |x: usize, y: usize, ds: f64, du: f64| { let (x, o) = (&craft[x], &craft[y]); let Some(m) = x.armed() else { return false }; if x.struck >> y & 1 == 1 || o.invuln > 0. || o.dead > 0. || !m.spin && du * x.shunt_dir < -0.3 * w { return false; } pow(ds.abs() / (LEN * m.reach), 4.) + pow(du.abs() / (w * m.reach), 4.) < 1. };
    let (mut a, mut b) = (lands(i, j, ds, du), lands(j, i, -ds, -du)); let spins = |i: usize| craft[i].armed().is_some_and(|m| m.spin); if a && b && spins(i) != spins(j) { if spins(i) { b = false; } else { a = false; } }
    for (x, y, d, on) in [(i, j, du, a), (j, i, -du, b)] { if on {
        let Some(m) = craft[x].armed() else { continue }; let counter = m.spin && craft[y].armed().is_some_and(|m| !m.spin); let soft = if craft[x].is_player { 1. } else if craft[y].is_player { [0.42, 0.62, 0.8][level] } else { 0.34 }; let sg = if m.spin { side_of(d) } else { craft[x].shunt_dir };
        craft[x].struck |= 1u64 << y; let o = &mut craft[y]; o.hit_side = -sg; if counter { o.shunt_t = 0.; }
        let h0 = o.hull; if !Craft::strike(craft, y, Some(x), m.dmg * soft * (if counter { 1.5 } else { 1. }), sg * m.push) { continue; } let o = &mut craft[y]; if !o.is_player { o.away_t = 0.8; o.away = sg; }
        let (dmg, up) = (round(h0 - o.hull), o.dead == 0.); let c = &mut craft[x]; if !m.spin { c.shunt_t = c.shunt_t.min(0.1); } c.hit_side = sg; c.emit(Ev::Slam { who: y, spin: m.spin, counter, side: sg, dmg }); if up { craft[y].emit(Ev::Slammed { who: x, spin: m.spin, side: sg, dmg }); }
    } }
}

/// what the picture needs to remember of a craft's last step
#[derive(Clone, Copy, Debug, Default)]
pub struct Snap { pub pos: V3, pub fwd: V3, pub up: V3, pub vel: V3, pub s: f64, pub u: f64, pub h: f64, pub head: f64, pub steer: f64, pub slip: f64 }
impl From<&Craft> for Snap { fn from(c: &Craft) -> Snap { Snap { pos: c.pos, fwd: c.fwd, up: c.up, vel: c.vel, s: c.s, u: c.u, h: c.h, head: c.head, steer: c.steer, slip: c.slip } } }
/// a craft as it is seen, between two steps
#[derive(Clone, Copy, Debug, Default)]
pub struct Vis { pub pos: V3, pub fwd: V3, pub up: V3, pub right: V3, pub vel: V3, pub s: f64, pub u: f64, pub h: f64, pub head: f64, pub steer: f64, pub slip: f64, pub grounded: bool }
impl Vis {
    /// a: how far from the last step (pv) to this one (c), 0..1
    pub fn between(tr: &Track, pv: &Snap, c: &Craft, a: f64) -> Vis {
        let mix = |p: f64, q: f64| p + (q - p) * a; let fwd = crate::camera::unit(pv.fwd.lerp(c.fwd, a)); let up = pv.up.lerp(c.up, a); let up = crate::camera::unit(up + fwd * -up.dot(fwd)); let mut d = c.head - pv.head; d -= round(d / 6.28318531) * 6.28318531;
        Vis { pos: pv.pos.lerp(c.pos, a), fwd, up, right: fwd.cross(up), vel: pv.vel.lerp(c.vel, a), s: tr.wrap(pv.s + tr.delta(c.s, pv.s) * a), u: mix(pv.u, c.u), h: mix(pv.h, c.h), head: pv.head + d * a, steer: mix(pv.steer, c.steer), slip: mix(pv.slip, c.slip), grounded: c.grounded }
    }
}
