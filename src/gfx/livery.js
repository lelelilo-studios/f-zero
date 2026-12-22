// Liveries, painted at load time in craft-space metres and projected from above and from the sides.
// Output channels: R region A, G region B, B decal tone (128 = none, 0 black, 255 white), A shut-lines and fasteners.
import { THREE } from './lib.js';
export const LV = 2048, LS = LV / 9, LZ = 4.9, LX = 2.7;            // texels per metre and origin
const A = '#f08', AA = 'rgb(255,0,128)', BB = 'rgb(0,255,128)', NO = 'rgb(0,0,128)', F = '"Saira X"', F2 = '"Saira S"';
class Painter {
  constructor() { const mk = () => { const c = document.createElement('canvas'); c.width = c.height = LV; const g = c.getContext('2d', { willReadFrequently: true }); return g; }; this.m = mk(); this.l = mk(); this.m.fillStyle = NO; this.m.fillRect(0, 0, LV, LV); this.l.fillStyle = '#000'; this.l.fillRect(0, 0, LV, LV); }
  /** run fn(g) in a panel: 'top' (x right, z down), or 'side' (X along the hull reading direction, y' down = -height), both flanks */
  top(g, fn, mir = true) { for (const s of mir ? [1, -1] : [1]) { g.save(); g.beginPath(); g.rect(0, 0, LX * 2 * LS, LV); g.clip(); g.setTransform(LS * s, 0, 0, LS, LX * LS, LZ * LS); fn(g, s); g.restore(); } }
  side(g, fn) { for (const s of [1, -1]) { g.save(); g.beginPath(); const x0 = LX * 2 * LS + (s < 0 ? 1.8 * LS : 0); g.rect(x0, 0, 1.8 * LS, LV); g.clip(); if (s > 0) g.setTransform(0, -LS, -LS, 0, x0, LZ * LS); else g.setTransform(0, LS, -LS, 0, x0, LZ * LS); fn(g, s, z => s > 0 ? -z : z); g.restore(); } }
  poly(g, col, pts) { g.fillStyle = col; g.beginPath(); pts.forEach((p, i) => i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1])); g.closePath(); g.fill(); }
  /** same region on the deck and flank: side polygons take z,y */
  T(col, ...pts) { this.top(this.m, g => this.poly(g, col, pts)); }
  S(col, ...pts) { this.side(this.m, (g, s, Z) => this.poly(g, col, pts.map(([z, y]) => [Z(z), -y]))); }
  ink(g, white) { g.globalCompositeOperation = white ? 'lighten' : 'darken'; g.fillStyle = g.strokeStyle = white ? '#00f' : '#ff0'; }
  text(g, str, x, y, h, { white = false, align = 'center', font = F, w = 700, track = 0, rot = 0, sx = 1 } = {}) { g.save(); this.ink(g, white); g.translate(x, y); g.rotate(rot); g.scale(h / 100 * sx, h / 100); g.font = `${w} 138px ${font}`; g.textAlign = align; g.textBaseline = 'alphabetic'; try { g.letterSpacing = track + 'px'; } catch { } g.fillText(str, 0, 50); g.restore(); }
  /** shut-line with fasteners either side */
  line(g, pts, { w = .011, a = 1, riv = true } = {}) { g.lineJoin = 'round'; g.strokeStyle = `rgba(255,255,255,${a})`; g.lineWidth = w; g.setLineDash([]); const P = () => { g.beginPath(); pts.forEach((p, i) => i ? g.lineTo(...p) : g.moveTo(...p)); }; P(); g.stroke(); if (riv) { for (const o of [.034, -.034]) { g.save(); g.lineWidth = .012; g.lineCap = 'round'; g.setLineDash([.0005, .074]); g.strokeStyle = 'rgba(255,255,255,.5)'; const [p, q] = [pts[0], pts[pts.length - 1]], l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1; g.translate(-(q[1] - p[1]) / l * o, (q[0] - p[0]) / l * o); P(); g.stroke(); g.restore(); } } }
  hatch(g, x, y, w, h, r = .03) { g.setLineDash([]); g.strokeStyle = 'rgba(255,255,255,.95)'; g.lineWidth = .010; g.beginPath(); g.roundRect(x - w / 2, y - h / 2, w, h, r); g.stroke(); g.fillStyle = 'rgba(255,255,255,.75)'; for (const a of [-1, 1]) for (const b of [-1, 1]) { g.beginPath(); g.arc(x + a * (w / 2 - .035), y + b * (h / 2 - .035), .011, 0, 7); g.fill(); } }
  warn(g, x, y, s) { this.ink(g, false); g.lineWidth = s * .13; g.lineJoin = 'round'; g.beginPath(); g.moveTo(x, y - s * .5); g.lineTo(x + s * .56, y + s * .45); g.lineTo(x - s * .56, y + s * .45); g.closePath(); g.stroke(); g.fillRect(x - s * .06, y - s * .15, s * .12, s * .28); g.fillRect(x - s * .06, y + s * .21, s * .12, s * .11); }
  chevrons(g, x, y, w, h, n, white) { this.ink(g, white); for (let i = 0; i < n; i++) { const a = y + i * h * 1.7; g.beginPath(); g.moveTo(x - w / 2, a + w * .35); g.lineTo(x, a); g.lineTo(x + w / 2, a + w * .35); g.lineTo(x + w / 2, a + w * .35 + h); g.lineTo(x, a + h); g.lineTo(x - w / 2, a + w * .35 + h); g.fill(); } }
  bake() { const a = this.m.getImageData(0, 0, LV, LV).data, b = this.l.getImageData(0, 0, LV, LV).data, o = new Uint8Array(a); for (let i = 0; i < o.length; i += 4) o[i + 3] = b[i]; const t = new THREE.DataTexture(o, LV, LV, THREE.RGBAFormat); t.generateMipmaps = true; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.anisotropy = 8; t.needsUpdate = true; return t; }
}
function common(p, d) {                                                // d: hull z-cuts, pod x, pod half-width, pod z-cuts, flank text
  const g = p.l;
  p.top(g, g => { for (const [z, w0, w1] of d.cuts) p.line(g, [[w0, z], [w1, z]]); for (const L of d.long) p.line(g, L); }); p.top(g, g => { for (const h of d.hatch) p.hatch(g, ...h); });
  p.top(g, g => { for (const z of d.pcuts) p.line(g, [[d.px - d.pw, z], [d.px + d.pw, z]]); p.line(g, [[d.px + .02, d.pz[0] + .5], [d.px + .02, d.pz[1] - .15]], { a: .8 }); });
  p.side(g, (g, s, Z) => { for (const z of d.pcuts) p.line(g, [[Z(z), -.15], [Z(z), -1.02]]); p.line(g, [[Z(d.pz[0] + .35), -d.sy], [Z(d.pz[1] - .1), -d.sy]], { a: .85 }); for (const h of d.shatch) p.hatch(g, Z(h[0]), -h[1], h[2], h[3]); });
}
const small = (p, d) => { p.top(p.m, (g, s) => { if (s < 0) return; for (const [t, x, z, h, o] of d) { p.text(g, t, x, z, h, { font: F2, w: 600, track: 6, ...o }); p.text(g, t, -x, z, h, { font: F2, w: 600, track: 6, ...o }); } }, false); };

