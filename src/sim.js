// OVERTIDE race simulation. Fixed 120 Hz, deterministic, no rendering imports.
import { SHIPS, SCALE } from './ships.js';
import { PILOTS, pilotFor } from './pilots.js';
export const DT = 1 / 120, KMH = 5.6, PAD = [7, 4.4];             // KMH: display scale
const HOVER = .74, HALF_W = 2.35 * SCALE, LEN = 8.4 * SCALE, GRAV = 40, W = 17;   // W: suspension frequency, rad/s
const clamp = (x, a, b) => x < a ? a : x > b ? b : x, lerp = (a, b, t) => a + (b - a) * t;
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b, o) => { const x = a[1] * b[2] - a[2] * b[1], y = a[2] * b[0] - a[0] * b[2], z = a[0] * b[1] - a[1] * b[0]; o[0] = x; o[1] = y; o[2] = z; return o; };
const norm = a => { const l = Math.hypot(a[0], a[1], a[2]) || 1; a[0] /= l; a[1] /= l; a[2] /= l; return l; };
const rot = (v, k, a) => { const c = Math.cos(a), s = Math.sin(a), d = dot(v, k) * (1 - c), x = v[0], y = v[1], z = v[2];
  v[0] = x * c + (k[1] * z - k[2] * y) * s + k[0] * d; v[1] = y * c + (k[2] * x - k[0] * z) * s + k[1] * d; v[2] = z * c + (k[0] * y - k[1] * x) * s + k[2] * d; };
export const rng = seed => () => { seed |= 0; seed = seed + 0x6D2B79F5 | 0; let t = Math.imul(seed ^ seed >>> 15, 1 | seed); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };

export class Craft {
  constructor(track, spec, id) {
    this.track = track; this.spec = spec; this.id = id; this.isPlayer = false; this.name = spec.name;
    this.pos = [0, 0, 0]; this.vel = [0, 0, 0]; this.fwd = [0, 0, 1]; this.up = [0, 1, 0]; this.right = [1, 0, 0];
    this.in = { steer: 0, thrust: 0, brake: 0, abL: 0, abR: 0, surge: false, shunt: 0, spin: false, attack: false, pitch: 0 }; this.koV = [0, 0, 0]; this.out = false; this.kos = 0;
    this.sf = track.newFrame(); this.q = { s: 0, u: 0, h: 0 };
    this.reset(0, 0);
  }
  reset(s, u) {
    const f = this.track.ride(s, u, this.sf);
    for (let i = 0; i < 3; i++) { this.pos[i] = f.p[i] + f.n0[i] * HOVER; this.vel[i] = 0; this.fwd[i] = f.t[i]; this.up[i] = f.u[i]; this.right[i] = f.r[i]; }
    Object.assign(this, { s, u, h: HOVER, vh: 0, head: 0, yawRate: 0, speed: 0, grounded: true, airTime: 0, steer: 0, steerV: 0, slip: 0, charge: 0, kick: 0, kickPow: 0, surgeT: 0, padT: 0, padCool: 0, linkT: 0, hull: this.spec.hull, draft: 0, shuntT: 0, shuntCool: 0, shuntDir: 0, spinT: 0, spinA: 0, struck: null, stunT: 0, foe: null, foeT: 0, warnT: 0, padAt: -1,
      pitch: 0, roll: 0, lap: 0, prog: 0, finished: false, finishTime: 0, lapStart: 0, laps: [], dead: 0, scrape: 0, hit: 0, hitSide: 0, landQ: 0, charging: 0, stall: 0, lastSafe: s, abL: 0, abR: 0, slide: 0, push: 0, bumpT: 0, awayT: 0, away: 0, liftT: 0, thrustVis: 0, wrong: 0, invuln: 0, wet: this.pos[1] < -1.5 && this.track.under(s) ? 1 : 0 });
    this.dUp = [0, 0, 0]; this.dFw = [0, 0, 0]; this.ev = [];
  }
  emit(t, v) { this.ev.push([t, v]); }
  /** speed boost sources share this: owe the craft some forward speed, paid out as a shove over a tenth of a second or so, and lift the ceiling for t seconds */
  kickBy(dv, t) { this.push += dv; this.kick = Math.max(this.kick, t); }
  /** where a point on the road lies as a driver sees it, with the road unrolled flat: o = [metres right of the nose, metres ahead] */
  aim(s, u, o = []) {
    const t = this.track, L = t.delta(s, this.s), n = 8, h = L / n; let a = 0, x = 0, z = 0; for (let i = 0; i < n; i++) { const k = t.curv(this.s + (i + .5) * h) * h; a += k / 2; x -= Math.sin(a) * h; z += Math.cos(a) * h; a += k / 2; }
    x += u * Math.cos(a) - this.u; z += u * Math.sin(a); const c = Math.cos(this.head), q = Math.sin(this.head); o[0] = x * c - z * q; o[1] = x * q + z * c; return o;
  }

