// Chase camera: lags in yaw, breathes with speed, rolls with the road, shakes only when something earns it.
import { THREE } from './gfx/lib.js';
const V = () => new THREE.Vector3(), lerp = (a, b, t) => a + (b - a) * t, damp = (r, dt) => 1 - Math.exp(-r * dt);
export class ChaseCam {
  constructor(track) { this.track = track; this.up = V().set(0, 1, 0); this.dir = V(); this.pos = V(); this.look = V(); this.fov = 74; this.mode = 0; this.dist = 10; this.lat = 0; this.shake = 0; this.t = 0; this.hOff = 0; this.reset = true; }
  update(cam, c, vis, dt, back = false) {
    this.t += dt; const P = vis.pos, F = vis.fwd, Un = vis.up, sp = Math.min(1.45, c.speed / 168), k = this.reset ? 1 : 0;
    const vd = V().set(...c.vel); const vl = vd.length(); const mix = V().copy(F); if (vl > 15) mix.lerp(vd.divideScalar(vl), .42); mix.addScaledVector(Un, -mix.dot(Un)).normalize();
    this.dir.lerp(mix, k || damp(9.5, dt)).normalize(); this.up.lerp(Un, k || damp(c.grounded ? 8 : 2.6, dt)).normalize(); this.dir.addScaledVector(this.up, -this.dir.dot(this.up)).normalize();
    const boost = c.surgeT > 0 ? 1 : c.padT > 0 || c.kick > 0 ? .55 : 0; this.fov = lerp(this.fov, 66 + 17 * Math.pow(sp, 1.4) + boost * 8, k || damp(4.2, dt)); this.dist = lerp(this.dist, 9.6 - 1.1 * sp + boost * 1.5 + (c.airTime > .2 ? 1.4 : 0), k || damp(3.4, dt));
    this.shake = Math.max(this.shake * Math.exp(-7 * dt), c.hit * .9, c.landQ * .55, boost * .10 + Math.max(0, sp - .85) * .07 + c.scrape * .16);
    const right = V().crossVectors(this.dir, this.up).normalize(); this.lat = lerp(this.lat, -c.steer * .85 - (c.abR - c.abL) * .7, k || damp(3.2, dt)); this.hOff = lerp(this.hOff, c.grounded ? 0 : 1.7, k || damp(2.5, dt));
    if (this.mode === 1) { this.pos.copy(P).addScaledVector(F, 2.6).addScaledVector(Un, 1.05); this.look.copy(this.pos).addScaledVector(F, 20).addScaledVector(Un, -.7); }
    else { const far = this.mode === 2 ? 1.5 : 1, s = back ? -1 : 1; this.pos.copy(P).addScaledVector(this.dir, -this.dist * far * s).addScaledVector(this.up, (3.05 + this.hOff) * far).addScaledVector(right, this.lat); this.look.copy(P).addScaledVector(this.dir, 15 * s).addScaledVector(this.up, 1.45 - this.hOff * .8); }
    const n = (a, b) => Math.sin(this.t * a) * Math.sin(this.t * b + 1.3), q = this.shake * (this.shakeScale ?? 1); this.pos.addScaledVector(right, q * .22 * n(61, 23)).addScaledVector(this.up, q * .26 * n(53, 31)); this.look.addScaledVector(right, q * .5 * n(47, 29)).addScaledVector(this.up, q * .6 * n(59, 19));
    cam.position.copy(this.pos); cam.up.copy(this.up).addScaledVector(right, c.steer * .035 + (c.abR - c.abL) * .03).normalize(); cam.lookAt(this.look); cam.fov = this.mode === 1 ? this.fov + 6 : this.fov; this.reset = false;
  }
}
/** scripted trackside / fly-by shots for the title, replay and trailer */
export class CineCam {
  constructor(track) { this.track = track; this.f = track.newFrame(); }
  side(cam, s, u, h, target, fov, roll = 0) { this.track.surface(s, u, this.f); const f = this.f; cam.position.set(f.p[0] + f.u[0] * h, f.p[1] + f.u[1] * h, f.p[2] + f.u[2] * h); cam.up.set(f.u[0] * (1 - roll), 1, f.u[2] * (1 - roll)).normalize(); cam.lookAt(target); cam.fov = fov; }
  orbit(cam, vis, ang, dist, h, fov, ahead = 0, lookH = .5) { const r = V().crossVectors(vis.fwd, vis.up); const d = V().copy(vis.fwd).multiplyScalar(Math.cos(ang)).addScaledVector(r, Math.sin(ang)); cam.position.copy(vis.pos).addScaledVector(d, dist).addScaledVector(vis.up, h).addScaledVector(vis.fwd, ahead); cam.up.copy(vis.up); cam.lookAt(V().copy(vis.pos).addScaledVector(vis.up, lookH).addScaledVector(vis.fwd, ahead)); cam.fov = fov; }
}
