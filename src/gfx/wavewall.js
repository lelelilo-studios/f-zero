// Where a grandstand would be there is a wall of the sea instead: a breaking wave a third of a kilometre long, skinned with twenty thousand loose plates of
// mother-of-pearl, each hung from its top edge and free to swing. The wind writes on it all day. Craft going by tear a wake through it, and a gannet, drawn
// only by plates turned to show their gilded backs, flies along beside whoever comes past.
import { THREE, litMaterial } from './lib.js';
const v = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), ROWS = 42, W = .84, HP = Math.PI / 2;
export const WU = { uWake: { value: Array.from({ length: 6 }, () => new THREE.Vector4(-1e4, 0, 0, 0)) }, uBird: { value: new THREE.Vector4(300, 13, 0, 1) }, uGust: { value: .5 }, uEyeP: { value: new THREE.Vector4(0, 0, 0, 0) }, uEyeF: { value: new THREE.Vector3(1, 0, 0) } };
/** the wave in section: across the road and up, b from 0 at its foot to 1 at the lip */
export const face = b => { const a = b * 1.72; return [27.2 + 20.5 * Math.sin(a), .9 + 21.6 * (1 - Math.cos(a)) / (1 - Math.cos(1.72))]; };
export function buildWaveWall({ F, K, col, M, LC, s0, s1, bay }) {
  const n = Math.floor((s1 - s0) / W), cum = [0], N = 200; for (let i = 1; i <= N; i++) { const p = face((i - 1) / N), q = face(i / N); cum.push(cum[i - 1] + Math.hypot(q[0] - p[0], q[1] - p[1])); } const len = cum[N], bAt = l => { let i = 0; while (i < N - 1 && cum[i + 1] < l) i++; return (i + (l - cum[i]) / (cum[i + 1] - cum[i])) / N; };
  const H = len / ROWS, cnt = n * ROWS, P = new Float32Array(cnt * 4), A = new Float32Array(cnt * 4), D = new Float32Array(cnt * 4); let k = 0, seed = 7; const R = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let i = 0; i < n; i++) { const s = s0 + (i + .5) * W, f = F(s); for (let j = 0; j < ROWS; j++) { const l1 = (j + 1) * H - .03, [u1, h1] = face(bAt(l1)), [u0, h0] = face(bAt(l1 - H * .9)), p = f.at(u1, h1), dn = v().subVectors(f.at(u0, h0), p).normalize(); P.set([p.x, p.y, p.z, R()], k * 4); A.set([f.t.x, f.t.y, f.t.z, s], k * 4); D.set([dn.x, dn.y, dn.z, l1 - H * .5], k * 4); k++; } }
  const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute([-.5, 0, 0, .5, 0, 0, .5, 1, 0, -.5, 1, 0], 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute([0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1], 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute([0, 0, 1, 0, 1, 1, 0, 1], 2)); g.setIndex([0, 1, 2, 0, 2, 3]); for (const [q, a] of [['iP', P], ['iA', A], ['iD', D]]) g.setAttribute(q, new THREE.InstancedBufferAttribute(a, 4)); g.instanceCount = cnt;
  // the bones behind it: a rib every bay, a rail under every fifth row, a sea-dark membrane so that neither daylight nor black pinholes show between plates
  for (let s = s0, i = 0, kt = K(); s <= s1 + .1; s += bay, i++) { if (i % 7 === 6) kt = K(); const f = F(s), rg = []; for (let j = 0; j <= 14; j++) { const [u, h] = face(j / 14), [u2, h2] = face(Math.min(1, j / 14 + .01)), [u3, h3] = face(Math.max(0, j / 14 - .01)), l = Math.hypot(u2 - u3, h2 - h3), nu = (h2 - h3) / l, nh = -(u2 - u3) / l, t = .45 + 1.1 * (1 - j / 14); rg.push([[.22, .35], [.22, .35 + t], [-.22, .35 + t], [-.22, .35]].map(([w, d]) => f.at(u + nu * d, h + nh * d, w))); } kt.sweep(rg, col(M.DEEP)); if (s + bay <= s1 + .1) { const f2 = F(s + bay), sk = [f, f2].map(q => Array.from({ length: 15 }, (_, j) => { const [u, h] = face(j / 14); return q.at(u + .42, h - .30); })); kt.sweep(sk, col(M.DEEP), { closed: false, cap: false }); for (const b of [.02, .35, .68, .995]) { const [u, h] = face(b); kt.beam(f.at(u + .3, h - .2), f2.at(u + .3, h - .2), .26, .26, col(M.DEEP)); } const [ul, hl] = face(1); kt.beam(f.at(ul - .1, hl + .30), f2.at(ul - .1, hl + .30), .12, .16, col(M.LAMP, LC.WHITE, 1, .42)); } }
  const mat = litMaterial({ uniforms: WU, side: THREE.DoubleSide, vdecl: `in vec4 iP,iA,iD;uniform vec4 uWake[6],uBird;uniform vec4 uEyeP;uniform vec3 uEyeF;uniform float uGust;out vec4 vK;out float vB;
    float seg(vec2 p,vec2 a,vec2 b,float ra,float rb){vec2 q=p-a,d=b-a;float h=clamp(dot(q,d)/dot(d,d),0.,1.);return length(q-d*h)-mix(ra,rb,h);}
    /* a gannet from the side and a little above: spear of a head, long cigar body, wedge tail, two crooked wings on one beat */
    float bird(vec2 p,float t,out float tip){float w=sin(t),b=seg(p,vec2(-4.2,.0),vec2(3.6,.25),.55,1.05);b=min(b,seg(p,vec2(3.6,.25),vec2(6.2,.10),.95,.62));b=min(b,seg(p,vec2(6.2,.10),vec2(8.6,-.25),.55,.06));b=min(b,seg(p,vec2(-4.2,0.),vec2(-7.6,.15),.62,.12));
      float bd=b;vec2 e=vec2(-.6,4.2*w+1.2),h=vec2(-5.6,4.2*w+1.2+5.6*sin(t-.75));b=min(b,seg(p,vec2(1.2,.6),e+vec2(1.6,0.),1.5,1.15));b=min(b,seg(p,e+vec2(1.6,0.),h,1.15,.16));vec2 e2=vec2(3.0,3.0*w+1.6),h2=vec2(1.6,3.0*w+1.6+5.2*sin(t-.75));b=min(b,seg(p,vec2(2.,.4),e2+vec2(1.4,0.),1.1,.85));/* the outer third of each wing is dark bronze */tip=max(smoothstep(3.0,2.4,length(p-h)),smoothstep(2.7,2.1,length(p-h2)))*step(.25,bd);return min(b,seg(p,e2+vec2(1.4,0.),h2,.85,.12));}`,
    vmain: `float s=iA.w,b=iD.w,r=iP.w,t=uTime;vec3 A=iA.xyz,Dn=iD.xyz,Nn=normalize(cross(Dn,A));
      // wind: long swells that travel along the wall, cat's-paws on top of them, and a flutter of each plate's own
      float sw=vnoise(vec2(s*.030-t*.55,b*.10+t*.13)),cp=vnoise(vec2(s*.12-t*2.1,b*.24)),th=.10+uGust*(1.15*smoothstep(.30,.85,sw)+.55*cp*cp)+.10*sin(t*(5.+3.*r)+r*40.)*(.25+sw);
      for(int i=0;i<6;i++){float d=s-uWake[i].x,k=uWake[i].y;if(k<.02)continue;float a=-d;th+=k*(1.15*exp(-sq((a-2.)/9.))+step(0.,a)*exp(-a/42.)*(.42+.40*sin(a*.42-t*3.+r)));}
      th=min(th,1.35);
      // the gannet. For whoever is racing past it is drawn the way it looks from the seat, so it keeps its shape at any angle; otherwise it wanders along the wall
      vec2 bp;if(uEyeP.w>0.){vec3 rl=iP.xyz+Dn*.4-uEyeP.xyz;float az=max(dot(rl,uEyeF),1.);bp=vec2((.64-dot(rl,vec3(-uEyeF.z,0.,uEyeF.x))/az)/(.0345*uEyeP.w),(rl.y/az-.172)/(.0280*uEyeP.w));if(az<=1.)bp=vec2(99.);}else bp=vec2((s-uBird.x)*uBird.w,b-uBird.y)/(1.3*max(-uEyeP.w,.01));
      float tip,q=smoothstep(.30,-.30,bird(bp,uBird.z,tip)+(r-.5)*.18);
      vec3 dr=Dn*cos(th*(1.-q))+Nn*sin(th*(1.-q));const float HH=${(H * 1.07).toFixed(3)};vec3 md=iP.xyz+dr*HH*.5,nr=cross(A,dr)*-1.;float fl=q*3.14159;vec3 d2=dr*cos(fl)+nr*sin(fl);/* a plate that turns spins about its own middle, so the gilded side lies where the pearl was */
      vB=b/${len.toFixed(2)};w=vec4(md+A*position.x*${(W * .985).toFixed(3)}+d2*(position.y-.5)*HH,1.);vN=normalize(cross(A,d2)*-1.);vK=vec4(r,q+4.*step(.5,tip),dot(Nn,vN),s+b*1.7);`,
    decl: 'in vec4 vK;in float vB;', surf: `float back=gl_FrontFacing?0.:1.;vec3 V=normalize(uCam-vW);float nv=sat(abs(dot(s.N,V))),r=vK.x;vec2 e=abs(vUv-.5);float ed=smoothstep(.47,.50,max(e.x,e.y));
      // thin layers of shell: the colour slides with the angle it is seen from
      vec3 pearl=mix(vec3(.62,.66,.70),.50+.42*cos(6.2832*(nv*1.15+r*.10+vUv.y*.06+vK.w*.021-uTime*.05+vec3(0.,.33,.62))),.55);
      // the plates are dyed as the sea is: deep at the foot, green where light comes through the wall, white along the breaking lip, with long streaks of foam drawn up the face
      float fo;{float fm=vnoise(vec2(vK.w*.35,vB*3.))*.6+vnoise(vec2(vK.w*1.3+3.,vB*7.))*.4,ft=smoothstep(.46,.66,fm+vB*.30-.12)*.55;fo=clamp(smoothstep(.62,.94,vB+.14*(fm-.5))+ft*smoothstep(.05,.4,vB),0.,1.);pearl=mix(pearl*mix(vec3(.05,.17,.27),vec3(.12,.62,.66),smoothstep(.02,.52,vB)),mix(pearl,vec3(.90,.93,.93),.62),fo);}vec3 gold=vec3(.96,.60,.22)*(.85+.25*r);
      s.N=normalize(s.N+(vec3(hash12(vec2(r,1.)),hash12(vec2(r,2.)),hash12(vec2(r,3.)))-.5)*.07+cross(s.N,vec3(0,1,0))*(vUv.x-.5)*.10);
      bool gilt=back>.5;s.albedo=gilt?gold:pearl;s.metal=gilt?.95:.72-.45*fo;s.rough=gilt?.24:.17;s.albedo*=1.-.42*ed*(1.-smoothstep(.10,.45,max(fwidth(vUv.x),fwidth(vUv.y))));s.ao=.80+.2*sat(vK.z);if(gilt){bool dark=vK.y>3.5;float sh=.45+.75*fract(r*7.3);gold=mix(vec3(.98,.52,.13),vec3(1.,.74,.36),fract(r*3.7))*sh;s.albedo=dark?vec3(.16,.055,.025):gold;s.emissive=dark?vec3(.10,.028,.010):gold*.30;s.rough=.30;s.mask=.0;}` });
  const m = new THREE.Mesh(g, mat); m.frustumCulled = false; m.name = 'wavewall'; m.matrixAutoUpdate = false; return m;
}
const near = [], wake = { x: 300, z: 0, d: 1 };
/** each frame: who is going past, and where the bird is */
export function driveWall(race, dt, s0, s1, tr) {
  const P = race.player, U = WU.uWake.value; near.length = 0; for (const c of race.craft) { const s = c.s; if (!c.dead && s > s0 - 60 && s < s1 + 160) near.push(c); } near.sort((a, b) => (b === P) - (a === P)); for (let i = 0; i < 6; i++) { const c = near[i], w = U[i]; if (c) { w.x = c.s; w.y += (Math.min(1, Math.max(0, c.speed - 14) / 130) - w.y) * (1 - Math.exp(-dt * 6)); } else { w.y *= Math.exp(-dt * 1.6); w.x += 60 * dt; } }
  const by = P && !(P.dead > 0) && P.speed > 45 && P.s > s0 - 110 && P.s < s1 - 26, E = WU.uEyeP.value, m = wake.m ?? -1; if (wake.x > s1 - 25) wake.d = -1; if (wake.x < s0 + 25) wake.d = 1;
  // it folds up where it was and opens again beside the player
  wake.g = Math.max(0, Math.min(1, (wake.g ?? 1) + dt * ((by ? 1 : -1) === m ? 2.6 : -5))); if (wake.g <= 0) wake.m = by ? 1 : -1; const g = wake.g * wake.g * (3 - 2 * wake.g), k = m > 0 ? 1 : 0;
  if (P && k) { const f = tr.surface(P.s, P.u * .7 + 2, wake.f ||= tr.newFrame()), l = Math.hypot(f.t[0], f.t[2]); WU.uEyeF.value.set(f.t[0] / l, 0, f.t[2] / l); E.set(f.p[0] - f.t[0] * 8, f.p[1] + 2.4, f.p[2] - f.t[2] * 8, Math.max(.01, g)); } else E.w = -Math.max(.01, g);
  wake.x += wake.d * 11 * dt; wake.z = (wake.z + dt * (k ? 11 : 5.2)) % 6.28318530718; WU.uBird.value.set(wake.x, 15 + 1.4 * Math.sin(wake.x * .031), wake.z, wake.d);
}