  step(dt, assist) {
    const { track, spec, vel, fwd, up, right, pos, q, sf } = this, inp = this.in, w3 = this._w ||= [0, 0, 0];
    if (this.dead > 0) { this.dead -= dt; if (this.dead <= 0) this.respawn(); return; }
    for (const k of ['kick', 'surgeT', 'padT', 'padCool', 'linkT', 'shuntT', 'shuntCool', 'spinT', 'stunT', 'foeT', 'warnT', 'invuln']) if (this[k] > 0) this[k] -= dt;
    this.hit *= Math.exp(-6 * dt); this.bumpT -= dt; this.awayT -= dt; this.liftT -= dt; this.landQ *= Math.exp(-3 * dt); this.scrape *= Math.exp(-14 * dt);
    track.project(pos[0], pos[1], pos[2], this.s, q); this.prog += track.delta(q.s, this.s); this.s = q.s; this.u = q.u; this.h = q.h;
    track.ride(this.s, this.u, sf); const { t, r, u: n } = sf, ring = track.closed(this.s), lim = ring ? 1e9 : sf.hw - HALF_W, wasG = this.grounded;
    const over = !track.inGap(this.s) && Math.abs(this.u) < sf.hw + 1.5 && this.h > -2.5; this.grounded = over && (wasG || this.h < HOVER + .25);
    const v = Math.hypot(vel[0], vel[1], vel[2]); this.speed = v;
    // ---- controls: the wheel follows the thumb along an S-curve, about a quarter of a second to full lock and no overshoot
    { const x = this.steer - inp.steer, w = Math.abs(inp.steer) < Math.abs(this.steer) || inp.steer * this.steer < 0 ? 26 : 23, c = this.steerV + w * x, d = Math.exp(-w * dt); this.steer = inp.steer + (x + c * dt) * d; this.steerV = (this.steerV - c * w * dt) * d; }
    this.abL += (inp.abL - this.abL) * (1 - Math.exp(-14 * dt)); this.abR += (inp.abR - this.abR) * (1 - Math.exp(-14 * dt));
    const hs = Math.min(1, v / 165), ab = this.abR - this.abL, abSum = Math.max(this.abL, this.abR); this.slide += (abSum - this.slide) * (1 - Math.exp(-(abSum > this.slide ? 14 : 5) * dt));
    let yaw = this.steer * lerp(1.75, .66, hs) * spec.turn * (v < 12 ? v / 12 : 1) + ab * lerp(.95, .52, hs) * spec.turn * (v < 25 ? v / 25 : 1);
    const vmaxB = 168 * spec.top * (1 + .06 * this.draft) * (this.tune || 1), G = this.grounded ? track.steep(sf.t) : 0, wet = pos[1] < -1.5 && track.under(this.s) ? 1 : 0, high = track.aloft(this.s), rail = high ? track.rail(this.s) : 0, lift = (1 + (G > 0 ? .62 : .02) * G + (high ? .74 * rail + .16 * track.thin(this.s) : 0) - .035 * wet) * (this.surgeT > 0 ? 1.34 * (.94 + .06 * spec.surge) * (this.linkT > 0 ? 1.06 : 1) : this.padT > 0 ? 1.34 : this.kick > 0 ? 1.16 : 1);
    const vmax = vmaxB * lift, th = inp.thrust * (this.stall > 0 ? .25 : 1); if (this.stall > 0) this.stall -= dt;
    this.thrustVis += ((this.surgeT > 0 ? 1.8 : this.padT > 0 || this.kick > 0 ? 1.4 : th) - this.thrustVis) * (1 - Math.exp(-10 * dt));
    if (this.grounded) {
      // ==== On the road the craft lives in road coordinates: metres along, metres across, height above, heading against the lane. The road can roll,
      // twist and dive as it likes and the craft goes with it; only bends have to be driven.
      if (!wasG) this.touch(sf);
      this.airTime = 0; this.pitch *= Math.exp(-7 * dt); this.lastSafe = this.s;
      const hd = this.head; if (assist > 0) yaw += -sf.k * v * assist * clamp(1 - Math.abs(hd) * 1.5, 0, 1) - hd * assist * 2.1 * (1 - Math.min(1, Math.abs(inp.steer) * 1.6));
      if (ring) { if (yaw * hd > 0) yaw *= clamp((1.0 - Math.abs(hd)) / .45, 0, 1); if (Math.abs(hd) > .95) yaw -= Math.sign(hd) * (Math.abs(hd) - .95) * 8; }              // no rail to lean on in the tube: full lock winds round it in a corkscrew instead of turning back
      this.yawRate = yaw; let psi = hd + yaw * dt, c = Math.cos(psi), z = Math.sin(psi), a = dot(vel, t), b = dot(vel, r), vh = dot(vel, n), vf = a * c + b * z, vl = b * c - a * z;
      const slip = Math.atan2(vl, Math.max(8, Math.abs(vf))); this.slip = slip;
      { // grip bends the velocity toward the nose; sliding bleeds speed
        const g = lerp(9.5, 3.6, this.slide) * spec.grip * (this.shuntT > 0 ? .25 : this.stunT > 0 ? .3 : 1), nl = vl * Math.exp(-g * dt), nv = Math.sqrt(Math.max(0, vf * vf + vl * vl - nl * nl)) * Math.sign(vf || 1); vf = lerp(vf, nv, .93); vl = nl;
        vf -= vf * Math.abs(Math.sin(slip)) * dt * .42 + vf * abSum * dt * .055; }
      // slip-kick charge
      if (abSum > .5 && v > 80 && Math.abs(slip) > .07 && Math.sign(slip) === -Math.sign(ab)) { const c0 = this.charge; this.charge = Math.min(1, this.charge + dt * (0.45 + Math.abs(slip) * 2.6)); if (c0 < .5 && this.charge >= .5) this.emit('tier', 1); if (c0 < 1 && this.charge >= 1) this.emit('tier', 2); }
      else if (abSum < .35 && this.charge > 0) {
        if (this.charge > .3) { this.kickPow = this.charge; this.push += 14 + 28 * this.charge * spec.surge; this.kick = Math.max(this.kick, .45 + .8 * this.charge); this.emit('slipkick', this.charge); }
        this.charge = 0;
      }
      // ---- straight down the road is a fall, and the sea takes back what the fall gave
      vf += ((G > 0 ? 30 : 5) * G + 58 * rail * Math.max(0, 1 - vf / (vmaxB * 1.8))) * dt; if (wet && !this.wet && v > 60) { this.emit('dive', v); this.push -= v * .10 * clamp((v - 170) / 100, 0, 1); } else if (!wet && this.wet && v > 60) this.emit('breach', v); if (wet) vf -= Math.max(0, vf - 200) * .9 * dt; this.wet = wet;
      [vf, vl] = this.engine(dt, vf, vl, vmax, th, v);
      a = vf * c - vl * z; b = vf * z + vl * c;
      // ---- air cushion: with assist on, the rail pushes back before you reach it
      if (assist > 0 && this.shuntT <= 0) { const e = lim - Math.abs(this.u), sd = Math.sign(this.u); if (e < 3) { const g = (1 - Math.max(0, e) / 3) * Math.min(1, assist * 1.35), o = z * sd; b -= sd * (Math.max(0, b * sd) * 6.5 + 9) * g * dt; if (o > 0) psi -= sd * Math.min(o, o * 4.2 * g * dt); } }
      // ---- suspension: a stiff spring on height above the road, pressed into dips and light over crests
      vh += (W * W * (HOVER - this.h) - 1.8 * W * vh - clamp(sf.kn * a * a, -70, 70) * .5) * dt; let h = this.h + vh * dt; if (h < .14) { h = .14; vh = Math.max(0, vh); }
      // ---- move along the road
      const ds = a * dt / sf.m; let u = this.u + b * dt;
      // ---- the tube: nothing holds a craft to the ceiling but speed, so hands off it settles slowly back towards the floor, faster as the way out comes near
      const tb = track.tube, funnel = this.s > tb[2] && this.s < tb[3]; if (ring) { const w = sf.hw, near = clamp((this.s - tb[2] + 420) / 420, 0, 1); u -= Math.sin(u * Math.abs(sf.cup)) * lerp(2.2, 13, near * near) * (1 - .6 * Math.abs(inp.steer)) * dt; if (u > w) u -= 2 * w; else if (u < -w) u += 2 * w; } const turn = sf.k * ds, ct = Math.cos(turn), st = Math.sin(turn), a1 = a * ct - b * st; b = a * st + b * ct; a = a1; psi += turn;
      // ---- rails
      if (Math.abs(u) > lim && funnel) {          // the walls uncurl under anyone still high on them and carry them down: a ride, not a crash
        const side = Math.sign(u), dn = (track.frame(this.s + 2, this._g ||= track.newFrame()).hw - sf.hw) / 2 * a; u = side * lim; b = side * Math.min(b * side, dn);
      } else if (Math.abs(u) > lim) {
        const side = Math.sign(u), vo = b * side; u = side * lim;
        if (vo > 0) {
          if (vo > 5 && this.foeT > 0) { this.strike(this.foe, 12, 0); this.foeT = 0; if (this.dead > 0) return; }          // rammed into the rail: that counts too
          b -= side * vo * (vo > 6 ? 1.26 : 1.02); const loss = 1 - clamp(vo * (this.isPlayer && assist > 0 ? .0036 : .0046), 0, .22); a *= loss; b *= loss;
          if (vo > 5) { this.damage(Math.max(0, vo - 4) * .17 / Math.sqrt(spec.mass)); this.hit = Math.min(1, vo / 34); this.hitSide = side; this.charge = 0; this.emit('wall', vo); const o = Math.sin(psi) * side; if (o > 0) psi -= side * Math.min(o * .75, .5); }
        }
        this.scrape = 1; this.scrapeSide = side; this.damage(3.2 * dt); a *= 1 - .16 * dt; b *= 1 - .16 * dt; if (assist > 0 || !this.isPlayer) { const o = Math.sin(psi) * side; if (o > 0) psi -= side * o * dt * 5; }
      }
      if (this.dead > 0) return;
      this.s = track.wrap(this.s + ds); this.prog += ds; this.u = u; this.h = h; this.vh = vh; this.head = psi; track.ride(this.s, u, sf); c = Math.cos(psi); z = Math.sin(psi); const k = Math.exp(-11 * dt), U = this.dUp, F = this.dFw;
      for (let i = 0; i < 3; i++) { pos[i] = sf.p[i] + sf.n0[i] * h; vel[i] = t[i] * a + r[i] * b + n[i] * vh; fwd[i] = t[i] * c + r[i] * z + (F[i] *= k); up[i] = n[i] + (U[i] *= k); }
      norm(fwd); let d = dot(up, fwd); for (let i = 0; i < 3; i++) up[i] -= fwd[i] * d; norm(up); cross(fwd, up, right);
      // ---- track furniture
      if (this.padCool <= 0) for (let i = 0; i < track.pads.length; i++) { const [s, u] = track.pads[i]; if (Math.abs(track.delta(this.s, s)) < PAD[0] + 1 + v * dt && Math.abs(track.across(this.u, u, s)) < PAD[1] + HALF_W * .8) { this.padT = 1.25; this.padCool = .5; this.padAt = i; this.kickBy(clamp(244 - vf, 12, 44), .3); this.emit('pad', i); break; } }
      let on = 0; for (const [a, b, u0, u1] of track.charge) if (this.s > a && this.s < b && this.u > u0 - HALF_W * .8 && this.u < u1 + HALF_W * .8) on = 1;
      this.charging += (on - this.charging) * (1 - Math.exp(-(on ? 16 : 7) * dt)); if (on && !this.onStrip) this.emit('strip', 1); else if (!on && this.onStrip) this.emit('strip', 0); this.onStrip = on; if (on && this.hull < spec.hull) { this.hull = Math.min(spec.hull, this.hull + 36 * dt); if (this.hull >= spec.hull) this.emit('full'); }
    } else {
      // ==== In the air it is a glider in world space
      this.airTime += dt; yaw *= .45; this.yawRate = yaw; this.pitch += clamp(clamp(inp.pitch, -1, 1) * .42 - this.pitch, -dt * 1.9, dt * 1.9);
      w3[0] = 0; w3[1] = 1; w3[2] = 0; const k = 1 - Math.exp(-2.2 * dt); for (let i = 0; i < 3; i++) up[i] += (w3[i] - up[i]) * k; norm(up);
      rot(fwd, up, -yaw * dt); let d = dot(fwd, up); for (let i = 0; i < 3; i++) fwd[i] -= up[i] * d; norm(fwd); cross(fwd, up, right);
      let vf = dot(vel, fwd), vl = dot(vel, right); const vu = dot(vel, up); this.slip = Math.atan2(vl, Math.max(8, Math.abs(vf))); [vf, vl] = this.engine(dt, vf, vl, vmax, th, v);
      for (let i = 0; i < 3; i++) vel[i] = fwd[i] * vf + right[i] * vl + up[i] * vu;
      const g = GRAV * (1 - .34 * Math.max(0, this.pitch / .42)) * (1 + .42 * Math.max(0, -this.pitch / .42)); vel[1] -= g * dt; const nose = this.pitch < 0 ? -this.pitch * 16 : -this.pitch * 20;
      for (let i = 0; i < 3; i++) { vel[i] += fwd[i] * nose * dt; pos[i] += vel[i] * dt; }
      if (!track.inGap(this.s) && this.h > -2.5 && this.h < 7 && Math.abs(this.u) > lim) {      // shepherd it back between the rails, don't punish
        const side = Math.sign(this.u), pen = Math.abs(this.u) - lim, vo = dot(vel, r) * side, f = 1 - .16 * dt; for (let i = 0; i < 3; i++) { pos[i] -= r[i] * side * pen; if (vo > 0) vel[i] -= r[i] * side * vo * 1.05; vel[i] *= f; }
      }
      this.head = Math.atan2(dot(fwd, r), dot(fwd, t)); this.vh = dot(vel, n); this.charging *= Math.exp(-8 * dt); this.charge *= Math.exp(-2 * dt);
    }
    if (this.draft > .3) this.hull = Math.min(spec.hull, this.hull + 1.6 * this.draft * dt);
    if (this.h < -14 || pos[1] < track.floor && !track.under(this.s)) { this.emit('fall'); this.wreck(2.0, .8); }
    if (this.spinT > 0) this.spinA = (1 - this.spinT / SPIN.t); this.wrong = dot(fwd, sf.t) < -.3 && v > 10 ? this.wrong + dt : 0;
  }
  /** thrust, drag, brakes and the driver's one-shot moves, in craft axes */
  engine(dt, vf, vl, vmax, th, v) {
    const inp = this.in, spec = this.spec, shove = this.push * (1 - Math.exp(-13 * dt)); this.push -= shove; vf += shove;
    if (vf < vmax) vf += th * (this.surgeT > 0 ? 88 : 54 * spec.accel) * (1 - Math.pow(Math.max(0, vf) / vmax, 2.4)) * dt; else vf -= (vf - vmax) * .85 * dt;
    vf -= vf * .012 * dt + (1 - th) * vf * .16 * dt + inp.brake * (vf > 0 ? 62 : 0) * dt;
    if (inp.brake > 0 && vf < 1 && vf > -12 && !th) vf -= 14 * dt;
    if (inp.surge && this.surgeT < .15 && v > 20) {
      const link = this.padT > .55 || this.kick > .5, cost = (link ? 6.5 : 11);
      if (this.hull > cost + 2) { this.hull -= cost; this.surgeT = 1.25; this.linkT = link ? 1.25 : 0; this.push += link ? 26 : 17; this.emit('surge', link ? 1 : 0); }
      else this.emit('deny');
    }
    inp.surge = false;
    // ---- attack: a ram throws the craft sideways, a spin sweeps everything around it. Both cost a little speed and leave it open for a moment after
    if (this.shuntCool <= 0 && v > 30 && this.stunT <= 0) {
      if (inp.shunt) { this.shuntT = RAM.t; this.shuntCool = this.cool0 = RAM.cool; this.shuntDir = Math.sign(inp.shunt); this.struck = []; vf *= .985; this.emit('shunt', this.shuntDir); }
      else if (inp.spin) { this.spinT = SPIN.t; this.shuntCool = this.cool0 = SPIN.cool; this.spinA = 0; this.struck = []; this.emit('spin', this.steer < 0 ? -1 : 1); }
    }
    if (this.shuntT > RAM.t - .1) vl += this.shuntDir * RAM.dv / .1 * dt;               // the jets push for a tenth of a second: a shove, not a teleport
    if (this.spinT > 0) vf -= vf * .055 * dt; inp.spin = false;
    inp.shunt = 0; return [vf, vl];
  }
  /** wheels down: score the landing, take up a heading on the road, and let the eye catch up */
  touch(f) {
    this.land(dot(this.vel, f.u), f.u); const { fwd, up, vel } = this; this.head = Math.atan2(dot(fwd, f.r), dot(fwd, f.t)); const c = Math.cos(this.head), z = Math.sin(this.head);
    for (let i = 0; i < 3; i++) { this.dUp[i] = up[i] - f.u[i]; this.dFw[i] = fwd[i] - f.t[i] * c - f.r[i] * z; } const vn = dot(vel, f.u); if (vn < -22) for (let i = 0; i < 3; i++) vel[i] -= f.u[i] * (vn + 22);
  }
  land(vn, n) {
    if (this.airTime < .22) return;
    // clean if the nose follows the flight path on contact
    const v = Math.max(20, this.speed), slope = Math.asin(clamp(-vn / v, -1, 1)), want = -slope, err = Math.abs(this.pitch - clamp(want * 1.4, -.42, .05));
    if (err < .13 && this.airTime > .5) { this.kick = .8; this.push += 18; this.emit('clean'); }
    else if (-vn > 16) { const l = clamp((-vn - 16) * .006 + err * .10, 0, .16); for (let i = 0; i < 3; i++) this.vel[i] *= 1 - l; this.damage((-vn - 16) * .22); }
    this.landQ = clamp(-vn / 34, .25, 1); this.emit('land', this.landQ);
  }
  get armed() { return this.shuntT > 0 ? RAM : this.spinT > 0 ? SPIN : null; }
  /** a blow from another craft: hull lost, shoved off line, grip gone for a moment. The last of the hull is a knock-out, and for a rival that is the end of the race */
  strike(by, dmg, push) {
    if (this.finished || this.invuln > 0 || this.dead > 0) return false; dmg *= Math.sqrt((by?.spec.mass ?? 1) / this.spec.mass); this.hull -= dmg; this.stunT = Math.max(this.stunT, push ? .45 : 0); if (push) for (let i = 0; i < 3; i++) this.vel[i] += this.sf.r[i] * push / this.spec.mass; this.hit = 1; this.charge = 0;
    if (this.hull > 0) { this.foe = by; this.foeT = 1.1; return true; } this.hull = 0; for (let i = 0; i < 3; i++) this.koV[i] = this.vel[i]; this.koSide = Math.sign(push) || 1; this.emit('ko', by?.name); if (by) { by.kos++; by.hull = Math.min(by.spec.hull, by.hull + by.spec.hull * .35); by.emit('kod', this); }
    if (this.isPlayer) this.wreck(2.0, .62); else { this.out = true; this.wreck(1e9, 0); } return true;
  }
  damage(x) { if (this.finished || this.invuln > 0 || this.dead > 0) return; this.hull -= x * (this.isPlayer ? 1 : .55); if (this.hull <= 0) { this.hull = 0; for (let i = 0; i < 3; i++) this.koV[i] = this.vel[i]; this.koSide = -(this.scrape > .3 ? this.scrapeSide : this.hitSide || 1); this.emit('wreck'); this.wreck(2.0, .62); } }
  wreck(t, frac) { this.dead = t; this.hullNext = Math.max(this.hull, this.spec.hull * frac); this.vel.fill(0); }
  respawn() {
    let s = this.lastSafe; for (const g of this.track.gaps) if (s > g[0] - 260 && s < g[1] + 30) s = g[1] + 45;
    const keep = { lap: this.lap, prog: this.prog + this.track.delta(s, this.s), laps: this.laps, lapStart: this.lapStart, finished: this.finished, finishTime: this.finishTime, hull: this.hullNext, ev: this.ev, kos: this.kos };
    this.reset(s, 0); Object.assign(this, keep); this.invuln = 1.6; for (let i = 0; i < 3; i++) this.vel[i] = this.fwd[i] * 60; this.emit('respawn');
  }
}

