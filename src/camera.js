// Chase camera. It is bolted to the piece of road under the craft: when the road rolls, dives or corkscrews, the camera goes with it in the same
// instant and it is the world that turns. The craft holds one spot in the frame, low and centred. The only thing that lags is heading, by a few hundredths.
import { THREE } from './gfx/lib.js';
import { SCALE } from './ships.js';
const V = () => new THREE.Vector3(), lerp = (a, b, t) => a + (b - a) * t, damp = (r, dt) => 1 - Math.exp(-r * dt), RAD = Math.PI / 360;
const HORIZON = .24, SEAT = .40, HOVER = .74;                          // on a level road: horizon this far above, craft this far below mid-frame (in half-heights)
export class ChaseCam {
  constructor(track) { this.track = track; this.f = track.newFrame(); this.up = V().set(0, 1, 0); this.dir = V(); this.dUp = V(); this.dDir = V(); this.pos = V(); this.look = V(); this.fov = 74; this.mode = 0; this.size = 6; this.psi = 0; this.air = 0; this.shake = 0; this.t = 0; this.boost = 0; this.lat = 0; this.s0 = 0; this.sl = 0; this.slV = 0; this.jolt = 0; this.h0 = 0; this.kt = 9; this.kp = 0; this.p0 = 0; this.g0 = 0; this.reset = true; }
  update(cam, c, vis, dt, back = false) {
    this.t += dt; const P = vis.pos, F = vis.fwd, sp = Math.min(1.45, c.speed / 168), k = this.reset ? 1 : 0, f = this.track.ride(vis.s, vis.u, this.f), T = V().set(...f.t), R = V().set(...f.r), N = V().set(...f.u);
    // ---- where to look: mostly along the nose, but in a slide along the way it is really going, so the hull swings across the frame
    const ds = this.track.delta(vis.s, this.s0); this.s0 = vis.s; if (Math.abs(ds) < 40) this.psi += f.k * ds;
    { const w = 7, x = this.sl - vis.slip, q = this.slV + w * x, g = k ? 0 : Math.exp(-w * dt); this.sl = vis.slip + (x + q * dt) * g; this.slV = k ? 0 : (this.slV - q * w * dt) * g; }      // let go of a slide and the view swings back on its own time, with no lurch
    const want = vis.head + this.sl * (.30 + .34 * Math.min(1, Math.abs(this.sl) / .3));
    let e = want - this.psi; e -= Math.round(e / 6.28318531) * 6.28318531; this.psi += e * (k || damp(17, dt)); const road = V().copy(T).multiplyScalar(Math.cos(this.psi)).addScaledVector(R, Math.sin(this.psi));
    if (vis.grounded || k) { this.dUp.multiplyScalar(k ? 0 : Math.exp(-7 * dt)); this.dDir.multiplyScalar(k ? 0 : Math.exp(-7 * dt)); this.up.copy(N).add(this.dUp).normalize(); this.dir.copy(road).add(this.dDir); }
    else { this.up.lerp(vis.up, damp(3, dt)).normalize(); const vd = V().copy(vis.vel).normalize().lerp(F, .55); this.dir.lerp(vd, damp(9, dt)); this.dUp.copy(this.up).sub(N); this.dDir.copy(this.dir).sub(road); }
    this.dir.addScaledVector(this.up, -this.dir.dot(this.up)).normalize(); this.air = lerp(this.air, vis.grounded ? 0 : 1, k || damp(2.6, dt));
    // ---- lens: opens with speed. Distance follows it so the craft keeps its size, giving a little on a boost
    if (c.padT > this.p0 + .1) { this.kt = 0; this.kp = 1; } else if (c.surgeT > this.g0 + .1) { this.kt = 0; this.kp = .7; } this.p0 = c.padT; this.g0 = c.surgeT; if (k) this.kt = 9; this.kt += dt;
    // on a pad or a surge the craft leaps ahead and the view is dragged after it
    const punch = this.kp * Math.exp(-this.kt * 3.1) * (1 - Math.exp(-this.kt * 26)), b = c.surgeT > 0 ? 1 : c.padT > .15 ? .9 : c.kick > 0 ? .5 : 0; this.boost = lerp(this.boost, b, k || damp(b > this.boost ? 6 : 2.4, dt)); this.fov = lerp(this.fov, 62 + 15 * Math.pow(sp, 1.3), k || damp(3, dt)); const fov = this.fov + this.boost * 8 + punch * 11, th = Math.tan(fov * RAD);
    if (c.hit > this.h0 + .02) this.jolt = Math.max(this.jolt, (c.hit - .14) * .5); this.h0 = c.hit; this.jolt *= Math.exp(-15 * dt);          // a graze is felt in the hull; only a real blow reaches the camera, and is gone in a blink
    this.shake = Math.max(this.shake * Math.exp(-9 * dt), this.jolt, c.landQ * .40, this.boost * .06 + Math.max(0, sp - .9) * .04 + c.scrape * .14 + punch * .22);
    const right = V().crossVectors(this.dir, this.up).normalize();
    this.lat = lerp(this.lat, -(vis.steer * .30 + (c.abR - c.abL) * .32), k || damp(6, dt));                    // it leads a hand's breadth into the turn
    // into the sea: the craft is gone in an instant. The view hangs over the hole it made for a breath, then is dragged in after it
    if (c.wet && !this.w0 && c.speed > 110 && T.y < -.4 && !k && this.hang) this.dk = 0; this.w0 = c.wet; this.dk = Math.min(9, (this.dk ?? 9) + dt); const hang = (1 - Math.exp(-this.dk * 10)) * Math.exp(-((this.dk / .33) ** 2.4));
    if (this.mode === 1) { this.pos.copy(P).addScaledVector(F, 1.7).addScaledVector(vis.up, .78); this.look.copy(this.pos).addScaledVector(F, 20).addScaledVector(vis.up, -.9); }
    else {
      const far = this.mode === 2 ? 1.45 : 1, s = back ? -1 : 1, pitch = Math.atan(HORIZON * th), d = (6.1 + this.boost * .9 + this.air * .8 + punch * 2.1) * far / th + hang * 40, H = Math.min(d, d - hang * 34) * Math.tan(pitch + Math.atan(SEAT * th)), g = 1 - this.air;
      this.pos.copy(P).addScaledVector(this.dir, -d * s).addScaledVector(this.up, H - Math.max(-.4, Math.min(.4, vis.h - HOVER)) * .75 * g).addScaledVector(right, this.lat); this.look.copy(this.pos).addScaledVector(this.dir, 30 * s * Math.cos(pitch)).addScaledVector(this.up, -30 * Math.sin(pitch));
    }
    // wrecked: the view stays with what is left of the craft as it slides, a little higher and drifting round to one side
    { const w = c.dead > 0 && this.wreck && !this.wreck.dead ? this.wreck : null; if (!w) this.wk = 0; else { this.wk = Math.min(1, this.wk + dt * 1.7); const e = this.wk * this.wk * (3 - 2 * this.wk), b = w.core.free ? w.core.p : w.p, g = this.track.frame(w.s, this.g ||= this.track.newFrame()), gt = V().set(...g.t), gu = V().set(...g.u), gr = V().set(...g.r); if (this.wk <= dt * 1.8) { this.wp = b.clone(); this.wo = this.pos.clone().sub(b); this.wl = this.look.clone().sub(this.pos); } this.wp.copy(b);
        const off = gt.clone().multiplyScalar(-8.4).addScaledVector(gu, 3.1).addScaledVector(gr, -2.6 * e * (w.c.koSide || 1)); this.pos.copy(this.wp).add(this.wo.clone().lerp(off, e)); const h = this.pos.clone().sub(V().set(...g.p)).dot(gu); if (h < 1.6) this.pos.addScaledVector(gu, 1.6 - h); this.look.copy(this.pos).add(this.wl.clone().normalize().multiplyScalar(9).lerp(this.wp.clone().addScaledVector(gt, 1.2).sub(this.pos), e)); this.up.lerp(gu, damp(6, dt)).normalize(); } }
    const n = (a, b) => Math.sin(this.t * a) * Math.sin(this.t * b + 1.3), q = this.shake * (this.shakeScale ?? 1); this.pos.addScaledVector(right, q * .15 * n(61, 23)).addScaledVector(this.up, q * .18 * n(53, 31)); this.look.addScaledVector(right, q * .6 * n(47, 29)).addScaledVector(this.up, q * .7 * n(59, 19));
    cam.position.copy(this.pos); cam.up.copy(this.up); cam.lookAt(this.look); cam.fov = this.mode === 1 ? fov + 6 : fov; this.reset = false;
  }
}
/** Out of the sky into the sea, seen from a boat that is much too close: low over the water, in front of the falling road, the sun behind the spray. Time runs slow meanwhile, so the race does not notice */
export class DiveCam {
  constructor(track) { const f = track.surface(track.sea[0], 0, track.newFrame()), l = Math.hypot(f.t[0], f.t[2]); this.e = V().set(f.p[0], 0, f.p[2]); this.f = V().set(f.t[0] / l, 0, f.t[2] / l); this.r = V().set(f.r[0], 0, f.r[2]).normalize(); this.l = V(); }
  /** a: seconds since the nose touched (below zero before it) */
  update(cam, vis, a, quake = 1) {
    const s = (x, y, v) => { const t = Math.max(0, Math.min(1, (v - x) / (y - x))); return t * t * (3 - 2 * t); }, up = s(-.004, .13, a), e = this.e, q = Math.max(0, a) < .2 && a > 0 ? Math.exp(-a * 16) * quake : 0, n = (k, o) => Math.sin(a * k + o) * q;
    cam.position.copy(e).addScaledVector(this.f, 17 + up * 3).addScaledVector(this.r, -15 - up * 1).setY(3.4 + up * .8 + n(320, 0) * .22); cam.up.set(this.r.x * -.05, 1, this.r.z * -.05).normalize();
    this.l.copy(vis.pos).lerp(e, s(-.03, .012, a)); this.l.y += 1 + up * 9.5; this.l.x += n(410, 1) * .5; this.l.y += n(370, 2) * .5; cam.lookAt(this.l); cam.fov = 36 + 34 * s(-.045, .15, a);
  }
}
/** scripted trackside / fly-by shots for the title, replay and trailer */
export class CineCam {
  constructor(track) { this.track = track; this.f = track.newFrame(); }
  side(cam, s, u, h, target, fov, roll = 0) { this.track.surface(s, u, this.f); const f = this.f; cam.position.set(f.p[0] + f.u[0] * h, f.p[1] + f.u[1] * h, f.p[2] + f.u[2] * h); cam.up.set(f.u[0] * (1 - roll), 1, f.u[2] * (1 - roll)).normalize(); cam.lookAt(target); cam.fov = fov; }
  /** distances here are in hull metres, before the hulls are scaled to the road */
  orbit(cam, vis, ang, dist, h, fov, ahead = 0, lookH = .5) { dist *= SCALE; h *= SCALE; ahead *= SCALE; lookH *= SCALE; const r = V().crossVectors(vis.fwd, vis.up); const d = V().copy(vis.fwd).multiplyScalar(Math.cos(ang)).addScaledVector(r, Math.sin(ang)); cam.position.copy(vis.pos).addScaledVector(d, dist).addScaledVector(vis.up, h).addScaledVector(vis.fwd, ahead); cam.up.copy(vis.up); cam.lookAt(V().copy(vis.pos).addScaledVector(vis.up, lookH).addScaledVector(vis.fwd, ahead)); cam.fov = fov; }
}
