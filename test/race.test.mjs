import test from 'node:test'; import assert from 'node:assert/strict'; import { Race, DT } from '../src/sim.js'; import { track, race } from './lib.mjs';
test('same seed, same race', () => { const a = race({ level: 1, seed: 3 }, 25), b = race({ level: 1, seed: 3 }, 25); assert.deepEqual(a.craft.map(c => c.pos), b.craft.map(c => c.pos)); });
for (const level of [0, 1, 2]) test(`rivals finish cleanly at level ${level}`, () => {
  let walls = 0, falls = 0; const r = race({ level, seed: 7 + level }, 430, r => { for (const c of r.craft) for (const [e] of c.ev) { if (e === 'wall') walls++; if (e === 'fall') falls++; } });
  assert.ok(r.craft.every(c => c.finished || c.out), 'all finish or are knocked out'); assert.ok(r.craft.filter(c => c.out).length <= 4, 'most of the field survives'); assert.ok(r.craft.every(c => c.pos.every(Number.isFinite))); assert.ok(walls < 1.03 * 3 * track.length / 1000, 'wall contacts ' + walls); /* for the whole field, per kilometre of race */ assert.ok(falls < 4, 'falls ' + falls);
});
test('crossing the line reports a finish for the player', () => { let fin = 0; const r = new Race(track, { laps: 1, solo: true, seed: 2 }); r.autopilot(true); while (r.time < 140) { r.step(DT); for (const [e] of r.player.ev) if (e === 'finish') fin++; r.player.ev.length = 0; } assert.equal(fin, 1); assert.equal(r.player.laps.length, 1); });