/** minimum-curvature line inside the rails, plus the speed each corner will take */
export function racingLine(track, margin = 3.8) {
  const N = Math.round(track.length / 8), h = track.length / N, u = new Float64Array(N), F = []; for (let i = 0; i < N; i++) F.push(track.frame(i * h));
  const [w0, , , w3] = track.tube, lim = F.map((f, i) => Math.max(1, i * h > w0 - 40 && i * h < w3 + 40 ? Math.min(6, f.hw - margin) : f.hw - margin)), pt = (i, u) => { const f = F[i]; return [f.p[0] + f.r[0] * u, f.p[1] + f.r[1] * u, f.p[2] + f.r[2] * u]; };
  for (const D of [16, 8, 4, 2, 1]) for (let it = 0; it < 220; it++) for (let i = 0; i < N; i++) {
    const a = pt((i + N - D) % N, u[(i + N - D) % N]), b = pt((i + D) % N, u[(i + D) % N]), f = F[i];
    const t = (a[0] + b[0]) / 2 - f.p[0], y = (a[1] + b[1]) / 2 - f.p[1], z = (a[2] + b[2]) / 2 - f.p[2];
    u[i] = clamp(lerp(u[i], t * f.r[0] + y * f.r[1] + z * f.r[2], .5), -lim[i], lim[i]);
  }
  const k = new Float64Array(N);
  for (let i = 0; i < N; i++) { const du = (u[(i + 1) % N] - 2 * u[i] + u[(i + N - 1) % N]) / (h * h); k[i] = F[i].k / (1 + F[i].k * u[i]) - du; }
  return { N, h, u, k, at(s, arr = u) { const x = ((s / h) % N + N) % N, i = x | 0, t = x - i; return arr[i] * (1 - t) + arr[(i + 1) % N] * t; } };
}

