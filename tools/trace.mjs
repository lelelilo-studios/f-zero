// Writes down races flown by the JavaScript sim, number by number, so that the Rust one (crates/sim) can be held against them.
//   node tools/trace.mjs DIR [name]     whole traces, then: SIM_TRACES=DIR cargo test --release -p sim --test parity -- --nocapture
//   node tools/trace.mjs golden         only a hash every five seconds, into crates/sim/tests/golden.json, which `cargo test` always checks
// The player is flown by Driver, which has a twin in crates/sim/tests/common/mod.rs. Whatever is changed in one must be changed in the other.
import fs from 'node:fs'; import { Track } from '../src/track.js'; import { Race, DT, racingLine, speedProfile, rng } from '../src/sim.js'; import { SHIPS } from '../src/ships.js'; import { ChaseCam, CineCam } from '../src/camera.js'; import { THREE } from '../src/gfx/lib.js'; import { decode, inflate } from '../src/meshpack.js';
const ROOT = new URL('../', import.meta.url), J = f => JSON.parse(fs.readFileSync(new URL(f, ROOT))), clamp = (x, a, b) => x < a ? a : x > b ? b : x;
const tracks = { saltglass: new Track(J('assets/track.json')), redwake: new Track(J('assets/ochra/track.json')) };
/** launch: 0 well timed, 1 flooded, 2 late. moves: throws rams and spins at nobody in particular; fight: at whoever is near. wild: swerves into the rails now and then. falls: brakes before every gap on the first lap.
 *  weak: from then on, every 25 s, the rivals are left with next to no hull; frail: so is the player at these times, who then asks for a surge there is no hull for. auto: skill of the pilot who flies instead. cam: the chase camera runs along. secs: how long */
