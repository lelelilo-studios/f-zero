// Reads a mesh pack for the tools: from build/ if a packer has just written it there, else from what the game loads.
import { readFileSync, existsSync } from 'node:fs'; import { decode, inflate, unpack } from '../src/meshpack.js';
export const ROOT = new URL('../', import.meta.url).pathname, J = f => JSON.parse(readFileSync(f));
export function source(name) {
  const f = `${ROOT}build/${name}.mesh.json`; if (existsSync(f)) { const b = Buffer.from(unpack(J(f))); return { meta: J(`${ROOT}build/${name}.json`), get: m => Buffer.from(b.subarray(m.off, m.off + m.len)) }; }
  const c = {}; return { meta: J(`${ROOT}assets/${name}.json`), get: m => { const b = c[m.f] ||= readFileSync(`${ROOT}assets/mesh/${m.f}.bin`); return Buffer.from(b.subarray(m.off, m.off + m.len)); } };
}
export const mesh = async (m, b) => decode(m, await inflate(b.buffer, b.byteOffset, b.length));