/** speed each metre of the line will bear for this craft, braking zones included */
const yawMax = (v, turn, ab) => (lerp(1.75, .66, Math.min(1, v / 165)) + (ab ? .42 * lerp(.95, .52, Math.min(1, v / 165)) : 0)) * turn;
export function speedProfile(L, spec) {
  const key = '_v' + spec.id; if (L[key]) return L[key]; const V = new Float64Array(L.N); for (let i = 0; i < L.N; i++) { let k = 0; for (let j = -2; j <= 2; j++) k += Math.abs(L.k[(i + j + L.N) % L.N]) / 5; let v = 360; while (v > 40 && k * v > yawMax(v, spec.turn, 1) * (.76 + .10 * spec.grip)) v -= 2; V[i] = v; }
  for (let p = 0; p < 2; p++) for (let i = L.N - 1; i >= 0; i--) { const n = V[(i + 1) % L.N]; V[i] = Math.min(V[i], Math.sqrt(n * n + 2 * 48 * L.h)); } return L[key] = V;
}

/** the two attack moves: seconds live, seconds before the next, hull taken, sideways throw of the victim, reach beyond the hull */
export const RAM = { t: .32, cool: 1.0, dv: 36, dmg: 30, push: 20, reach: 1.06 }, SPIN = { t: .72, cool: 1.7, dmg: 24, push: 17, reach: 1.42 };
const REFLEX = .11;
/** the three fields. lead, tail: engine tune of the quickest and slowest; spot, step: where the quickest wants to be, in metres ahead of the player, and how far apart the rest line up behind;
 *  push, ease: how much harder or softer than its own pace a rival will go to be there; fade: how much of that ground it gives up over the last lap */
