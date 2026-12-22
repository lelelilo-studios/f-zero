// Puts a race on screen: owns the fleet's visuals, their light on the deck, and event-driven effects.
import { THREE, U } from './gfx/lib.js';
import { CraftVisual, paletteFor, ORIGIN_Y } from './gfx/craft.js';
import { FX } from './gfx/fx.js';
import { TU } from './gfx/trackmesh.js';
import { LAYER } from './gfx/pipeline.js';
import { DT } from './sim.js';
import { SCALE } from './ships.js';
const rgb = h => { const c = new THREE.Color(h); return [c.r, c.g, c.b]; };
const LEAD = .07; // seconds
export class Stage {
  constructor(W) { this.W = W; this.pipe = W.pipe; this.fx = new FX(W.pipe.scene, { motes: W.pipe.q.motes ?? 200 }); this.fleet = []; this.acc = 0; this.time = 0; this.prev = []; this.f = W.track.newFrame(); this.flash = 0; this.quake = 0; this.rush = { k: 0, c: [1, .06, .42] }; this.moteAcc = 0; this.onEvent = () => { }; }
  setRace(race) {
    for (const f of this.fleet) { this.pipe.scene.remove(f.root); this.pipe.removeCaster(f.shadow); f.mat.dispose(); f.aura.material.dispose(); } this.race = race; let k = 0; const own = race.player?.spec.id;
    this.fleet = race.craft.map((c, i) => { const p = paletteFor(c.spec, c.isPlayer, c.isPlayer ? 0 : k++); c.num = p.num; const v = new CraftVisual(this.W.ships, c.spec, p.pal, p.num, i * 1.7); v.cols = [p.pal.base, p.pal.a, p.pal.b].filter(Boolean).map(rgb); this.pipe.scene.add(v.root); this.pipe.addCaster(v.shadow, v.shadow.userData.depthMat); return v; }); this.prev = race.craft.map(c => this.snap(c)); this.acc = 0; this.wetT = 9; this.fx.reset(); TU.uPadT.value.fill(-1e3); TU.uOn.value.set(0, 0, 0, 0); this.rush.k = 0;
  }
  snap(c, o = { pos: [0, 0, 0], fwd: [0, 0, 0], up: [0, 0, 0], vel: [0, 0, 0] }) { for (const k of ['s', 'u', 'h', 'head', 'steer', 'slip']) o[k] = c[k]; for (const k of ['pos', 'fwd', 'up', 'vel']) for (let i = 0; i < 3; i++) o[k][i] = c[k][i]; return o; }
  light(s) { const L = this.W.light, x = s / this.W.track.length * L.sun.length, i = Math.floor(x) % L.sun.length, j = (i + 1) % L.sun.length, t = x - Math.floor(x); return [L.sun[i] * (1 - t) + L.sun[j] * t, this.W.sky(s)]; }
  /** how far between the last two sim states the picture is: always one step behind, so it moves by exactly the time that passed */
  get alpha() { return Math.max(0, Math.min(1, this.acc / DT)); }
  /** advance the sim by real time dt in fixed steps, leaving a remainder to interpolate */
  tick(dt, input) { const R = this.race; this.acc += dt; let n = 0; while (this.acc >= DT - 1e-9 && n < 14) { R.craft.forEach((c, i) => this.snap(c, this.prev[i])); input?.(DT, n === 0); R.step(DT); this.acc -= DT; n++; } if (n === 14) this.acc = 0; return n; }
  update(dt, cam) {
    this.time += dt; this.fx.t = this.time; const { race: R, W, fleet, fx } = this, tr = W.track, al = this.alpha, P = R.player; const near = fleet.map((f, i) => [f, R.craft[i], i]).sort((x, y) => (y[1] === P) - (x[1] === P) || cam.position.distanceToSquared(new THREE.Vector3(...x[1].pos)) - cam.position.distanceToSquared(new THREE.Vector3(...y[1].pos)));
    near.forEach(([f, c, i], k) => {
      f.mat.uniforms.uNear.value = c !== P ? +this.nearFade : 0;
      f.update(c, this.prev[i], al, dt, this.time, cam); const V = f.vis; tr.ride(V.s, V.u, this.f); const [sun, sky] = this.light(V.s), tun = this.W.inside(V.s); f.deck(this.f, V.u, sky, tun * .5, sun, !tr.inGap(V.s) && V.h > -3, V.s - tr.tunnel[0]);
      if (k < 8) { const on = c.dead > 0 ? 0 : 1, h = Math.max(.3, V.h / SCALE); TU.uBlob.value[k].set(this.f.p[0], this.f.p[1], this.f.p[2], on * Math.min(1, 1.5 / (h * h * .8 + .5))); const fl = f.mat.uniforms.uFlame.value, m = (f.magenta || 0) * .9, g = c.charging * 3.2, e = on * (.2 + f.thr * 2.4 + (c.surgeT > 0 ? 3.6 : 0) + m * 1.5) / (1 + Math.max(0, h - 1.2) * .6); TU.uGlow.value[k].set((fl.r + (1 - fl.r) * m) * e + .05 * g * on, (fl.g + (.06 - fl.g) * m) * e + g * on, (fl.b + (.42 - fl.b) * m) * e + .5 * g * on, 1); }
      { // through the skin of the sea, on the way down or on the way out
        const s1 = c.s + Math.max(0, c.speed) * LEAD, s0 = f.lastS ?? s1; f.lastS = s1; const q = !c.dead && Math.abs(s1 - s0) < 60 && s1 !== s0 && this.time > (f.wetAt ?? -9) + .6 ? tr.sea.findIndex(x => s0 < x && s1 >= x) : -1; if (q >= 0) { f.wetAt = this.time; this.splash(c, f, q); this.onEvent(['splash', q], c, f); }
        if (f.drip > 0 && k < 6 && dt > 0) { f.drip -= dt; const m = c === P ? 90 : 40, n = Math.floor(dt * m * f.drip + Math.random()); for (let i = 0; i < n; i++) { const e = Math.random() < .5 ? -1 : 1; fx.emit(fx.sp, ...f.pos.clone().addScaledVector(V.right, e * (.5 + Math.random()) * c.spec.half * SCALE).addScaledVector(V.fwd, -1.8 - Math.random() * 1.6).addScaledVector(V.up, .1 + Math.random() * .3).toArray(), ...c.vel.map((x, i) => x * .965 + V.right.getComponent(i) * e * (1 + Math.random() * 3) + V.up.getComponent(i) * 2 * Math.random()), .2 + .3 * Math.random(), .006 + .010 * Math.random(), 16, .3, -1, 1.3, 1.6, 1.7); } }
      }
      const ds = 170; if (c.ev.length) { for (const e of c.ev) { this.event(e, c, f); this.onEvent(e, c, f); } c.ev.length = 0; }
      if (c.scrape > .3 && c.speed > 20 && !c.dead) { const s = c.scrapeSide, p = f.pos.clone().addScaledVector(f.vis.right, s * 2.3 * SCALE).addScaledVector(f.vis.fwd, (-1 + Math.random() * 3) * SCALE); const n = f.vis.right.clone().multiplyScalar(-s); fx.sparks(p, n, null, c.vel, Math.min(14, Math.ceil(dt * 420 * Math.min(1, c.speed / 120))), .8); }
      if (c.hull < c.spec.hull * .3 && !c.dead && Math.random() < dt * 30) fx.puff(f.pos.clone().addScaledVector(f.vis.fwd, -1.4).addScaledVector(f.up, .2), c.vel.map(x => x * .55), 1, .6, .35, .9, 2, .6);
      // spray torn off damp deck near the water
      if (k < 4 && c.grounded && c.speed > 90 && c.pos[1] < 27 && c.pos[1] > 1 && !tr.closed(c.s) && Math.random() < dt * 90) { fx.lit = sun; fx.puff(f.pos.clone().addScaledVector(f.vis.fwd, -3.5).addScaledVector(f.vis.up, -.65).addScaledVector(f.vis.right, (Math.random() - .5) * 2.2), c.vel.map(x => x * .62), 1, .30, .05, 0, 3, .5); }
      if (f.fall) { const F = f.fall; if (k < 8 && dt > 0) { fx.fire(F.p, F.v.toArray().map(x => x * .5), 1, 1.2, .38, .4, 1); fx.puff(F.p, F.v.toArray().map(x => x * .4), 1, .9, .6, .9, 2, 1.0); } if (F.t > F.end) { this.blow(F.p, F.v.toArray().map(x => x * .84), f, 1); this.onBlow?.(cam.position.distanceTo(F.p)); f.fall = null; } }
      // charge lifts off the coils and climbs round the hull
      if (k < 5 && c.charging > .3 && !c.dead) { f.mAcc = (f.mAcc || 0) + dt * 95; while (f.mAcc > 1) { f.mAcc--; const a = Math.random() * 6.28, w = c.spec.half * SCALE * (1 + .5 * Math.random()); fx.motes(f.pos.clone().addScaledVector(V.right, Math.cos(a) * w).addScaledVector(V.fwd, (Math.random() - .3) * 5).addScaledVector(V.up, -.55), c.vel.map(x => x * .985), 1, [2.5, 26, 13], 1.6, .42, .017, 0, V.up); } }
    });
    if (P) { const f0 = fleet[R.craft.indexOf(P)], o = TU.uOn.value; o.set(P.s, P.u, P.dead > 0 ? 0 : P.charging, 0); const r = this.rush, w = P.surgeT > 0 ? .85 : P.padT > .2 ? 1 : P.kick > .3 ? .45 : 0; if (P.padT > .2) r.c = [1, .07, .42]; else if (P.surgeT > 0) r.c = [.45, .75, 1]; else if (P.kick > .3) r.c = [1, .55, .18]; r.k += ((P.dead > 0 ? 0 : w) - r.k) * (1 - Math.exp(-dt * (w > r.k ? 14 : 3.2))); const on = this.riding === false ? 0 : this.rushOn ?? 1; fx.uRush.value.set(...r.c, r.k * on);
      // the harder it pulls, and the faster it goes, the more of the air shows
      const pull = P.dead > 0 ? 0 : Math.max(0, Math.min(1, (P.speed - 70) / 90)) * (.35 + .65 * Math.min(1, f0.thr)) + r.k * .4; r.a = (r.a || 0) + (pull - (r.a || 0)) * (1 - Math.exp(-dt * 5)); fx.uAir.value = r.a * on * (f0.hidden ? 0 : 1); fx.uRun.value += (16 + P.speed * .30 + r.k * 26) * dt;
      const V = f0.vis, d = this.air ||= new THREE.Vector3(); d.copy(V.vel).normalize().lerp(V.fwd, .5); if (P.speed < 20) d.copy(V.fwd); d.normalize(); const x = new THREE.Vector3().crossVectors(d, V.up).normalize(), y = new THREE.Vector3().crossVectors(x, d); fx.uShip.value.makeBasis(x, y, d).setPosition(f0.origin || f0.pos); fx.uHull.value.set(P.spec.half * SCALE, .62); }
    { fx.sea.t = this.time; fx.sea.update(dt, P ? P.speed : 0); const y = cam.position.y, y0 = this.camY ?? y, far = !P || Math.min(...tr.sea.map(x => Math.abs(P.s - x))) > 120; this.camY = y; if (!far && dt > 0 && y * y0 <= 0 && Math.abs(y - y0) < 20 && this.riding !== false) this.wetT = 0; else this.wetT = (this.wetT ?? 9) + dt; const w = this.pipe.pComp.uniforms.uWet.value, L = .95; w.set(this.wetT < L ? (1 - this.wetT / L) ** 1.3 : 0, this.wetT); }
    { const F = this.lamp, a = F ? this.time - F.t : 9; if (F && a >= 0 && a < F.life) U.uLamp.value.set(F.p.x + F.v[0] * a, F.p.y + F.v[1] * a, F.p.z + F.v[2] * a, F.I * (1 - a / F.life) ** 2 * (.8 + .2 * Math.sin(this.time * 71))); else U.uLamp.value.w = 0; }
    fx.update(dt, this.time, fleet, R.craft, cam); TU.uPace.value = Math.min(1, fx.camVel.length() / 150); const cs = P ? P.s : 0, [sv] = this.light(cs); this.pipe.sunVis = sv; fx.uMote.value = 1 - this.W.inside(cs) * .7;
  }
  /** a craft goes through the surface: q 0 on the way in, 1 on the way out */
  splash(c, f, q) {
    const fx = this.fx, V = f.vis, p = f.pos.clone().addScaledVector(new THREE.Vector3(...c.vel), LEAD).setY(0), /* the air it pushes ahead opens the water a moment before the nose gets there */ me = c === this.race.player, k = Math.min(1, .35 + c.speed / 230), d = new THREE.Vector3(...c.vel).normalize(), R = () => Math.random() * 2 - 1; fx.lit = q ? .30 : .16; fx.sea.hit(this.time, p, d, k * (me ? 1 : .85));
    // drops thrown wide of the hull; they keep nearly all of its speed, so they hang beside it before they fall behind
    for (let i = 0, n = me ? 110 : 40; i < n; i++) { const e = i & 1 ? 1 : -1, a = Math.random(), o = 3 + 15 * Math.random() ** 1.6; fx.emit(fx.sp, p.x + V.right.x * e * 1.3 + R() * .4, p.y + .1, p.z + V.right.z * e * 1.3 + R() * .4, ...c.vel.map((x, j) => x * (.80 + .16 * a) + V.right.getComponent(j) * e * o + (j === 1 ? 1 + 7 * Math.random() : 0)), .25 + .45 * Math.random(), .006 + .016 * Math.random() ** 3, 20, .5, -1, 1.5, 1.8, 1.9); }
    if (q || !me) for (const e of [-1, 1]) fx.puff(p.clone().addScaledVector(V.right, e * 2.2), c.vel.map((x, j) => x * .72 + V.right.getComponent(j) * e * 9), 4, .7, .45, 0, 4, .45); fx.puff(p, c.vel.map(x => x * .16), 6, 2.6, .55, 0, 6, 1.3);
    // under: air dragged down with it boils up on both sides. Out: water still pouring off the hull
    for (let i = 0, n = me ? 34 : 12; i < n; i++) { const e = i & 1 ? 1 : -1; fx.puff(p.clone().addScaledVector(V.right, e * (1.1 + Math.random() * 1.6)), c.vel.map((x, j) => x * (.90 + .085 * Math.random()) + V.right.getComponent(j) * e * (1 + 4 * Math.random())), 1, q ? .16 : .24, q ? .5 : .8, 0, 1.2, q ? .5 : .8); }
    if (me) { fx.sea.bow(k * (q ? .72 : 1), c.spec.half * SCALE, LEAD); this.quake = Math.max(this.quake, .55 * k); } f.drip = q ? 1.5 : .8;
  }
  /** a craft goes up: fire, a wave through the air, bodywork and smoke */
  blow(p, v, f, k = 1) {
    const fx = this.fx, up = f.vis.up; fx.burst(p, v, 12 * k, .16, [1, .70, .40], 1.5); fx.fire(p, v, 7, 5.2 * k, 1.5, .55, 5); fx.fire(p, v, 9, 3.0 * k, 1.05, .8, 13); fx.ring(p, up, v, 16 * k, .34, [1, .50, .18], 1.4, 0, 1); this.flashAt(p, v, 800 * k, .5, [1, .50, .19]); fx.debris(p, v, 26, [...(f.cols || []), [.5, .5, .52], [.06, .06, .07]], 17); fx.sparks(p, up, null, v, 150, 2.4); fx.puff(p, v.map(x => x * .7), 26, 2.6, .8, .85, 12, 1.7); this.shakeAt(p, 1.5);
  }
  /** light thrown on everything around, riding along at v and dying over life */
  flashAt(p, v, I, life, col) { const F = this.lamp; if (F && this.time - F.t < F.life && F.I * (1 - (this.time - F.t) / F.life) > I) return; this.lamp = { p: p.clone(), v: [...v], I, life, t: this.time }; U.uLampC.value.set(...col); }
  shakeAt(p, k) { const d = this.pipe.cam.position.distanceTo(p); this.quake = Math.max(this.quake, k / (1 + (d / 26) ** 2)); }
  event([t, v], c, f) {
    const fx = this.fx, p = f.pos.clone(), V = f.vis, E = f.sE ||= { ch: 0, ram: 0, hit: 0, pad: 0, warn: 0 }, half = o => (f.origin || p).clone().add(new THREE.Vector3(o.pos[0] - c.pos[0], o.pos[1] - c.pos[1], o.pos[2] - c.pos[2]).multiplyScalar(.5)).addScaledVector(V.up, .15);
    if (t === 'pad') { TU.uPadT.value[v] = this.time; E.pad = 1; const w = c.vel.map(x => x * .80); fx.ring(p, V.fwd, w, 6.2, .46, [1, .08, .45], 5); fx.ring(p, V.fwd, c.vel.map(x => x * .9), 3.6, .34, [1, .5, .7], 3.4, .05); for (const x of [-.8, 0, .8]) fx.motes(p.clone().addScaledVector(V.right, x * c.spec.half * SCALE).addScaledVector(V.fwd, .5), c.vel.map(x => x * .93), c.isPlayer ? 14 : 6, [30, 3, 14], 4.5, .26, .022, 6, V.up); if (c.isPlayer) fx.burst(p.clone().addScaledVector(V.fwd, -3.0), c.vel, 2.4, .20, [1, .16, .5], 1.6, V.up); }
    else if (t === 'full') { fx.ring(p, V.up, c.vel, 5.5, .5, [.1, 1, .55], 3); fx.motes(p, c.vel, 30, [4, 30, 16], 5, .6, .02, 0, V.up); }
    else if (t === 'shunt') { const q = p.clone().addScaledVector(V.right, -v * c.spec.half * SCALE * .9), col = c.isPlayer ? [34, 15, 3] : [34, 7, 3]; fx.motes(q, c.vel.map((x, i) => x * .96 - V.right.getComponent(i) * v * 26), 26, col, 6, .32, .026); fx.burst(q, c.vel.map((x, i) => x + V.right.getComponent(i) * v * 12), 1.3, .16, c.isPlayer ? [1, .5, .12] : [1, .2, .08], 2.4, V.up); }
    else if (t === 'spin') { f.spinDir = v; fx.motes(p, c.vel, 36, c.isPlayer ? [8, 24, 34] : [34, 9, 4], 11, .34, .024); }
    else if (t === 'slam') { const o = v.c, q = half(o), w = c.vel.map((x, i) => (x + o.vel[i]) / 2); fx.burst(q, w, 4.4, .24, [1, .74, .42], 4.4, V.up); fx.ring(q, v.spin ? V.up : V.right, w, 4.6, .30, v.counter ? [.4, .85, 1] : [1, .6, .22], 2.6, 0, 1); this.flashAt(q, w, 190, .20, v.counter ? [.4, .8, 1] : [1, .62, .30]); fx.sparks(q, V.right.clone().multiplyScalar(v.side).addScaledVector(V.up, .5), null, c.vel, 80, 1.5); fx.debris(q, c.vel, 5, [[.55, .55, .57], [.08, .08, .09]], 9); this.shakeAt(q, .55); }
    else if (t === 'slammed') { E.hit = 1; const o = v.c; E.hs = o && (o.pos[0] - c.pos[0]) * V.right.x + (o.pos[1] - c.pos[1]) * V.right.y + (o.pos[2] - c.pos[2]) * V.right.z < 0 ? -1 : 1; }
    else if (t === 'ko') { const w = new THREE.Vector3(...c.koV), sd = c.koSide; f.fall = { t: 0, end: c.isPlayer ? .42 : .58, p: f.origin?.clone() || p.clone(), v: w.addScaledVector(V.right, sd * 9 - w.dot(V.right)).addScaledVector(V.up, 14).addScaledVector(V.fwd, 2), a: 0, w: -sd * 13, k: V.fwd.clone().addScaledVector(V.right, .35 * sd).normalize(), x: V.right.clone(), y: V.up.clone(), z: V.fwd.clone().negate() }; fx.burst(p, c.koV, 7, .3, [1, .6, .3], 5); fx.sparks(p, V.up, null, c.koV, 90, 1.8); }
    else if (t === 'wall') { const s = c.hitSide || 1; fx.sparks(p.clone().addScaledVector(V.right, s * 1.5), V.right.clone().multiplyScalar(-s), null, c.vel, Math.min(90, 14 + v * 3), 1.1); if (v > 12) fx.puff(p.addScaledVector(V.right, s * 1.3), c.vel.map(x => x * .6), 4, .8, .4, .6); }
    else if (t === 'bump' && v > 3) fx.sparks(p.addScaledVector(V.right, (c.hitSide || 0) * 1.35), V.up, null, c.vel, Math.min(40, 6 + v * 2), .8); else if (t === 'land') { for (const s of [-1, 1]) fx.sparks(p.clone().addScaledVector(V.up, -.58).addScaledVector(V.right, s * .9), V.up, null, c.vel, Math.round(12 + v * 36), .7); fx.puff(p.addScaledVector(V.up, -.58), c.vel.map(x => x * .5), 7, 1.1, .3 * v, 0, 7); }
    else if (t === 'wreck') this.blow(p, V.fwd.clone().multiplyScalar(50).toArray(), f, .8);
  }
}
