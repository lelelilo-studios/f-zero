// OVERTIDE race simulation. Fixed 120 Hz, deterministic, no rendering imports.
import { SHIPS, RIVALS } from './ships.js';
export const DT = 1 / 120, KMH = 5.6;             // KMH: display scale, the craft are drawn at ~8 m
const HOVER = 1.15, HALF_W = 2.35, LEN = 8.4, GRAV = 40;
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
    this.in = { steer: 0, thrust: 0, brake: 0, abL: 0, abR: 0, surge: false, shunt: 0, pitch: 0 };
    this.sf = track.newFrame(); this.q = { s: 0, u: 0, h: 0 };
    this.reset(0, 0);
  }
  reset(s, u) {
    const f = this.track.surface(s, u, this.sf);
    for (let i = 0; i < 3; i++) { this.pos[i] = f.p[i] + f.u[i] * HOVER; this.vel[i] = 0; this.fwd[i] = f.t[i]; this.up[i] = f.u[i]; this.right[i] = f.r[i]; }
    Object.assign(this, { s, u, h: HOVER, speed: 0, grounded: true, airTime: 0, steer: 0, slip: 0, charge: 0, kick: 0, kickPow: 0, surgeT: 0, padT: 0, padCool: 0, linkT: 0, hull: this.spec.hull, draft: 0, shuntT: 0, shuntCool: 0, shuntDir: 0,
      pitch: 0, roll: 0, lap: 0, prog: 0, finished: false, finishTime: 0, lapStart: 0, laps: [], dead: 0, scrape: 0, hit: 0, hitSide: 0, landQ: 0, charging: 0, stall: 0, lastSafe: s, abL: 0, abR: 0, thrustVis: 0, wrong: 0, invuln: 0 });
    this.ev = [];
  }
  emit(t, v) { this.ev.push([t, v]); }
  /** speed boost sources share this: raise forward speed now, and lift the ceiling for t seconds */
  kickBy(dv, t) { for (let i = 0; i < 3; i++) this.vel[i] += this.fwd[i] * dv; this.kick = Math.max(this.kick, t); }

  step(dt, assist) {
    const { track, spec, vel, fwd, up, right, pos, q, sf } = this, inp = this.in;
    if (this.dead > 0) { this.dead -= dt; if (this.dead <= 0) this.respawn(); return; }
    for (const k of ['kick', 'surgeT', 'padT', 'padCool', 'linkT', 'shuntT', 'shuntCool', 'invuln']) if (this[k] > 0) this[k] -= dt;
    this.hit *= Math.exp(-6 * dt); this.landQ *= Math.exp(-3 * dt); this.scrape *= Math.exp(-14 * dt);
    track.project(pos[0], pos[1], pos[2], this.s, q);
    const ps = this.s; this.s = q.s; this.u = q.u; this.h = q.h;
    let ds = track.delta(this.s, ps); this.prog += ds;
    track.surface(this.s, this.u, sf);
    const over = !track.inGap(this.s) && Math.abs(this.u) < sf.hw + 1.5 && this.h > -2.5;
    const n = sf.u, vn = dot(vel, n), wasG = this.grounded;
    this.grounded = over && (this.h < (wasG ? 3.4 : HOVER + .25)) && this.h > -2.5;
    // ---- steering
    const v = Math.hypot(vel[0], vel[1], vel[2]); this.speed = v;
    this.steer += clamp(inp.steer - this.steer, -dt * 7.5, dt * 7.5);
    this.abL += (inp.abL - this.abL) * (1 - Math.exp(-14 * dt)); this.abR += (inp.abR - this.abR) * (1 - Math.exp(-14 * dt));
    const hs = clamp(v / 165, 0, 1.4), ab = this.abR - this.abL, abSum = Math.max(this.abL, this.abR);
    let yaw = this.steer * lerp(1.75, .66, Math.min(1, hs)) * spec.turn * (v < 12 ? v / 12 : 1) + ab * lerp(.95, .52, Math.min(1, hs)) * spec.turn * (v < 25 ? v / 25 : 1);
    if (this.grounded) {
      if (!wasG) this.land(vn, n);
      // parallel-transport the nose onto the road surface
      const k = 1 - Math.exp(-16 * dt); for (let i = 0; i < 3; i++) up[i] += (n[i] - up[i]) * k; norm(up);
      const head = Math.atan2(dot(fwd, sf.r), dot(fwd, sf.t)); this.head = head;
      if (assist > 0) yaw += -sf.k * v * assist * clamp(1 - Math.abs(head) * 1.5, 0, 1) - head * assist * 2.1 * (1 - Math.min(1, Math.abs(inp.steer) * 1.6));
      this.airTime = 0; this.pitch *= Math.exp(-7 * dt); this.lastSafe = this.s;
    } else {
      this.airTime += dt; yaw *= .45;
      this.pitch += clamp(clamp(inp.pitch, -1, 1) * .42 - this.pitch, -dt * 1.9, dt * 1.9);
      const w = [0, 1, 0], k = 1 - Math.exp(-2.2 * dt); for (let i = 0; i < 3; i++) up[i] += (w[i] - up[i]) * k; norm(up);
    }
    rot(fwd, up, -yaw * dt); let d = dot(fwd, up); for (let i = 0; i < 3; i++) fwd[i] -= up[i] * d; norm(fwd); cross(fwd, up, right);
    // ---- velocity in craft axes
    let vf = dot(vel, fwd), vl = dot(vel, right), vu = dot(vel, up);
    const slip = Math.atan2(vl, Math.max(8, Math.abs(vf))); this.slip = slip;
    if (this.grounded) {
      // grip bends the velocity toward the nose; sliding bleeds speed
      const g = lerp(6.4, 2.0, abSum) * spec.grip * (this.shuntT > 0 ? .25 : 1), nl = vl * Math.exp(-g * dt), keep = Math.hypot(vf, vl);
      const nv = Math.sqrt(Math.max(0, keep * keep - nl * nl)) * Math.sign(vf || 1); vf = lerp(vf, nv, .93); vl = nl;
      vf -= vf * Math.abs(Math.sin(slip)) * dt * .42 + vf * abSum * dt * .055;
      // slip-kick charge
      if (abSum > .5 && v > 80 && Math.abs(slip) > .07 && Math.sign(slip) === -Math.sign(ab)) { const c0 = this.charge; this.charge = Math.min(1, this.charge + dt * (0.45 + Math.abs(slip) * 2.6)); if (c0 < .5 && this.charge >= .5) this.emit('tier', 1); if (c0 < 1 && this.charge >= 1) this.emit('tier', 2); }
      else if (abSum < .35 && this.charge > 0) {
        if (this.charge > .3) { this.kickPow = this.charge; vf += 13 + 25 * this.charge * spec.surge; this.kick = Math.max(this.kick, .35 + .65 * this.charge); this.emit('slipkick', this.charge); }
        this.charge = 0;
      }
    }
    // ---- engine
    const vmaxB = 168 * spec.top * (1 + .06 * this.draft) * (this.tune || 1), lift = this.surgeT > 0 ? 1.34 * (.94 + .06 * spec.surge) * (this.linkT > 0 ? 1.06 : 1) : this.padT > 0 ? 1.26 : this.kick > 0 ? 1.16 : 1;
    const vmax = vmaxB * lift, th = inp.thrust * (this.stall > 0 ? .25 : 1); if (this.stall > 0) this.stall -= dt;
    this.thrustVis += ((this.surgeT > 0 ? 1.8 : this.padT > 0 || this.kick > 0 ? 1.4 : th) - this.thrustVis) * (1 - Math.exp(-10 * dt));
    if (vf < vmax) vf += th * (this.surgeT > 0 ? 88 : 54 * spec.accel) * (1 - Math.pow(Math.max(0, vf) / vmax, 2.4)) * dt; else vf -= (vf - vmax) * .85 * dt;
    vf -= vf * .012 * dt + (1 - th) * vf * .16 * dt + inp.brake * (vf > 0 ? 62 : 0) * dt;
    if (inp.brake > 0 && vf < 1 && vf > -12 && !th) vf -= 14 * dt;
    // ---- actions
    if (inp.surge && this.surgeT < .15 && this.grounded !== null && v > 20) {
      const link = this.padT > .55 || this.kick > .5, cost = (link ? 6.5 : 11);
      if (this.hull > cost + 2) { this.hull -= cost; this.surgeT = 1.25; this.linkT = link ? 1.25 : 0; vf += link ? 26 : 17; this.emit('surge', link ? 1 : 0); }
      else this.emit('deny');
    }
    inp.surge = false;
    if (inp.shunt && this.shuntCool <= 0 && v > 30) { this.shuntT = .26; this.shuntCool = 1.0; this.shuntDir = Math.sign(inp.shunt); vl += this.shuntDir * 27; vf *= .988; this.emit('shunt', this.shuntDir); }
    inp.shunt = 0;
    // ---- lift and gravity
    if (this.grounded) { const w = 17, e = HOVER - this.h; vu = vu; const vnn = vf * dot(fwd, n) + vl * dot(right, n) + vu * dot(up, n), a = w * w * e - 2 * .85 * w * vnn; this._na = a; }
    for (let i = 0; i < 3; i++) vel[i] = fwd[i] * vf + right[i] * vl + up[i] * vu;
    if (this.grounded) {
      // the road is a moving target: remove the normal velocity it demands, then spring to hover height
      const w = 17, e = HOVER - this.h, vnow = dot(vel, n), a = w * w * e - 2 * .9 * w * vnow; for (let i = 0; i < 3; i++) vel[i] += n[i] * a * dt;
    } else {
      const g = GRAV * (1 - .34 * Math.max(0, this.pitch / .42)) * (1 + .42 * Math.max(0, -this.pitch / .42)); vel[1] -= g * dt;
      if (this.pitch < 0) for (let i = 0; i < 3; i++) vel[i] += fwd[i] * -this.pitch * 16 * dt; else for (let i = 0; i < 3; i++) vel[i] -= fwd[i] * this.pitch * 20 * dt;
    }
    for (let i = 0; i < 3; i++) pos[i] += vel[i] * dt;
    // ---- air cushion: with assist on, the rail pushes back before you reach it
    if (assist > 0 && this.grounded && this.shuntT <= 0) { const e = sf.hw - HALF_W - Math.abs(this.u), sd = Math.sign(this.u), out = dot(vel, sf.r) * sd; if (e < 3.4) { const g = (1 - Math.max(0, e) / 3.4) * Math.min(1, assist * 1.35), f = (Math.max(0, out) * 6.5 + 9) * g * dt; for (let i = 0; i < 3; i++) vel[i] -= sf.r[i] * sd * f; const hd = dot(fwd, sf.r) * sd; if (hd > 0) rot(fwd, up, sd * Math.min(hd, hd * 4.2 * g * dt)); } }
    // ---- walls
    const lim = sf.hw - HALF_W, rail = !track.inGap(this.s) && this.h > -2.5 && this.h < 7;
    if (rail && Math.abs(this.u) > lim) {
      const side = Math.sign(this.u), pen = Math.abs(this.u) - lim, vo = dot(vel, sf.r) * side;
      for (let i = 0; i < 3; i++) pos[i] -= sf.r[i] * side * pen;
      if (vo > 0 && this.h > 2.6) { for (let i = 0; i < 3; i++) vel[i] -= sf.r[i] * side * vo * 1.05; }      // airborne: shepherd, don't punish
      else if (vo > 0) {
        for (let i = 0; i < 3; i++) vel[i] -= sf.r[i] * side * vo * (vo > 6 ? 1.26 : 1.02);
        const loss = clamp(vo * (this.isPlayer && assist > 0 ? .0036 : .0046), 0, .22); for (let i = 0; i < 3; i++) vel[i] *= 1 - loss;
        if (vo > 5) { this.damage(Math.max(0, vo - 4) * .17 / Math.sqrt(spec.mass)); this.hit = Math.min(1, vo / 34); this.hitSide = side; this.charge = 0; this.emit('wall', vo); const a = dot(fwd, sf.r) * side; if (a > 0) rot(fwd, up, side * Math.min(a * .75, .5)); }
      }
      if (this.h < 2.6) { this.scrape = 1; this.scrapeSide = side; this.damage(3.2 * dt); } const f = 1 - .16 * dt; for (let i = 0; i < 3; i++) vel[i] *= f;
      if (assist > 0 || !this.isPlayer) { const a = dot(fwd, sf.r) * side; if (a > 0) rot(fwd, up, side * a * dt * 5); }
    }
    // ---- track furniture
    if (this.grounded) {
      if (this.padCool <= 0) for (const [s, u] of track.pads) if (Math.abs(track.delta(this.s, s)) < 5 + v * dt && Math.abs(this.u - u) < 4.2) { this.padT = 1.0; this.padCool = .7; const f = Math.max(0, Math.min(34, 226 - vf)); this.kickBy(f, .3); this.emit('pad'); }
      let c = 0; for (const [a, b, u0, u1] of track.charge) if (this.s > a && this.s < b && this.u > u0 && this.u < u1) c = 1;
      this.charging += (c - this.charging) * (1 - Math.exp(-9 * dt)); if (c && this.hull < spec.hull) this.hull = Math.min(spec.hull, this.hull + 30 * dt);
    } else this.charging *= Math.exp(-8 * dt);
    if (this.draft > .3) this.hull = Math.min(spec.hull, this.hull + 1.6 * this.draft * dt);
    if (this.h < -14 || pos[1] < 1.5) { this.emit('fall'); this.wreck(2.0, .8); }
    this.wrong = dot(fwd, sf.t) < -.3 && v > 10 ? this.wrong + dt : 0;
  }
  land(vn, n) {
    if (this.airTime < .22) return;
    // clean if the nose follows the flight path on contact
    const v = Math.max(20, this.speed), slope = Math.asin(clamp(-vn / v, -1, 1)), want = -slope, err = Math.abs(this.pitch - clamp(want * 1.4, -.42, .05));
    if (err < .13 && this.airTime > .5) { this.kick = .8; for (let i = 0; i < 3; i++) this.vel[i] += this.fwd[i] * 18; this.emit('clean'); }
    else if (-vn > 16) { const l = clamp((-vn - 16) * .006 + err * .10, 0, .16); for (let i = 0; i < 3; i++) this.vel[i] *= 1 - l; this.damage((-vn - 16) * .22); }
    this.landQ = clamp(-vn / 34, .25, 1); this.emit('land', this.landQ);
  }
  damage(x) { if (this.finished || this.invuln > 0) return; this.hull -= x * (this.isPlayer ? 1 : .55); if (this.hull <= 0) { this.hull = 0; this.emit('wreck'); this.wreck(2.0, .62); } }
  wreck(t, frac) { this.dead = t; this.hullNext = Math.max(this.hull, this.spec.hull * frac); this.vel.fill(0); }
  respawn() {
    const g = this.track.gap; let s = this.lastSafe; if (s > g[0] - 260 && s < g[1] + 30) s = g[1] + 45;
    const keep = { lap: this.lap, prog: this.prog + this.track.delta(s, this.s), laps: this.laps, lapStart: this.lapStart, finished: this.finished, finishTime: this.finishTime, hull: this.hullNext, ev: this.ev };
    this.reset(s, 0); Object.assign(this, keep); this.invuln = 1.6; for (let i = 0; i < 3; i++) this.vel[i] = this.fwd[i] * 60; this.emit('respawn');
  }
}

