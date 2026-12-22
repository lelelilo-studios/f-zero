import test from 'node:test'; import assert from 'node:assert/strict'; import { SHIPS } from '../src/ships.js'; import { run as fly } from '../tools/keybot.mjs';
test('every craft can be raced by keyboard alone, and difficulty orders sensibly', () => {
  for (let ship = 0; ship < SHIPS.length; ship++) { const r = fly({ level: 0, ship, delay: .13, laps: 1, seed: 3 }); assert.ok(+r.time > 52 && +r.time < 82, SHIPS[ship].name + ' ' + r.time); assert.ok(r.falls < 2); }
  const lead = [0, 1, 2].map(level => +fly({ level, delay: .13, seed: 5, laps: 2 }).lead); assert.ok(lead[0] >= lead[1] - .5 && lead[1] >= lead[2] - .5, String(lead));
});
