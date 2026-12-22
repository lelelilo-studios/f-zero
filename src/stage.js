// Puts a race on screen: owns the fleet's visuals, their light on the deck, and event-driven effects.
import { THREE, U } from './gfx/lib.js';
import { CraftVisual, paletteFor, ORIGIN_Y } from './gfx/craft.js';
import { FX } from './gfx/fx.js';
import { TU } from './gfx/trackmesh.js';
import { LAYER } from './gfx/pipeline.js';
import { DT } from './sim.js';
import { SCALE } from './ships.js';
export class Stage {
  constructor(W) { this.W = W; this.pipe = W.pipe; this.fx = new FX(W.pipe.scene, { motes: W.pipe.q.motes ?? 200 }); this.fleet = []; this.acc = 0; this.time = 0; this.prev = []; this.f = W.track.newFrame(); this.flash = 0; this.onEvent = () => { }; }
  setRace(race) {
    for (const f of this.fleet) { this.pipe.scene.remove(f.root); this.pipe.removeCaster(f.shadow); f.mat.dispose(); } this.race = race; let k = 0; const own = race.player?.spec.id;
    this.fleet = race.craft.map((c, i) => { const p = paletteFor(c.spec, c.isPlayer, c.isPlayer ? 0 : k++); c.num = p.num; const v = new CraftVisual(this.W.ships, c.spec, p.pal, p.num, i * 1.7); this.pipe.scene.add(v.root); this.pipe.addCaster(v.shadow, v.shadow.userData.depthMat); return v; }); this.prev = race.craft.map(c => this.snap(c)); this.acc = 0; this.fx.reset();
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
      f.mat.uniforms.uNear.value = this.nearFade && c !== P ? 1 : 0;
      f.update(c, this.prev[i], al, dt, this.time, cam); const V = f.vis; tr.ride(V.s, V.u, this.f); const [sun, sky] = this.light(V.s), tun = this.W.inside(V.s); f.deck(this.f, V.u, sky, tun * .5, sun, !tr.inGap(V.s) && V.h > -3, V.s - tr.tunnel[0]);
      if (k < 8) { const on = c.dead > 0 ? 0 : 1, h = Math.max(.3, V.h / SCALE); TU.uBlob.value[k].set(this.f.p[0], this.f.p[1], this.f.p[2], on * Math.min(1, 1.5 / (h * h * .8 + .5))); const fl = f.mat.uniforms.uFlame.value; TU.uGlow.value[k].set(fl.r, fl.g, fl.b, on * (.2 + f.thr * 2.4 + (c.surgeT > 0 ? 3.6 : 0)) / (1 + Math.max(0, h - 1.2) * .6)); }
      const ds = 170; if (c.ev.length) { for (const e of c.ev) { this.event(e, c, f); this.onEvent(e, c, f); } c.ev.length = 0; }
      if (c.scrape > .3 && c.speed > 20 && !c.dead) { const s = c.scrapeSide, p = f.pos.clone().addScaledVector(f.vis.right, s * 2.3 * SCALE).addScaledVector(f.vis.fwd, (-1 + Math.random() * 3) * SCALE); const n = f.vis.right.clone().multiplyScalar(-s); fx.sparks(p, n, null, c.vel, Math.min(14, Math.ceil(dt * 420 * Math.min(1, c.speed / 120))), .8); }
      if (c.hull < c.spec.hull * .3 && !c.dead && Math.random() < dt * 30) fx.puff(f.pos.clone().addScaledVector(f.vis.fwd, -1.4).addScaledVector(f.up, .2), c.vel.map(x => x * .55), 1, .6, .35, .9, 2, .6);
      // spray torn off damp deck near the water
      if (k < 4 && c.grounded && c.speed > 90 && c.pos[1] < 27 && Math.random() < dt * 90) { fx.lit = sun; fx.puff(f.pos.clone().addScaledVector(f.vis.fwd, -3.5).addScaledVector(f.vis.up, -.65).addScaledVector(f.vis.right, (Math.random() - .5) * 2.2), c.vel.map(x => x * .62), 1, .30, .05, 0, 3, .5); }
    });
    fx.update(dt, this.time, fleet, R.craft, cam); TU.uPace.value = Math.min(1, fx.camVel.length() / 150); const cs = P ? P.s : 0, [sv] = this.light(cs); this.pipe.sunVis = sv; fx.uMote.value = 1 - this.W.inside(cs) * .7;
  }
  event([t, v], c, f) {
    const fx = this.fx, p = f.pos.clone(), V = f.vis; if (t === 'wall') { const s = c.hitSide || 1; fx.sparks(p.clone().addScaledVector(V.right, s * 1.5), V.right.clone().multiplyScalar(-s), null, c.vel, Math.min(90, 14 + v * 3), 1.1); if (v > 12) fx.puff(p.addScaledVector(V.right, s * 1.3), c.vel.map(x => x * .6), 4, .8, .4, .6); }
    else if (t === 'bump' && v > 3) fx.sparks(p.addScaledVector(V.right, (c.hitSide || 0) * 1.35), V.up, null, c.vel, Math.min(40, 6 + v * 2), .8); else if (t === 'land') { for (const s of [-1, 1]) fx.sparks(p.clone().addScaledVector(V.up, -.58).addScaledVector(V.right, s * .9), V.up, null, c.vel, Math.round(12 + v * 36), .7); fx.puff(p.addScaledVector(V.up, -.58), c.vel.map(x => x * .5), 7, 1.1, .3 * v, 0, 7); }
    else if (t === 'wreck') { fx.sparks(p, V.up, null, V.fwd.clone().multiplyScalar(60).toArray(), 160, 2.2); fx.puff(p, V.fwd.clone().multiplyScalar(40).toArray(), 26, 2.2, .8, .85, 14, 1.5); }
  }
}
