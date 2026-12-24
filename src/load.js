// Everything the game fetches goes through here, so that the loading screen counts what has really arrived, and so that nothing is unpacked or decoded where it would hold up the picture.
import { THREE } from './gfx/lib.js'; import { FIRST as LISTS } from './manifest.js'; import { HERE } from './circuit.js'; import { decode, inflate } from './meshpack.js';
const FIRST = LISTS[HERE.id], all = Object.values(FIRST).reduce((a, b) => a + b, 0); let got = 0, hear = null;
export const listen = f => { hear = f; f(got / all); };
/** one file as bytes. late: it is not needed for the title, so it gives way to everything else and is not counted */
export async function get(url, late = false) {
  const go = async () => {
    const r = await fetch(url, late ? { priority: 'low' } : {}); if (!r.ok) throw new Error(url + ' ' + r.status); if (late || !r.body) { const b = await r.arrayBuffer(); if (!late) hear?.((got += FIRST[url] || 0) / all); return b; }
    const q = r.body.getReader(), a = []; let n = 0; for (;;) { const { done, value } = await q.read(); if (done) break; a.push(value); n += value.length; got += value.length; hear?.(Math.min(1, got / all)); } const o = new Uint8Array(n); let p = 0; for (const x of a) { o.set(x, p); p += x.length; } return o.buffer;
  };
  try { return await go(); } catch (e) { await new Promise(r => setTimeout(r, 700)); return go(); }                                       // one dropped connection among sixty files should not end the evening
}
export const json = async (url, late) => JSON.parse(new TextDecoder().decode(await get(url, late)));
const old = (a => (a = navigator.userAgent, /^((?!chrome|android).)*safari/i.test(a) && +(a.match(/Version\/(\d+)/)?.[1] || 0) < 17 || +(a.match(/Firefox\/(\d+)/)?.[1] || 99) < 98 || !window.createImageBitmap))();
/** a decoded picture, made off the main thread where the browser can */
export async function picture(url, late) {
  const b = new Blob([await get(url, late)], { type: 'image/' + url.split('.').pop().replace('jpg', 'jpeg') }); if (!old) try { return await createImageBitmap(b, { premultiplyAlpha: 'none', colorSpaceConversion: 'none' }); } catch { }
  return new Promise((ok, no) => { const i = new Image(), u = URL.createObjectURL(b); i.onload = () => { ok(i); URL.revokeObjectURL(u); }; i.onerror = () => no(new Error('image ' + url)); i.src = u; });
}
/** a texture at once, its picture when it comes: t.ready. The pixels are let go as soon as the graphics card has them */
export function loadTex(url, { srgb = false, wrap = THREE.RepeatWrapping, wrapT = wrap, aniso = 8, mips = true, late = false, gl = null } = {}) {
  const t = new THREE.Texture(); t.colorSpace = srgb ? THREE.SRGBColorSpace : THREE.NoColorSpace; t.wrapS = wrap; t.wrapT = wrapT; t.anisotropy = aniso; t.flipY = false; t.generateMipmaps = mips; t.minFilter = mips ? THREE.LinearMipmapLinearFilter : THREE.LinearFilter; t.magFilter = THREE.LinearFilter;
  t.ready = picture(url, late).then(i => { t.image = i; t.onUpdate = () => { t.onUpdate = null; i.close?.(); }; t.needsUpdate = true; gl?.initTexture(t); return t; }); return t;
}
// ---- meshes
let men = null, id = 0; const wait = new Map();
const crew = () => men ||= (() => { try { return Array.from({ length: Math.min(3, Math.max(1, (navigator.hardwareConcurrency || 4) - 2)) }, () => { const w = new Worker(new URL('./unpack.js', import.meta.url), { type: 'module' }), mine = w.mine = new Set(); w.onmessage = e => { const j = wait.get(e.data.id); mine.delete(e.data.id); wait.delete(e.data.id); e.data.d ? j.ok(e.data.d) : j.here(); }; w.onerror = e => { e.preventDefault?.(); w.dead = true; for (const i of mine) { wait.get(i)?.here(); wait.delete(i); } mine.clear(); }; return w; }); } catch { return []; } })();
/** unpack mesh m out of the pack it lies in, in a worker if there is one */
export const mesh = (m, pack) => new Promise((ok, no) => { const b = pack.slice(m.off, m.off + m.len), here = () => inflate(pack, m.off, m.len).then(x => ok(decode(m, x))).catch(no), w = crew().filter(w => !w.dead).sort((a, b) => a.mine.size - b.mine.size)[0]; if (!w) return here(); const k = ++id; wait.set(k, { ok, here }); w.mine.add(k); w.postMessage({ id: k, m, b }, [b]); });
/** the same shape under a second name: stands in for the full mesh until fill() puts the real one in its place, in every craft that uses it */
export const stand = g => { const o = new THREE.BufferGeometry(); fill(o, g); return o; };
export const fill = (o, g) => { for (const k in g.attributes) o.setAttribute(k, g.attributes[k]); o.setIndex(g.index); o.boundingSphere = g.boundingSphere?.clone() ?? null; o.boundingBox = g.boundingBox?.clone() ?? null; };
/** a moment for the page to draw itself; does not stop when the tab is in the background */
export const breath = () => new Promise(r => { let d = 0; const f = () => d++ || r(); if (document.hidden) setTimeout(f, 0); else { requestAnimationFrame(f); setTimeout(f, 120); } });
