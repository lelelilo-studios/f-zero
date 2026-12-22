import test from 'node:test'; import assert from 'node:assert/strict'; import fs from 'node:fs';
import { Track } from '../src/track.js'; import { Race, Craft, DT } from '../src/sim.js'; import { SHIPS } from '../src/ships.js'; import { decode, inflate } from '../src/meshpack.js'; import { run as fly } from '../tools/keybot.mjs';
const read = f => fs.readFileSync(new URL('../' + f, import.meta.url)), track = new Track(JSON.parse(read('assets/track.json')));
const race = (o, secs, each) => { const r = new Race(track, o); r.autopilot(true); while (r.time < secs) { r.step(DT); each?.(r); for (const c of r.craft) c.ev.length = 0; } return r; };

test('track is a closed loop with unit frames everywhere', () => {
  const a = track.frame(0), b = track.frame(track.length - .01); assert.ok(Math.hypot(...a.p.map((x, i) => x - b.p[i])) < .1);
  for (let s = 0; s < track.length; s += 7) { const f = track.frame(s); for (const v of [f.t, f.r, f.u]) assert.ok(Math.abs(Math.hypot(...v) - 1) < 2e-3, 's=' + s); assert.ok(Math.abs(f.t.reduce((q, x, i) => q + x * f.u[i], 0)) < 5e-3, 's=' + s); assert.ok(f.hw > 10); }
});
test('project() inverts surface()', () => { for (let s = 5; s < track.length; s += 211) for (const u of [-9, 0, 9]) { if (track.inGap(s)) continue; const f = track.surface(s, u), q = track.project(...f.p, s + 4); assert.ok(Math.abs(q.s - s) < .5 && Math.abs(q.u - u) < .5, `s=${s} u=${u} -> ${q.s} ${q.u}`); } });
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
  const meta = JSON.parse(read('assets/cliffs.json')), b = read('assets/cliffs.bin'), buf = b.buffer.slice(b.byteOffset, b.byteOffset + b.length);
  for (const m of [...meta.near.map(l => l[2]), ...meta.isles.map(l => l[1])]) { const d = decode(m, await inflate(buf, m.off, m.len)), n = d.pos.length / m.nv, P = i => [0, 1, 2].map(k => d.pos[i * n + k] / 65535 * (m.hi[k] - m.lo[k]) - (m.hi[k] - m.lo[k]) / 2); let v = 0; const I = d.idx ?? d.index; for (let i = 0; i < I.length; i += 3) { const [a, q, c] = [P(I[i]), P(I[i + 1]), P(I[i + 2])]; v += a[0] * (q[1] * c[2] - q[2] * c[1]) - a[1] * (q[0] * c[2] - q[2] * c[0]) + a[2] * (q[0] * c[1] - q[1] * c[0]); } assert.ok(v > 0, m.name); }
});
test('every asset the game asks for exists', () => { const src = ['world.js', 'audio.js', 'main.js'].map(f => String(read('src/' + f))).join('') + read('style.css') + read('index.html'); for (const [, f] of src.matchAll(/['"(`](?:\.\/)?((?:assets|vendor)\/[\w./-]+\.\w+)/g)) assert.ok(fs.existsSync(new URL('../' + f, import.meta.url)), f); });
