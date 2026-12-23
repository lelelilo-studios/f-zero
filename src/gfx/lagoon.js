// Who lives on the lagoon: a stilt village with its lamps lit, fish farms, longtails and outriggers pulled up at the sandbanks, huts under the palms, a lighthouse.
import { THREE } from './lib.js';
import { rng } from '../sim.js';
const v = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), lerp = (a, b, t) => a + (b - a) * t, UP = v(0, 1, 0);
// The barrier hides whatever lies close below the road, so nearly everything here stands where a driver's eye really falls: x, z, reach in metres.
// Measured by drawing the driver's view every 50 m of a lap and adding up which patches of sea show, and how large.
const SEEN = [[-398, -1056, 130], [-330, -900, 150], [522, -716, 110], [400, -960, 90], [-418, 2264, 90], [22, 1884, 90], [-378, 1924, 90], [-278, 124, 120], [122, 2084, 80], [-98, 1504, 110], [-518, 264, 120], [602, -296, 70], [-598, -36, 120], [-58, 1124, 120], [-78, 2444, 110], [-78, -416, 150], [-718, 764, 140], [-698, 964, 120], [-238, 2564, 120], [-150, 420, 130]];
export const LOCAL = 15;   // structure material: 0-7 roofs, 8-15 board walls, 16+ hull paint

/** GLSL branch for LOCAL. uv in metres on every face */
export const LOCAL_SURF = `else if(m==15){int q=vM.y;float n=vnoise(vUv*vec2(3.1,1.3)+par*50.);
  if(q<8){vec3 b=q==0?vec3(.34,.105,.060):q==1?vec3(.065,.20,.235):q==2?vec3(.36,.37,.37):q==3?vec3(.19,.085,.050):vec3(.265,.205,.125);
    if(q<4){float rb=vUv.x*5.2,fw=fwidth(rb),c=mix(.5+.5*cos(rb*6.2832),.5,smoothstep(.35,.9,fw));b*=.70+.42*c;float rs=smoothstep(.50,.78,n*.6+vnoise(vUv*.9+par*9.)*.55);b=mix(b,vec3(.20,.085,.040),rs*.7);b*=1.-.35*smoothstep(.06,.0,abs(fract(vUv.y/2.1)-.02));s.rough=.55;s.metal=.0;s.spec=vec3(.05);}
    else{float st=vnoise(vec2(vUv.x*17.,vUv.y*1.3+par*9.)),lay=fract(vUv.y/.42+vnoise(vec2(vUv.x*2.,3.))*.5);b*=(.62+.65*st)*(.70+.40*lay);b=mix(b,vec3(.20,.19,.17),.35*vnoise(vUv*.7+par*33.));s.rough=.95;}
    s.albedo=b;s.ao=.95;
  }else if(q<16){vec3 b=q==8?vec3(.13,.36,.36):q==9?vec3(.60,.55,.44):q==10?vec3(.52,.24,.17):q==11?vec3(.20,.125,.075):q==12?vec3(.50,.47,.20):vec3(.55,.56,.55);
    float bd=vUv.x*5.5,fw=fwidth(bd);b*=1.-.35*smoothstep(.40,.5,abs(fract(bd)-.5))*(1.-smoothstep(.4,1.,fw));b*=.68+.5*n;b=mix(b,vec3(.17,.135,.10),smoothstep(.62,.85,n*.6+vnoise(vUv*1.1+par*7.)*.5)*.6);
    // shutters and a door, some with somebody home
    vec2 g=vec2(vUv.x/2.3,vUv.y),id=vec2(floor(g.x),par*31.);float h=hash12(id+3.),dr=step(.72,h);vec2 f=vec2(abs(fract(g.x)-.5)*2.3,abs(g.y-(dr>.5?1.02:1.45))),hs=dr>.5?vec2(.44,1.02):vec2(.42,.48);float px=max(fwidth(vUv.x),fwidth(vUv.y))*.8+.01,in0=smoothstep(px,-px,max(f.x-hs.x,f.y-hs.y)),fr=smoothstep(px,-px,max(f.x-hs.x,f.y-hs.y)-.09)-in0;
    b=mix(b,vec3(.60,.58,.52),fr*.7);float lt=step(.42,hash12(id+9.));b=mix(b,vec3(.020,.018,.016),in0);s.emissive=vec3(1.,.58,.24)*in0*lt*.62;s.rough=.8;s.albedo=b;s.ao=mix(.55,1.,smoothstep(2.7,1.9,vUv.y));
  }else{vec3 b=q==16?vec3(.72,.72,.70):q==17?vec3(.10,.26,.42):q==18?vec3(.10,.36,.33):q==19?vec3(.52,.075,.045):q==20?vec3(.60,.36,.06):q==21?vec3(.05,.17,.36):vec3(.62,.60,.55);b*=.80+.30*n;b=mix(b,b*.45,smoothstep(.75,.15,P.y)*.8);s.albedo=b;s.rough=.38;s.coat=.25;s.coatRough=.25;}
}`;

