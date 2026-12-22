import test from 'node:test'; import assert from 'node:assert/strict'; import { Race, DT } from '../src/sim.js'; import { SHIPS } from '../src/ships.js'; import { track, drive } from './lib.mjs';
test('a craft stays on the corkscrew in any lane, at any speed, whatever the driver does', () => {
  const [a, b] = track.corkscrew; for (let ship = 0; ship < SHIPS.length; ship++) for (const u of [-13, -7, 0, 7, 13]) for (const v of [60, 168, 235]) for (const [k, st] of [() => 0, t => Math.sin(t * 2.4), t => -Math.sin(t * 5), () => 1, () => -1].entries()) for (const assist of [0, .55]) {
    const d = drive(a - 60, u, v, b + 60, st, { ship, assist, surge: k & 1 }); assert.ok(!d.air && !d.bad && d.lo > .3 && d.hi < 1.5 && d.tilt < .01, JSON.stringify({ ship, u, v, k, assist, ...d, P: 0 }));
  }
});
test('hands off in the corkscrew holds the lane', () => { const [a, b] = track.corkscrew; for (const u of [-12, -5, 5, 12]) { const { P } = drive(a, u, 168, b, () => 0); assert.ok(Math.abs(P.u - u) < 1.5, u + ' -> ' + P.u.toFixed(2)); } });
test('nothing but the leap throws a craft off the road', () => { for (let s = 0; s < track.length; s += 173) for (const u of [-11, 0, 11]) { const g = track.delta(track.gap[0], s); if (g > -190 && g < 330) continue; const d = drive(s, u, 235, s + 280, () => 0); assert.equal(d.air + d.bad, 0, `s=${s} u=${u}`); } });
test('steering builds along an S-curve in about a quarter of a second and never overshoots', () => {
  const r = new Race(track, { solo: true, assist: 0 }), P = r.player; r.time = 1; r.state = 'race'; P.reset(track.loop[1] + 663, 0); P.lap = 1; P.in.steer = 1; let t90 = 0, first = 0, big = 0, last = 0, max = 0; for (let i = 0; i < 120; i++) { P.in.steer = 1; r.step(DT); const d = P.steer - last; last = P.steer; if (!i) first = d; big = Math.max(big, d); max = Math.max(max, P.steer); if (!t90 && P.steer > .9) t90 = i * DT; }
  assert.ok(t90 > .1 && t90 < .3, 't90 ' + t90); assert.ok(max <= 1.0001); assert.ok(first < big * .45, 'eases in');
});
test('boosts are a shove, never a step: no single tick changes speed by more than a few m/s off contact', () => {
  for (const ship of [0, 3]) { const r = new Race(track, { solo: true, ship, seed: 2 }), P = r.player; r.autopilot(true); let v = 0, top = 0, at = 0, boosts = 0; const along = c => c.vel[0] * c.fwd[0] + c.vel[1] * c.fwd[1] + c.vel[2] * c.fwd[2]; while (r.time < 45) { r.step(DT); if (P.ev.some(([e]) => e === 'pad' || e === 'surge' || e === 'slipkick' || e === 'clean')) boosts++; P.ev.length = 0; if (r.time > .5 && P.grounded && P.hit < .01 && P.airTime === 0) { const d = Math.abs(along(P) - v); if (v && d > top) { top = d; at = P.s; } } v = P.grounded ? along(P) : 0; }
    assert.ok(boosts > 4, 'saw boosts: ' + boosts); assert.ok(top < 6, `ship ${ship}: ${top.toFixed(1)} m/s in one tick at s=${at.toFixed(0)}`); }
});