export const RUNS = [
  { name: 'club', track: 'saltglass', level: 1, seed: 7, ship: 0, laps: 3, secs: 400, launch: 0, fight: 1 },
  { name: 'brawl', track: 'saltglass', level: 0, seed: 3, ship: 2, laps: 2, assist: .92, secs: 270, launch: 2, fight: 1, moves: 1, weak: 30 },
  { name: 'wild', track: 'saltglass', level: 2, seed: 11, ship: 1, laps: 2, assist: 0, secs: 280, launch: 1, moves: 1, wild: 1, falls: 1 },
  { name: 'overboard', track: 'saltglass', level: 2, seed: 21, ship: 3, laps: 1, secs: 170, launch: 0, falls: 1, moves: 1, frail: [20, 60], cam: 1 },
  { name: 'rift', track: 'redwake', level: 1, seed: 7, ship: 3, laps: 3, secs: 270, launch: 0, fight: 1 },
  { name: 'riftbrawl', track: 'redwake', level: 2, seed: 5, ship: 2, laps: 2, secs: 200, launch: 0, fight: 1, moves: 1, weak: 20, frail: [40, 90], cam: 1 },
  { name: 'riftwild', track: 'redwake', level: 0, seed: 9, ship: 1, laps: 2, assist: .92, secs: 200, launch: 2, wild: 1, falls: 1 },
  { name: 'trial', track: 'redwake', level: 1, seed: 40321, ship: 0, laps: 2, solo: 1, secs: 170, launch: 0 },
  { name: 'title', track: 'saltglass', level: 2, seed: 9001, ship: 3, laps: 99, secs: 150, auto: .96, cam: 1 },
  { name: 'evening', track: 'redwake', level: 2, seed: 99999, ship: 1, laps: 1, secs: 110, auto: .7 },
];
export class Driver {
  constructor(o) { this.o = o; this.r = rng(o.seed * 7 + 1); this.n = 0; this.q = []; this.k = [0, 0, 1, 0, 0]; this.w = 0; this.next = 6 + this.r() * 4; this.wait = 0; this.swerve = 12 + this.r() * 6; this.side = 1; this.weak = o.weak ?? 1e9; this.frail = [...o.frail ?? []]; }
  drive(R) {
    const P = R.player, t = R.track, o = this.o, I = P.in, T = R.time; if (T > this.weak) { this.weak += 25; for (const c of R.craft) if (c !== P) c.hull = Math.min(c.hull, 9); } if (T > (this.frail[0] ?? 1e9)) { this.frail.shift(); P.hull = 4; I.surge = true; }
    if (R.auto) return;
    if (this.n++ % 4 === 0) {
      const v = Math.max(30, P.speed), la = 14 + v * .42, [x, z] = P.aim(P.s + la, R.line.at(P.s + la) * .62); this.w = this.w * .6 + P.yawRate * .4; const e = Math.atan2(x, z) - this.w * .144 - Math.sin(P.slip) * .28, kk = t.frame(P.s + v * .55).k, bend = Math.abs(kk) * v;
      this.q.push([o.ship & 1 ? clamp(e * 9, -1, 1) : e < -.035 ? -1 : e > .035 ? 1 : 0, bend > .72 && e * -Math.sign(kk) > -.03 ? -Math.sign(kk) : 0, bend > 1.12 ? 0 : 1, bend > 1.35 ? 1 : 0, Math.abs(kk) < .0015 && P.hull > 52 && T > 5 ? 1 : 0]); if (this.q.length > 4) this.k = this.q.shift();
    }
    const [st, ab, th, br, su] = this.k; I.steer = st; I.thrust = T < [-1.1, -3.5, 0][o.launch] ? 0 : th; I.brake = br && P.grounded ? 1 : 0; I.abR = ab > 0 ? 1 : 0; I.abL = ab < 0 ? 1 : 0; I.pitch = P.airTime > .1 && P.airTime < .5 ? 1 : o.wild && P.airTime >= .5 ? -1 : 0; if (su && T > this.wait) { I.surge = true; this.wait = T + 4; }
    if (o.wild && T > this.swerve) { I.steer = this.side; if (T > this.swerve + .9) { this.swerve = T + 6 + this.r() * 8; this.side = -this.side; } }
    if (o.falls && P.lap === 1 && P.grounded) for (const g of t.gaps) { const d = t.delta(g[0], P.s); if (d > 0 && d < 420) { I.thrust = P.speed < 60 ? 1 : 0; I.brake = P.speed > 70 ? 1 : 0; I.surge = false; } }
    if (o.fight && P.shuntCool <= 0 && T > 8 && R.craft.some(c => c !== P && !c.dead && Math.abs(t.delta(c.s, P.s)) < 4 && Math.abs(t.across(c.u, P.u, P.s)) < 6.5)) I.attack = true;
    if (o.moves && T > this.next) { const x = this.r(); if (x < .25) I.shunt = -1; else if (x < .5) I.shunt = 1; else if (x < .7) I.spin = true; else I.attack = true; this.next = T + 3 + this.r() * 6; }
  }
}
export const EVENTS = ['launch', 'tier', 'slipkick', 'dive', 'breach', 'wall', 'pad', 'strip', 'full', 'fall', 'surge', 'deny', 'shunt', 'spin', 'clean', 'land', 'ko', 'kod', 'wreck', 'respawn', 'tell', 'lap', 'finish', 'bump', 'slam', 'slammed'];
const NUM = ['s', 'u', 'h', 'speed', 'hull', 'head', 'vh', 'steer', 'steerV', 'slip', 'yawRate', 'charge', 'push', 'kick', 'kickPow', 'surgeT', 'padT', 'linkT', 'draft', 'prog', 'lap', 'place', 'dead', 'shuntT', 'shuntCool', 'spinT', 'spinA', 'stunT', 'warnT', 'thrustVis', 'pitch', 'hit', 'hitSide', 'scrape', 'charging', 'landQ', 'airTime', 'wrong', 'finishTime', 'lapStart', 'kos'], VEC = ['pos', 'vel', 'fwd', 'up', 'right', 'koV'], FLAG = ['grounded', 'finished', 'out', 'wet'], OPT = ['tune', 'scrapeSide', 'koSide', 'warnS', 'cool0'];
/** Everything a run gives, as one list of numbers. 0: tick, then every craft; 1: tick, craft, event, how many numbers, the numbers; 2: frame, camera */
export function play(o, mark = () => { }) {
  const track = tracks[o.track], R = new Race(track, { ship: o.ship, laps: o.laps, level: o.level, seed: o.seed, assist: o.assist ?? .55, solo: !!o.solo }), D = new Driver(o), P = R.player, out = []; if (o.auto) R.autopilot(true, o.auto); let n = 0; const id = c => typeof c === 'string' ? R.craft.findIndex(x => x.name === c) : R.craft.indexOf(c);
  const step = () => {
    D.drive(R); R.step(DT); n++;
    R.craft.forEach((c, i) => { for (const [e, v] of c.ev) { const w = e === 'ko' ? [v === undefined ? -1 : id(v)] : e === 'kod' ? [id(v)] : e === 'slam' ? [id(v.c), +v.spin, +v.counter, v.side, v.dmg] : e === 'slammed' ? [id(v.c), +v.spin, v.side, v.dmg] : v === undefined ? [] : [v]; out.push(1, n, i, EVENTS.indexOf(e), w.length, ...w); } c.ev.length = 0; });
    if (n % 30 === 0) { out.push(0, n); for (const c of R.craft) { for (const k of NUM) out.push(c[k]); for (const k of VEC) out.push(...c[k]); for (const k of FLAG) out.push(+c[k]); for (const k of OPT) out.push(c[k] ?? 0); for (const k of ['steer', 'thrust', 'brake', 'abL', 'abR', 'pitch']) out.push(c.in[k]); } } if (n % 600 === 0) mark(out);
  };
  if (!o.cam) { while (n < o.secs * 120) step(); return out; }
  const chase = new ChaseCam(track), cine = new CineCam(track), cam = new THREE.PerspectiveCamera(60, 1.6, .1, 100), r = rng(4711), V = () => new THREE.Vector3(), VK = ['pos', 'fwd', 'up', 'vel'], SK = ['s', 'u', 'h', 'head', 'steer', 'slip'], pv = {}, turn = () => cam.quaternion.toArray().map(x => Math.round(x * 1e9)); /* m3 looks at things in its own way, equal but for the last bit */ let acc = 0, w = null;
  for (let fr = 0; n < o.secs * 120; fr++) {
    const dt = 1 / 144 + r() * (1 / 30 - 1 / 144); acc += dt; while (acc >= DT - 1e-9) { for (const k of SK) pv[k] = P[k]; for (const k of VK) pv[k] = [...P[k]]; step(); acc -= DT; } if (!pv.pos) continue;
    const a = clamp(acc / DT, 0, 1), mix = k => V().set(...pv[k].map((x, i) => x + (P[k][i] - x) * a)), vis = { pos: mix('pos'), fwd: mix('fwd').normalize(), up: mix('up'), vel: mix('vel'), grounded: P.grounded }; vis.up.addScaledVector(vis.fwd, -vis.up.dot(vis.fwd)).normalize(); vis.right = V().crossVectors(vis.fwd, vis.up); vis.s = track.wrap(pv.s + track.delta(P.s, pv.s) * a); { let d = P.head - pv.head; d -= Math.round(d / 6.28318531) * 6.28318531; vis.head = pv.head + d * a; } for (const k of ['u', 'h', 'steer', 'slip']) vis[k] = pv[k] + (P[k] - pv[k]) * a;
    // stands in for the wreck the stage would have made
    if (!(P.dead > 0 && P.hull === 0)) w = null; else { w ??= { p: V().set(...P.pos), s: P.s, t: 0, t1: undefined, c: P, dead: false, core: { free: false } }; w.p.addScaledVector(V().set(...P.koV), dt * .8); w.t += dt; if (w.t > .46) w.t1 ??= w.t; } chase.wreck = w;
    if (fr % 1500 === 1499) { chase.mode = (chase.mode + 1) % 3; chase.reset = fr % 3000 === 2999; } if (fr % 400 === 399) chase.jolt = Math.max(chase.jolt, .5); chase.update(cam, P, vis, dt, fr % 97 < 9);
    if (fr % 10 === 0) out.push(2, fr, ...chase.pos.toArray(), ...chase.look.toArray(), ...chase.up.toArray(), cam.fov, ...turn()); if (fr % 100 === 0) { cine.orbit(cam, vis, fr * .01, 8.6, 1.5, 46, .8); out.push(2, fr, ...cam.position.toArray(), ...cam.up.toArray(), ...turn()); cine.side(cam, vis.s + 40, -9, 3, vis.pos, 40, .3); out.push(2, fr, ...cam.position.toArray(), ...cam.up.toArray(), ...turn()); }
  }
  return out;
}
/** the road at n random places, in, on and off it */
export function places(name, n) {
  const t = tracks[name], r = rng(77), out = []; for (let i = 0; i < n; i++) {
    const s = (r() * 3 - 1) * t.length, w = t.wrap(s), hw = t.frameHW(s), u = (r() - .5) * 2.3 * hw, h = r() * 6 - 2, f = t.frame(s), g = t.surface(s, u), q = t.ride(w, u), p = [0, 1, 2].map(k => g.p[k] + g.u[k] * h), v = t.project(...p, w + r() * 12 - 6), all = f => out.push(...f.p, ...f.t, ...f.u, ...f.r, f.hw, f.cup, f.k);
    all(f); all(g); all(q); out.push(...q.n0, q.m, q.kn, v.s, v.u, v.h, w, hw, t.delta(s, u * 900), +t.inGap(w), t.gapBy(s)[0], +t.closed(w), t.curl(w), t.paved(w), t.steep(q.t), +t.under(w), +t.plunge(w), t.rail(w), t.thin(w), +t.aloft(w), t.across(u, -h * 9, w), +t.inTunnel(w), t.sections.findLastIndex(q => w >= q[1]), t.curv(s));
  } return out;
}
export const line = name => { const L = racingLine(tracks[name]), S = SHIPS.map(s => speedProfile(L, s)), out = [L.N, L.h, ...L.u, ...L.k, ...S.flatMap(v => [...v])]; for (let s = -900; s < tracks[name].length * 1.2; s += 777.7) out.push(L.at(s)); return out; };
export async function meshes() {
  const C = J('assets/cliffs.json'), S = J('assets/ships.json'), P = J('assets/pilots.json').pilots, B = {}, out = [], seen = m => m && typeof m === 'object' ? m.nv && m.off !== undefined ? [m] : Object.values(m).flatMap(seen) : [], h = (a, x = -2128831035) => { for (let i = 0; i < a.length; i++) x = Math.imul(x ^ a[i], 16777619); return x >>> 0; };
  const O = 'assets/ochra/', L = J(O + 'land.json').tiles, Q = J(O + 'props.json'), of = (f, a) => a.map(m => [f + '.bin', m]);
  for (const [f, m] of [...seen([C.near, C.isles, C.veg, S, P]).map(m => [`assets/mesh/${m.f}.bin`, m]), ...L.flatMap(t => t.m).map(m => [O + `mesh/land${m.late ? '-near' : ''}.bin`, m]), ...of(O + 'mesh/rocks', seen(Q.rocks)), ...of(O + 'mesh/bones', seen(Q.bones))]) { const b = B[f] ??= fs.readFileSync(new URL(f, ROOT)), d = decode(m, await inflate(b.buffer, b.byteOffset + m.off, m.len)); out.push([f, m.off, m.len, m.nv, m.ni, m.n16 ? 1 : 0, m.w ? 1 : 0, h(d.pos), h(d.nor), h(d.col), h(d.idx)]); } return out;
}
/** the engine's own sin and the rest, which m3::js has to match */
export function maths() {
  const M = Math, F = { sin: x => M.sin(x), cos: x => M.cos(x), tan: x => M.tan(x), exp: x => M.exp(x), atan: x => M.atan(x), atan2: (x, y) => M.atan2(y, x), asin: (x, y, u) => M.asin(u), acos: (x, y, u) => M.acos(u), pow: (x, y, u) => M.pow(M.abs(y) + 1e-3, u * 6), hypot: (x, y, u) => M.hypot(x, y, u), round: x => M.round(x) };
  return Object.entries(F).map(([k, f]) => { const r = rng(31), a = []; for (let i = 0; i < 20000; i++) { const x = (r() - .5) * [2, 20, 1300, 1e-3, 1e-9][i % 5], y = (r() - .5) * [40, .02][i % 2], u = (r() - .5) * 2; a.push(f(x, y, u)); } return [k, (hash(a) >>> 0).toString(16)]; });
}
/** FNV-1a over the halves of the numbers' bits, from x */
export const hash = (a, from = 0, x = -2128831035) => { const f = new Float64Array(1), u = new Uint32Array(f.buffer); for (let i = from; i < a.length; i++) { f[0] = a[i] + 0; x = Math.imul(x ^ u[0], 16777619); x = Math.imul(x ^ u[1], 16777619); } return x; };

