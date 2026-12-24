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
    // out of the sky into the sea: over the last of the fall the view drops back a little, so that there is time to see the water open, and it goes in through the same hole. All
    // of it hangs on the place on the road, so it is one unbroken movement at any speed
    const q0 = this.track.delta(vis.s, this.track.sea2[0]), e0 = (a, b, x) => { x = Math.min(1, Math.max(0, (x - a) / (b - a))); return x * x * x * (x * (x * 6 - 15) + 10); }, hang = this.track.sea2[0] < 0 ? 0 : e0(-260, 20, q0) * (1 - e0(20, 210, q0));
    if (this.mode === 1) { this.pos.copy(P).addScaledVector(F, 1.7).addScaledVector(vis.up, .78); this.look.copy(this.pos).addScaledVector(F, 20).addScaledVector(vis.up, -.9); }
    else {
      const far = this.mode === 2 ? 1.45 : 1, s = back ? -1 : 1, pitch = Math.atan(HORIZON * th), d = (6.1 + this.boost * .9 + this.air * .8 + punch * 2.1) * far / th + hang * 4, H = Math.min(d, d - hang * 2.4) * Math.tan(pitch + Math.atan(SEAT * th)), g = 1 - this.air;
      this.pos.copy(P).addScaledVector(this.dir, -d * s).addScaledVector(this.up, H - Math.max(-.4, Math.min(.4, vis.h - HOVER)) * .75 * g).addScaledVector(right, this.lat); this.look.copy(this.pos).addScaledVector(this.dir, 30 * s * Math.cos(pitch)).addScaledVector(this.up, -30 * Math.sin(pitch));
    }
    // wrecked: the view stays with what is left of the craft as it slides, a little higher and drifting round to one side
    { const w = c.dead > 0 && this.wreck && !this.wreck.dead ? this.wreck : null; if (!w) this.wk = 0; else { const first = !this.wk || !this.wp; this.wk = Math.min(1, this.wk + dt * 2.6); const e = this.wk * this.wk * (3 - 2 * this.wk), b = w.core.free ? w.core.p : w.p, g = this.track.frame(w.s, this.g ||= this.track.newFrame()), gt = V().set(...g.t), gu = V().set(...g.u), gr = V().set(...g.r); if (first) { this.wp = b.clone(); this.wo = this.pos.clone().sub(b); this.wl = this.look.clone().sub(this.pos); } this.wp.copy(b);
        /* the blast throws the view back, then it closes in again */ const ab = w.t1 === undefined ? 9 : w.t - w.t1, kb = ab < 4 ? (1 - Math.exp(-ab * 16)) * Math.exp(-ab * 1.0) : 0, off = gt.clone().multiplyScalar(-7.6 - 10 * kb).addScaledVector(gu, 3.1 + 2.9 * kb).addScaledVector(gr, -2.6 * e * (w.c.koSide || 1)); this.pos.copy(this.wp).add(this.wo.clone().lerp(off, e)); { /* never out over the rail: it would slide through the picture */ const o = this.track.project(this.pos.x, this.pos.y, this.pos.z, w.s, this.po ||= {}), hw = this.track.frameHW(o.s) - 1.5, f = this.track.frame(o.s, this.g2 ||= this.track.newFrame()), d = Math.max(-hw, Math.min(hw, o.u)) - o.u; if (!this.track.closed(o.s)) this.pos.addScaledVector(V().set(...f.r), d); } const h = this.pos.clone().sub(V().set(...g.p)).dot(gu); if (h < 1.6) this.pos.addScaledVector(gu, 1.6 - h); this.look.copy(this.pos).add(this.wl.clone().normalize().multiplyScalar(9).lerp(this.wp.clone().addScaledVector(gt, 1.2).sub(this.pos), e)); this.up.lerp(gu, damp(6, dt)).normalize(); } }
    const n = (a, b) => Math.sin(this.t * a) * Math.sin(this.t * b + 1.3), q = this.shake * (this.shakeScale ?? 1); this.pos.addScaledVector(right, q * .15 * n(61, 23)).addScaledVector(this.up, q * .18 * n(53, 31)); this.look.addScaledVector(right, q * .6 * n(47, 29)).addScaledVector(this.up, q * .7 * n(59, 19));
    cam.position.copy(this.pos); cam.up.copy(this.up); cam.lookAt(this.look); cam.fov = this.mode === 1 ? fov + 6 : fov; this.reset = false;
  }
}
/** scripted trackside / fly-by shots for the title, replay and trailer */
export class CineCam {
  constructor(track) { this.track = track; this.f = track.newFrame(); }
  side(cam, s, u, h, target, fov, roll = 0) { this.track.surface(s, u, this.f); const f = this.f; cam.position.set(f.p[0] + f.u[0] * h, f.p[1] + f.u[1] * h, f.p[2] + f.u[2] * h); cam.up.set(f.u[0] * (1 - roll), 1, f.u[2] * (1 - roll)).normalize(); cam.lookAt(target); cam.fov = fov; }
  /** distances here are in hull metres, before the hulls are scaled to the road */
  orbit(cam, vis, ang, dist, h, fov, ahead = 0, lookH = .5) { dist *= SCALE; h *= SCALE; ahead *= SCALE; lookH *= SCALE; const r = V().crossVectors(vis.fwd, vis.up); const d = V().copy(vis.fwd).multiplyScalar(Math.cos(ang)).addScaledVector(r, Math.sin(ang)); cam.position.copy(vis.pos).addScaledVector(d, dist).addScaledVector(vis.up, h).addScaledVector(vis.fwd, ahead); cam.up.copy(vis.up); cam.lookAt(V().copy(vis.pos).addScaledVector(vis.up, lookH).addScaledVector(vis.fwd, ahead)); cam.fov = fov; }
}