const PAINT = {
  kestrel(p) {
    // red shoulders swept back from the intakes, ink spine, pin-stripes
    p.T(BB, [0, -4.5], [.40, -4.5], [.40, -4.02], [0, -3.70]); p.T(AA, [0, -3.62], [.42, -3.96], [.42, -3.70], [0, -3.36]);
    p.T(BB, [0, .35], [.21, .35], [.26, 1.2], [.17, 3.4], [0, 3.4]); p.T(AA, [.27, .1], [.33, .1], [.38, 1.25], [.27, 3.4], [.22, 3.4], [.32, 1.2]);
    p.T(AA, [1.20, -2.72], [2.3, -2.72], [2.3, .95], [1.72, -.35], [1.52, -1.25], [1.20, -1.75]); p.T(BB, [2.3, 1.20], [2.3, 1.48], [1.70, .12], [1.45, -.62], [1.45, -.98], [1.75, -.12]);
    p.T(BB, [1.78, 2.65], [2.4, 2.65], [2.4, 4], [1.78, 4]); p.T(AA, [.58, 1.50], [1.42, 1.62], [1.42, 1.86], [.58, 1.78]);
    p.S(AA, [-2.75, 1.2], [.95, 1.2], [.55, .60], [.30, 0], [-2.75, 0]); p.S(BB, [1.20, 1.2], [1.48, 1.2], [1.05, .60], [.82, 0], [.55, 0], [.80, .60]); p.S(BB, [2.1, 1.8], [3.9, 1.8], [3.9, 1.02], [2.6, 1.02]);
    common(p, { cuts: [[-3.3, 0, .45], [-2.35, 0, .62], [-1.62, .30, .72], [.86, .22, .85], [1.95, .18, .8], [2.7, 0, .7]], long: [[[.13, -3.3], [.30, -2.0]], [[.46, .86], [.43, 2.7]], [[.95, .3], [.92, 2.2]]], hatch: [[.52, -.55, .22, .46], [.62, 1.40, .18, .32], [1.12, 1.28, .3, .5]], px: 1.68, pw: .42, pz: [-2.6, 3.36], pcuts: [-1.55, -.35, .42, 1.95, 2.75], sy: .56, shatch: [[-.95, .72, .5, .2], [2.35, .40, .36, .2]] });
    p.side(p.m, (g, s, Z) => { p.text(g, 'HALDEN AERO', Z(-.72), -.41, .155, { white: true, track: 4 }); p.text(g, 'KESTREL', Z(1.64), -.66, .20, { track: 8 }); p.text(g, 'RESCUE ▸', Z(-1.95), -.70, .055, { white: true, font: F2 }); p.text(g, 'HA-07 / SERIES 4', Z(2.32), -.27, .05, { font: F2, w: 600 }); p.warn(g, Z(-2.05), -.40, .15); });
    small(p, [['SEVENTH TIDE', 1.68, 1.80, .105, { track: 2 }], ['NO STEP', .98, 1.86, .042], ['LIFT HERE', 1.68, 2.62, .04], ['TURBINE', .52, -.85, .04]]); p.top(p.m, g => p.warn(g, 1.68, -2.02, .15)); p.top(p.m, g => p.text(g, 'HALDEN', 0, -2.86, .135, { track: 4 }), false);
  },
  mantis(p) {
    // whole craft in one loud colour, dark fangs, hazard blade-ends
    p.T(BB, [1.0, -4.5], [2.2, -4.5], [2.2, -1.6], [1.62, -2.2], [1.45, -3.1], [1.0, -3.1]); p.T(AA, [2.2, -1.35], [2.2, -1.0], [1.58, -1.72], [1.40, -2.5], [1.40, -2.85], [1.62, -1.98]);
    p.T(BB, [0, -3.2], [.4, -3.2], [.30, -2.35], [0, -2.1]); p.T(AA, [0, -2.0], [.30, -2.25], [.33, -2.05], [0, -1.78]); p.T(BB, [0, .4], [.30, .4], [.36, 1.1], [.20, 3], [0, 3]);
    p.T(BB, [1.9, .85], [2.7, .3], [2.7, 1.1], [1.9, 2.1]); for (let i = 0; i < 4; i++) p.T(AA, [2.02 + i * .17, -.9], [2.10 + i * .17, -.9], [2.02 + i * .17, 2.2], [1.94 + i * .17, 2.2]);
    p.T(BB, [1.1, 1.75], [2.2, 1.95], [2.2, 2.3], [1.1, 2.1]); p.S(BB, [-4.5, 1.2], [-1.6, 1.2], [-1.95, .55], [-2.1, 0], [-4.5, 0]); p.S(AA, [-1.35, 1.2], [-1.0, 1.2], [-1.35, .55], [-1.5, 0], [-1.85, 0], [-1.70, .55]); p.S(BB, [1.6, 1.8], [3.4, 1.8], [3.4, 1.25], [2.2, 1.25]);
    common(p, { cuts: [[-2.4, 0, .4], [-1.5, .30, .7], [.70, .22, .85], [1.55, 0, .75], [2.1, 0, .7]], long: [[[.12, -2.8], [.30, -1.9]], [[.45, .70], [.42, 2.1]]], hatch: [[.54, -.6, .2, .42], [1.0, .95, .28, .4]], px: 1.55, pw: .42, pz: [-4.2, 2.8], pcuts: [-3.0, -1.85, -.55, .35, 1.75, 2.35], sy: .57, shatch: [[.0, .74, .4, .18], [1.25, .38, .4, .2]] });
    p.side(p.m, (g, s, Z) => { p.text(g, 'ORRERY WORKS', Z(.10), -.36, .13, { track: 3 }); p.text(g, 'MANTIS', Z(.88), -.70, .16, { track: 8 }); p.text(g, 'DANGER  INTAKE', Z(-3.2), -.46, .055, { white: true, font: F2 }); p.text(g, 'OW-23', Z(1.2), -.24, .05, { font: F2 }); });
    small(p, [['KITTIWAKE', 1.57, -.10, .12, { track: 2 }], ['NO STEP', .92, .42, .04], ['ORRERY', 1.55, 1.60, .10, {}]]); p.top(p.m, g => p.warn(g, 1.50, -1.55, .14));
  },
  ironwood(p) {
    // works-truck honesty: broad band, big numbers, hazard bow
    p.T(AA, [0, -3.9], [1.6, -3.9], [1.6, -3.15], [0, -3.0]); p.T(AA, [0, -1.05], [1.15, -1.25], [1.15, -.62], [0, -.62]); for (let i = 0; i < 6; i++) p.T(BB, [i * .3, -3.9], [i * .3 + .15, -3.9], [i * .3 - .08, -3.0], [i * .3 - .23, -3.0]);
    p.T(AA, [1.2, -2.3], [2.6, -2.3], [2.6, -1.35], [1.2, -1.35]); p.T(BB, [1.2, -1.24], [2.6, -1.24], [2.6, -1.10], [1.2, -1.10]); p.T(AA, [1.2, 2.35], [2.6, 2.35], [2.6, 4], [1.2, 4]); p.T(AA, [.42, 1.0], [.72, 1.0], [.72, 3.3], [.42, 3.3]);
    p.S(AA, [-2.4, 1.3], [-1.35, 1.3], [-1.35, 0], [-2.4, 0]); p.S(BB, [-1.24, 1.3], [-1.10, 1.3], [-1.10, 0], [-1.24, 0]); p.S(AA, [2.35, 1.8], [4, 1.8], [4, 0], [2.35, 0]); p.S(BB, [2.1, 1.3], [2.24, 1.3], [2.24, 0], [2.1, 0]);
    common(p, { cuts: [[-2.9, 0, .95], [-1.55, 0, 1.0], [-.5, .5, 1.05], [.90, .3, 1.0], [2.3, .2, .95], [2.9, 0, .9]], long: [[[.62, -3.3], [.70, -.5]], [[.76, .9], [.70, 2.9]]], hatch: [[.80, -2.25, .24, .5], [.80, .25, .26, .5], [1.32, .8, .34, .6], [.92, 1.7, .22, .4]], px: 1.88, pw: .54, pz: [-2.2, 3.5], pcuts: [-1.62, -.85, .22, 2.0, 2.95], sy: .60, shatch: [[-.3, .82, .5, .22], [1.5, .40, .5, .26], [2.7, .40, .3, .2]] });
    p.side(p.m, (g, s, Z) => { p.text(g, 'BRANDT & SONS', Z(.55), -.86, .20, { track: 3 }); p.text(g, 'HEAVY LIFT · SINCE 1931', Z(.55), -.42, .065, { font: F2, w: 600, track: 5 }); p.warn(g, Z(-1.55), -.80, .16); });
    small(p, [['IRONWOOD', 1.88, 2.18, .13, { track: 3 }], ['NO STEP', 1.32, .28, .045], ['MERROW DEEPWATER', 1.88, -.98, .072, {}]]); p.top(p.m, g => p.text(g, 'BRANDT', 0, -1.32, .19, { track: 4, white: true }), false);
  },
  sable(p) {
    // night-coloured, knife-edge pinstripes and one metallic sweep
    p.T(AA, [0, -5], [.10, -5], [.30, -2.9], [.52, -1.6], [.44, -1.6], [.20, -2.9], [0, -4.2]); p.T(AA, [.62, -1.2], [.68, -1.2], [1.34, .4], [2.6, 2.2], [2.6, 2.45], [1.28, .75]); p.T(BB, [.76, -1.2], [.80, -1.2], [1.40, .1], [2.6, 1.85], [2.6, 1.95], [1.36, .20]);
    p.T(AA, [.60, 2.55], [1.34, 2.55], [1.34, 3.6], [.60, 3.6]); p.T(BB, [0, 1.1], [.04, 1.1], [.04, 3], [0, 3]); p.T(AA, [1.45, 2.38], [2.45, 2.66], [2.45, 2.80], [1.45, 2.52]);
    p.S(AA, [-1.2, 1.3], [-1.05, 1.3], [.9, .46], [.6, .46]); p.S(BB, [-.95, 1.3], [-.90, 1.3], [1.1, .46], [1.02, .46]); p.S(AA, [1.9, 1.8], [3.6, 1.8], [3.6, 1.30], [2.3, 1.30]); p.S(AA, [-5, .33], [-1.6, .45], [-1.6, .40], [-5, .30]);
    common(p, { cuts: [[-3.4, 0, .4], [-2.3, 0, .6], [-1.5, .28, .7], [.95, .10, .6], [2.0, .08, .6]], long: [[[.10, -3.9], [.27, -2.1]], [[.36, .95], [.30, 2.6]], [[1.40, -.2], [1.46, 2.6]], [[1.9, .7], [1.95, 2.7]]], hatch: [[.46, -.5, .16, .4], [1.62, .75, .22, .42]], px: .98, pw: .35, pz: [-1.0, 3.3], pcuts: [-.55, .75, 1.75, 2.6], sy: .74, shatch: [[.35, .86, .42, .16]] });
    p.side(p.m, (g, s, Z) => { p.text(g, 'NOCTURNE', Z(1.06), -.80, .17, { white: true, track: 14 }); p.text(g, 'SABLE', Z(-2.2), -.40, .10, { white: true, track: 12 }); p.text(g, 'N-88', Z(2.5), -.55, .05, { white: true, font: F2 }); });
    small(p, [['NOCTURNE', 1.92, 1.98, .085, { white: true, track: 12 }], ['NO STEP', 1.66, .42, .04, { white: true }], ['PALLAS ICE', .98, 1.30, .07, { white: true, track: 5 }]]);
  },
};
export async function makeLiveries(ids) { await Promise.all([`700 40px ${F}`, `600 40px ${F2}`].map(f => document.fonts.load(f))); const o = {}; for (const id of ids) { const p = new Painter(); PAINT[id](p); o[id] = p.bake(); } return o; }
export function digitAtlas() { // ten cells of 128 x 256, each numeral fitted to 104 x 214 inside its cell so that small mips never touch a neighbour
  const c = document.createElement('canvas'); c.width = 1280; c.height = 256; const g = c.getContext('2d'); g.fillStyle = '#000'; g.fillRect(0, 0, 1280, 256); g.fillStyle = '#fff'; g.font = `700 200px ${F}`; g.textAlign = 'left'; g.textBaseline = 'alphabetic'; const M = [...'0123456789'].map(d => g.measureText(d)), W = Math.max(...M.map(m => m.actualBoundingBoxRight + m.actualBoundingBoxLeft)), H = Math.max(...M.map(m => m.actualBoundingBoxAscent + m.actualBoundingBoxDescent)), lo = Math.max(...M.map(m => m.actualBoundingBoxDescent));
  M.forEach((m, i) => { const w = m.actualBoundingBoxRight + m.actualBoundingBoxLeft; g.save(); g.translate(i * 128 + 64, 235); g.scale(104 / W, 214 / H); g.fillText(i, m.actualBoundingBoxLeft - w / 2, -lo); g.restore(); });
  const t = new THREE.CanvasTexture(c); t.flipY = false; t.colorSpace = THREE.NoColorSpace; t.anisotropy = 8; t.minFilter = THREE.LinearMipmapLinearFilter; t.generateMipmaps = true; return t;
}

