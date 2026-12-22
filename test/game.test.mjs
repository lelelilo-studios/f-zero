import test from 'node:test'; import assert from 'node:assert/strict'; import fs from 'node:fs';
import { decode, inflate, unpack } from '../src/meshpack.js'; import { read, track } from './lib.mjs';

test('track is a closed loop with unit frames everywhere', () => {
  const a = track.frame(0), b = track.frame(track.length - .01); assert.ok(Math.hypot(...a.p.map((x, i) => x - b.p[i])) < .1);
  for (let s = 0; s < track.length; s += 7) { const f = track.frame(s); for (const v of [f.t, f.r, f.u]) assert.ok(Math.abs(Math.hypot(...v) - 1) < 2e-3, 's=' + s); assert.ok(Math.abs(f.t.reduce((q, x, i) => q + x * f.u[i], 0)) < 5e-3, 's=' + s); assert.ok(f.hw > 10); }
});
test('project() inverts surface()', () => { for (let s = 5; s < track.length; s += 211) for (const u of [-9, 0, 9]) { if (track.inGap(s)) continue; const f = track.surface(s, u), q = track.project(...f.p, s + 4); assert.ok(Math.abs(q.s - s) < .5 && Math.abs(q.u - u) < .5, `s=${s} u=${u} -> ${q.s} ${q.u}`); } });
test('the shell still treats that finish as the player\'s own once the autopilot takes over', () => { const g = String(read('src/game.js')); assert.match(g, /c === this\.race\.player && \(!this\.race\.auto \|\| c\.finished\)/); });
test('cliff meshes wind outwards (they were once inside-out)', async () => {
  const meta = JSON.parse(read('assets/cliffs.json')), buf = unpack(JSON.parse(read('assets/cliffs.mesh.json')));
  for (const m of [...meta.near.map(l => l[2]), ...meta.isles.map(l => l[1])]) { const d = decode(m, await inflate(buf, m.off, m.len)), n = d.pos.length / m.nv, P = i => [0, 1, 2].map(k => d.pos[i * n + k] / 65535 * (m.hi[k] - m.lo[k]) - (m.hi[k] - m.lo[k]) / 2); let v = 0; const I = d.idx ?? d.index; for (let i = 0; i < I.length; i += 3) { const [a, q, c] = [P(I[i]), P(I[i + 1]), P(I[i + 2])]; v += a[0] * (q[1] * c[2] - q[2] * c[1]) - a[1] * (q[0] * c[2] - q[2] * c[0]) + a[2] * (q[0] * c[1] - q[1] * c[0]); } assert.ok(v > 0, m.name); }
});
test('every asset the game asks for exists', () => { const src = ['world.js', 'audio.js', 'main.js'].map(f => String(read('src/' + f))).join('') + read('style.css') + read('index.html'); for (const [, f] of src.matchAll(/['"(`](?:\.\/)?((?:assets|vendor)\/[\w./-]+\.\w+)/g)) assert.ok(fs.existsSync(new URL('../' + f, import.meta.url)), f); });