export const PACE = [{ lead: .945, tail: .905, spot: 45, step: 15, push: .080, ease: .050, fade: 60 }, { lead: .985, tail: .950, spot: 75, step: 16, push: .070, ease: .058, fade: 50 }, { lead: 1.030, tail: .985, spot: 140, step: 20, push: .052, ease: .045, fade: 0 }];
export class Pilot {
  constructor(craft, line, skill, seed) { this.c = craft; this.line = line; this.skill = skill; this.r = rng(seed); this.bias = (this.r() - .5) * 13; this.wander = 0; this.off = 0; this.surgeWait = 2 + this.r() * 8; this.ab = 0; this.wall = this.r() < .45 ? 0 : (this.r() - .5) * 80; this.hot = this.r(); this.strikeWait = 8 + this.r() * 10; this.mark = null; }
  think(dt, race) {
    const c = this.c, t = c.track, inp = c.in, v = Math.max(20, c.speed), L = this.line;
    this.wander += (this.r() - .5) * dt * 6; this.wander *= Math.exp(-dt * .5);
    // look for traffic and pick a side
    let want = 0, shy = 0, jam = 0; for (const o of race.craft) if (o !== c && !o.dead) { const d = t.delta(o.s, c.s), du = t.across(o.u, c.u, c.s), side = du > 0 || (du === 0 && o.id > c.id) ? 1 : -1, room = (c.spec.half + o.spec.half) * SCALE + 1.3 - Math.abs(du);
      { const cl = c.speed - o.speed; if (d > 3 && cl > 1 && room > 1 && d < 6.4 + cl * .42) jam = Math.max(jam, Math.min(1, cl / 12)); }        // about to climb its exhaust: lift
      if (room > 0 && d > -7 && d < 7.5 + Math.max(0, c.speed - o.speed) * .45) shy -= side * room * (d < -5 ? .5 : 1);      // elbow room: a reflex, straight to the wheel
      if (d > 2 && d < 12 + v * .22 && Math.abs(du) < 4.4) { const close = c.speed - o.speed + 6; if (close > 0) want += (du > 0 ? -1 : 1) * (4.9 - Math.abs(du)) * 1.2; } else if (Math.abs(d) < 9 && Math.abs(du) < 4.6) want += (du > 0 ? -1 : 1) * 3.4; }
    // the hot-headed ones go looking for the player: they close to striking distance and sit there until the moment comes
    { const o = race.player; if (o && o !== c && !o.dead && this.hot > [.62, .38, .2][race.level] && this.strikeWait < 1.2 && race.time > 9) { const d = t.delta(o.s, c.s), du = t.across(o.u, c.u, c.s); if (Math.abs(d) < 9 && Math.abs(du) > 5.2 && Math.abs(du) < 17) want += Math.sign(du) * Math.min(8, Math.abs(du) - 4.6); } }
    if (c.awayT > 0) shy += c.away * 1.5; if (c.liftT > 0) jam = Math.max(jam, .7);          // touched someone: give them room before racing them again
    this.off += (clamp(want, -9, 9) - this.off) * (1 - Math.exp(-dt * 3));
    const keen = clamp(this.skill + (this.rub ?? 0) * 7, 0, 1);          // pressed hard, a driver brakes later and spends hull on surges it would otherwise save
    const la = 12 + v * lerp(.40, .33, this.skill), sa = c.s + la, f = t.surface(sa, 0, this.f || (this.f = t.newFrame())), lim = f.hw - 3.2;
    let u = L.at(sa) * lerp(.72, 1, this.skill) + this.bias * (1 - this.skill * .35) + this.wander * (1.4 - this.skill) + this.off;
    if (race.grid && race.time < 5) u = lerp(c.u, u, clamp(race.time / 5, 0, 1));
    // detour over pads and the charge strip when it pays
    for (const [s, pu] of t.pads) { const d = t.delta(s, c.s); if (d > 0 && d < 150 && Math.abs(pu - u) < 9 + this.skill * 5) u = lerp(u, pu, .85); }
    if (c.hull < c.spec.hull * .72) for (const [a, b, u0, u1] of t.charge) { const d = t.delta(a, c.s); if ((d > 0 && d < 220) || (c.s > a && c.s < b)) u = (u0 + u1) / 2; }
    const tb = t.tube, tin = clamp((sa - tb[1]) / 160, 0, 1) * clamp((tb[2] - 330 - sa) / 160, 0, 1); if (tin > 0 && this.wall) u = lerp(u, this.wall, tin);          // some of them like the walls
    const gp = t.gapBy(sa), gd = t.delta(sa, gp[0]); if (gd > -170 && gd < 330) u = clamp(u, -6.5, 6.5);          // take the leap down the middle
    const base = L.at(sa), want2 = u - base; this.dev = (this.dev ?? want2) + clamp(want2 - (this.dev ?? want2), -(sa > tb[1] - 60 && sa < tb[3] ? 30 : 9) * dt, (sa > tb[1] - 60 && sa < tb[3] ? 30 : 9) * dt); u = clamp(base + this.dev, -lim, lim);
    const [x, z] = c.aim(sa, u, this.a ||= []), err = Math.atan2(x, Math.max(1, z)), kreq = 2 * Math.sin(err) / Math.max(6, Math.hypot(x, z)), yreq = kreq * v - Math.sin(c.slip) * .6 + clamp(shy, -2.2, 2.2) * REFLEX * clamp((lim - c.u * Math.sign(shy) - .3) / 2.6, 0, 1);
    const ymax = lerp(1.75, .66, Math.min(1, v / 165)) * c.spec.turn; const st = clamp(yreq / ymax, -1.4, 1.4);
    inp.steer = clamp(st, -1, 1);
    const kahead = Math.abs(L.at(c.s + v * .35, L.k)), need = kahead * v / ymax;
    if (Math.abs(st) > 1.02 || (need > .98 && Math.abs(st) > .6)) this.ab = Math.min(1, this.ab + dt * 6); else this.ab = Math.max(0, this.ab - dt * 7);
    const on = this.ab > .4 ? 1 : 0; inp.abR = on && st > 0 ? 1 : 0; inp.abL = on && st < 0 ? 1 : 0;
    const far = Math.abs(L.at(c.s + v * .9, L.k)) * v / ymax, vt = L.at(c.s + v * .12, speedProfile(L, c.spec)) * lerp(.90, 1.0, keen), ex = v / vt; inp.thrust = ex > 1.03 ? 0 : ex > .99 ? .5 : 1; inp.brake = ex > 1.09 ? 1 : ex > 1.04 ? .45 : 0;
    if (jam > 0) { inp.thrust *= 1 - jam; if (jam > .8) inp.brake = Math.max(inp.brake, .35); }
    const gn = t.gapBy(c.s + 100), run = t.delta(gn[0], c.s); if (run > 0 && run < 330) { inp.thrust = 1; inp.brake = 0; if (run < 260 && v < gn[2] && c.surgeT <= 0 && c.hull > 24 && c.grounded) inp.surge = true; }   // a slow craft spends a surge rather than fall short
    inp.pitch = c.grounded ? 0 : (c.airTime < .45 ? .3 : -.75);
    this.surgeWait -= dt; const reserve = c.spec.hull * lerp(.62, .34, keen);
    if (this.surgeWait < 0 && c.hull > reserve && need < .5 && far < .62 && race.time > 4 && !t.inGap(c.s + v * .8)) { inp.surge = true; this.surgeWait = lerp(9, 3.4, keen) + this.r() * 5; }
    this.fight(dt, race, v);
    // pacing: every rival has a pace of its own and a place in the pack it races for, some lengths ahead of the player or behind. Within limits it lifts or digs in to
    // hold it, on engine tune only: never on grip, never by jumping. Out of reach of those limits the better driver simply gets away
    const p = race.player, G = PACE[race.level]; if (p && p !== c) {
      const L = t.length, end = clamp((c.prog - (race.laps - 1) * L) / L * 1.6 - .5, 0, 1), err = p.prog + this.spot - G.fade * end - c.prog, w = clamp(err / 2700, -G.ease, G.push); this.rub = (this.rub ?? 0) + (w - (this.rub ?? 0)) * (1 - Math.exp(-dt * .8)); c.tune = this.base * (1 + this.rub * clamp(race.time / 8, 0, 1));
    } else c.tune = this.base;
  }
}

