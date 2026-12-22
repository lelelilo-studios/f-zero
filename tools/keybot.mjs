// Estimates how a person fares: keyboard-only on/off inputs, reaction delay, imperfect line, the game's own steering ramp and assist.
import fs from 'fs'; import { Track } from '../src/track.js'; import { Race, DT, KMH } from '../src/sim.js';
const t = new Track(JSON.parse(fs.readFileSync(new URL('../assets/track.json', import.meta.url))));
export function run({ level = 1, seed = 3, ship = 0, delay = .16, look = .42, slide = true, surge = true, assist = .55, laps = 3, skill = .8 }) {
  const r = new Race(t, { level, seed, ship, laps, assist }), P = r.player, q = [], st = { walls: 0, falls: 0, wrecks: 0, kicks: 0 }; let k = { l: 0, r: 0, a: 0, th: 1 }, n = 0, wait = 0, places = [];
  while (!(P.finished && r.craft.some(c => c !== P && c.finished)) && r.time < 260) {
    if (n++ % 4 === 0) { const v = Math.max(30, P.speed), la = 14 + v * look, [x, z] = P.aim(P.s + la, r.line.at(P.s + la) * .62); st.w = (st.w ?? 0) * .6 + P.yawRate * .4; const e = Math.atan2(x, z) - st.w * (delay + .05) * skill - Math.sin(P.slip) * .35 * skill; const kk = t.frame(P.s + v * .55).k, hard = Math.abs(kk) * v > .72;
      q.push([r.time, { l: e < -.035 ? 1 : 0, r: e > .035 ? 1 : 0, a: slide && hard && e * -Math.sign(kk) > -.03 ? -Math.sign(kk) : 0, th: Math.abs(kk) * v > 1.12 ? 0 : 1, br: Math.abs(kk) * v > 1.35 ? 1 : 0, su: surge && Math.abs(kk) < .0015 && P.hull > 52 && r.time > 5 }]); }
    while (q.length && q[0][0] < r.time - delay) k = q.shift()[1];
    if (P.finished) { r.step(DT); continue; } const I = P.in; I.steer = k.r - k.l; I.thrust = r.time < -1.1 ? 0 : k.th; I.brake = k.br && P.grounded ? 1 : 0; I.abR = k.a > 0 ? 1 : 0; I.abL = k.a < 0 ? 1 : 0; I.pitch = P.airTime > .1 && P.airTime < .5 ? 1 : 0; if (k.su && r.time > wait) { I.surge = true; wait = r.time + 4; }
    r.step(DT); for (const [e] of P.ev) { if (e === 'wall') st.walls++; if (e === 'fall') st.falls++; if (e === 'wreck') st.wrecks++; if (e === 'slipkick') st.kicks++; } for (const c of r.craft) c.ev.length = 0; }
  delete st.w; return { place: P.place, time: P.finishTime.toFixed(1), laps: P.laps.map(x => x.toFixed(1)).join(' '), hull: P.hull | 0, ...st, lead: Math.min(...r.craft.filter(c => c !== P).map(c => c.finished ? c.finishTime : 999)).toFixed(1) };
}
if (process.argv[1].endsWith('keybot.mjs')) for (const [n, o] of [['novice', { delay: .30, slide: false, surge: false, look: .40, assist: .92, skill: .45 }], ['casual', { delay: .24, slide: true, surge: false, skill: .6 }], ['decent', { delay: .19 }], ['sharp', { delay: .13 }]]) for (const level of (process.argv[2] ? process.argv[2].split(',').map(Number) : [0, 1, 2])) console.log(n, 'L' + level, JSON.stringify(run({ ...o, level })));
