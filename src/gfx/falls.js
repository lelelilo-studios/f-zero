// Waterfalls off the tall faces the road goes past. The rock itself decides where the water runs: each fall is traced down the real mesh, leaving it wherever it leans back.
import { THREE, material } from './lib.js';
/** the rock's outline in a thin upright slice: for each height the reach of the rock from (cx,cz) in direction az. obj: a level of a cliff LOD, already placed */
export function slice(obj, cx, cz, az, half = 1.6, step = 1.5, top = 190) {
  const G = obj.geometry, P = G.attributes.position, I = G.index.array, M = obj.matrixWorld.elements, n = P.count, d = [Math.cos(az), Math.sin(az)], X = slice.X?.n === obj ? slice.X.a : (() => { const a = new Float32Array(n * 3); for (let i = 0; i < n; i++) { a[i * 3] = P.getX(i) * M[0] + M[12]; a[i * 3 + 1] = P.getY(i) * M[5] + M[13]; a[i * 3 + 2] = P.getZ(i) * M[10] + M[14]; } slice.X = { n: obj, a }; return a; })();
  const rows = Math.ceil(top / step), out = new Float32Array(rows).fill(-1); // unrotated meshes: scale and offset are all there is
  for (let t = 0; t < I.length; t += 3) { let w0 = 1e9, w1 = -1e9, y0 = 1e9, y1 = -1e9, r1 = -1e9; const c = []; for (let q = 0; q < 3; q++) { const i = I[t + q] * 3, x = X[i] - cx, z = X[i + 2] - cz, y = X[i + 1], w = -x * d[1] + z * d[0], r = x * d[0] + z * d[1]; w0 = Math.min(w0, w); w1 = Math.max(w1, w); y0 = Math.min(y0, y); y1 = Math.max(y1, y); r1 = Math.max(r1, r); c.push([y, r]); }
    if (w1 < -half || w0 > half || r1 < 0) continue; for (let k = Math.max(0, Math.ceil(y0 / step)); k <= Math.min(rows - 1, Math.floor(y1 / step)); k++) { // reach at this height, by weighting the corners
      const y = k * step; let a = 0, b = 0; for (const [cy, cr] of c) { const e = 1 / (.05 + Math.abs(cy - y)); a += cr * e; b += e; } out[k] = Math.max(out[k], a / b); } }
  return { step, r: out };
}
/** where the rock is wet: middle of the rock x,z, direction, lip height (0: none) */
export const FU = { uFall: { value: Array.from({ length: 3 }, () => new THREE.Vector4()) } };
/** [rock, direction it faces, width at the lip] */
const SITES = [['needle3', 4.45, 6.5], ['leapB', .26, 6.5], ['needle7', 4.71, 4.6]];
const KEEP = { blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendEquation: THREE.AddEquation, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, transparent: true, depthWrite: false, side: THREE.DoubleSide };
const LIT = `vec3 lit(vec3 P,float sh,float th){vec3 V=normalize(uCam-P);float ph=.55+1.3*pow(sat(dot(-V,uSunDir)),4.);return mix(vec3(.60,.76,.82),vec3(.95,.98,1.),th)*(irradiance(vec3(0,1,0))*.50+uSunE*.125*ph*sh);}`;