export function buildLagoon({ K, col, M, LC, track, bed, foam, palms }) {
  const r = rng(606), W = i => col(LOCAL, 8 + i, 1, r()), RF = i => col(LOCAL, i, 1, r()), HP = i => col(LOCAL, 16 + i, 1, r()), T = () => col(M.TIMBER);
  const beside = (s, u) => { const f = track.frame(track.wrap(s)), q = Math.hypot(f.r[0], f.r[2]); return v(f.p[0] + f.r[0] / q * u, 0, f.p[2] + f.r[2] / q * u); }, H = (x, z) => bed.height(x, z);
  const near = new Map(); for (const p of palms) { const k = Math.floor(p[0] / 8) + ':' + Math.floor(p[2] / 8); (near.get(k) ?? near.set(k, []).get(k)).push(p); }
  const free = (x, z, d) => { for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) for (const p of near.get((Math.floor(x / 8) + a) + ':' + (Math.floor(z / 8) + b)) || []) if (Math.hypot(p[0] - x, p[2] - z) < d) return false; return true; };
  const road = []; for (let s = 0; s < track.length; s += 12) { const p = track.frame(s).p; if (p[1] < 260) road.push(p); } const clear = (x, z, d) => !road.some(p => Math.abs(p[0] - x) < d && Math.abs(p[2] - z) < d && Math.hypot(p[0] - x, p[2] - z) < d);
  const axes = yaw => { const d = v(Math.cos(yaw), 0, Math.sin(yaw)); return [d, v(-d.z, 0, d.x)]; };

  // ---- boats
  const kits = new Map(), KB = (x, z) => { const q = Math.floor(x / 260) + ':' + Math.floor(z / 260); return kits.get(q) ?? kits.set(q, K()).get(q); }; // one mesh for all the boats of a bay
  const longtail = (x, z, yaw, S = 1, y0 = 0) => {
    const k = KB(x, z), [d, w] = axes(yaw), c = v(x, y0, z), at = (l, a, h) => v().copy(c).addScaledVector(d, l * S).addScaledVector(w, a * S).addScaledVector(UP, h * S), paint = HP([1, 2, 3, 5][r() * 4 | 0]), st = [[-5.6, .62, .62], [-4, .82, .56], [-1, .95, .52], [2, .86, .60], [4.4, .52, .95], [5.8, .20, 1.65], [6.6, .06, 2.35]];
    k.sweep(st.map(([l, b, h]) => [[-1, h], [-.96, h - .20], [-.55, -.22], [0, -.34], [.55, -.22], [.96, h - .20], [1, h], [.86, h], [.5, .10], [-.5, .10], [-.86, h]].map(([a, y]) => at(l, a * b, l > 5 ? Math.max(y, h - .55) : y))), T(), {});
    for (const e of [-1, 1]) k.tube(st.slice(0, 6).map(([l, b, h]) => at(l, e * b * 1.0, h - .06)), .055 * S, paint, 5);
    const roof = r() < .75; if (roof) { for (const [l, e] of [[-3.4, -1], [-3.4, 1], [-.6, -1], [-.6, 1], [2, -1], [2, 1]]) k.tube([at(l, e * .72, .4), at(l, e * .70, 2.05)], .03 * S, T(), 4); const ring = l => [-1, -.6, 0, .6, 1].map(a => at(l, a * .95, 2.04 + .26 * (1 - a * a))).concat([1, .6, 0, -.6, -1].map(a => at(l, a * .95, 1.99 + .26 * (1 - a * a)))); k.sweep([ring(-4), ring(-.8), ring(2.5)], [HP(0), HP(1), HP(2), HP(4)][r() * 4 | 0]); }
    for (const l of [-2.6, -1.2, .4, 1.8]) k.beam(at(l, -.8, .42), at(l, .8, .42), .26 * S, .05 * S, T()); k.tube([at(-5, 0, 1.0), at(-8.6, .5, .1)], .035 * S, col(M.STEEL), 5); k.box(at(-5, 0, 1.05), v().copy(w).multiplyScalar(.45 * S), v(0, .4 * S, 0), v().copy(d).multiplyScalar(.7 * S), HP(4)); for (const q of [0, .06, .12]) k.tube([at(6.2 + q, -.12, 1.95 + q * 2), at(6.2 + q, .12, 1.95 + q * 2), at(6.15 + q, 0, 1.55)], .04 * S, HP([3, 4, 1][Math.round(q / .06)]), 4);
    if (y0 < .05) foam.push([x, z, 1.4, .35]);
  };
  const outrigger = (x, z, yaw, S = 1, y0 = 0) => {
    const k = KB(x, z), [d, w] = axes(yaw), c = v(x, y0, z), at = (l, a, h) => v().copy(c).addScaledVector(d, l * S).addScaledVector(w, a * S).addScaledVector(UP, h * S), st = [[-7, .70, 1.05], [-6, .95, .92], [-2, 1.12, .85], [3, 1.0, .95], [6, .55, 1.25], [7.6, .06, 1.75]], stripe = HP([1, 2, 5, 3][r() * 4 | 0]);
    k.sweep(st.map(([l, b, h]) => [[-1, h], [-.98, h * .55], [-.55, -.35], [0, -.55], [.55, -.35], [.98, h * .55], [1, h]].map(([a, y]) => at(l, a * b, l > 7 ? Math.max(y, .7) : y))), HP(0)); for (const e of [-1, 1]) k.tube(st.map(([l, b, h]) => at(l, e * b * 1.01, h - .08)), .07 * S, stripe, 5);
    const ring = (l, b, h0, h1) => [at(l, -b, h0), at(l, -b, h1), at(l, b, h1), at(l, b, h0)]; k.sweep([ring(-5.2, .9, .9, 1.9), ring(2.2, .85, .9, 1.9)], [M.GLASS / 255, 45 / 255, 1, .1]); k.sweep([ring(-6, 1.25, 1.92, 2.04), ring(3, 1.15, 1.92, 2.04)], HP(r() < .5 ? 0 : 6));
    for (const l of [-4.6, -.8, 3]) k.tube([at(l, -4.4, .18), at(l, -2.6, 1.05), at(l, 0, 1.25), at(l, 2.6, 1.05), at(l, 4.4, .18)], .05 * S, T(), 5); for (const e of [-1, 1]) for (const o of [0, .22]) k.tube([at(-6.2, e * (4.4 + o), .22), at(0, e * (4.45 + o), .10), at(5.8, e * (4.4 + o), .30)], .065 * S, HP(6), 5); foam.push([x, z, 1.8, .3]);
  };
  // ---- a fish farm: walkways of planks round square pens, on drums, with a watchman's hut
  const farm = (x, z, yaw, n, m) => {
    let k = K(); const [d, w] = axes(yaw), P = 5.4, at = (i, j, h) => v(x, h, z).addScaledVector(d, (i - n / 2) * P).addScaledVector(w, (j - m / 2) * P), gone = new Set(); for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) if ((i === 0 || j === 0 || i === n - 1 || j === m - 1) && r() < .22) gone.add(i + ':' + j); const has = (i, j) => i >= 0 && j >= 0 && i < n && j < m && !gone.has(i + ':' + j);
    for (let i = 0; i <= n; i++) for (let j = 0; j <= m; j++) {
      if (i < n && (has(i, j) || has(i, j - 1))) { const y = .42 + r() * .06; for (const e of [-.36, 0, .36]) k.beam(at(i, j, y).addScaledVector(w, e), at(i + 1, j, y).addScaledVector(w, e), .30, .07, T(), { ch: .05 }); for (const q of [.2, .75]) k.tube([at(i + q, j, .14).addScaledVector(w, -.55), at(i + q, j, .14).addScaledVector(w, .55)], .29, HP([1, 0, 5, 2][r() * 4 | 0]), 7); }
      if (j < m && (has(i, j) || has(i - 1, j))) { const y = .40 + r() * .06; for (const e of [-.2, .2]) k.beam(at(i, j, y).addScaledVector(d, e), at(i, j + 1, y).addScaledVector(d, e), .30, .07, T(), { ch: .05 }); }
      if ((has(i, j) || has(i - 1, j - 1)) && r() < .5) k.tube([at(i, j, .3), at(i, j, 1.3 + r() * .7)], .05, T(), 4);
      if (has(i, j) && r() < .55) { const h = .95; for (const [a, b] of [[[.08, .08], [.92, .08]], [[.92, .08], [.92, .92]], [[.92, .92], [.08, .92]], [[.08, .92], [.08, .08]]]) k.tube([at(i + a[0], j + a[1], h), at(i + b[0], j + b[1], h)], .035, HP(r() < .5 ? 1 : 0), 4); }
    }
    k = K(); const hi = 1 + (r() * (n - 2) | 0), hj = 1 + (r() * (m - 2) | 0); house(k, at(hi + .5, hj + .5, .55), d, 4.4, 3.6, 2.3, 0); foam.push([x, z, 3, .16]);
  };
  /** a room with a pitched roof; base is the floor */
  const house = (k, b, d, w, l, h, legs, roof = r() * 4 | 0, wall = r() * 6 | 0) => {
    const x = v(-d.z, 0, d.x), at = (a, c, y) => v().copy(b).addScaledVector(d, a * w / 2).addScaledVector(x, c * l / 2).addScaledVector(UP, y), cw = W(wall), cr = RF(roof), rise = l * (.24 + .10 * r()), o = 1.16;
    for (const [p, q, t] of [[[-1, -1], [1, -1], w], [[1, 1], [-1, 1], w], [[1, -1], [1, 1], l], [[-1, 1], [-1, -1], l]]) k.quad(at(p[0], p[1], 0), at(q[0], q[1], 0), at(q[0], q[1], h), at(p[0], p[1], h), cw, [0, 0, t, 0, t, h, 0, h]);
    for (const e of [-1, 1]) { const g = at(e, 0, h + rise); k.quad(at(e, -1, h), at(e, 1, h), g, g, cw, [0, 2.7, l, 2.7, l / 2, 3.4, l / 2, 3.4]); }
    const sl = Math.hypot(l / 2 * o, rise * o); for (const e of [-1, 1]) { const y0 = h - rise * (o - 1), p = [at(-1.12, e * o, y0), at(1.12, e * o, y0), at(1.12, 0, h + rise), at(-1.12, 0, h + rise)]; k.quad(...p, cr, [0, sl, w * 1.12, sl, w * 1.12, 0, 0, 0]); k.beam(p[0], p[1], .10, .10, T()); }
    if (legs >= 0) k.box(at(0, 0, -.12), v().copy(d).multiplyScalar(w * 1.18), v(0, .18, 0), v().copy(x).multiplyScalar(l * 1.2), T(), .04); if (legs > 0) for (const a of [-1, 0, 1]) for (const c of [-1, 1]) k.tube([at(a * 1.05, c * 1.05, -legs), at(a * 1.05, c * 1.05, -.1)], .11, T(), 5);
  };
  const lamp = (k, p, b = .30) => { k.tube([p, v(p.x, p.y + 2.3, p.z)], .045, T(), 4); k.box(v(p.x, p.y + 2.4, p.z), v(.20, 0, 0), v(0, .26, 0), v(0, 0, .20), col(M.LAMP, LC.WARM, 1, b)); };
  // ---- the village: lanes of planks on stilts, houses down both sides, a pavilion with tiered roofs at the head of the pier
  const village = (cx, cz, yaw, lanes, len) => {
    const c = v(cx, 0, cz), [d, x] = axes(yaw), at = (a, b, y) => v(c.x, y, c.z).addScaledVector(d, a).addScaledVector(x, b), Y = 2.7, deck = (k, a0, b0, a1, b1, w) => { k.beam(at(a0, b0, Y), at(a1, b1, Y), w, .16, T(), { ch: .05 }); const n = Math.ceil(Math.hypot(a1 - a0, b1 - b0) / 5); for (let i = 0; i <= n; i++) { const t = i / n, p = at(lerp(a0, a1, t), lerp(b0, b1, t), 0), q = v(a1 - a0, 0, b1 - b0).normalize(); for (const e of [-1, 1]) { const o = at(lerp(a0, a1, t) - q.z * e * w * .42, lerp(b0, b1, t) + q.x * e * w * .42, 0); k.tube([v(o.x, H(o.x, o.z) - .4, o.z), v(o.x, Y + (i % 2 ? .1 : 1.05), o.z)], .09, T(), 5); } } };
    for (let q = 0; q < lanes; q++) { const b = (q - (lanes - 1) / 2) * 25; let k = K(); deck(k, -len / 2, b, len / 2, b, 2.4); for (let a = -len / 2 + 6; a < len / 2; a += 13) lamp(k, at(a, b + 1.05, Y), .26);
      let i = 0; for (const e of [-1, 1]) for (let a = -len / 2 + 4; a < len / 2 - 2;) { const w = 5.4 + r() * 4, l = 5.2 + r() * 2.6; { const o = at(a + w / 2, b + e * (2.2 + l / 2), 0); if (r() > .88 || !clear(o.x, o.z, 22)) { a += w + 1; continue; } if (i++ % 6 === 0) k = K(); const g = at(a + w / 2, b + e * (2.2 + l / 2), Y + .15 + r() * .25), two = r() < .16; if (two) house(k, g, d, w, l, 2.7, 0, r() * 4 | 0); house(k, two ? v(g.x, g.y + 2.75, g.z) : g, d, w * (two ? .96 : 1), l * (two ? .94 : 1), 2.6, two ? 0 : 3.4, r() < .22 ? 4 : r() * 4 | 0); if (two) for (const m of [-.5, .5]) for (const n of [-.5, .5]) { const o = v().copy(g).addScaledVector(d, m * w).addScaledVector(x, n * l); k.tube([v(o.x, -1.6, o.z), v(o.x, g.y, o.z)], .11, T(), 5); } foam.push([g.x, g.z, 2.2, .10]); } a += w + .7 + r() * 1.6; } }
    const k = K(); for (const a of [-len / 2, 0, len / 2]) deck(k, a, -(lanes - 1) * 12.5, a, (lanes - 1) * 12.5, 2.2); const e0 = (lanes - 1) * 12.5; deck(k, 0, e0, 0, e0 + 52, 2.8); for (let b = e0 + 8; b < e0 + 46; b += 9) lamp(k, at(1.2, b, Y), .34); deck(k, -9, e0 + 46, 9, e0 + 46, 3.4);
    { const g = at(0, e0 + 60, Y), kk = K(); kk.box(v(g.x, Y, g.z), v().copy(d).multiplyScalar(17), v(0, .3, 0), v().copy(x).multiplyScalar(17), T(), .04); for (const a of [-1, 1]) for (const b of [-1, 1]) { for (const m of [.95, .55]) kk.tube([v().copy(g).addScaledVector(d, a * 7.6 * m).addScaledVector(x, b * 7.6).setY(-2), v().copy(g).addScaledVector(d, a * 7.6 * m).addScaledVector(x, b * 7.6).setY(Y + 3.6)], .2, HP(3), 6); } let y = Y + 3.4; for (const [w, h] of [[10.4, 2.0], [7.6, 2.0], [4.9, 2.2], [2.6, 3.2]]) { const R = (q, yy) => [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([a, b]) => v(g.x, yy, g.z).addScaledVector(d, a * q).addScaledVector(x, b * q)); const lo = R(w, y), hi = R(w * .52, y + h); for (let i = 0; i < 4; i++) { const j = (i + 1) % 4; kk.quad(lo[i], lo[j], hi[j], hi[i], RF(0), [0, h * 1.6, w * 2, h * 1.6, w * 1.5, 0, w * .5, 0]); kk.beam(lo[i], lo[j], .22, .30, HP(4)); kk.beam(lo[i].clone().addScaledVector(UP, .1), hi[i].clone().addScaledVector(UP, .1), .20, .24, HP(4)); } y += h * .86; } kk.lathe(v(g.x, y + .2, g.z), [[.42, 0], [.55, .3], [.22, .9], [.30, 1.2], [.08, 2.0], [.02, 3.6]], HP(4), 10); for (const a of [-6, 6]) for (const b of [-6, 6]) lamp(kk, v().copy(g).addScaledVector(d, a).addScaledVector(x, b), .34); foam.push([g.x, g.z, 7, .12]); }
    for (let i = 0; i < 9; i++) { const a = -len / 2 + (i + .5) / 9 * len, b = (i % 2 ? 1 : -1) * ((lanes - 1) * 12.5 + 14 + r() * 9), p = at(a, b, 0); if (clear(p.x, p.z, 26) && Math.abs(a) > 14) longtail(p.x, p.z, yaw + (i % 2 ? 1 : -1) * 1.57 + (r() - .5) * .9, .95 + r() * .2); }
  };
  village(-352, -968, 2.30, 3, 104); village(446, -640, 1.25, 2, 78);
  for (const [x, z, yaw, n, m] of [[-505, -905, .5, 6, 4], [-250, -1085, 1.1, 5, 3], [556, -800, .4, 5, 4], [-400, 2205, .2, 6, 4], [-340, 2235, .5, 4, 3], [30, 1838, 1.0, 5, 4], [-350, 1962, .3, 5, 3], [-262, 60, 1.4, 6, 4], [-215, 130, 1.1, 4, 4], [150, 2040, .7, 5, 3], [-90, 1490, .3, 6, 4], [-545, 250, 1.4, 6, 4], [-615, 20, 1.2, 5, 4], [612, -300, .9, 4, 3], [-40, 1090, 1.3, 5, 4], [600, 470, .2, 6, 4], [-60, -440, .8, 6, 5], [-700, 720, 1.3, 6, 4]]) if (H(x, z) < -.7 && clear(x, z, 34)) farm(x, z, yaw, n, m);
  // ---- boats nosed in at the banks and beaches facing the road; huts above the tide line
  let boats = 0, huts = 0, moored = 0; for (let t = 0; t < 60000 && (boats < 70 || huts < 46 || moored < 150); t++) {
    const s = r() * track.length, u = (r() < .62 ? 1 : -1) * (46 + r() * 260); if (s > 2280 && s < track.sea[1] + 140 || s < 700 || s > track.sky.a + 300 && s < track.sky.b) continue;  const q = SEEN[r() ** 1.5 * SEEN.length | 0], pick = r() < .7, p = pick ? v(q[0] + (r() + r() - 1) * q[2] * 1.3, 0, q[1] + (r() + r() - 1) * q[2] * 1.3) : beside(s, u), h = H(p.x, p.z), gx = H(p.x + 5, p.z) - H(p.x - 5, p.z), gz = H(p.x, p.z + 5) - H(p.x, p.z - 5), gl = Math.hypot(gx, gz);
    if (h > -1.25 && h < -.55 && gl > .5 && boats < 70 && clear(p.x, p.z, 34) && free(p.x, p.z, 0) && bed.rock(p.x, p.z) > 9) { const k = p.x.toFixed(0), in0 = Math.atan2(gz, gx) + (r() - .5) * .5; if (taken(p, 9)) continue; r() < .55 ? longtail(p.x, p.z, in0, .95 + r() * .25) : outrigger(p.x, p.z, in0 + (r() < .4 ? Math.PI : 0), .85 + r() * .3); boats++; }
    else if (pick && h < -1.4 && moored < 150 && clear(p.x, p.z, 26) && bed.rock(p.x, p.z) > 12 && r() < .5 && !taken(p, 13)) { const a = .9 + (r() - .5) * .9; r() < .5 ? longtail(p.x, p.z, a, .95 + r() * .25) : outrigger(p.x, p.z, a, .9 + r() * .35); moored++; } // at anchor, all swung the same way by the tide
    else if (h > 1.35 && h < 2.6 && huts < 46 && bed.rock(p.x, p.z) > 8 && clear(p.x, p.z, 34) && free(p.x, p.z, 3.4) && !taken(p, 11)) { const k = huts % 5 ? hutKit : (hutKit = K()), a = Math.atan2(gz, gx) + (r() - .5) * .4 + Math.PI / 2, [d] = axes(a); house(k, v(p.x, h + .75, p.z), d, 4.6 + r() * 1.6, 4.2 + r(), 2.35, 1.3, 4, [3, 1, 3, 5][r() * 4 | 0]); lamp(k, v(p.x, h - .1, p.z).addScaledVector(d, 4), .3); huts++; }
  }
  // ---- the light at the end of the reef
  { const p = beside(8560, 400); let best = [p.x, H(p.x, p.z), p.z]; for (let i = 0; i < 400; i++) { const x = p.x + (r() - .5) * 220, z = p.z + (r() - .5) * 120, h = H(x, z); if (h > best[1] && free(x, z, 5)) best = [x, h, z]; } const [x, y, z] = best, k = K(), base = v(x, y - .6, z), band = (a, b, c) => { const R = h => lerp(3.3, 2.05, h / 25); k.lathe(base, [[R(a), a], [R((a + b) / 2), (a + b) / 2], [R(b), b]], c, 24); };
    k.lathe(base, [[5.4, 0], [5.4, 1.5], [4.6, 1.7], [3.4, 1.7]], col(M.CONC), 20); [[1.6, 6.4, 0], [6.4, 11.2, 3], [11.2, 16, 0], [16, 20.8, 3], [20.8, 25, 0]].forEach(([a, b, c]) => band(a, b, HP(c))); k.lathe(base, [[2.05, 25], [3.1, 25.2], [3.1, 25.5], [1.6, 25.5]], col(M.CONC), 20); for (let i = 0; i < 14; i++) { const a = i / 14 * 6.2832; k.tube([v(x + Math.cos(a) * 2.95, y + 24.9, z + Math.sin(a) * 2.95), v(x + Math.cos(a) * 2.95, y + 26, z + Math.sin(a) * 2.95)], .035, col(M.STEEL), 4); } k.lathe(base, [[1.5, 25.5], [1.5, 28.4]], [M.GLASS / 255, 45 / 255, 1, .1], 12); k.lathe(base, [[.7, 26], [.7, 27.9]], col(M.LAMP, LC.WARM, 1, .7), 10); k.lathe(base, [[1.9, 28.4], [1.5, 29.2], [.5, 30], [.12, 30.3], [.04, 31.6]], HP(3), 16);
    const kk = K(); house(kk, v(x + 10, H(x + 10, z + 3) + .5, z + 3), v(1, 0, 0), 8, 6, 2.8, .8, 0, 5); }
  return { boats, huts, moored };
  function taken(p, d) { taken.L ||= []; if (taken.L.some(o => Math.hypot(o.x - p.x, o.z - p.z) < d)) return true; taken.L.push(p); return false; }
}
let hutKit = null;
