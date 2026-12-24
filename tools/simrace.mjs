// headless race: node tools/simrace.mjs [level] [seed] [ship]
import fs from 'fs'; import { Track } from '../src/track.js'; import { Race, DT, KMH } from '../src/sim.js';
const RIFT = process.argv.includes('rift'), t = new Track(JSON.parse(fs.readFileSync(new URL(RIFT ? '../assets/ochra/track.json' : '../assets/track.json', import.meta.url))));
const [lv = 1, seed = 7, ship = 0] = process.argv.slice(2).filter(a => a !== 'rift').map(Number);
const r = new Race(t, { level: lv, seed, ship }); r.autopilot(true);
const ev = {}, sec = {}; let vmax = 0, T0 = performance.now(), prev = null, nan = false;
while (r.time < 260 && !r.craft.every(c => c.finished)) { r.step(DT); for (const c of r.craft) { for (const [e, v] of c.ev) { ev[e] = (ev[e] || 0) + 1; if (e === 'wall' || e === 'fall' || e === 'wreck') { const k = e + ':' + t.sectionAt(c.s); sec[k] = (sec[k] || 0) + 1; } } c.ev.length = 0; if (!(c.speed >= 0)) nan = true; }
  vmax = Math.max(vmax, r.player.speed); if (r.player.lap === 2) { const s = t.sectionAt(r.player.s); (prev ??= {})[s] ??= [1e9, 0]; prev[s][0] = Math.min(prev[s][0], r.player.speed); prev[s][1] = Math.max(prev[s][1], r.player.speed); } }
console.log('wall', ((performance.now() - T0) / 1000).toFixed(1) + 's', 'nan', nan, 'vmax km/h', (vmax * KMH).toFixed(0));
for (const c of r.order) console.log(c.place, c.name.padEnd(18), c.spec.id.padEnd(9), c.finishTime.toFixed(2), c.laps.map(x => x.toFixed(2)).join(' '), 'hull', c.hull.toFixed(0));
console.log(ev, sec); console.log('player lap2 min/max km/h', Object.entries(prev || {}).map(([k, v]) => k + ' ' + (v[0] * KMH | 0) + '-' + (v[1] * KMH | 0)).join(', '));
