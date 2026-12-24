// Counterpart of tools/meshpack.py
const raw = s => { if (Uint8Array.fromBase64) return Uint8Array.fromBase64(s); const t = atob(s), a = new Uint8Array(t.length); for (let i = 0; i < a.length; i++) a[i] = t.charCodeAt(i); return a; };
export const unpack = j => { const o = new Uint8Array(j.bytes); let p = 0; for (const s of j.data) { const a = raw(s); o.set(a, p); p += a.length; } return o.buffer; };
export async function inflate(buf, off, len) { const s = new Blob([new Uint8Array(buf, off, len)]).stream().pipeThrough(new DecompressionStream('deflate')); return new Uint8Array(await new Response(s).arrayBuffer()); }
export function decode(m, b) {
  const { nv, ni } = m, pos = new Uint16Array(nv * 4), fine = !!m.n16, nor = fine ? new Int16Array(nv * 4) : new Int8Array(nv * 4), K = fine ? 32767 : 127, Q = fine ? 32767.5 : 127.5, col = new Uint8Array(nv * 4), idx = nv > 65535 ? new Uint32Array(ni) : new Uint16Array(ni); let o = 0;
  for (let a = 0; a < 3; a++) { let p = 0; const lo = a * 2 * nv, hi = lo + nv; for (let i = 0; i < nv; i++) { const z = b[lo + i] | b[hi + i] << 8; p = (p + ((z >> 1) ^ -(z & 1))) & 65535; pos[i * 4 + a] = p; } } o = nv * 6;
  const O = [new Uint16Array(nv), new Uint16Array(nv)]; if (fine) for (let a = 0; a < 2; a++) { let p = 0; const lo = o + a * 2 * nv, hi = lo + nv; for (let i = 0; i < nv; i++) { const z = b[lo + i] | b[hi + i] << 8; p = (p + ((z >> 1) ^ -(z & 1))) & 65535; O[a][i] = p; } } else for (let a = 0; a < 2; a++) { let p = 0; for (let i = 0; i < nv; i++) { const z = b[o++]; p = (p + ((z >> 1) ^ -(z & 1))) & 255; O[a][i] = p; } }
  if (fine) o += nv * 4;
  for (let i = 0; i < nv; i++) { let x = O[0][i] / Q - 1, z = O[1][i] / Q - 1; const y = 1 - Math.abs(x) - Math.abs(z); if (y < 0) { const t = x; x = (1 - Math.abs(z)) * (t >= 0 ? 1 : -1); z = (1 - Math.abs(t)) * (z >= 0 ? 1 : -1); } const l = K / Math.hypot(x, y, z); nor[i * 4] = Math.round(x * l); nor[i * 4 + 1] = Math.round(y * l); nor[i * 4 + 2] = Math.round(z * l); }
  for (let a = 0; a < 4; a++) { let p = 0; for (let i = 0; i < nv; i++) { const z = b[o++]; p = (p + ((z >> 1) ^ -(z & 1))) & 255; col[i * 4 + a] = p; } }
  if (m.w) { let p = 0; for (let i = 0; i < nv; i++) { const z = b[o++]; p = (p + ((z >> 1) ^ -(z & 1))) & 255; nor[i * 4 + 3] = p >> 1; } }
  let hw = 0; for (let i = 0; i < ni; i++) { const v = hw - (b[o + i] | b[o + ni + i] << 8 | b[o + 2 * ni + i] << 16); idx[i] = v; if (v >= hw) hw = v + 1; }
  return { pos, nor, col, idx };
}
