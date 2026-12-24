// Hot-air balloons over the mesa: on race days half of Ochra comes to watch from up there. Patched and striped cloth, a flame that lights the envelope from inside now and then, and a slow drift that shows how still the high air is above all that speed.
import { THREE, U, litMaterial } from './lib.js';
/** [x, y, z, height in metres, pattern, colour, colour, colour]. None within seventy metres of the road */
const AT = [
  [-1010, 655, -120, 30, 0, 0, 3, 5], [-1290, 760, -420, 34, 3, 2, 5, 1], [-1160, 610, 210, 28, 1, 1, 3, 0], [-1560, 700, -60, 36, 2, 5, 2, 3], [-1480, 880, -760, 30, 4, 4, 5, 3],
  [-420, 640, 190, 30, 3, 0, 1, 7], [-60, 760, 330, 34, 0, 7, 3, 5], [210, 628, 236, 27, 1, 2, 3, 5], [620, 700, 250, 32, 4, 1, 0, 3],
  [-120, 690, -560, 33, 2, 0, 3, 1], [420, 780, -820, 30, 0, 2, 3, 6], [880, 652, -520, 30, 3, 5, 7, 0], [1330, 720, 90, 33, 1, 4, 5, 3], [1120, 840, -560, 28, 2, 6, 3, 4], [-620, 860, -620, 36, 3, 1, 5, 2], [-1840, 640, -620, 32, 0, 5, 3, 1],
];
function shape(gores, rows) {
  const P = [], N = [], T = [], I = [], v = () => new THREE.Vector3(), a = v(), b = v(), n = v();
  // from the mouth up: a cone that swells into a dome, as cloth does that hangs from its own lift
  const r = q => q < .46 ? .062 + .333 * Math.sin(q / .46 * 1.5708) ** 1.12 : .395 * Math.sqrt(Math.max(0, 1 - ((q - .46) / .54) ** 2.25)), at = (g, q, o) => { const w = g * Math.PI * 2, e = 1 + .045 * Math.abs(Math.cos(g * gores * Math.PI)) ** .7 * Math.sin(Math.min(1, q * 1.15) * 3.1416) - .012; return o.set(Math.cos(w) * r(q) * e, q, Math.sin(w) * r(q) * e); }, m = gores * 4;
  for (let j = 0; j <= rows; j++) { const q = 1 - (1 - j / rows) ** 1.25; for (let i = 0; i <= m; i++) { const g = i / m, p = at(g, q, v()), e = 1e-3; at(g + e, q, a).sub(p); at(g, Math.min(.9995, q + e), b).sub(at(g, Math.min(.9995, q + e) - e, n)); n.crossVectors(b, a).normalize(); if (j === rows) n.set(0, 1, 0); P.push(p.x, p.y, p.z); N.push(n.x, n.y, n.z); T.push(g, q); } }
  for (let j = 0; j < rows; j++) for (let i = 0; i < m; i++) { const k = j * (m + 1) + i; I.push(k, k + m + 1, k + 1, k + 1, k + m + 1, k + m + 2); }
  // basket, burner and the lines that carry them. The second number says which: 2 wicker, 3 steel, 4 rope
  const box = (c, x, y, z, w) => { for (const [d, s, t] of [[0, 1, 2], [1, 2, 0], [2, 0, 1]]) for (const e of [-1, 1]) { const h = [x, y, z], k = P.length / 3, nn = [0, 0, 0]; nn[d] = e; for (const [f, g] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { const q = [...c]; q[d] += e * h[d]; q[s] += f * h[s]; q[t] += g * h[t]; P.push(...q); N.push(...nn); T.push(f * .5 + .5, w + (g * .5 + .5) * .9); } e > 0 ? I.push(k, k + 1, k + 2, k, k + 2, k + 3) : I.push(k, k + 2, k + 1, k, k + 3, k + 2); } };
  box([0, -.215, 0], .046, .024, .034, 2); box([0, -.100, 0], .012, .012, .012, 3); for (const [x, z] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) box([x * .040, -.148, z * .029], .0016, .046, .0016, 4);
  for (let i = 0; i < 8; i++) { const w = i / 8 * 6.2832, k = P.length / 3, x0 = Math.cos(w) * .061, z0 = Math.sin(w) * .061, x1 = Math.cos(w) * .034, z1 = Math.sin(w) * .026, tx = -Math.sin(w) * .0013, tz = Math.cos(w) * .0013; for (const [x, y, z, e] of [[x0, .002, z0, 1], [x0, .002, z0, -1], [x1, -.104, z1, -1], [x1, -.104, z1, 1]]) { P.push(x + tx * e, y, z + tz * e); N.push(Math.cos(w), 0, Math.sin(w)); T.push(0, 4.5); } I.push(k, k + 1, k + 2, k, k + 2, k + 3); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(N, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(T, 2)); g.setIndex(I); return g;
}
export function buildBalloons() {
  const g = shape(20, 26), n = AT.length, A = new Float32Array(n * 4), B = new Float32Array(n * 2); AT.forEach((q, i) => { A.set(q.slice(4, 8), i * 4); B.set([i * 1.37 % 1, q[3]], i * 2); }); g.setAttribute('iA', new THREE.InstancedBufferAttribute(A, 4)); g.setAttribute('iB', new THREE.InstancedBufferAttribute(B, 2));
  const mat = litMaterial({ side: THREE.DoubleSide, uniforms: {}, vdecl: 'in vec4 iA;in vec2 iB;flat out ivec4 vA;flat out vec2 vB;', vmain: 'vA=ivec4(iA+.5);vB=iB;', decl: `flat in ivec4 vA;flat in vec2 vB;const vec3 SA[8]=vec3[8](vec3(.93,.36,.07),vec3(.02,.30,.33),vec3(.70,.045,.055),vec3(.86,.80,.68),vec3(.09,.075,.30),vec3(.88,.55,.05),vec3(.80,.20,.24),vec3(.03,.42,.38));
      vec3 pick(float h){return h<.36?SA[vA.y]:h<.66?SA[vA.z]:h<.86?SA[vA.w]:SA[3];}`,
    surf: `float d=length(uCam-vW),x=vUv.x*20.,y=vUv.y;vec2 px=vec2(fwidth(x),fwidth(y));if(px.x>8.)px.x=.01;
    if(y>1.5){s.albedo=y<3.?mix(vec3(.30,.17,.075),vec3(.52,.33,.16),step(.5,fract(floor(vUv.x*16.)*.5+floor(y*18.)*.5)))*(.8+.3*vnoise(vUv*40.)):y<4.?vec3(.30,.29,.28):vec3(.06);if(y>2.75&&y<3.)s.albedo=vec3(.16,.07,.03);s.rough=.8;}
    else{vec3 a=SA[vA.y],b=SA[vA.z],c=SA[vA.w],k;float gi=floor(x),f=px.x*.75+.01;
      if(vA.x==0){float w=mod(gi,4.);k=w<2.?a:w<3.?b:c;}
      else if(vA.x==1){float z=y*9.+abs(fract(x*.25)-.5)*2.6,i=floor(z);k=mod(i,3.)<1.?a:mod(i,3.)<2.?b:c;float e=min(fract(z),1.-fract(z)),w=fwidth(z);k=mix(k,(a+b+c)/3.,smoothstep(.8,3.,w));}
      else if(vA.x==2){k=y<.30?a:y<.36?c:y<.60?b:y<.66?c:y<.86?a:b;}
      else if(vA.x==3){vec2 q=vec2(floor(x*.5),floor(y*8.));float h=hash12(q+vec2(vA.y*7,vA.z*3));k=pick(h);vec2 l=vec2(fract(x*.5),fract(y*8.))-.5;float o=hash12(q+31.);if(o>.70)k=mix(k,pick(fract(h+.37)),step(abs(l.x)+abs(l.y),.34));else if(o>.45)k=mix(k,pick(fract(h+.5)),step(.5,fract(l.x*3.+.25)));}
      else{float r=length(vec2((fract(vUv.x*2.+.25)-.5)*4.4,(y-.56)*4.2)),an=atan(y-.56,(fract(vUv.x*2.+.25)-.5)*1.05);k=mix(a,b,step(r,.62));k=mix(k,b,step(r,1.25)*step(.72,r)*step(.5,fract(an*2.546)));k=y>.90||y<.12?c:k;}
      float sg=min(fract(x),1.-fract(x)),sr=abs(fract(y*16.)-.5),seam=max(smoothstep(.05+f,.01,sg)*min(1.,.07/f),smoothstep(.02+px.y*16.,.0,.5-sr)*.7*min(1.,.03/max(px.y*16.,.03)));
      k*=1.-.32*seam;k*=.93+.12*vnoise(vec2(x*1.3,y*31.));s.albedo=k;s.rough=.72;s.spec=vec3(.025);s.trans=1.15*(1.-.5*seam)*smoothstep(0.,.12,y+.04);
      /* the burner: a few seconds of flame, then a long quiet */
      float t=fract(uTime*.071+vB.x),fl=smoothstep(0.,.015,t)*smoothstep(.17,.13,t)*(.82+.18*sin(uTime*23.+vB.x*40.));s.emissive+=k*vec3(1.,.62,.28)*fl*(.95*exp(-y*3.2)+.18);}
    if(y>3.&&y<4.){float t=fract(uTime*.071+vB.x);s.emissive+=vec3(1.,.5,.16)*smoothstep(0.,.015,t)*smoothstep(.17,.13,t)*14.;}` });
  const m = new THREE.InstancedMesh(g, mat, n), M = new THREE.Matrix4(), Q = new THREE.Quaternion(), E = new THREE.Euler(), p = new THREE.Vector3(), z = new THREE.Vector3(); m.frustumCulled = false; m.name = 'balloons';
  const update = () => { const t = U.uTime.value; AT.forEach((q, i) => { const f = i * 2.1; p.set(q[0] + 9 * Math.sin(t * .043 + f), q[1] + 5 * Math.sin(t * .061 + f * 1.7), q[2] + 9 * Math.cos(t * .037 + f)); E.set(.022 * Math.sin(t * .31 + f), f + t * .012 * (i % 2 ? 1 : -1), .022 * Math.cos(t * .27 + f)); m.setMatrixAt(i, M.compose(p, Q.setFromEuler(E), z.setScalar(q[3]))); }); m.instanceMatrix.needsUpdate = true; };
  update(); return { mesh: m, update };
}
