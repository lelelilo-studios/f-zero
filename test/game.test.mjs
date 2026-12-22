import test from 'node:test'; import assert from 'node:assert/strict'; import fs from 'node:fs';
import { Track } from '../src/track.js'; import { Race, Craft, DT } from '../src/sim.js'; import { SHIPS } from '../src/ships.js'; import { decode, inflate, unpack } from '../src/meshpack.js'; import { run as fly } from '../tools/keybot.mjs';
const read = f => fs.readFileSync(new URL('../' + f, import.meta.url)), track = new Track(JSON.parse(read('assets/track.json')));
const race = (o, secs, each) => { const r = new Race(track, o); r.autopilot(true); while (r.time < secs) { r.step(DT); each?.(r); for (const c of r.craft) c.ev.length = 0; } return r; };

test('track is a closed loop with unit frames everywhere', () => {
  const a = track.frame(0), b = track.frame(track.length - .01); assert.ok(Math.hypot(...a.p.map((x, i) => x - b.p[i])) < .1);
  for (let s = 0; s < track.length; s += 7) { const f = track.frame(s); for (const v of [f.t, f.r, f.u]) assert.ok(Math.abs(Math.hypot(...v) - 1) < 2e-3, 's=' + s); assert.ok(Math.abs(f.t.reduce((q, x, i) => q + x * f.u[i], 0)) < 5e-3, 's=' + s); assert.ok(f.hw > 10); }
});
test('project() inverts surface()', () => { for (let s = 5; s < track.length; s += 211) for (const u of [-9, 0, 9]) { if (track.inGap(s)) continue; const f = track.surface(s, u), q = track.project(...f.p, s + 4); assert.ok(Math.abs(q.s - s) < .5 && Math.abs(q.u - u) < .5, `s=${s} u=${u} -> ${q.s} ${q.u}`); } });
/** put a lone craft on the road at (s,u) doing v, drive it with steer(t), and report everything that went wrong before `to` */
const drive = (s, u, v, to, steer, o = {}) => {
  const r = new Race(track, { solo: true, ship: o.ship || 0, assist: o.assist ?? .55 }), P = r.player; r.time = 1; r.state = 'race'; P.reset(track.wrap(s), u); for (let i = 0; i < 3; i++) P.vel[i] = P.fwd[i] * v; P.lap = 1; let air = 0, bad = 0, lo = 9, hi = 0, T = 0, tilt = 0;
  while (track.delta(P.s, to) < 0 && T < 14) { P.in.thrust = 1; P.in.steer = steer(T); if (o.surge && T > .3 && T < .4) P.in.surge = true; r.step(DT); T += DT; if (!P.grounded) air++; lo = Math.min(lo, P.h); hi = Math.max(hi, P.h); const n = track.ride(P.s, P.u).u; tilt = Math.max(tilt, Math.acos(Math.min(1, n.reduce((q, x, i) => q + x * P.up[i], 0)))); for (const [e] of P.ev) if (e === 'fall') bad++; P.ev.length = 0; if (P.dead > 0) break; }
  return { air, bad, lo, hi, tilt, P };
};
test('a craft stays on the corkscrew in any lane, at any speed, whatever the driver does', () => {
  const [a, b] = track.corkscrew; for (let ship = 0; ship < SHIPS.length; ship++) for (const u of [-13, -7, 0, 7, 13]) for (const v of [60, 168, 235]) for (const [k, st] of [() => 0, t => Math.sin(t * 2.4), t => -Math.sin(t * 5), () => 1, () => -1].entries()) for (const assist of [0, .55]) {
    const d = drive(a - 60, u, v, b + 60, st, { ship, assist, surge: k & 1 }); assert.ok(!d.air && !d.bad && d.lo > .3 && d.hi < 1.5 && d.tilt < .01, JSON.stringify({ ship, u, v, k, assist, ...d, P: 0 }));
  }
});
test('hands off in the corkscrew holds the lane', () => { const [a, b] = track.corkscrew; for (const u of [-12, -5, 5, 12]) { const { P } = drive(a, u, 168, b, () => 0); assert.ok(Math.abs(P.u - u) < 1.5, u + ' -> ' + P.u.toFixed(2)); } });
test('nothing but the leap throws a craft off the road', () => { for (let s = 0; s < track.length; s += 173) for (const u of [-11, 0, 11]) { const g = track.delta(track.gap[0], s); if (g > -190 && g < 330) continue; const d = drive(s, u, 235, s + 280, () => 0); assert.equal(d.air + d.bad, 0, `s=${s} u=${u}`); } });
test('steering builds along an S-curve in about a quarter of a second and never overshoots', () => {
  const r = new Race(track, { solo: true, assist: 0 }), P = r.player; r.time = 1; r.state = 'race'; P.reset(6500, 0); P.lap = 1; P.in.steer = 1; let t90 = 0, first = 0, big = 0, last = 0, max = 0; for (let i = 0; i < 120; i++) { P.in.steer = 1; r.step(DT); const d = P.steer - last; last = P.steer; if (!i) first = d; big = Math.max(big, d); max = Math.max(max, P.steer); if (!t90 && P.steer > .9) t90 = i * DT; }
  assert.ok(t90 > .1 && t90 < .3, 't90 ' + t90); assert.ok(max <= 1.0001); assert.ok(first < big * .45, 'eases in');
});
test('boosts are a shove, never a step: no single tick changes speed by more than a few m/s off contact', () => {
  for (const ship of [0, 3]) { const r = new Race(track, { solo: true, ship, seed: 2 }), P = r.player; r.autopilot(true); let v = 0, top = 0, at = 0, boosts = 0; const along = c => c.vel[0] * c.fwd[0] + c.vel[1] * c.fwd[1] + c.vel[2] * c.fwd[2]; while (r.time < 45) { r.step(DT); if (P.ev.some(([e]) => e === 'pad' || e === 'surge' || e === 'slipkick' || e === 'clean')) boosts++; P.ev.length = 0; if (r.time > .5 && P.grounded && P.hit < .01 && P.airTime === 0) { const d = Math.abs(along(P) - v); if (v && d > top) { top = d; at = P.s; } } v = P.grounded ? along(P) : 0; }
    assert.ok(boosts > 4, 'saw boosts: ' + boosts); assert.ok(top < 6, `ship ${ship}: ${top.toFixed(1)} m/s in one tick at s=${at.toFixed(0)}`); }
});
test('same seed, same race', () => { const a = race({ level: 1, seed: 3 }, 25), b = race({ level: 1, seed: 3 }, 25); assert.deepEqual(a.craft.map(c => c.pos), b.craft.map(c => c.pos)); });
for (const level of [0, 1, 2]) test(`rivals finish cleanly at level ${level}`, () => {
  let walls = 0, falls = 0; const r = race({ level, seed: 7 + level }, 175, r => { for (const c of r.craft) for (const [e] of c.ev) { if (e === 'wall') walls++; if (e === 'fall') falls++; } });
  assert.ok(r.craft.every(c => c.finished), 'all finish'); assert.ok(r.craft.every(c => c.pos.every(Number.isFinite))); assert.ok(walls < 40, 'wall contacts ' + walls); assert.ok(falls < 4, 'falls ' + falls);
});
test('crossing the line reports a finish for the player', () => { let fin = 0; const r = new Race(track, { laps: 1, solo: true, seed: 2 }); r.autopilot(true); while (r.time < 60) { r.step(DT); for (const [e] of r.player.ev) if (e === 'finish') fin++; r.player.ev.length = 0; } assert.equal(fin, 1); assert.equal(r.player.laps.length, 1); });
test('the shell still treats that finish as the player\'s own once the autopilot takes over', () => { const g = String(read('src/game.js')); assert.match(g, /c === this\.race\.player && \(!this\.race\.auto \|\| c\.finished\)/); });
test('every craft can be raced by keyboard alone, and difficulty orders sensibly', () => {
  for (let ship = 0; ship < SHIPS.length; ship++) { const r = fly({ level: 0, ship, delay: .13, laps: 1, seed: 3 }); assert.ok(+r.time > 38 && +r.time < 62, SHIPS[ship].name + ' ' + r.time); assert.ok(r.falls < 2); }
  const lead = [0, 1, 2].map(level => +fly({ level, delay: .13, seed: 5, laps: 2 }).lead); assert.ok(lead[0] >= lead[1] - .5 && lead[1] >= lead[2] - .5, String(lead));
});
test('cliff meshes wind outwards (they were once inside-out)', async () => {
  const meta = JSON.parse(read('assets/cliffs.json')), buf = unpack(JSON.parse(read('assets/cliffs.mesh.json')));
  for (const m of [...meta.near.map(l => l[2]), ...meta.isles.map(l => l[1])]) { const d = decode(m, await inflate(buf, m.off, m.len)), n = d.pos.length / m.nv, P = i => [0, 1, 2].map(k => d.pos[i * n + k] / 65535 * (m.hi[k] - m.lo[k]) - (m.hi[k] - m.lo[k]) / 2); let v = 0; const I = d.idx ?? d.index; for (let i = 0; i < I.length; i += 3) { const [a, q, c] = [P(I[i]), P(I[i + 1]), P(I[i + 2])]; v += a[0] * (q[1] * c[2] - q[2] * c[1]) - a[1] * (q[0] * c[2] - q[2] * c[0]) + a[2] * (q[0] * c[1] - q[1] * c[0]); } assert.ok(v > 0, m.name); }
});
test('every asset the game asks for exists', () => { const src = ['world.js', 'audio.js', 'main.js'].map(f => String(read('src/' + f))).join('') + read('style.css') + read('index.html'); for (const [, f] of src.matchAll(/['"(`](?:\.\/)?((?:assets|vendor)\/[\w./-]+\.\w+)/g)) assert.ok(fs.existsSync(new URL('../' + f, import.meta.url)), f); });
