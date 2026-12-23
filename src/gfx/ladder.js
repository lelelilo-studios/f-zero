// What carries the Skyway. For the first few hundred metres a trestle of splayed towers standing in the sea, with the launch coils round the road; above that nothing
// could reach, so the road floats: every hundred metres a rib with a lifter on either side, burning quietly downwards. At the very top a ring station with the road
// running through its eye, held in place by one long cable that goes all the way down to the water.
import { THREE } from './lib.js';
const v = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), lerp = (a, b, t) => a + (b - a) * t, P2 = Math.PI * 2;
export function buildLadder({ K, F, col, M, LC, track, foam, under }) {
  const Q = track.sky, { a, b, top } = Q, W = col(M.WHITE), S = col(M.STEEL), C = col(M.CONC); let k = K(), cnt = 0; const next = n => { if (++cnt % n === 0) k = K(); };
  const lamp = (c, p) => col(M.LAMP, c, 1, p), yAt = s => track.frame(s).p[1];
  /** a hoop round the road: centre h above it, radius r, from angle q0 to q1 (0 is to the right, a quarter turn is up) */
  const hoop = (f, h, r, sec, m, q0 = 0, q1 = P2, n = 64) => { const o = f.at(0, h), rg = []; for (let i = 0; i <= n; i++) { const q = lerp(q0, q1, i / n), c = Math.cos(q), s = Math.sin(q); rg.push(sec.map(([d, l]) => v().copy(o).addScaledVector(f.r, c * (r + d)).addScaledVector(f.u, s * (r + d)).addScaledVector(f.t, l))); } k.sweep(rg, m, { cap: q1 - q0 < 6.2 }); };
  // ---- the trestle
  let s1 = a; while (yAt(s1) < 440) s1 += 4;
  for (let s = a + 96; s < s1; s += 84) {
    k = K(); const f = F(s), r = v(f.r.x, 0, f.r.z).normalize(), t = v(-r.z, 0, r.x), y = f.at(0, -4).y, hw = f.hw, sp = 33 + y * .085, foot = e => v(f.p.x, -8, f.p.z).addScaledVector(r, e * sp), head = e => f.at(e * (hw + 4.5), -2.6), at = (e, q) => v().lerpVectors(head(e), foot(e), q), wd = lerp(1.0, 1.9, Math.min(1, y / 420));
    k.beam(f.at(-hw - 6, -4.0), f.at(hw + 6, -4.0), 3.4, 2.6, W, { up: f.u, ch: .25 });
    for (const e of [-1, 1]) { const sec = q => { const o = at(e, q), w = lerp(1.0, 2.0, q) * wd, d = lerp(1.5, 3.3, q) * wd; return Array.from({ length: 14 }, (_, j) => { const an = j / 14 * P2, c = Math.cos(an), z = Math.sin(an), g = (c ** 4 + z ** 4) ** -.25; return v().copy(o).addScaledVector(r, c * g * w).addScaledVector(t, z * g * d); }); }; k.sweep([0, .15, .35, .6, .8, 1].map(sec), W, { smooth: true });
      const wl = at(e, y / (y + 8)); k.box(v(wl.x, -1, wl.z), v().copy(r).multiplyScalar(9 * wd), v(0, 7, 0), v().copy(t).multiplyScalar(13 * wd), C, .12); foam.push([wl.x, wl.z, 7, 1.2]); for (let h = 60; h < y - 20; h += 90) { const p = at(e, 1 - (h + 8) / (y + 8)); k.box(p.addScaledVector(r, e * 2.1 * wd), v(1.3, 0, 0), v(0, 1.3, 0), v(0, 0, 1.3), lamp(LC.RED, 1)); } }
    const n = Math.max(1, Math.round(y / 74)); for (let i = 1; i <= n; i++) { const q0 = (i - 1) / n * .96, q1 = i / n * .96; if (q1 * y > y - 34 && y < 60) continue; k.beam(at(-1, q1), at(1, q1), 1.5 * wd, 2.1 * wd, W, { ch: .2 }); if (i > 1 || y > 90) for (const e of [-1, 1]) k.beam(at(e, Math.max(q0, .03)), at(-e, q1), .7 * wd, .9 * wd, S); }
  }
  // ---- the launch coils: heavy horseshoes open at the bottom, closer together the faster one goes
  { let ds = 74; for (let s = a + 170; s < Q.turn0 + 260; s += ds, ds = Math.max(46, ds * .955)) { const f = F(s), R = f.hw + 5.2; k = K(); hoop(f, 1.5, R, [[-.9, -1.5], [-.9, 1.5], [.4, 2.3], [1.5, 1.6], [1.5, -1.6], [.4, -2.3]], W, -.32, Math.PI + .32, 40); hoop(f, 1.5, R - .95, [[-.05, -.5], [-.05, .5], [.03, .5], [.03, -.5]], lamp(LC.CYAN, .42), -.25, Math.PI + .25, 40); for (const l of [-1.0, 1.0]) hoop(f, 1.5, R + .9, [[-.5, -.5], [-.5, .5], [1.1, .4], [1.1, -.4]], S, .35 + l * .0, Math.PI - .35, 28);
      for (const e of [-1, 1]) { k.beam(f.at(e * (f.hw + 1.4), -2.6), f.at(e * R * .955, -.4), 2.4, 1.8, W, { up: f.t, ch: .3 }); k.lathe(f.at(e * (R + 1.6), .6), [[.2, -4.2], [1.3, -3.8], [1.5, -2.6], [1.5, 2.6], [1.3, 3.8], [.2, 4.2]], S, 14, [f.r, f.t, f.u]); } } }
  // ---- ribs and lifters, all the way round and down to the sea
  for (let s = s1 - 30, i = 0; s < Q.pull + 180; s += 104, i++) {
    if (Math.abs(s - top) < 100) continue; if (i % 5 === 0) k = K(); const f = F(s), hw = f.hw;
    k.beam(f.at(-hw - 1.6, -3.7), f.at(hw + 1.6, -3.7), 2.6, 1.7, W, { up: f.u, ch: .25 });
    for (const e of [-1, 1]) {
      const rg = [[1.0, -4.2, 1.35, .6], [3.1, -2.2, 1.25, .6], [4.0, 1.4, 1.05, .5], [3.7, 5.2, .75, .36], [2.6, 8.6, .32, .16]].map(([x, h, w, t]) => [[-w, -t], [w, -t], [w * .7, t], [-w * .7, t]].map(([l, q]) => f.at(e * (hw + x - q), h, l))); k.sweep(rg, W, { smooth: false }); k.beam(f.at(e * (hw + 3.30), 1.2), f.at(e * (hw + 2.35), 8.3), .34, .16, lamp(LC.WHITE, .10), { up: f.t });
      // the lifter: a slim pod slung out on an arm, its mouth turned to the road's own down
      const o = f.at(e * (hw + 8.6), -4.6), ax = [f.r, f.u, f.t]; k.beam(f.at(e * (hw + .8), -3.6), f.at(e * (hw + 7.4), -4.2), 1.1, .8, S, { up: f.u, s1: .8 }); k.lathe(o, [[.05, 3.4], [1.0, 3.1], [1.75, 2.0], [2.0, .4], [2.0, -1.6], [1.7, -2.9], [1.5, -3.0], [1.45, -2.2]], W, 18, ax); k.lathe(o, [[2.03, -.9], [2.08, -.6], [2.03, -.3]], col(M.ORANGE), 18, ax); k.lathe(o, [[1.45, -2.3], [.05, -2.1]], lamp(LC.CYAN, .9), 18, ax);
    }
  }
  // ---- rings to fall through
  for (let s = Q.over1 + 120, i = 0; s < Q.pull - 100; s += 330, i++) { const f = F(s), R = 31; k = K(); hoop(f, 4, R, [[-.6, -.9], [-.6, .9], [.7, .6], [.7, -.6]], W); hoop(f, 4, R - .66, [[-.06, -.2], [-.06, .2], [.02, .2], [.02, -.2]], lamp(i & 1 ? LC.AMBER : LC.WHITE, .55)); for (const e of [-1, 1]) k.beam(f.at(e * f.hw * .9, -3), f.at(e * Math.sqrt((R - .5) ** 2 - 49), -3), 1.3, 1.0, W, { up: f.t }); }
  // ---- the ring at the top
  { const f = F(top), RR = 60, c = f.at(0, 7), at = (q, r, l = 0) => v().copy(c).addScaledVector(f.r, Math.cos(q) * r).addScaledVector(f.u, Math.sin(q) * r).addScaledVector(f.t, l), N = 96, P = Math.PI; k = K();
    const torus = (r, sec, m, l0 = 0, q0 = 0, q1 = 2 * P, n = N) => { const g = []; for (let i = 0; i <= n; i++) { const q = lerp(q0, q1, i / n); g.push(sec.map(([d, l]) => at(q, r + d, l + l0))); } k.sweep(g, m, { cap: q1 - q0 < 6.2 }); };
    torus(RR, [[-3.4, -4.6], [-4.4, -3], [-4.4, 3], [-3.4, 4.6], [3.2, 4.6], [4.4, 3], [4.4, -3], [3.2, -4.6]], W); for (const l of [-5.6, 5.6]) torus(RR, [[-2, -.5], [-2, .5], [2, .5], [2, -.5]], S, l); torus(RR - 4.46, [[-.05, -.55], [-.05, .55], [.05, .55], [.05, -.55]], lamp(LC.WHITE, .55)); for (const l of [-2.2, 2.2]) torus(RR - 4.46, [[-.05, -.16], [-.05, .16], [.05, .16], [.05, -.16]], lamp(LC.TEAL, .5), l);
    for (let i = 0; i < 64; i++) { const q = (i + .5) / 64 * 2 * P; if (i % 8 === 0) continue; for (const l of [-4.66, 4.66]) k.box(at(q, RR + .4, l), v().copy(at(q, 1)).sub(c).multiplyScalar(1.0), v().copy(at(q + P / 2, 1)).sub(c).multiplyScalar(2.1), v().copy(f.t).multiplyScalar(.1), lamp(i * 7 % 5 ? LC.WARM : LC.WHITE, i * 13 % 4 ? .10 : .02)); }
    k = K(); for (let i = 0; i < 8; i++) { const q = (i + .5) / 8 * 2 * P, o = at(q, RR + 7.6), out = v().copy(at(q, 1)).sub(c), sd = v().crossVectors(out, f.t); k.lathe(o, [[.4, -17], [2.6, -16.4], [4.3, -14], [4.6, -13], [4.6, -4], [4.9, -3.8], [4.9, 3.8], [4.6, 4], [4.6, 13], [4.3, 14], [2.6, 16.4], [.4, 17]], W, 20, [out, f.t, sd]); for (const l of [-9, 9]) k.lathe(v().copy(o).addScaledVector(f.t, l), [[4.66, -.5], [4.72, 0], [4.66, .5]], col(M.ORANGE), 20, [out, f.t, sd]); }
    // wings: cells as dark as water, with gold in the seams
    for (const e of [-1, 1]) for (const l of [-30, 30]) { k = K(); const o = at(e > 0 ? 0 : P, RR + 10, 0), x = v().copy(f.r).multiplyScalar(e), A = (p, q, h = 0) => v().copy(o).addScaledVector(x, p).addScaledVector(f.t, q + l).addScaledVector(f.u, h); k.beam(A(-6, -l), A(4, 0), 1.2, 1.2, S); k.beam(A(2, 0), A(128, 0), .9, .9, W); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) { const p0 = 7 + i * 20, y0 = s * 1.4, y1 = s * 15.5; k.quad(A(p0, y0), A(p0 + 18.8, y0), A(p0 + 18.8, y1), A(p0, y1), [16 / 255, 0, 1, 0], [0, 0, 18.8, 0, 18.8, 14.1, 0, 14.1]); k.beam(A(p0 - .3, 0), A(p0 - .3, y1), .22, .3, S); } }
    for (const e of [-1, 1]) for (const q of [-.33, .33]) k.beam(at(-P / 2 + e * .95 + q * .2, RR - 3.5, q * 9), f.at(e * f.hw * .8, -3.6, q * 30), 1.3, 1.3, W, { ch: .2 });
    // the hub under it, where the cable is made fast, and the cable
    { const o = at(-P / 2, RR + 9), ax = [f.r, f.u, f.t]; k = K(); k.lathe(o, [[.1, 9], [5, 8.4], [8.2, 5], [9, 0], [8.4, -5], [5.6, -11], [2.6, -20], [1.4, -34], [.1, -34.4]], W, 28, ax); k.lathe(o, [[9.05, -.6], [9.12, 0], [9.05, .6]], lamp(LC.WARM, .5), 28, ax); const foot = [o.x, o.z], pts = []; for (let y = o.y - 30; y > 5; y = y > 300 ? y - 260 : y - 60) pts.push(v(foot[0], y, foot[1])); pts.push(v(foot[0], 5, foot[1])); k = K(); k.tube(pts, .9, S, 8);
      k = K(); k.lathe(v(foot[0], -9, foot[1]), [[24, 0], [24, 9.5], [22.5, 10.6], [15, 11.2], [12, 17], [5, 26], [2.2, 42], [1.2, 60]], C, 36); for (let i = 0; i < 12; i++) { const q = i / 12 * P2; k.box(v(foot[0] + Math.cos(q) * 23.9, 1.1, foot[1] + Math.sin(q) * 23.9), v(-Math.sin(q) * 1.4, 0, Math.cos(q) * 1.4), v(0, 2.6, 0), v(Math.cos(q), 0, Math.sin(q)), S); } foam.push([foot[0], foot[1], 24, 1.2]); }
    // slimmer hoops before and after it, closing in on the big one
    for (const [ds, r] of [[-320, 25], [-240, 27], [-160, 31], [-80, 37], [80, 37], [160, 31], [240, 27], [320, 25]]) { const g = F(top + ds); k = K(); hoop(g, 4, r, [[-.5, -.8], [-.5, .8], [.6, .5], [.6, -.5]], W); hoop(g, 4, r, [[-.54, -.14], [-.54, .14], [-.60, .14], [-.60, -.14]], lamp(LC.WHITE, .6)); for (const e of [-1, 1]) k.beam(g.at(e * g.hw * .9, -3), g.at(e * Math.sqrt(Math.max(1, (r - .5) ** 2 - 49)), -3), 1.2, 1, W, { up: g.t }); } }
}