/** minimum-curvature line inside the rails, plus the speed each corner will take */
export function racingLine(track, margin = 4.6) {
  const N = Math.round(track.length / 8), h = track.length / N, u = new Float64Array(N), F = []; for (let i = 0; i < N; i++) F.push(track.frame(i * h));
  const lim = F.map(f => f.hw - margin), pt = (i, u) => { const f = F[i]; return [f.p[0] + f.r[0] * u, f.p[1] + f.r[1] * u, f.p[2] + f.r[2] * u]; };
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
  const key = '_v' + spec.id; if (L[key]) return L[key]; const V = new Float64Array(L.N); for (let i = 0; i < L.N; i++) { let k = 0; for (let j = -2; j <= 2; j++) k += Math.abs(L.k[(i + j + L.N) % L.N]) / 5; let v = 250; while (v > 40 && k * v > yawMax(v, spec.turn, 1) * (.76 + .10 * spec.grip)) v -= 2; V[i] = v; }
  for (let p = 0; p < 2; p++) for (let i = L.N - 1; i >= 0; i--) { const n = V[(i + 1) % L.N]; V[i] = Math.min(V[i], Math.sqrt(n * n + 2 * 48 * L.h)); } return L[key] = V;
}

export class Pilot {
  constructor(craft, line, skill, seed) { this.c = craft; this.line = line; this.skill = skill; this.r = rng(seed); this.bias = (this.r() - .5) * 5; this.wander = 0; this.off = 0; this.surgeWait = 2 + this.r() * 8; this.ab = 0; }
  think(dt, race) {
    const c = this.c, t = c.track, inp = c.in, v = Math.max(20, c.speed), L = this.line;
    this.wander += (this.r() - .5) * dt * 6; this.wander *= Math.exp(-dt * .5);
    // look for traffic and pick a side
    let want = 0; for (const o of race.craft) if (o !== c && !o.dead) { const d = t.delta(o.s, c.s), du = o.u - c.u; if (d > 2 && d < 14 + v * .22 && Math.abs(du) < 6) { const close = c.speed - o.speed + 6; if (close > 0) want += (du > 0 ? -1 : 1) * (6.5 - Math.abs(du)) * 1.1; } else if (Math.abs(d) < 9 && Math.abs(du) < 6.5) want += (du > 0 ? -1 : 1) * 2.4; }
    this.off += (clamp(want, -9, 9) - this.off) * (1 - Math.exp(-dt * 3));
    const la = 12 + v * lerp(.40, .33, this.skill), sa = c.s + la, f = t.surface(sa, 0, this.f || (this.f = t.newFrame())), lim = f.hw - 4.2;
    let u = L.at(sa) * lerp(.72, 1, this.skill) + this.bias * (1 - this.skill * .6) + this.wander * (1.4 - this.skill) + this.off;
    if (race.grid && race.time < 5) u = lerp(c.u, u, clamp(race.time / 5, 0, 1));
    // detour over pads and the charge strip when it pays
    for (const [s, pu] of t.pads) { const d = t.delta(s, c.s); if (d > 0 && d < 150 && Math.abs(pu - u) < 9 + this.skill * 5) u = lerp(u, pu, .85); }
    if (c.hull < c.spec.hull * .72) for (const [a, b, u0, u1] of t.charge) { const d = t.delta(a, c.s); if ((d > 0 && d < 220) || (c.s > a && c.s < b)) u = (u0 + u1) / 2; }
    const gd = t.delta(sa, t.gap[0]); if (gd > -170 && gd < 330) u = clamp(u, -6.5, 6.5);          // take the leap down the middle
    const cd = t.delta(c.s, t.corkscrew[0]), inCork = cd > -160 && cd < t.corkscrew[1] - t.corkscrew[0]; if (inCork) u = clamp(u, -5, 5);   // and stay off the open edges of the corkscrew
    const base = L.at(sa), want2 = u - base; this.dev = (this.dev ?? want2) + clamp(want2 - (this.dev ?? want2), -11 * dt, 11 * dt); u = clamp(base + this.dev, -lim, lim); t.surface(sa, u, f);
    const dx = f.p[0] - c.pos[0], dy = f.p[1] - c.pos[1], dz = f.p[2] - c.pos[2];
    const x = dx * c.right[0] + dy * c.right[1] + dz * c.right[2], z = dx * c.fwd[0] + dy * c.fwd[1] + dz * c.fwd[2];
    const vx = dot(c.vel, c.right) / v, err = Math.atan2(x, Math.max(1, z)), kreq = 2 * Math.sin(err) / Math.max(6, Math.hypot(x, z)), yreq = kreq * v + vx * -.6;
    const ymax = lerp(1.75, .66, Math.min(1, v / 165)) * c.spec.turn; const st = clamp(yreq / ymax, -1.4, 1.4);
    inp.steer = clamp(st, -1, 1);
    const kahead = Math.abs(L.at(c.s + v * .35, L.k)), need = kahead * v / ymax;
    if (Math.abs(st) > 1.02 || (need > .98 && Math.abs(st) > .6)) this.ab = Math.min(1, this.ab + dt * 6); else this.ab = Math.max(0, this.ab - dt * 7);
    const on = this.ab > .4 ? 1 : 0; inp.abR = on && st > 0 ? 1 : 0; inp.abL = on && st < 0 ? 1 : 0;
    const far = Math.abs(L.at(c.s + v * .9, L.k)) * v / ymax, vt = L.at(c.s + v * .12, speedProfile(L, c.spec)) * lerp(.90, 1.0, this.skill), ex = v / vt; inp.thrust = ex > 1.03 ? 0 : ex > .99 ? .5 : 1; inp.brake = ex > 1.09 ? 1 : ex > 1.04 ? .45 : 0;
    const run = t.delta(t.gap[0], c.s); if (run > 0 && run < 330) { inp.thrust = 1; inp.brake = 0; if (run < 260 && v < 186 && c.surgeT <= 0 && c.hull > 24 && c.grounded) inp.surge = true; }   // a slow craft spends a surge rather than fall short
    inp.pitch = c.grounded ? 0 : (c.airTime < .45 ? .3 : -.75);
    this.surgeWait -= dt; const reserve = c.spec.hull * lerp(.62, .34, this.skill);
    if (this.surgeWait < 0 && c.hull > reserve && need < .5 && far < .62 && race.time > 4 && !inCork && !t.inGap(c.s + v * .8)) { inp.surge = true; this.surgeWait = lerp(9, 3.4, this.skill) + this.r() * 5; }
    // rubber: gentle, and only on engine tune, never on grip or teleporting
    const p = race.player; if (p) { const gap = p.prog - c.prog; c.tune = this.base * (1 + clamp(gap / 9000, -.018, .024)); } else c.tune = this.base;
  }
}

