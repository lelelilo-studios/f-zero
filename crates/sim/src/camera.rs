//! Chase camera. It is bolted to the piece of road under the craft: when the road rolls, dives or corkscrews, the camera goes with it in the same instant and it is the world that turns.
//! The craft holds one spot in the frame, low and centred. The only thing that lags is heading, by a few hundredths.
use crate::race::{Craft, Vis};
use crate::ships::SCALE;
use crate::track::Track;
use m3::js::{atan, cos, exp, pow, round, sin, tan};
use m3::{Cam, PI, V3, ZERO, clamp, lerp, sat, v3};

const RAD: f64 = PI / 360.;
/// on a level road: horizon this far above, craft this far below mid-frame (in half-heights)
const HORIZON: f64 = 0.24;
const SEAT: f64 = 0.40;
const HOVER: f64 = 0.74;
const TURN: f64 = 6.28318531;
fn damp(r: f64, dt: f64) -> f64 { 1. - exp(-r * dt) }
/// three.js normalize(), which multiplies by the inverse
pub(crate) fn unit(v: V3) -> V3 { let l = v.len(); v * (1. / if l == 0. { 1. } else { l }) }

/// what the camera has to know of a craft that has broken up: the middle of its largest piece (or of the whole while that is one), the road beneath it, seconds since it was hit, when the tanks went, and Craft::ko_side
#[derive(Clone, Copy, Debug)]
pub struct WreckView { pub p: V3, pub s: f64, pub t: f64, pub blown: Option<f64>, pub ko_side: f64 }
/// the wreck as the view last had it: where, and how the camera stood to it when it began
#[derive(Clone, Copy, Debug)]
struct Grave { k: f64, off: V3, look: V3 }
#[derive(Clone, Debug)]
pub struct ChaseCam {
    /// 0 close, 1 from the seat, 2 far
    pub mode: usize,
    /// jump there at once instead of easing: set it after any cut
    pub reset: bool,
    /// add a blow to the view by raising it to that; how much of any shake is let through 0..1
    pub jolt: f64, pub shake_scale: f64,
    pub pos: V3, pub look: V3, pub up: V3, pub dir: V3, pub fov: f64, pub shake: f64, pub boost: f64, pub air: f64,
    d_up: V3, d_dir: V3, psi: f64, t: f64, lat: f64, s0: f64, sl: f64, sl_v: f64, h0: f64, kt: f64, kp: f64, p0: f64, g0: f64, grave: Option<Grave>,
}
impl Default for ChaseCam { fn default() -> ChaseCam { ChaseCam { mode: 0, reset: true, jolt: 0., shake_scale: 1., pos: ZERO, look: ZERO, up: m3::UP, dir: ZERO, fov: 74., shake: 0., boost: 0., air: 0., d_up: ZERO, d_dir: ZERO, psi: 0., t: 0., lat: 0., s0: 0., sl: 0., sl_v: 0., h0: 0., kt: 9., kp: 0., p0: 0., g0: 0., grave: None } } }
impl ChaseCam {
    pub fn new() -> ChaseCam { ChaseCam::default() }
    /// Follow craft c, seen as vis, for dt seconds; back: look behind. Sets where cam stands, its up, turn and fov; project() and place() are the caller's. wreck: what is left of c while it is dead
    pub fn update(&mut self, cam: &mut Cam, tr: &Track, c: &Craft, vis: &Vis, dt: f64, back: bool, wreck: Option<&WreckView>) {
        self.t += dt; let (p, fw, sp, cut, f) = (vis.pos, vis.fwd, f64::min(1.45, c.speed / 168.), self.reset, tr.ride(vis.s, vis.u)); let go = |r: f64| if cut { 1. } else { damp(r, dt) };
        // ---- where to look: mostly along the nose, but in a slide along the way it is really going, so the hull swings across the frame
        let ds = tr.delta(vis.s, self.s0); self.s0 = vis.s; if ds.abs() < 40. { self.psi += f.k * ds; }
        { let w = 7.; let x = self.sl - vis.slip; let q = self.sl_v + w * x; let g = if cut { 0. } else { exp(-w * dt) }; self.sl = vis.slip + (x + q * dt) * g; self.sl_v = if cut { 0. } else { (self.sl_v - q * w * dt) * g }; }      // let go of a slide and the view swings back on its own time, with no lurch
        let want = vis.head + self.sl * (0.30 + 0.34 * f64::min(1., self.sl.abs() / 0.3));
        let mut e = want - self.psi; e -= round(e / TURN) * TURN; self.psi += e * go(17.); let road = f.t * cos(self.psi) + f.r * sin(self.psi);
        if vis.grounded || cut { let k = if cut { 0. } else { exp(-7. * dt) }; self.d_up *= k; self.d_dir *= k; self.up = unit(f.u + self.d_up); self.dir = road + self.d_dir; }
        else { self.up = unit(self.up.lerp(vis.up, damp(3., dt))); let vd = unit(vis.vel).lerp(fw, 0.55); self.dir = self.dir.lerp(vd, damp(9., dt)); self.d_up = self.up - f.u; self.d_dir = self.dir - road; }
        self.dir = unit(self.dir + self.up * -self.dir.dot(self.up)); self.air = lerp(self.air, if vis.grounded { 0. } else { 1. }, go(2.6));
        // ---- lens: opens with speed. Distance follows it so the craft keeps its size, giving a little on a boost
        if c.pad_t > self.p0 + 0.1 { self.kt = 0.; self.kp = 1.; } else if c.surge_t > self.g0 + 0.1 { self.kt = 0.; self.kp = 0.7; } self.p0 = c.pad_t; self.g0 = c.surge_t; if cut { self.kt = 9.; } self.kt += dt;
        // on a pad or a surge the craft leaps ahead and the view is dragged after it
        let punch = self.kp * exp(-self.kt * 3.1) * (1. - exp(-self.kt * 26.)); let b = if c.surge_t > 0. { 1. } else if c.pad_t > 0.15 { 0.9 } else if c.kick > 0. { 0.5 } else { 0. }; self.boost = lerp(self.boost, b, go(if b > self.boost { 6. } else { 2.4 }));
        self.fov = lerp(self.fov, 62. + 15. * pow(sp, 1.3), go(3.)); let fov = self.fov + self.boost * 8. + punch * 11.; let th = tan(fov * RAD);
        if c.hit > self.h0 + 0.02 { self.jolt = self.jolt.max((c.hit - 0.14) * 0.5); } self.h0 = c.hit; self.jolt *= exp(-15. * dt);          // a graze is felt in the hull; only a real blow reaches the camera, and is gone in a blink
        self.shake = (self.shake * exp(-9. * dt)).max(self.jolt).max(c.land_q * 0.40).max(self.boost * 0.06 + f64::max(0., sp - 0.9) * 0.04 + c.scrape * 0.14 + punch * 0.22);
        let right = unit(self.dir.cross(self.up));
        self.lat = lerp(self.lat, -(vis.steer * 0.30 + (c.ab_r - c.ab_l) * 0.32), go(6.));                    // it leads a hand's breadth into the turn
        // out of the sky into the sea: over the last of the fall the view drops back a little, so that there is time to see the water open, and it goes in through the same hole. All
        // of it hangs on the place on the road, so it is one unbroken movement at any speed
        let q0 = tr.delta(vis.s, tr.sea2[0]); let e0 = |a: f64, b: f64, x: f64| { let x = sat((x - a) / (b - a)); x * x * x * (x * (x * 6. - 15.) + 10.) }; let hang = if tr.sea2[0] < 0. { 0. } else { e0(-260., 20., q0) * (1. - e0(20., 210., q0)) };
        if self.mode == 1 { self.pos = p + fw * 1.7 + vis.up * 0.78; self.look = self.pos + fw * 20. + vis.up * -0.9; }
        else {
            let far = if self.mode == 2 { 1.45 } else { 1. }; let s = if back { -1. } else { 1. }; let pitch = atan(HORIZON * th); let d = (6.1 + self.boost * 0.9 + self.air * 0.8 + punch * 2.1) * far / th + hang * 4.; let h = f64::min(d, d - hang * 2.4) * tan(pitch + atan(SEAT * th)); let g = 1. - self.air;
            self.pos = p + self.dir * (-d * s) + self.up * (h - clamp(vis.h - HOVER, -0.4, 0.4) * 0.75 * g) + right * self.lat; self.look = self.pos + self.dir * (30. * s * cos(pitch)) + self.up * (-30. * sin(pitch));
        }
        // wrecked: the view stays with what is left of the craft as it slides, a little higher and drifting round to one side
        match wreck.filter(|_| c.dead > 0.) {
            None => self.grave = None,
            Some(w) => {
                let was = self.grave.unwrap_or(Grave { k: 0., off: self.pos - w.p, look: self.look - self.pos }); let was = Grave { k: f64::min(1., was.k + dt * 2.6), ..was }; self.grave = Some(was); let e = was.k * was.k * (3. - 2. * was.k); let g = tr.frame(w.s);
                // the blast throws the view back, then it closes in again
                let ab = w.blown.map_or(9., |t| w.t - t); let kb = if ab < 4. { (1. - exp(-ab * 16.)) * exp(-ab * 1.0) } else { 0. }; let off = g.t * (-7.6 - 10. * kb) + g.u * (3.1 + 2.9 * kb) + g.r * (-2.6 * e * if w.ko_side == 0. { 1. } else { w.ko_side }); self.pos = w.p + was.off.lerp(off, e);
                { let o = tr.project(self.pos, w.s); let hw = tr.frame_hw(o.s) - 1.5; let d = f64::max(-hw, f64::min(hw, o.u)) - o.u; if !tr.closed(o.s) { self.pos += tr.frame(o.s).r * d; } }          // never out over the rail: it would slide through the picture
                let h = (self.pos - g.p).dot(g.u); if h < 1.6 { self.pos += g.u * (1.6 - h); } self.look = self.pos + (unit(was.look) * 9.).lerp(w.p + g.t * 1.2 - self.pos, e); self.up = unit(self.up.lerp(g.u, damp(6., dt)));
            }
        }
        let n = |a: f64, b: f64| sin(self.t * a) * sin(self.t * b + 1.3); let q = self.shake * self.shake_scale;
        self.pos = self.pos + right * (q * 0.15 * n(61., 23.)) + self.up * (q * 0.18 * n(53., 31.)); self.look = self.look + right * (q * 0.6 * n(47., 29.)) + self.up * (q * 0.7 * n(59., 19.));
        cam.pos = self.pos; cam.up = self.up; cam.look_at(self.look); cam.fov = if self.mode == 1 { fov + 6. } else { fov }; self.reset = false;
    }
}

/// scripted trackside / fly-by shots for the title, replay and trailer
pub struct CineCam;
impl CineCam {
    pub fn side(cam: &mut Cam, tr: &Track, s: f64, u: f64, h: f64, target: V3, fov: f64, roll: f64) { let f = tr.surface(s, u); cam.pos = f.p + f.u * h; cam.up = unit(v3(f.u.x * (1. - roll), 1., f.u.z * (1. - roll))); cam.look_at(target); cam.fov = fov; }
    /// distances here are in hull metres, before the hulls are scaled to the road. In the JS version ahead is 0 and look_h .5 unless given
    pub fn orbit(cam: &mut Cam, vis: &Vis, ang: f64, dist: f64, h: f64, fov: f64, ahead: f64, look_h: f64) {
        let (dist, h, ahead, look_h) = (dist * SCALE, h * SCALE, ahead * SCALE, look_h * SCALE); let r = vis.fwd.cross(vis.up); let d = vis.fwd * cos(ang) + r * sin(ang);
        cam.pos = vis.pos + d * dist + vis.up * h + vis.fwd * ahead; cam.up = vis.up; cam.look_at(vis.pos + vis.up * look_h + vis.fwd * ahead); cam.fov = fov;
    }
}
