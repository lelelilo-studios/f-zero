// Sorts the packed meshes into what the title picture shows and what can follow while the player is in the menu.
// The Blender packers (pack_cliffs.py, pack_ships.py, pack_pilots.py) write whole packs into build/; this cuts them into assets/mesh/*.bin and notes in the .json which file each mesh is in.
// Run without build/ it re-cuts what is already in assets/mesh. usage: node tools/split.mjs
import { writeFileSync, mkdirSync } from 'node:fs'; import { ROOT as R, source, mesh } from './packs.mjs'; import { slice } from './slice.mjs';
const M = R + 'assets/mesh/', W = (f, o) => writeFileSync(f, JSON.stringify(o)); mkdirSync(M, { recursive: true });
const out = {}, put = (f, m, b) => { const o = out[f] ||= { n: 0, a: [] }; m.f = f; m.off = o.n; o.n += b.length; o.a.push(b); };
// ---- cliffs. The three rocks behind the title come at full detail at once; the other seventeen follow, nearest the start first
const TITLE = ['needle0', 'gan', 'gan2'], c = source('cliffs'), near = c.meta.near, get = c.get;
c.meta.falls = {}; for (const [name, az, w0] of [['needle3', 4.45, 6.5], ['leapB', .26, 6.5], ['needle7', 4.71, 4.6]]) { const m = near.find(l => l[0].name === name)[0]; c.meta.falls[name] = slice(m, await mesh(m, get(m)), az, w0 * .4); }
{ const B = new Map([...near.flat(), ...c.meta.isles.flat(), c.meta.veg].map(m => [m, get(m)])); for (const l of near) l.forEach((m, i) => { if (i || TITLE.includes(m.name)) put('cliffs', m, B.get(m)); }); for (const m of [...c.meta.isles.flat(), c.meta.veg]) put('cliffs', m, B.get(m)); for (const l of near) if (!TITLE.includes(l[0].name)) put('cliffs-near', l[0], B.get(l[0])); }
// ---- craft in one file; of the pilots the two lighter meshes together and the full ones a file each
for (const name of ['ships', 'pilots']) { const p = source(name), T = p.meta.pilots || p.meta, B = new Map(Object.values(T).flatMap(s => s.lods).map(m => [m, p.get(m)])); for (const [id, s] of Object.entries(T)) s.lods.forEach((m, i) => put(i || name === 'ships' ? name : id, m, B.get(m))); W(`${R}assets/${name}.json`, p.meta); }
W(R + 'assets/cliffs.json', c.meta); for (const [f, o] of Object.entries(out)) { writeFileSync(M + f + '.bin', Buffer.concat(o.a)); console.log(f.padEnd(12), (o.n / 1e6).toFixed(2), 'MB'); }
