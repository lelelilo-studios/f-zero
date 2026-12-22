// Puts a race on screen: owns the fleet's visuals, their light on the deck, and event-driven effects.
import { THREE, U } from './gfx/lib.js';
import { CraftVisual, paletteFor, ORIGIN_Y } from './gfx/craft.js';
import { FX } from './gfx/fx.js';
import { TU } from './gfx/trackmesh.js';
import { LAYER } from './gfx/pipeline.js';
import { DT } from './sim.js';
import { SCALE } from './ships.js';
const rgb = h => { const c = new THREE.Color(h); return [c.r, c.g, c.b]; };
export class Stage {
  constructor(W) { this.W = W; this.pipe = W.pipe; this.fx = new FX(W.pipe.scene, { motes: W.pipe.q.motes ?? 200 }); this.fleet = []; this.acc = 0; this.time = 0; this.prev = []; this.f = W.track.newFrame(); this.flash = 0; this.quake = 0; this.rush = { k: 0, c: [1, .06, .42] }; this.moteAcc = 0; this.onEvent = () => { }; }
  setRace(race) {
    for (const f of this.fleet) { this.pipe.scene.remove(f.root); this.pipe.removeCaster(f.shadow); f.mat.dispose(); f.aura.material.dispose(); } this.race = race; let k = 0; const own = race.player?.spec.id;
    this.fleet = race.craft.map((c, i) => { const p = paletteFor(c.spec, c.isPlayer, c.isPlayer ? 0 : k++); c.num = p.num; const v = new CraftVisual(this.W.ships, c.spec, p.pal, p.num, i * 1.7); v.cols = [p.pal.base, p.pal.a, p.pal.b].filter(Boolean).map(rgb); this.pipe.scene.add(v.root); this.pipe.addCaster(v.shadow, v.shadow.userData.depthMat); return v; }); this.prev = race.craft.map(c => this.snap(c)); this.acc = 0; this.fx.reset(); TU.uPadT.value.fill(-1e3); TU.uOn.value.set(0, 0, 0, 0); this.rush.k = 0;
  }
  snap(c, o = { pos: [0, 0, 0], fwd: [0, 0, 0], up: [0, 0, 0], vel: [0, 0, 0] }) { for (const k of ['s', 'u', 'h', 'head', 'steer', 'slip']) o[k] = c[k]; for (const k of ['pos', 'fwd', 'up', 'vel']) for (let i = 0; i < 3; i++) o[k][i] = c[k][i]; return o; }
  light(s) { const L = this.W.light, x = s / this.W.track.length * L.sun.length, i = Math.floor(x) % L.sun.length, j = (i + 1) % L.sun.length, t = x - Math.floor(x); return [L.sun[i] * (1 - t) + L.sun[j] * t, this.W.sky(s)]; }
  /** how far between the last two sim states the picture is: always one step behind, so it moves by exactly the time that passed */
  get alpha() { return Math.max(0, Math.min(1, this.acc / DT)); }
  /** advance the sim by real time dt in fixed steps, leaving a remainder to interpolate */
  tick(dt, input) { const R = this.race; this.acc += dt; let n = 0; while (this.acc >= DT - 1e-9 && n < 14) { R.craft.forEach((c, i) => this.snap(c, this.prev[i])); input?.(DT, n === 0); R.step(DT); this.acc -= DT; n++; } if (n === 14) this.acc = 0; return n; }
  update(dt, cam) {
    this.time += dt; const { race: R, W, fleet, fx } = this, tr = W.track, al = this.alpha, P = R.player; const near = fleet.map((f, i) => [f, R.craft[i], i]).sort((x, y) => (y[1] === P) - (x[1] === P) || cam.position.distanceToSquared(new THREE.Vector3(...x[1].pos)) - cam.position.distanceToSquared(new THREE.Vector3(...y[1].pos)));
    near.forEach(([f, c, i], k) => {
      f.mat.uniforms.uNear.value = c !== P ? +this.nearFade : 0;
      f.update(c, this.prev[i], al, dt, this.time, cam); const V = f.vis; tr.ride(V.s, V.u, this.f); const [sun, sky] = this.light(V.s), tun = this.W.inside(V.s); f.deck(this.f, V.u, sky, tun * .5, sun, !tr.inGap(V.s) && V.h > -3, V.s - tr.tunnel[0]);
      if (k < 8) { const on = c.dead > 0 ? 0 : 1, h = Math.max(.3, V.h / SCALE); TU.uBlob.value[k].set(this.f.p[0], this.f.p[1], this.f.p[2], on * Math.min(1, 1.5 / (h * h * .8 + .5))); const fl = f.mat.uniforms.uFlame.value, m = (f.magenta || 0) * .9, g = c.charging * 3.2, e = on * (.2 + f.thr * 2.4 + (c.surgeT > 0 ? 3.6 : 0) + m * 1.5) / (1 + Math.max(0, h - 1.2) * .6); TU.uGlow.value[k].set((fl.r + (1 - fl.r) * m) * e + .05 * g * on, (fl.g + (.06 - fl.g) * m) * e + g * on, (fl.b + (.42 - fl.b) * m) * e + .5 * g * on, 1); }
      const ds = 170; if (c.ev.length) { for (const e of c.ev) { this.event(e, c, f); this.onEvent(e, c, f); } c.ev.length = 0; }
      if (c.scrape > .3 && c.speed > 20 && !c.dead) { const s = c.scrapeSide, p = f.pos.clone().addScaledVector(f.vis.right, s * 2.3 * SCALE).addScaledVector(f.vis.fwd, (-1 + Math.random() * 3) * SCALE); const n = f.vis.right.clone().multiplyScalar(-s); fx.sparks(p, n, null, c.vel, Math.min(14, Math.ceil(dt * 420 * Math.min(1, c.speed / 120))), .8); }
      if (c.hull < c.spec.hull * .3 && !c.dead && Math.random() < dt * 30) fx.puff(f.pos.clone().addScaledVector(f.vis.fwd, -1.4).addScaledVector(f.up, .2), c.vel.map(x => x * .55), 1, .6, .35, .9, 2, .6);
      // spray torn off damp deck near the water
      if (k < 4 && c.grounded && c.speed > 90 && c.pos[1] < 27 && c.pos[1] > 1 && !tr.closed(c.s) && Math.random() < dt * 90) { fx.lit = sun; fx.puff(f.pos.clone().addScaledVector(f.vis.fwd, -3.5).addScaledVector(f.vis.up, -.65).addScaledVector(f.vis.right, (Math.random() - .5) * 2.2), c.vel.map(x => x * .62), 1, .30, .05, 0, 3, .5); }
      if (f.fall) { const F = f.fall; if (k < 8 && dt > 0) { fx.fire(F.p, F.v.toArray().map(x => x * .5), 1, 1.2, .38, .4, 1); fx.puff(F.p, F.v.toArray().map(x => x * .4), 1, .9, .6, .9, 2, 1.0); } if (F.t > F.end) { this.blow(F.p, F.v.toArray().map(x => x * .84), f, 1); this.onBlow?.(cam.position.distanceTo(F.p)); f.fall = null; } }
      // charge lifts off the coils and climbs round the hull
      if (k < 5 && c.charging > .3 && !c.dead) { f.mAcc = (f.mAcc || 0) + dt * 95; while (f.mAcc > 1) { f.mAcc--; const a = Math.random() * 6.28, w = c.spec.half * SCALE * (1 + .5 * Math.random()); fx.motes(f.pos.clone().addScaledVector(V.right, Math.cos(a) * w).addScaledVector(V.fwd, (Math.random() - .3) * 5).addScaledVector(V.up, -.55), c.vel.map(x => x * .985), 1, [2.5, 26, 13], 1.6, .42, .017, 0, V.up); } }
    });
    if (P) { const o = TU.uOn.value; o.set(P.s, P.u, P.dead > 0 ? 0 : P.charging, 0); const r = this.rush, w = P.surgeT > 0 ? .85 : P.padT > .2 ? 1 : P.kick > .3 ? .45 : 0; if (P.padT > .2) r.c = [1, .07, .42]; else if (P.surgeT > 0) r.c = [.45, .75, 1]; else if (P.kick > .3) r.c = [1, .55, .18]; r.k += ((P.dead > 0 ? 0 : w) - r.k) * (1 - Math.exp(-dt * (w > r.k ? 14 : 3.2))); fx.uRush.value.set(...r.c, this.riding === false ? 0 : r.k * (this.rushOn ?? 1)); fx.uRun.value += P.speed * dt * 1.7; }
    fx.update(dt, this.time, fleet, R.craft, cam); TU.uPace.value = Math.min(1, fx.camVel.length() / 150); const cs = P ? P.s : 0, [sv] = this.light(cs); this.pipe.sunVis = sv; fx.uMote.value = 1 - this.W.inside(cs) * .7;
  }
  /** a craft goes up: fire, a wave through the air, bodywork and smoke */
  blow(p, v, f, k = 1) {
    const fx = this.fx, up = f.vis.up; fx.burst(p, v, 13 * k, .22, [1, .70, .40], 1.8); fx.fire(p, v, 12, 4.4 * k, 1.0, .55, 9); fx.ring(p, up, v, 17 * k, .55, [1, .50, .18], 1.7); fx.ring(p, f.vis.fwd, v, 11 * k, .45, [1, .55, .26], 1.2, .04); fx.debris(p, v, 26, [...(f.cols || []), [.5, .5, .52], [.06, .06, .07]], 17); fx.sparks(p, up, null, v, 150, 2.4); fx.puff(p, v.map(x => x * .7), 26, 2.6, .8, .85, 12, 1.7); this.shakeAt(p, 1.5);
  }
  shakeAt(p, k) { const d = this.pipe.cam.position.distanceTo(p); this.quake = Math.max(this.quake, k / (1 + (d / 26) ** 2)); }
  event([t, v], c, f) {
    const fx = this.fx, p = f.pos.clone(), V = f.vis, E = f.sE ||= { ch: 0, ram: 0, hit: 0, pad: 0, warn: 0 }, mid = (a, b) => new THREE.Vector3((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2).addScaledVector(V.up, .1);
    if (t === 'pad') { TU.uPadT.value[v] = this.time; E.pad = 1; const w = c.vel.map(x => x * .80); fx.ring(p, V.fwd, w, 6.2, .46, [1, .08, .45], 5); fx.ring(p, V.fwd, c.vel.map(x => x * .9), 3.6, .34, [1, .5, .7], 3.4, .05); fx.motes(p.clone().addScaledVector(V.fwd, -2), c.vel.map(x => x * .7), c.isPlayer ? 42 : 18, [30, 3, 14], 9, .55, .024, 6, V.up); if (c.isPlayer) fx.burst(p.clone().addScaledVector(V.fwd, -3.0), c.vel, 2.4, .20, [1, .16, .5], 1.6); }
    else if (t === 'full') { fx.ring(p, V.up, c.vel, 5.5, .5, [.1, 1, .55], 3); fx.motes(p, c.vel, 30, [4, 30, 16], 5, .6, .02, 0, V.up); }
    else if (t === 'shunt') { const q = p.clone().addScaledVector(V.right, -v * c.spec.half * SCALE * .9), col = c.isPlayer ? [34, 15, 3] : [34, 7, 3]; fx.motes(q, c.vel.map((x, i) => x * .96 - V.right.getComponent(i) * v * 26), 26, col, 6, .32, .026); fx.burst(q, c.vel, 2.6, .20, c.isPlayer ? [1, .5, .12] : [1, .2, .08], 3); }
    else if (t === 'spin') { f.spinDir = v; fx.ring(p, V.up, c.vel, 4.6, .55, c.isPlayer ? [.2, .75, 1] : [1, .25, .12], 2.6); }
    else if (t === 'slam') { const o = v.c, q = mid(c.pos, o.pos); fx.burst(q, c.vel, 5.2, .26, [1, .74, .42], 5); fx.ring(q, v.spin ? V.up : V.right, c.vel, 6.5, .40, v.counter ? [.4, .85, 1] : [1, .6, .22], 4); fx.sparks(q, V.right.clone().multiplyScalar(v.side).addScaledVector(V.up, .5), null, c.vel, 80, 1.5); fx.debris(q, c.vel, 5, [[.55, .55, .57], [.08, .08, .09]], 9); this.shakeAt(q, .55); }
    else if (t === 'slammed') E.hit = 1;
    else if (t === 'ko') { const w = new THREE.Vector3(...c.koV), sd = c.koSide; f.fall = { t: 0, end: c.isPlayer ? .42 : .58, p: f.origin?.clone() || p.clone(), v: w.addScaledVector(V.right, sd * 9 - w.dot(V.right)).addScaledVector(V.up, 14).addScaledVector(V.fwd, 2), a: 0, w: -sd * 13, k: V.fwd.clone().addScaledVector(V.right, .35 * sd).normalize(), x: V.right.clone(), y: V.up.clone(), z: V.fwd.clone().negate() }; fx.burst(p, c.koV, 7, .3, [1, .6, .3], 5); fx.sparks(p, V.up, null, c.koV, 90, 1.8); }
    else if (t === 'wall') { const s = c.hitSide || 1; fx.sparks(p.clone().addScaledVector(V.right, s * 1.5), V.right.clone().multiplyScalar(-s), null, c.vel, Math.min(90, 14 + v * 3), 1.1); if (v > 12) fx.puff(p.addScaledVector(V.right, s * 1.3), c.vel.map(x => x * .6), 4, .8, .4, .6); }
    else if (t === 'bump' && v > 3) fx.sparks(p.addScaledVector(V.right, (c.hitSide || 0) * 1.35), V.up, null, c.vel, Math.min(40, 6 + v * 2), .8); else if (t === 'land') { for (const s of [-1, 1]) fx.sparks(p.clone().addScaledVector(V.up, -.58).addScaledVector(V.right, s * .9), V.up, null, c.vel, Math.round(12 + v * 36), .7); fx.puff(p.addScaledVector(V.up, -.58), c.vel.map(x => x * .5), 7, 1.1, .3 * v, 0, 7); }
    else if (t === 'wreck') this.blow(p, V.fwd.clone().multiplyScalar(50).toArray(), f, .8);
  }
}