if (process.argv[1]?.endsWith('trace.mjs')) {
  const [dir, only] = process.argv.slice(2); if (!dir) { console.log('node tools/trace.mjs DIR [name] | golden'); process.exit(1); } const hex = x => (x >>> 0).toString(16);
  if (dir === 'golden') {
    const g = { maths: maths(), runs: RUNS.map(o => { const h = []; let x, at = 0; play(o, a => { x = hash(a, at, x); at = a.length; h.push(hex(x)); }); return { ...o, hash: h.join(' ') }; }), places: Object.keys(tracks).map(k => [k, 4000, hex(hash(places(k, 4000)))]), lines: Object.keys(tracks).map(k => [k, hex(hash(line(k)))]), meshes: (await meshes()).filter((m, i) => m[5] || i % (i < 200 ? 5 : 60) === 0) };
    fs.writeFileSync(new URL('crates/sim/tests/golden.json', ROOT), JSON.stringify(g).replace(/(\{"name"|"runs"|"places"|"lines"|"meshes")/g, '\n$1') + '\n');
  } else {
    fs.mkdirSync(dir, { recursive: true }); const put = (f, a) => fs.writeFileSync(`${dir}/${f}`, new Float64Array(a)); for (const o of RUNS) if (!only || only === o.name) { const t0 = performance.now(), a = play(o); put(o.name + '.run', a); fs.writeFileSync(`${dir}/${o.name}.json`, JSON.stringify(o)); console.log(o.name, a.length, 'numbers', ((performance.now() - t0) / 1000).toFixed(1) + ' s'); }
    if (!only) { for (const k in tracks) { put(k + '.places', places(k, 8000)); put(k + '.line', line(k)); } fs.writeFileSync(`${dir}/meshes.json`, JSON.stringify(await meshes())); }
  }
}
