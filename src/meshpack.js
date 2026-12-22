// Counterpart of tools/meshpack.py
export async function inflate(buf, off, len) { const s = new Blob([new Uint8Array(buf, off, len)]).stream().pipeThrough(new DecompressionStream('deflate')); return new Uint8Array(await new Response(s).arrayBuffer()); }
export function decode(m, b) {
  const { nv, ni } = m, pos = new Uint16Array(nv * 4), nor = new Int8Array(nv * 4), col = new Uint8Array(nv * 4), idx = nv > 65535 ? new Uint32Array(ni) : new Uint16Array(ni); let o = 0;
  for (let a = 0; a < 3; a++) { let p = 0; const lo = a * 2 * nv, hi = lo + nv; for (let i = 0; i < nv; i++) { const z = b[lo + i] | b[hi + i] << 8; p = (p + ((z >> 1) ^ -(z & 1))) & 65535; pos[i * 4 + a] = p; } } o = nv * 6;
  const O = [new Uint8Array(nv), new Uint8Array(nv)]; for (let a = 0; a < 2; a++) { let p = 0; for (let i = 0; i < nv; i++) { const z = b[o++]; p = (p + ((z >> 1) ^ -(z & 1))) & 255; O[a][i] = p; } }
  for (let i = 0; i < nv; i++) { let x = O[0][i] / 127.5 - 1, z = O[1][i] / 127.5 - 1; const y = 1 - Math.abs(x) - Math.abs(z); if (y < 0) { const t = x; x = (1 - Math.abs(z)) * (t >= 0 ? 1 : -1); z = (1 - Math.abs(t)) * (z >= 0 ? 1 : -1); } const l = 127 / Math.hypot(x, y, z); nor[i * 4] = Math.round(x * l); nor[i * 4 + 1] = Math.round(y * l); nor[i * 4 + 2] = Math.round(z * l); }
  for (let a = 0; a < 4; a++) { let p = 0; for (let i = 0; i < nv; i++) { const z = b[o++]; p = (p + ((z >> 1) ^ -(z & 1))) & 255; col[i * 4 + a] = p; } }
  let hw = 0; for (let i = 0; i < ni; i++) { const v = hw - (b[o + i] | b[o + ni + i] << 8 | b[o + 2 * ni + i] << 16); idx[i] = v; if (v >= hw) hw = v + 1; }
  return { pos, nor, col, idx };
}