export function buildFalls(near) {
  near.updateMatrixWorld(true); const P = [], F = [], K = [], I = [], M = [], foam = [], wet = [];
  for (const [name, az, w0] of SITES) {
    const lod = near.children.find(l => l.name === name); if (!lod) continue; const m = lod.levels[0].object, e = m.matrixWorld.elements, cx = e[12] + e[0] / 2, cz = e[14] + e[10] / 2, { r, step } = slice(m, cx, cz, az, w0 * .4), D = [Math.cos(az), Math.sin(az)], A = [-D[1], D[0]];
    let q = r.length - 1; while (q > 0 && r[q] < 0) q--; while (q > 8 && r[q] < Math.max(r[q - 6], r[q - 3]) - 3.5) q--; const lip = q * step, rock = y => { const x = Math.max(0, y / step), i = Math.min(r.length - 2, Math.floor(x)); return r[i] + (r[i + 1] - r[i]) * (x - i); };
    // follow a parcel of water down
    const line = []; let x = r[q] - 3, y = lip + 1.2, vx = 2.6, vy = -.5, t = 0, on = 1, s = 0; for (let n = 0; n < 4000 && y > -.6; n++) { const h = 1 / 60; if (n % 6 === 0 && (line.length || vy < -2.2 * vx)) line.push([x, y, t, on, s]); /* seen from where it turns down */ vy -= 9.8 * h * (on ? .75 : 1); vx *= 1 - .10 * h; const v = Math.hypot(vx, vy); if (v > 34) { vx *= 34 / v; vy *= 34 / v; } x += vx * h; y += vy * h; t += h; s += v * h; const w = rock(y) + .7; if (x <= w) { if (!on && vy < -14 && y > 4) M.push([cx + D[0] * w, y, cz + D[1] * w, 5 + w0 * .5, .55, D[0], D[1]]); if (w - x > .05) vy *= .93; x = w; vx = Math.max(vx * .9, .8); on = 1; } else if (x > w + .8) on = 0; }
    line.push([x, y, t, on, s]); const bx = cx + D[0] * x, bz = cz + D[1] * x, H = lip, cols = 8;
    for (let L = 0; L < 3; L++) { const b = P.length / 3, seed = name.length * 3.1 + L * 17.3 + az; line.forEach(([lx, ly, lt, lo], j) => { const f = Math.max(0, 1 - Math.max(0, ly) / H), wd = w0 * (L === 2 ? 1.1 + 3.2 * f : (L ? .75 : .9) * (.62 + 2.1 * f ** .8)) * .5, out = [0, .7 + 1.4 * f, 1.6 + 3 * f][L]; for (let i = 0; i <= cols; i++) { const a = i / cols * 2 - 1, k = lx + out * (1 - a * a) + (1 - a * a) * .5; P.push(cx + D[0] * k + A[0] * a * wd, ly, cz + D[1] * k + A[1] * a * wd); F.push(a, lt, wd, f); K.push(L, seed, lo); } if (j) for (let i = 0; i < cols; i++) { const p = b + (j - 1) * (cols + 1) + i; I.push(p, p + 1, p + cols + 2, p, p + cols + 2, p + cols + 1); } }); }
    for (let i = 0; i < 9; i++) { const g = i / 9 * 6.283; M.push([bx + D[0] * 3 + Math.cos(g) * w0 * 1.1, 2 + i % 3 * 3.2, bz + D[1] * 3 + Math.sin(g) * w0 * 1.1, 7 + w0 * (.9 + i % 4 * .35), .8, D[0], D[1]]); }
    foam.push([bx + D[0] * 2, bz + D[1] * 2, w0 * .9, 1]); wet.push(new THREE.Vector4(cx, cz, az, lip));
  }
  const G = new THREE.BufferGeometry(); G.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); G.setAttribute('aF', new THREE.Float32BufferAttribute(F, 4)); G.setAttribute('aK', new THREE.Float32BufferAttribute(K, 3)); G.setIndex(I);
  // the pattern is laid out in seconds of fall, not metres: lumps leave the lip close together and draw apart on the way down, as they do
  const water = new THREE.Mesh(G, material({ ...KEEP, vs: `in vec4 aF;in vec3 aK;out vec4 vF;out vec3 vK,vW;void main(){vec3 p=position;vF=aF;vK=aK;float s=sin(uTime*.7+aK.y+aF.y*1.1)*aF.w*aF.w*(aK.x>1.5?2.2:.7);p.x+=s;p.z-=s*.5;vW=p;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}`,
    pre: '', fs: LIT + `in vec4 vF;in vec3 vK,vW;void main(){float a=vF.x,t=vF.y-uTime,x=a*vF.z,f=vF.w;float wob=vnoise(vec2(vK.y,t*1.3))-.5;
      float n1=vnoise(vec2(x*.75+vK.y,t*2.1+wob)),n2=vnoise(vec2(x*2.1+vK.y*2.,t*4.7)),n3=vnoise(vec2(x*5.3,t*10.+vK.y)),st=n1*.5+n2*.32+mix(.5,n3,smoothstep(.03,.22,f))*.18,al,ed=1.-abs(a)-.20*(n2-.3);
      if(vK.x>1.5){al=smoothstep(0.,.8,ed)*smoothstep(.15,.8,vnoise(vec2(x*.35+vK.y,t*.9)))*.34*smoothstep(.12,.6,f);}
      else{float th=mix(.12,.50,f)+vK.x*.14-(vK.z>.5?.10:0.);al=smoothstep(th,th+.30,st)*smoothstep(0.,.30,ed)*mix(.96,.80,f);}
      al*=smoothstep(.0,.05,f-.045*n2-.02*a*a)*smoothstep(-.6,3.,vW.y);if(al<.006)discard;float sh=sunShadow(vW,uSunDir);oCol=vec4(applyFog(lit(vW,sh,sat(st*1.5-.05))*(.55+.75*st),vW)*al,al);}` }));
  const q = new THREE.InstancedBufferGeometry(); q.setAttribute('position', new THREE.Float32BufferAttribute([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], 3)); q.setIndex([0, 1, 2, 0, 2, 3]); q.instanceCount = M.length; q.setAttribute('iP', new THREE.InstancedBufferAttribute(new Float32Array(M.flatMap(m => m.slice(0, 4))), 4)); q.setAttribute('iD', new THREE.InstancedBufferAttribute(new Float32Array(M.flatMap((m, i) => [m[4], m[5], m[6], i * .377 % 1])), 4));
  const mist = new THREE.Mesh(q, material({ ...KEEP, vs: `in vec4 iP,iD;out vec2 vQ;out vec3 vW;out float vA,vS;void main(){float a=fract(uTime*.16+iD.w);vA=a;vS=iD.w;vQ=position.xy;vec3 c=iP.xyz+vec3(iD.y,.35,iD.z)*a*iP.w*.9,F=normalize(uCam-c),R=normalize(cross(vec3(0,1,0),F)),Up=cross(F,R);vec3 p=c+(R*position.x+Up*position.y)*iP.w*(.45+.75*a)+F*2.;p.y=max(p.y,.15);vW=p;vK0;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}`.replace('vK0;', 'vD=iD.x;').replace('out float vA,vS;', 'out float vA,vS,vD;'),
    pre: '', fs: LIT + `in vec2 vQ;in vec3 vW;in float vA,vS,vD;void main(){float r=length(vQ),n=fbm(vQ*1.5+vS*37.+vec2(0.,-uTime*.25));float al=smoothstep(1.,.1,r+(n-.5)*.8)*sin(vA*3.14159)*vD*.42*smoothstep(.1,2.5,vW.y);if(al<.004)discard;oCol=vec4(applyFog(lit(vW,sunShadow(vW,uSunDir),.8)*(.85+.3*n),vW)*al,al);}` }));
  const group = new THREE.Group(); for (const [o, n, k] of [[water, 'falls', 32], [mist, 'mist', 33]]) { o.frustumCulled = false; o.renderOrder = k; o.name = n; group.add(o); }
  wet.forEach((v, i) => FU.uFall.value[i]?.copy(v)); return { group, foam };
}