// base, A, B (linear), metalness of the base coat, numeral tone
const h = (s, k = 1) => new THREE.Color(s).multiplyScalar(k);
export const PALETTES = {
  kestrel: { base: h('#e9e4d8'), a: h('#d9341a'), b: h('#152233'), metal: 0, num: h('#152233') }, mantis: { base: h('#c9d41c'), a: h('#f2f0e4'), b: h('#15181a'), metal: 0, num: h('#15181a') },
  ironwood: { base: h('#0f4a4a'), a: h('#e8dcc0'), b: h('#c8371c'), metal: 0, num: h('#e8dcc0'), flame: [1, .45, .15] }, sable: { base: h('#1b1d24'), a: h('#c9793f'), b: h('#49d6e0'), metal: .55, num: h('#e6ddd0'), flame: [.62, .30, 1] },
};
export const RIVAL_PALETTES = [
  { base: h('#1d3f8f'), a: h('#f1efe6'), b: h('#e8a81c'), metal: 0, num: h('#f1efe6'), n: 14 }, { base: h('#e07a12'), a: h('#1a1d22'), b: h('#f1ede0'), metal: 0, num: h('#1a1d22'), n: 31, flame: [1, .42, .14] }, { base: h('#9aa3a8'), a: h('#b01c2e'), b: h('#1b2026'), metal: .7, num: h('#1b2026'), n: 5 },
  { base: h('#7a1230'), a: h('#e5c9a0'), b: h('#1b1216'), metal: .35, num: h('#e5c9a0'), n: 62, flame: [1, .30, .34] }, { base: h('#f0efe9'), a: h('#1c6b52'), b: h('#c6a13a'), metal: 0, num: h('#1c6b52'), n: 18, flame: [.25, 1, .62] }, { base: h('#25282d'), a: h('#d81f45'), b: h('#e9e6de'), metal: .4, num: h('#e9e6de'), n: 90, flame: [1, .42, .14] },
  { base: h('#4fb2c4'), a: h('#f4f0e2'), b: h('#d8472a'), metal: 0, num: h('#17303a'), n: 44 }, { base: h('#e3b713'), a: h('#1b2a55'), b: h('#f4f0e2'), metal: 0, num: h('#1b2a55'), n: 9 }, { base: h('#583a78'), a: h('#e8e0d0'), b: h('#ef8a2a'), metal: .3, num: h('#e8e0d0'), n: 73, flame: [.75, .32, 1] },
  { base: h('#d9d4c6'), a: h('#2c3f63'), b: h('#d23d28'), metal: 0, num: h('#2c3f63'), n: 26 }, { base: h('#3d4a34'), a: h('#d8cfae'), b: h('#d97a1e'), metal: .1, num: h('#d8cfae'), n: 52, flame: [1, .48, .16] },
];
