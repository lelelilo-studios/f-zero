import test from 'node:test'; import assert from 'node:assert/strict'; import { SHIPS } from '../src/ships.js'; import { run as fly } from '../tools/keybot.mjs';
test('every craft can be raced by keyboard alone, and difficulty orders sensibly', () => {
  for (let ship = 0; ship < SHIPS.length; ship++) { const r = fly({ level: 0, ship, delay: .13, laps: 1, seed: 3 }); assert.ok(+r.time > 100 && +r.time < 145, SHIPS[ship].name + ' ' + r.time); assert.ok(r.falls < 2); }
  // rivals pace themselves against the player, so difficulty shows in how far ahead of the best of them the player gets, not in lap times
  const lead = [0, 1, 2].map(level => [3, 5].reduce((q, seed) => { const r = fly({ level, delay: .13, seed, laps: 2 }); return q + (r.lead - r.time) / 2; }, 0)); assert.ok(lead[0] > lead[1] - .6 && lead[1] > lead[2] - .6 && lead[0] > lead[2] + 1, String(lead));
});
