// Where a grandstand would be there is a wall of the sea instead: a breaking wave a third of a kilometre long, skinned with ten thousand loose plates of
// mother-of-pearl, each hung from its top edge and free to swing. The wind writes on it all day. Craft going by tear a wake through it, and a gannet, drawn
// only by plates turned to show their gilded backs, flies along beside whoever comes past.
import { THREE, litMaterial } from './lib.js';
const v = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), ROWS = 30, W = 1.12, HP = Math.PI / 2;
export const WU = { uWake: { value: Array.from({ length: 6 }, () => new THREE.Vector4(-1e4, 0, 0, 0)) }, uBird: { value: new THREE.Vector4(300, 13, 0, 1) }, uGust: { value: .5 } };
/** the wave in section: across the road and up, b from 0 at its foot to 1 at the lip */
export const face = b => { const a = b * 1.72; return [27.2 + 20.5 * Math.sin(a), .9 + 21.6 * (1 - Math.cos(a)) / (1 - Math.cos(1.72))]; };
export function buildWaveWall({ F, K, col, M, LC, s0, s1, bay }) {
  const n = Math.floor((s1 - s0) / W), cum = [0], N = 200; for (let i = 1; i <= N; i++) { const p = face((i - 1) / N), q = face(i / N); cum.push(cum[i - 1] + Math.hypot(q[0] - p[0], q[1] - p[1])); } const len = cum[N], bAt = l => { let i = 0; while (i < N - 1 && cum[i + 1] < l) i++; return (i + (l - cum[i]) / (cum[i + 1] - cum[i])) / N; };
  const H = len / ROWS, cnt = n * ROWS, P = new Float32Array(cnt * 4), A = new Float32Array(cnt * 4), D = new Float32Array(cnt * 4); let k = 0, seed = 7; const R = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let i = 0; i < n; i++) { const s = s0 + (i + .5) * W, f = F(s); for (let j = 0; j < ROWS; j++) { const l1 = (j + 1) * H - .03, [u1, h1] = face(bAt(l1)), [u0, h0] = face(bAt(l1 - H * .9)), p = f.at(u1, h1), dn = v().subVectors(f.at(u0, h0), p).normalize(); P.set([p.x, p.y, p.z, R()], k * 4); A.set([f.t.x, f.t.y, f.t.z, s], k * 4); D.set([dn.x, dn.y, dn.z, l1 - H * .5], k * 4); k++; } }
  const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute([-.5, 0, 0, .5, 0, 0, .5, 1, 0, -.5, 1, 0], 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute([0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1], 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute([0, 0, 1, 0, 1, 1, 0, 1], 2)); g.setIndex([0, 1, 2, 0, 2, 3]); for (const [q, a] of [['iP', P], ['iA', A], ['iD', D]]) g.setAttribute(q, new THREE.InstancedBufferAttribute(a, 4)); g.instanceCount = cnt;
  // the bones behind it: a rib every bay, a rail under every fifth row, a pale membrane so that neither daylight nor black pinholes show between plates
  for (let s = s0, i = 0, kt = K(); s <= s1 + .1; s += bay, i++) { if (i % 7 === 6) kt = K(); const f = F(s), rg = []; for (let j = 0; j <= 14; j++) { const [u, h] = face(j / 14), [u2, h2] = face(Math.min(1, j / 14 + .01)), [u3, h3] = face(Math.max(0, j / 14 - .01)), l = Math.hypot(u2 - u3, h2 - h3), nu = (h2 - h3) / l, nh = -(u2 - u3) / l, t = .45 + 1.1 * (1 - j / 14); rg.push([[.22, .35], [.22, .35 + t], [-.22, .35 + t], [-.22, .35]].map(([w, d]) => f.at(u + nu * d, h + nh * d, w))); } kt.sweep(rg, col(M.WHITE)); if (s + bay <= s1 + .1) { const f2 = F(s + bay), sk = [f, f2].map(q => Array.from({ length: 15 }, (_, j) => { const [u, h] = face(j / 14); return q.at(u + .42, h - .30); })); kt.sweep(sk, col(M.WHITE, 0, .5), { closed: false, cap: false }); for (const b of [.02, .35, .68, .995]) { const [u, h] = face(b); kt.beam(f.at(u + .3, h - .2), f2.at(u + .3, h - .2), .26, .26, col(M.WHITE)); } const [ul, hl] = face(1); kt.beam(f.at(ul - .1, hl + .30), f2.at(ul - .1, hl + .30), .12, .16, col(M.LAMP, LC.WHITE, 1, .42)); } }
  const mat = litMaterial({ uniforms: WU, side: THREE.DoubleSide, vdecl: `in vec4 iP,iA,iD;uniform vec4 uWake[6],uBird;uniform float uGust;out vec3 vK;
    float seg(vec2 p,vec2 a,vec2 b,float ra,float rb){vec2 q=p-a,d=b-a;float h=clamp(dot(q,d)/dot(d,d),0.,1.);return length(q-d*h)-mix(ra,rb,h);}
    /* a gannet from the side and a little above: spear of a head, long cigar body, wedge tail, two crooked wings on one beat */
    float bird(vec2 p,float t){float w=sin(t),b=seg(p,vec2(-4.2,.0),vec2(3.6,.25),.55,1.05);b=min(b,seg(p,vec2(3.6,.25),vec2(6.2,.10),.95,.62));b=min(b,seg(p,vec2(6.2,.10),vec2(8.6,-.25),.55,.06));b=min(b,seg(p,vec2(-4.2,0.),vec2(-7.6,.15),.62,.12));
      vec2 e=vec2(-.4,5.0*w+1.4),h=vec2(-4.6,5.0*w+1.4+6.4*sin(t-.75));b=min(b,seg(p,vec2(1.2,.6),e+vec2(1.6,0.),1.5,1.15));b=min(b,seg(p,e+vec2(1.6,0.),h,1.15,.16));vec2 e2=vec2(1.6,3.6*w+.8),h2=vec2(-1.4,3.6*w+.8+5.*sin(t-.75));b=min(b,seg(p,vec2(2.,.4),e2+vec2(1.4,0.),1.1,.85));return min(b,seg(p,e2+vec2(1.4,0.),h2,.85,.12));}`,
    vmain: `float s=iA.w,b=iD.w,r=iP.w,t=uTime;vec3 A=iA.xyz,Dn=iD.xyz,Nn=normalize(cross(Dn,A));
      // wind: long swells that travel along the wall, cat's-paws on top of them, and a flutter of each plate's own
      float sw=vnoise(vec2(s*.030-t*.55,b*.10+t*.13)),cp=vnoise(vec2(s*.12-t*2.1,b*.24)),th=.10+uGust*(1.15*smoothstep(.30,.85,sw)+.55*cp*cp)+.10*sin(t*(5.+3.*r)+r*40.)*(.25+sw);
      for(int i=0;i<6;i++){float d=s-uWake[i].x,k=uWake[i].y;if(k<.02)continue;float a=-d;th+=k*(1.75*exp(-sq((a-2.)/9.))+step(0.,a)*exp(-a/42.)*(.75+.65*sin(a*.42-t*3.+r)));}
      th=min(th,1.75);float q=smoothstep(.45,-.45,bird(vec2((s-uBird.x)*uBird.w,b-uBird.y)/1.12,uBird.z)+(r-.5)*.35);th=mix(th,2.86+.12*sin(t*6.+r*30.),q);
      vec3 dr=Dn*cos(th)+Nn*sin(th);w=vec4(iP.xyz+A*position.x*${(W * .985).toFixed(3)}+dr*position.y*${(H * 1.07).toFixed(3)},1.);vN=normalize(Nn*cos(th)-Dn*sin(th));vK=vec3(r,q,dot(Nn,vN));`,
    decl: 'in vec3 vK;', surf: `float back=gl_FrontFacing?0.:1.;vec3 V=normalize(uCam-vW);float nv=sat(abs(dot(s.N,V))),r=vK.x;vec2 e=abs(vUv-.5);float ed=smoothstep(.47,.50,max(e.x,e.y));
      // thin layers of shell: the colour slides with the angle it is seen from
      vec3 pearl=mix(vec3(.80,.80,.78),.58+.30*cos(6.2832*(nv*.9+r*.22+vUv.y*.10+vec3(0.,.33,.62))),.42),gold=vec3(.96,.60,.22)*(.85+.25*r);
      s.N=normalize(s.N+(vec3(hash12(vec2(r,1.)),hash12(vec2(r,2.)),hash12(vec2(r,3.)))-.5)*.07+cross(s.N,vec3(0,1,0))*(vUv.x-.5)*.10);
      bool gilt=back>.5;s.albedo=gilt?gold:pearl;s.metal=gilt?.95:.72;s.rough=gilt?.24:.17;s.albedo*=1.-.42*ed*(1.-smoothstep(.10,.45,max(fwidth(vUv.x),fwidth(vUv.y))));s.ao=.80+.2*sat(vK.z);if(gilt)s.emissive=gold*.42;` });
  const m = new THREE.Mesh(g, mat); m.frustumCulled = false; m.name = 'wavewall'; m.matrixAutoUpdate = false; return m;
}
const near = [], wake = { x: 300, z: 0, d: 1 };
/** each frame: who is going past, and where the bird is */
export function driveWall(race, dt, s0, s1, tr) {
  const P = race.player, U = WU.uWake.value; near.length = 0; for (const c of race.craft) { const s = c.s; if (!c.dead && s > s0 - 60 && s < s1 + 160) near.push(c); } near.sort((a, b) => (b === P) - (a === P)); for (let i = 0; i < 6; i++) { const c = near[i], w = U[i]; if (c) { w.x = c.s; w.y += (Math.min(1, Math.max(0, c.speed - 14) / 130) - w.y) * (1 - Math.exp(-dt * 6)); } else { w.y *= Math.exp(-dt * 1.6); w.x += 60 * dt; } }
  const by = P && !P.dead && P.speed > 45 && P.s > s0 - 140 && P.s < s1 + 80; let go; if (by) go = Math.max(P.speed * 1.0, 20) + (P.s + 26 - wake.x) * 1.8; else { if (wake.x > s1 - 25) wake.d = -1; if (wake.x < s0 + 25) wake.d = 1; go = wake.d * 11; } if (by && P.s < s0 - 60 && Math.abs(wake.x - s0) > 60) wake.x = s0 - 20; wake.v = (wake.v ?? 0) + (go - (wake.v ?? 0)) * (1 - Math.exp(-dt * 5)); wake.x = Math.max(s0 - 40, Math.min(s1 + 40, wake.x + wake.v * dt)); wake.z = (wake.z + dt * (5.2 + Math.min(9, Math.abs(wake.v) * .06))) % 6.28318530718; WU.uBird.value.set(wake.x, 13 + 1.6 * Math.sin(wake.x * .031), wake.z, wake.v < 0 ? -1 : 1);
}
