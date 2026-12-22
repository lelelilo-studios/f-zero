// what every test file needs: the track, a race on autopilot, and a lone craft to throw at the road
import fs from 'node:fs'; import { Track } from '../src/track.js'; import { Race, DT } from '../src/sim.js';
export const read = f => fs.readFileSync(new URL('../' + f, import.meta.url)), track = new Track(JSON.parse(read('assets/track.json')));
export const race = (o, secs, each) => { const r = new Race(track, o); r.autopilot(true); while (r.time < secs) { r.step(DT); each?.(r); for (const c of r.craft) c.ev.length = 0; } return r; };
/** put a lone craft on the road at (s,u) doing v, drive it with steer(t), and report everything that went wrong before `to` */
export const drive = (s, u, v, to, steer, o = {}) => {
  const r = new Race(track, { solo: true, ship: o.ship || 0, assist: o.assist ?? .55 }), P = r.player; r.time = 1; r.state = 'race'; P.reset(track.wrap(s), u); for (let i = 0; i < 3; i++) P.vel[i] = P.fwd[i] * v; P.lap = 1; let air = 0, bad = 0, lo = 9, hi = 0, T = 0, tilt = 0;
  while (track.delta(P.s, to) < 0 && T < 16) { P.in.thrust = 1; P.in.steer = steer(T); if (o.surge && T > .3 && T < .4) P.in.surge = true; r.step(DT); T += DT; if (!P.grounded) air++; lo = Math.min(lo, P.h); hi = Math.max(hi, P.h); const n = track.ride(P.s, P.u).u; tilt = Math.max(tilt, Math.acos(Math.min(1, n.reduce((q, x, i) => q + x * P.up[i], 0)))); for (const [e] of P.ev) if (e === 'fall') bad++; P.ev.length = 0; if (P.dead > 0) break; }
  return { air, bad, lo, hi, tilt, P };
};