/** pick on whoever is alongside: a short tell (the wing lamps flash), then the ram. How often, and how hard, goes with the level */
Pilot.prototype.fight = function (dt, race, v) {
  const c = this.c, t = c.track; this.strikeWait -= dt; if (this.mark) { const m = this.mark, d = t.delta(m.s, c.s), du = t.across(m.u, c.u, c.s); this.tell -= dt; if (m.dead || Math.abs(d) > 7.5 || Math.abs(du) > 9) { this.mark = null; c.warnT = 0; this.strikeWait = 2; return; } if (this.tell <= 0) { const p = race.player, side = Math.sign(du) || 1, pu = p ? t.across(p.u, c.u, c.s) * side : 0; if (p && p !== m && p !== c && Math.abs(t.delta(p.s, c.s)) < 9 && pu > -1 && pu < 10) { this.mark = null; c.warnT = 0; this.strikeWait = 1; return; }          // the player has come between: nobody hits them without a warning
      c.in.shunt = side; this.mark = null; this.strikeWait = lerp([18, 10, 6][race.level], [10, 5.5, 3][race.level], this.hot) * (.7 + .6 * this.r()); } return; }
  if (this.strikeWait > 0 || race.time < 9 || c.finished || !c.grounded || v < 90 || Math.abs(t.curv(c.s + 60)) > .0045 || t.gaps.some(g => t.delta(g[0], c.s) < 420 && t.delta(g[0], c.s) > -200)) return;
  for (const o of race.craft) if (o !== c && !o.dead && o.invuln <= 0) { const d = Math.abs(t.delta(o.s, c.s)), du = Math.abs(t.across(o.u, c.u, c.s)); if (d < 4.5 && du > 2.2 && du < 7.5 && (o.isPlayer || this.r() < .25)) { this.mark = o; this.tell = .42; c.warnT = .5; c.warnS = Math.sign(t.across(o.u, c.u, c.s)) || 1; if (o.isPlayer) c.emit('tell', Math.sign(t.across(c.u, o.u, c.s))); return; } }
  this.strikeWait = .15;
};