export class Race {
  constructor(track, { ship = 0, laps = 3, field = 12, level = 1, seed = 7, assist = .55, solo = false } = {}) {
    this.track = track; this.laps = laps; this.time = -3.6; this.state = 'grid'; this.assist = assist; this.line = Race.line && Race.line.t === track ? Race.line.l : racingLine(track); Race.line = { t: track, l: this.line };
    const r = rng(seed); this.craft = []; this.pilots = []; this.grid = true; const n = solo ? 1 : field;
    const slot = solo ? 0 : n - 1 - (level === 0 ? 3 : 0), skillLo = [.05, .20, .55][level], skillHi = [.60, .88, 1][level], tune = [.868, .938, 1.0][level];
    let k = 0; for (let g = 0; g < n; g++) {
      const pl = g === slot, spec = SHIPS[pl ? ship : (g * 3 + 1 + (seed % 4)) % 4], c = new Craft(track, spec, g), s = track.wrap(track.start - 16 - g * 11), u = (g % 2 ? 7.2 : -7.2);
      c.reset(s, u); c.prog = track.delta(s, track.start); c.gridSlot = g; this.craft.push(c);
      if (pl) { c.isPlayer = true; c.name = 'You'; this.player = c; }
      else { c.name = RIVALS[k++ % RIVALS.length]; const sk = lerp(skillHi, skillLo, (g / Math.max(1, n - 1)) * .85 + r() * .15), p = new Pilot(c, this.line, sk, seed * 131 + g * 17); p.base = tune * lerp([.930, .926, .950][level], 1.008, sk); this.pilots.push(p); }
    }
    this.livery(); this.order = [...this.craft]; this.launch = 0; this.rank();
  }
  livery() { this.craft.forEach((c, i) => { c.livery = c.isPlayer ? 0 : 1 + (i % 7); }); }
  autopilot(on = true, skill = .96) { const c = this.player; this.auto = on ? new Pilot(c, this.line, skill, 99) : null; if (on) this.auto.base = 1; }
  step(dt = DT) {
    this.time += dt; const P = this.player;
    if (this.state === 'grid') {
      if (P && !this.auto) { if (P.in.thrust > .5) this.launch += dt; else this.launch = 0; }
      if (this.time >= 0) { this.state = 'race'; if (P) { const l = this.launch; if (this.auto || (l > .3 && l < 1.42)) { P.kickBy(34, 1.1); P.emit('launch', 1); } else if (l > 2.2) { P.stall = 1.1; P.emit('launch', -1); } else P.emit('launch', 0); } }
      else { for (const c of this.craft) { c.thrustVis += ((c.isPlayer ? c.in.thrust : .5 + .4 * Math.sin(this.time * 7 + c.id)) * .8 - c.thrustVis) * .06; c.in.surge = false; c.in.shunt = 0; } return; }
    }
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
  rank() { this.order.sort((a, b) => (a.finished && b.finished) ? a.finishTime - b.finishTime : (b.finished - a.finished) || b.prog - a.prog); this.order.forEach((c, i) => c.place = i + 1); }
  draft(dt) { for (const c of this.craft) { let d = 0; for (const o of this.craft) if (o !== c && !o.dead) { const ds = this.track.delta(o.s, c.s), du = Math.abs(o.u - c.u); if (ds > 6 && ds < 70 && du < 4.5 && o.speed > 90) d = Math.max(d, (1 - (ds - 6) / 64) * (1 - du / 4.5) * 1.5); } c.draft += (Math.min(1, d) - c.draft) * (1 - Math.exp(-dt * 3.5)); } }
  contacts() {
    const A = this.craft; for (let i = 0; i < A.length; i++) for (let j = i + 1; j < A.length; j++) {
      const a = A[i], b = A[j]; if (a.dead || b.dead) continue; const ds = this.track.delta(b.s, a.s); if (Math.abs(ds) > LEN) continue;
      const W = a.spec.half + b.spec.half + .15, du = b.u - a.u, dh = b.h - a.h; if (Math.abs(du) > W || Math.abs(dh) > 2.6) continue;
      const nx = ds / LEN, ny = du / W, d = (nx ** 6 + ny ** 6) ** (1 / 6); if (d >= 1) continue;       // rounded box the size of the hulls, so wings never slide through each other
      const side = Math.abs(ny) > Math.abs(nx) * .72, t = a.sf.t, r = a.sf.r, ma = a.spec.mass, mb = b.spec.mass, wa = mb / (ma + mb), wb = 1 - wa;
      const ax = side ? r : t, sg = Math.sign(side ? du : ds) || 1, pen = (1 - d) * (side ? W : LEN) * .6;
      for (let q = 0; q < 3; q++) { a.pos[q] -= ax[q] * sg * pen * wa; b.pos[q] += ax[q] * sg * pen * wb; }
      const rv = (dot(a.vel, ax) - dot(b.vel, ax)) * sg; if (rv <= 0) continue;
      const J = rv * (side ? 1.35 : 1.1), slam = side && (a.shuntT > 0 || b.shuntT > 0);
      for (let q = 0; q < 3; q++) { a.vel[q] -= ax[q] * sg * J * wa * (a.shuntT > 0 ? .5 : 1); b.vel[q] += ax[q] * sg * J * wb * (b.shuntT > 0 ? .5 : 1); }
      const imp = Math.min(30, rv);
      if (imp > 2.5) { if (slam) { const [w, l] = a.shuntT > 0 ? [a, b] : [b, a]; const dr = Math.sign(l.u - w.u) || 1; for (let q = 0; q < 3; q++) l.vel[q] += r[q] * dr * 15 / l.spec.mass; l.damage(15 * w.spec.mass / l.spec.mass); l.stall = .5; w.hull = Math.min(w.spec.hull, w.hull + 5); w.emit('slam', l.name); l.emit('slammed', w.name); w.shuntT = 0; }
        else { a.damage(imp * .10 * wa * 2); b.damage(imp * .10 * wb * 2); }
        a.hit = Math.max(a.hit, imp / 40); b.hit = Math.max(b.hit, imp / 40); a.hitSide = side ? sg : 0; b.hitSide = side ? -sg : 0; a.emit('bump', imp); b.emit('bump', imp); }
    }
  }
}
