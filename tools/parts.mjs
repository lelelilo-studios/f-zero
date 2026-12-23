// Which piece of a craft every vertex belongs to, so that a hull can lose a wing, or come apart altogether, along real joints.
// Reads assets/ships*.json, finds the loose components of each model (a wing, a cowl, a nozzle petal ...), sorts them into at most 24 pieces and writes assets/parts.json.
// A piece is either whole components or half of a big one: the fuselage breaks ahead of and behind the cockpit, pods and floor in the middle, the rear wing in two.
import { readFileSync, writeFileSync } from 'fs';
import { decode, unpack, inflate } from '../src/meshpack.js';
const A = new URL('../assets/', import.meta.url).pathname, meta = JSON.parse(readFileSync(A + 'ships.json')), buf = unpack(JSON.parse(readFileSync(A + 'ships.mesh.json')));
export const P = { TUB: 0, NOSE: 1, TAIL: 2, JET: 3, PODF: 4, PODR: 6, PODJ: 8, SHOULDER: 10, TIP: 12, WING: 14, CANARD: 16, FLAP: 18, FLOORF: 20, FLOORR: 21, FIN: 22 };
//            nose    tail   pod    floor  wing tip (x)
const CUT = { kestrel: [-2.12, 1.10, .15, -.2, 9], mantis: [-2.30, .85, -1.75, -.2, 9], ironwood: [-1.55, 1.25, .25, -.2, 9], sable: [-2.30, 1.10, .85, -.2, 1.86] };
const out = {};
for (const id in meta) {
  const [zN, zT, zP, zF, xT] = CUT[id], table = [], key = new Map(), cls = (a, b = a, axis = 0, cut = 0) => { const k = [a, b, axis, cut].join(); if (!key.has(k)) { key.set(k, table.length); table.push([a, b, axis, cut]); } return key.get(k); }; const lods = [];
  for (const L of meta[id].lods) {
    const d = decode(L, await inflate(buf, L.off, L.len)), nv = L.nv, par = Int32Array.from({ length: nv }, (_, i) => i), find = i => { while (par[i] !== i) i = par[i] = par[par[i]]; return i; }, weld = new Map(), x = (i, a) => L.lo[a] + d.pos[i * 4 + a] / 65535 * (L.hi[a] - L.lo[a]);
    for (let i = 0; i < nv; i++) { const k = `${d.pos[i * 4] >> 2},${d.pos[i * 4 + 1] >> 2},${d.pos[i * 4 + 2] >> 2}`, j = weld.get(k); if (j === undefined) weld.set(k, i); else par[find(i)] = find(j); }
    for (let i = 0; i < d.idx.length; i += 3) { par[find(d.idx[i])] = find(d.idx[i + 1]); par[find(d.idx[i + 1])] = find(d.idx[i + 2]); }
    const C = new Map(); for (let i = 0; i < nv; i++) { const r = find(i); let c = C.get(r); if (!c) C.set(r, c = { v: [], lo: [9, 9, 9], hi: [-9, -9, -9], flap: 0, m: {} }); c.v.push(i); c.flap ||= d.col[i * 4 + 1]; const m = d.col[i * 4]; c.m[m] = (c.m[m] || 0) + 1; for (let a = 0; a < 3; a++) { c.lo[a] = Math.min(c.lo[a], x(i, a)); c.hi[a] = Math.max(c.hi[a], x(i, a)); } }
    const part = new Uint8Array(nv), pods = [];
    const rule = c => {
      const [x0, y0, z0] = c.lo, [x1, y1, z1] = c.hi, cx = (x0 + x1) / 2, cz = (z0 + z1) / 2, cy = (y0 + y1) / 2, sd = cx > 0 ? 1 : 0, ax = Math.abs(cx), mid = ax < .06, len = z1 - z0, wide = x1 - x0, out = Math.max(Math.abs(x0), Math.abs(x1));
      if (c.flap) return cls(P.FLAP + (c.flap === 1 ? 0 : 1));
      if (mid && len > 4.5 && y1 < .2 && wide > .5) return cls(P.FLOORF, P.FLOORR, 2, zF);
      if (mid && len > 4.0 && wide < .5) return cls(P.FLOORF, P.FLOORR, 2, zF);
      if (mid && len > 4.5) return 'hull';
      if (mid && wide > 1.2 && y0 > 1.2) return cls(P.WING, P.WING + 1, 0, 0);
      if (mid && wide > 2 && z1 < 0) return cls(P.CANARD, P.CANARD + 1, 0, 0);
      if (!mid && len > 3.9 && c.m[0] && y1 > .5 && (id !== 'sable' || out < 1.4)) { pods.push([x0, x1]); return cls(P.PODF + sd, P.PODR + sd, 2, zP); }
      const noz = meta[id].noz;                                                                       // (nozzles are found by where they sit)
      const back = z0 > (id === 'mantis' ? 2.1 : id === 'sable' ? 2.3 : 2.7) && out < 2.25 && y1 < 1.05 && !(c.m[1] > c.v.length / 2) && !c.m[0]; if (back) { const inner = id === 'ironwood' ? 1.0 : id === 'sable' ? .55 : .7; return cls(ax < inner ? P.JET : P.PODJ + sd); }
      if (!mid && z1 < zN + .7 && z0 < zN) return cls(P.CANARD + sd);
      if (id === 'sable' && !mid && x1 * (sd ? 1 : 0) + -x0 * (sd ? 0 : 1) > 2.3 && ax < 2.3 && len > 2) return sd ? cls(P.SHOULDER + 1, P.TIP + 1, 0, xT) : cls(P.TIP, P.SHOULDER, 0, -xT);
      if (!mid && ax > (id === 'mantis' ? 2.1 : id === 'sable' ? 2.35 : 9)) return cls(P.TIP + sd);
      if (!mid && y1 > 1.3 && len > 1.0) return cls(P.FIN + sd);
      if (id === 'kestrel' && !mid && ax > 1.97 && len > 1 && z0 > 1) return cls(P.FIN + sd);
      if (mid && y1 > 1.35 && len > 1.0 && id === 'sable') return cls(P.TAIL);
      return null; };
    const rest = []; for (const c of C.values()) { let k = rule(c); if (k === null) { rest.push(c); continue; } if (k === 'hull') for (const i of c.v) part[i] = x(i, 2) < (zN + zT) / 2 ? cls(P.NOSE, P.TUB, 2, zN) : cls(P.TUB, P.TAIL, 2, zT); else for (const i of c.v) part[i] = k; }
    // everything small goes with whatever it is bolted to
    for (const c of rest) { const cx = (c.lo[0] + c.hi[0]) / 2, cy = (c.lo[1] + c.hi[1]) / 2, cz = (c.lo[2] + c.hi[2]) / 2, sd = cx > 0 ? 1 : 0, ax = Math.abs(cx), big = Math.hypot(...c.hi.map((h, i) => h - c.lo[i])); let k; const pod = pods.find(([a, b]) => cx > a - .16 && cx < b + .16);
      if (pod && !(c.lo[0] < pod[0] - .2 || c.hi[0] > pod[1] + .2)) k = cls(cz < zP ? P.PODF + sd : P.PODR + sd); else if (ax < .5) k = cls(cz < zN ? P.NOSE : cz < zT ? P.TUB : P.TAIL); else if (big > .5 && c.m[0]) k = cls(P.SHOULDER + sd); else k = cls(cz < zT + .3 ? P.SHOULDER + sd : ax < .9 ? P.TAIL : P.SHOULDER + sd); for (const i of c.v) part[i] = k; }
    const rle = []; for (let i = 0; i < nv;) { let j = i; while (j < nv && part[j] === part[i]) j++; rle.push(part[i], j - i); i = j; } lods.push(rle);
    const n = {}; for (let i = 0; i < nv; i++) n[part[i]] = (n[part[i]] || 0) + 1; console.log(id, L.nv, 'components', C.size, Object.entries(n).map(([k, c]) => table[k].join('/') + ':' + c).join('  '));
  }
  out[id] = { table, lods };
}
writeFileSync(A + 'parts.json', JSON.stringify(out)); console.log('parts.json', JSON.stringify(out).length);