export class Race {
  constructor(track, { ship = 0, pilot, laps = 3, field = 12, level = 1, seed = 7, assist = .55, solo = false } = {}) {
    this.track = track; this.laps = laps; this.level = level; this.time = -3.6; this.state = 'grid'; this.assist = assist; this.line = Race.line && Race.line.t === track ? Race.line.l : racingLine(track); Race.line = { t: track, l: this.line };
    const r = rng(seed); this.craft = []; this.pilots = []; this.grid = true; const n = solo ? 1 : field;
    const slot = solo ? 0 : n - 1 - (level === 0 ? 3 : 0), skillLo = [.05, .20, .55][level], skillHi = [.78, .94, 1][level], G = PACE[level];
    const me = pilot ?? pilotFor(SHIPS[ship].id), cast = PILOTS.map((_, i) => i).filter(i => i !== me); // everyone who is not at your controls races against you
    let k = 0; for (let g = 0; g < n; g++) {
      const pl = g === slot, spec = SHIPS[pl ? ship : (g * 3 + 1 + (seed % 4)) % 4], c = new Craft(track, spec, g), s = track.wrap(track.start - 16 - g * 11), u = [-7.5, 2.5, -2.5, 7.5][g % 4];      // four files, so a good launch has clear road ahead of it
     
      c.reset(s, u); c.prog = track.delta(s, track.start); c.gridSlot = g; this.craft.push(c);
      if (pl) { c.isPlayer = true; c.name = 'You'; c.pilot = me; this.player = c; }
      else { c.pilot = cast[k++ % cast.length]; c.name = PILOTS[c.pilot].name; const sk = lerp(skillHi, skillLo, (g / Math.max(1, n - 1)) * .85 + r() * .15), p = new Pilot(c, this.line, sk, seed * 131 + g * 17); this.pilots.push(p); }
    }
    [...this.pilots].sort((a, b) => b.skill - a.skill).forEach((p, i, A) => { p.base = lerp(G.lead, G.tail, A.length > 1 ? i / (A.length - 1) : 0); p.spot = G.spot - i * G.step; });
    this.livery(); this.order = [...this.craft]; this.launch = 0; this.rank();
  }
  livery() { this.craft.forEach((c, i) => { c.livery = c.isPlayer ? 0 : 1 + (i % 7); }); }
  autopilot(on = true, skill = .96) { const c = this.player; this.auto = on ? new Pilot(c, this.line, skill, 99) : null; if (on) this.auto.base = 1; }
  step(dt = DT) {
    this.time += dt; const P = this.player;
    if (this.state === 'grid') {
      if (P && !this.auto) { if (P.in.thrust > .5) this.launch += dt; else this.launch = 0; }
      if (this.time >= 0) { this.state = 'race'; if (P) { const l = this.launch; if (this.auto || (l > .3 && l < 1.42)) { P.kickBy(34, 1.1); P.emit('launch', 1); } else if (l > 2.2) { P.stall = 1.1; P.emit('launch', -1); } else P.emit('launch', 0); } }
      else { for (const c of this.craft) { c.thrustVis += ((c.isPlayer ? c.in.thrust : .5 + .4 * Math.sin(this.time * 7 + c.id)) * .8 - c.thrustVis) * .06; c.in.surge = false; c.in.shunt = 0; c.in.spin = false; } return; }
    }
    if (P?.in.attack) { P.in.attack = false; const d = this.aim(P); if (d) P.in.shunt = d; else P.in.spin = true; }
    for (const p of this.pilots) p.think(dt, this); if (this.auto) this.auto.think(dt, this);
    for (const c of this.craft) c.step(dt, c.isPlayer && !this.auto ? this.assist : 0);
    this.contacts(dt); this.draft(dt);
    for (const c of this.craft) {
      const lap = Math.floor(c.prog / this.track.length) + 1;
      if (lap > c.lap) { if (c.lap > 0) { c.laps.push(this.time - c.lapStart); c.emit('lap', lap); } c.lap = lap; c.lapStart = this.time;
        if (lap > this.laps && !c.finished) { c.finished = true; c.finishTime = this.time; c.emit('finish'); if (c === P && !this.auto) { this.auto = new Pilot(c, this.line, .8, 5); this.auto.base = .8; this.state = 'done'; } } }
    }
    this.rank();
  }
  rank() { this.order.sort((a, b) => (a.finished && b.finished) ? a.finishTime - b.finishTime : (b.finished - a.finished) || (a.out - b.out) || b.prog - a.prog); this.order.forEach((c, i) => c.place = i + 1); }
  draft(dt) { for (const c of this.craft) { let d = 0; for (const o of this.craft) if (o !== c && !o.dead) { const ds = this.track.delta(o.s, c.s), du = Math.abs(this.track.across(o.u, c.u, c.s)); if (ds > 6 && ds < 70 && du < 3.6 && o.speed > 90) d = Math.max(d, (1 - (ds - 6) / 64) * (1 - du / 3.6) * 1.5); } c.draft += (Math.min(1, d) - c.draft) * (1 - Math.exp(-dt * 3.5)); } }
  contacts() {
    const A = this.craft; for (let i = 0; i < A.length; i++) for (let j = i + 1; j < A.length; j++) {
      const a = A[i], b = A[j]; if (a.dead || b.dead) continue; const ds = this.track.delta(b.s, a.s); if (Math.abs(ds) > LEN * 1.5) continue;
      const W = (a.spec.half + b.spec.half) * SCALE + .1, du = this.track.across(b.u, a.u, a.s), dh = b.h - a.h; if (Math.abs(dh) > 1.7) continue;
      if (a.armed || b.armed) this.attack(a, b, ds, du, W); if (a.dead || b.dead || Math.abs(ds) > LEN || Math.abs(du) > W) continue;
      const nx = ds / LEN, ny = du / W, d = (nx ** 6 + ny ** 6) ** (1 / 6); if (d >= 1) continue;       // rounded box the size of the hulls, so wings never slide through each other
      const side = Math.abs(ny) > Math.abs(nx) * .72, ma = a.spec.mass, mb = b.spec.mass, wa = mb / (ma + mb), wb = 1 - wa;
      const ax = side ? a.sf.r : a.sf.t, bx = side ? b.sf.r : b.sf.t, sg = Math.sign(side ? du : ds) || 1, pen = (1 - d) * (side ? W : LEN) * .6;
      for (let q = 0; q < 3; q++) { a.pos[q] -= ax[q] * sg * pen * wa; b.pos[q] += bx[q] * sg * pen * wb; }
      const rv = (dot(a.vel, ax) - dot(b.vel, bx)) * sg; if (rv <= 0) continue;
      const J = Math.max(rv * (side ? 1.35 : 1.1), rv + (side ? 3.4 : 4.5));
      for (let q = 0; q < 3; q++) { a.vel[q] -= ax[q] * sg * J * wa * (a.armed ? .35 : 1); b.vel[q] += bx[q] * sg * J * wb * (b.armed ? .35 : 1); }
      if (side) { if (!a.isPlayer) { a.awayT = .55; a.away = -sg; } if (!b.isPlayer) { b.awayT = .55; b.away = sg; } } else { const q = ds > 0 ? a : b; if (!q.isPlayer) q.liftT = .3; }
      const imp = Math.min(30, rv);
      if (imp > 2.5 && !a.armed && !b.armed && (a.bumpT <= 0 || b.bumpT <= 0)) { a.bumpT = b.bumpT = .35; a.damage(imp * .10 * wa * 2); b.damage(imp * .10 * wb * 2);
        a.hit = Math.max(a.hit, imp / 40); b.hit = Math.max(b.hit, imp / 40); a.hitSide = side ? sg : 0; b.hitSide = side ? -sg : 0; a.emit('bump', imp); b.emit('bump', imp); }
    }
  }
  /** one button to attack with: which side is there someone to ram? 0 when they are on both, close behind, or nowhere near: then a spin is the better move */
  aim(c) {
    if (Math.abs(c.in.steer) > .45) return Math.sign(c.in.steer); const near = [0, 0]; for (const o of this.craft) if (o !== c && !o.dead) { const d = this.track.delta(o.s, c.s), du = this.track.across(o.u, c.u, c.s); if (Math.abs(d) < 8 && Math.abs(du) > 1.2 && Math.abs(du) < 9.5) near[du > 0 ? 1 : 0]++; }
    return near[0] && near[1] ? 0 : near[1] ? 1 : near[0] ? -1 : 0;
  }
  /** settle who struck whom. A ram only counts on the side it is thrown; a spin reaches all round, and turns a ram back on whoever threw it */
  attack(a, b, ds, du, W) {
    const lands = (x, y, ds, du) => { const m = x.armed; if (!m || x.struck.includes(y) || y.invuln > 0 || y.dead > 0) return false; if (m === RAM && du * x.shuntDir < -.3 * W) return false; return (Math.abs(ds) / (LEN * m.reach)) ** 4 + (Math.abs(du) / (W * m.reach)) ** 4 < 1; };
    let A = lands(a, b, ds, du), B = lands(b, a, -ds, -du); if (A && B && a.armed !== b.armed) a.armed === SPIN ? B = false : A = false;
    for (const [x, y, d, on] of [[a, b, du, A], [b, a, -du, B]]) if (on) { const m = x.armed, counter = m === SPIN && y.armed === RAM, soft = x.isPlayer ? 1 : y.isPlayer ? [.42, .62, .8][this.level] : .34, sg = m === RAM ? x.shuntDir : Math.sign(d) || 1; x.struck.push(y); y.hitSide = -sg; if (counter) y.shuntT = 0;
      const h0 = y.hull; if (!y.strike(x, m.dmg * soft * (counter ? 1.5 : 1), sg * m.push)) continue; if (!y.isPlayer) { y.awayT = .8; y.away = sg; } if (m === RAM) x.shuntT = Math.min(x.shuntT, .1); x.hitSide = sg; x.emit('slam', { who: y.name, spin: m === SPIN, counter, side: sg, c: y, dmg: Math.round(h0 - y.hull) }); if (!y.dead) y.emit('slammed', { who: x.name, spin: m === SPIN, side: sg, c: x, dmg: Math.round(h0 - y.hull) }); }
  }
}
