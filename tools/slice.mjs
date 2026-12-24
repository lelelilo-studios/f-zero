// The rock's outline in a thin upright slice through its middle: for each height the reach of the rock in direction az. This is what a waterfall runs down (src/gfx/falls.js).
export function slice(m, d, az, half, step = 1.5, top = 190) {
  const S = [0, 1, 2].map(a => m.hi[a] - m.lo[a]), n = m.nv, X = new Float32Array(n * 3), D = [Math.cos(az), Math.sin(az)], cx = m.lo[0] + S[0] / 2, cz = m.lo[2] + S[2] / 2; for (let i = 0; i < n; i++) for (let a = 0; a < 3; a++) X[i * 3 + a] = m.lo[a] + d.pos[i * 4 + a] / 65535 * S[a];
  const I = d.idx, rows = Math.ceil(top / step), out = new Float32Array(rows).fill(-1);
  for (let t = 0; t < I.length; t += 3) { let w0 = 1e9, w1 = -1e9, y0 = 1e9, y1 = -1e9, r1 = -1e9; const c = []; for (let q = 0; q < 3; q++) { const i = I[t + q] * 3, x = X[i] - cx, z = X[i + 2] - cz, y = X[i + 1], w = -x * D[1] + z * D[0], r = x * D[0] + z * D[1]; w0 = Math.min(w0, w); w1 = Math.max(w1, w); y0 = Math.min(y0, y); y1 = Math.max(y1, y); r1 = Math.max(r1, r); c.push([y, r]); }
    if (w1 < -half || w0 > half || r1 < 0) continue; for (let k = Math.max(0, Math.ceil(y0 / step)); k <= Math.min(rows - 1, Math.floor(y1 / step)); k++) { // reach at this height, by weighting the corners
      const y = k * step; let a = 0, b = 0; for (const [cy, cr] of c) { const e = 1 / (.05 + Math.abs(cy - y)); a += cr * e; b += e; } out[k] = Math.max(out[k], a / b); } }
  return { c: [cx, cz], step, r: Array.from(out, x => +x.toFixed(3)) };
}
