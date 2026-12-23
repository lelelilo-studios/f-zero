// The shallows: the shape of the sea floor (which the ocean shader reads to colour the water), the sand where it comes up for air, and what grows on it.
import { THREE, U, litMaterial, material } from './lib.js';
import { rng } from '../sim.js';
import { LAYER } from './pipeline.js';
import { pass, draw } from './fullscreen.js';
const lerp = (a, b, t) => a + (b - a) * t, clamp = (x, a, b) => x < a ? a : x > b ? b : x;
export const BU = { tBed: { value: null }, tFar: { value: null }, uBedR: { value: new THREE.Vector4(0, 0, 1, 0) } };
/** how far up the beach the last wave has run, in metres above the still sea. Sand and sea shaders both use it, so the film on one meets the foam on the other */
export const SWASH = `float swash(vec2 p){float n=vnoise(p*.045)*6.28+vnoise(p*.012)*11.,k=.5+.5*sin(uTime*.62+n);return -.10+.42*k*k*(.55+.7*vnoise(p*.13+4.));}`;

/** read assets/bed.png: metres above the sea, and how much coral. rock: the shore map, for the distance to the nearest cliff */
export function readBed(img, shore, [x0, z0, W]) {
  const n = img.width, px = i => { const c = document.createElement('canvas'); c.width = c.height = n; const g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(i, 0, 0, n, n); return g.getImageData(0, 0, n, n).data; }, d = px(img), H = new Float32Array(n * n), half = new Uint16Array(n * n * 2), th = THREE.DataUtils.toHalfFloat, lut = new Float32Array(256), hl = new Uint16Array(256), cl = new Uint16Array(256);
  for (let i = 0; i < 256; i++) { const e = i / 255; lut[i] = e < .75 ? -16 * (1 - e / .75) ** 2 : 4 * ((e - .75) / .25) ** 2; hl[i] = th(lut[i]); cl[i] = th(e); }
  for (let i = 0, q = 0; i < H.length; i++, q += 4) { H[i] = lut[d[q]]; half[i * 2] = hl[d[q]]; half[i * 2 + 1] = cl[d[q + 1]]; }
  const t = new THREE.DataTexture(half, n, n, THREE.RGFormat, THREE.HalfFloatType); t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.generateMipmaps = true; t.anisotropy = 4; t.needsUpdate = true; BU.tBed.value = t; BU.uBedR.value.set(x0, z0, 1 / W, 1);
  const s = px(shore), K = W / n, at = (A, x, z) => { const a = clamp((x - x0) / K - .5, 0, n - 1.001), b = clamp((z - z0) / K - .5, 0, n - 1.001), i = a | 0, j = b | 0, p = a - i, q = b - j, o = j * n + i; return lerp(lerp(A(o), A(o + 1), p), lerp(A(o + n), A(o + n + 1), p), q); };
  return { n, K, x0, z0, W, H, height: (x, z) => at(i => H[i], x, z), rock: (x, z) => at(i => s[i * 4] / 255 * 64, x, z) };
}

/** the far islands have shallows too. They are seen from above on the way up, and need no more than a soft ring: the outline of the rock, spread by a hundred metres or two */
export function farShallows(gl, group, half = 13000, n = 1024) {
  const O = { type: THREE.HalfFloatType, format: THREE.RGFormat, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false }, a = new THREE.WebGLRenderTarget(n, n, O), b = new THREE.WebGLRenderTarget(n, n, { ...O, depthBuffer: false }), cam = new THREE.OrthographicCamera(-half, half, half, -half, 1, 2000), sw = [];
  const m = material({ side: THREE.DoubleSide, vs: `void main(){mat4 M=modelMatrix;
#ifdef USE_INSTANCING
M=M*instanceMatrix;
#endif
gl_Position=projectionMatrix*viewMatrix*M*vec4(position,1);}`, fs: 'void main(){oCol=vec4(1);}' }); group.traverse(o => { if (o.isMesh) { sw.push([o, o.material]); o.material = o.userData.mask || m; } });
  cam.up.set(0, 0, 1); cam.position.set(0, 1000, 0); cam.lookAt(0, 0, 0); cam.updateMatrixWorld(true); gl.setRenderTarget(a); gl.setClearColor(0, 0); gl.clear(true, true, false); group.updateMatrixWorld(true); gl.render(group, cam); for (const [o, k] of sw) o.material = k; m.dispose();
  const q = pass(`uniform sampler2D t;uniform vec2 d;uniform float uCut;void main(){vec2 s=vec2(0),w=vec2(0);for(int i=-24;i<=24;i++){float x=float(i);vec2 k=vec2(exp(-x*x/22.),exp(-x*x/150.));s+=k*textureLod(t,vUv+d*x,0.).rg;w+=k;}s/=w;/* the port, the old waterfront and the harbour are dredged */if(uCut>.5){vec2 p=(vUv-.5)*${(2 * half).toFixed(1)};p.x=-p.x;s*=1.-.92*max(smoothstep(1180.,1020.,abs(p.x+330.))*smoothstep(-2360.,-2200.,p.y)*smoothstep(-1700.,-1900.,p.y),smoothstep(620.,430.,length((p-vec2(-120.,-2800.))*vec2(1.,.9))));}o=vec4(s,0,1);}`, { uCut: { value: 0 }, t: { value: null }, d: { value: new THREE.Vector2() } });
  q.uniforms.t.value = a.texture; q.uniforms.d.value.set(1 / n, 0); draw(gl, q, b); q.uniforms.t.value = b.texture; q.uniforms.d.value.set(0, 1 / n); q.uniforms.uCut.value = 1; draw(gl, q, a); b.dispose(); q.dispose(); gl.setRenderTarget(null); BU.tFar.value = a.texture; BU.FAR = half;
}

const sandMaterial = tex => litMaterial({
  side: THREE.FrontSide, uniforms: { ...BU, tN2: { value: tex.scrub_n }, tG: { value: tex.scrub_d } }, decl: 'uniform sampler2D tN2,tG;' + SWASH,
  surf: `vec3 P=vW;float d=length(uCam-P),n1=fbm(P.xz*.11),n2=vnoise(P.xz*.9),n3=vnoise(P.xz*3.7),y=P.y+(n1-.5)*.25;
    vec3 dry=mix(vec3(.70,.615,.475),vec3(.86,.785,.655),n1*.7+n2*.3)*(.94+.12*n3);
    // above the reach of the tide: vines, fallen fronds and thin grass, thicker towards the middle
    float gr=smoothstep(1.15,2.3,y+(n1-.5)*1.7+(n2-.5)*.7),lit=dot(texture(tG,P.xz*.16).rgb,vec3(.33));vec3 veg=mix(vec3(.13,.115,.052),vec3(.075,.105,.030),smoothstep(.3,.7,vnoise(P.xz*.33+7.)))*(.45+4.5*lit);dry=mix(dry,veg,gr*smoothstep(.02,.12,lit+gr*.10-.02)*.92);
    float wr=exp(-sq((y-.88-.10*n2)/.045))*smoothstep(.45,.7,vnoise(P.xz*vec2(.7,.8)+3.));dry*=1.-.62*wr;
    // where the last waves have been it stays dark, then shines; the film itself ends in a line of foam
    float run=swash(P.xz),wet=smoothstep(.46,.20,y),film=smoothstep(.05,-.03,P.y-run);s.albedo=dry*mix(vec3(1.),vec3(.60,.575,.54),wet);s.rough=mix(.94,mix(.42,.10,film),wet);s.spec=vec3(mix(.03,.045,wet));
    vec2 e=vec2(.35,0.);vec2 g=(vec2(vnoise((P.xz+e.xy)*.9)-n2,vnoise((P.xz+e.yx)*.9)-n2)*.34+(texture(tN2,P.xz*.07).xy-.5)*.40*smoothstep(260.,40.,d))*(1.-.92*wet);s.N=normalize(s.N+vec3(-g.x,0.,-g.y)*.55);
    float lace=smoothstep(.45,.75,vnoise(P.xz*2.3+uTime*.05)*.6+vnoise(P.xz*6.1)*.4),fo=exp(-sq((P.y-run)/.030))*(.35+.65*lace)+film*lace*.35*smoothstep(-.35,0.,P.y-run);s.albedo=mix(s.albedo,vec3(.78),sat(fo)*.85);s.rough=mix(s.rough,.75,sat(fo));
    s.shadow=1.;s.extra=uSunE*vec3(1.,.9,.72)*.012;` });

/** one coconut palm in unit form; t: how far up the stem, or along the frond */
function palmGeometry(fine) {
  const P = [], T = [], I = [], rows = fine ? 9 : 3, sides = fine ? 7 : 4, nf = fine ? 21 : 13, seg = fine ? 7 : 3; let n = 0;
  // position: x,y,z in the part's own frame. aT: part (0 stem, 1 frond), along, across, which frond
  for (let i = 0; i <= rows; i++) for (let j = 0; j < sides; j++) { const a = j / sides * 6.2832; P.push(Math.cos(a), i / rows, Math.sin(a)); T.push(0, i / rows, j / sides, 0); n++; if (i < rows) { const q = i * sides + j, r = i * sides + (j + 1) % sides; I.push(q, q + sides, r, r, q + sides, r + sides); } }
  for (let f = 0; f < nf; f++) for (const e of [-1, 1]) { const b = n; for (let i = 0; i <= seg; i++) for (const x of [0, 1]) { P.push(x * e, i / seg, 0); T.push(1, i / seg, x * e, (f + .5) / nf); n++; } for (let i = 0; i < seg; i++) { const q = b + i * 2; e > 0 ? I.push(q, q + 1, q + 3, q, q + 3, q + 2) : I.push(q, q + 3, q + 1, q, q + 2, q + 3); } }
  return [P, T, I];
}
const PALM_V = `in vec4 aT,iP,iR;out vec3 vW,vN;out vec4 vT;out float vS;
void main(){float h=iP.w,sd=iR.z,ca=cos(iR.x),sa=sin(iR.x);float gust=sin(uTime*.9+iP.x*.021+iP.z*.017)*.5+sin(uTime*2.1+sd*40.)*.22;
  // the stem starts out leaning and bends back towards the light
  vec2 ld=vec2(ca,sa);float bend=iR.y+gust*.012;
  #define STEM(t) (iP.xyz+vec3(ld.x,0.,ld.y)*h*bend*(1.55*(t)-.62*(t)*(t))+vec3(0.,h*(t)*(1.-.35*bend*bend*(t)),0.))
  vec3 p,n;if(aT.x<.5){float t=aT.y;vec3 c=STEM(t);float r=mix(.135,.085,t)*(1.+1.1*exp(-t*11.))*(h/12.);p=c+vec3(position.x,0.,position.z)*r;n=vec3(position.x,.1,position.z);}
  else{float l=aT.y,x=aT.z,f=aT.w,az=f*6.2832*34.09+sd*9./* a golden-angle spiral for 13 fronds and for 21 alike */,old=fract(f*7.7+sd*3.);old=mix(old,f,.75);
    // young fronds stand up in the middle of the crown, old ones hang below it
    float el=mix(1.25,-.62,pow(old,.85)),L=mix(3.1,5.1,smoothstep(0.,.35,old))*mix(1.,.86,smoothstep(.8,1.,old))*iR.w;vec3 o=vec3(cos(az),0.,sin(az)),d=o*cos(el)+vec3(0.,sin(el),0.);
    float drop=mix(1.0,2.4,old)*(1.+.10*gust);vec3 c=STEM(1.)+d*L*l-vec3(0.,drop*l*l*(.5+.5*l),0.)+o*gust*.10*l*l;vec3 tn=normalize(d*L-vec3(0.,drop*(l+1.5*l*l),0.)),sdw=normalize(cross(tn,vec3(0.,1.,.001))),upw=cross(sdw,tn);
    float tw=.35*sin(f*91.+sd*13.)+gust*.10;sdw=sdw*cos(tw)+upw*sin(tw);upw=cross(sdw,tn);float w=(.12+.88*pow(sin(3.1416*clamp(.14+.80*l,0.,1.)),.6))*.80*iR.w;
    #ifdef SHADOW
    w*=.62;
    #endif
    p=c+(sdw*x-upw*abs(x)*(.42+.5*old))*w+tn*abs(x)*w*.35;n=normalize(upw+sdw*x*.55);}
  vT=aT;vS=sd;vW=p;vN=n;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}`;
const palmMaterial = soft => material({ defines: { CUT: soft ? '.06' : '.45' }, // without multisampling a leaf is there or it is not
  side: THREE.DoubleSide, vs: PALM_V, alphaToCoverage: true, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.ZeroFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.ZeroFactor,
  fs: `in vec3 vW,vN;in vec4 vT;in float vS;void main(){if(vW.y<uClipY)discard;float al=1.;vec3 V=normalize(uCam-vW),N=normalize(vN);if(dot(N,V)<0.)N=-N;Surf s=newSurf(N);
    if(vT.x<.5){float r=vT.y*34.+vnoise(vec2(vT.z*6.,vT.y*30.))*.5,k=abs(fract(r)-.5)*2.;float lod=smoothstep(.4,1.2,fwidth(r));s.albedo=mix(vec3(.19,.165,.135),vec3(.105,.088,.070),mix(smoothstep(.55,1.,k),.4,lod))*(.75+.5*vnoise(vec2(vT.z*8.,vT.y*50.)));s.rough=.85;s.ao=mix(.55,1.,smoothstep(1.,.86,vT.y));}
    else{float l=vT.y,x=abs(vT.z),q=l*42.-x*2.1+vS*9.,fw=fwidth(q),wd=.86-.44*x*x-.25*smoothstep(.75,1.,l),e=wd*.5-abs(fract(q)-.5);al=mix(sat(e/max(fw,.02)+.5),wd*.92,smoothstep(.35,1.,fw));al*=smoothstep(1.02,.93,x+.10*fract(floor(q)*.618));if(x<.035)al=1.;if(al<CUT)discard;
      float old=mix(fract(vT.w*7.7+vS*3.),vT.w,.75),br=smoothstep(.90,1.,old+.12*(fract(vS*17.)-.5));vec3 g=mix(vec3(.080,.112,.032),vec3(.046,.076,.026),old)*(.80+.45*fract(vS*31.+vT.w*5.));g=mix(g,vec3(.15,.12,.045),.35*x*x+.25*smoothstep(.7,1.,l));g=mix(g,vec3(.17,.115,.055),br);if(x<.05)g=mix(g,vec3(.17,.16,.06),.7);s.albedo=g;s.rough=.42;s.spec=vec3(.045);s.trans=.55*(1.-br*.6);s.ao=mix(.42,1.,smoothstep(0.,.45,l))*mix(1.,.75,old);}
    s.Ng=N;vec3 c=shade(s,vW);oCol=vec4(min(applyFog(c,vW),vec3(40.)),uRefl>.5?1.:al);}` });
const palmDepth = () => material({ side: THREE.DoubleSide, defines: { SHADOW: '' }, vs: PALM_V, colorWrite: false, fs: 'void main(){oCol=vec4(1.);}' });

/** the sand and the palms; also hands back low scrub for the foliage batch */
export function buildShoals(track, bed, tex, Q) {
  const g = new THREE.Group(); g.name = 'shoals'; const { n, K, x0, z0, W, H } = bed, r = rng(2024), M = n >> 1, S = K * 2, mat = sandMaterial(tex);
  // ---- sand: one sheet per 512 m square, only where the floor comes within reach of the surface
  const hv = (i, j) => { const a = clamp(i * 2, 0, n - 2), b = clamp(j * 2, 0, n - 2), q = b * n + a; return (H[q] + H[q + 1] + H[q + n] + H[q + n + 1]) / 4; }, C = 128;
  for (let cj = 0; cj < M; cj += C) for (let ci = 0; ci < M; ci += C) {
    const id = new Map(), P = [], N = [], I = []; const vert = (i, j) => { const k = j * (M + 1) + i; let o = id.get(k); if (o === undefined) { o = P.length / 3; id.set(k, o); const y = hv(i, j), a = hv(i - 1, j) - hv(i + 1, j), b = hv(i, j - 1) - hv(i, j + 1), l = Math.hypot(a, 2 * S, b); P.push(x0 + (i + .5) * S, y, z0 + (j + .5) * S); N.push(a / l, 2 * S / l, b / l); } return o; };
    for (let j = cj; j < cj + C && j < M - 1; j++) for (let i = ci; i < ci + C && i < M - 1; i++) { const a = hv(i, j), b = hv(i + 1, j), c = hv(i, j + 1), d = hv(i + 1, j + 1); if (Math.max(a, b, c, d) < -.55) continue; const x = x0 + (i + 1) * S, z = z0 + (j + 1) * S; if (Math.max(a, b, c, d) < -.2 && bed.rock(x, z) < 1) continue; const p = vert(i, j), q = vert(i + 1, j), s = vert(i, j + 1), t = vert(i + 1, j + 1); I.push(p, s, q, q, s, t); }
    if (!I.length) continue; const G = new THREE.BufferGeometry(); G.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); G.setAttribute('normal', new THREE.Float32BufferAttribute(N, 3)); G.setAttribute('uv', new THREE.Float32BufferAttribute(new Float32Array(P.length / 3 * 2), 2)); G.setIndex(I); G.computeBoundingSphere(); const m = new THREE.Mesh(G, mat); m.name = 'sand'; m.layers.enable(LAYER.REFLECT); g.add(m);
  }
  // ---- what grows on it. Palms keep their distance from each other, from the cliffs and from the road, and lean out over the water
  const cell = new Map(), key = (x, z) => Math.floor(x / 6) + ':' + Math.floor(z / 6), road = []; for (let s = 0; s < track.length; s += 10) { const p = track.frame(s).p; road.push([p[0], p[1], p[2]]); }
  const rc = new Map(); for (const p of road) for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) { const k = Math.floor(p[0] / 40) + a + ':' + (Math.floor(p[2] / 40) + b); (rc.get(k) ?? rc.set(k, []).get(k)).push(p); }
  const clear = (x, z, top) => !(rc.get(Math.floor(x / 40) + ':' + Math.floor(z / 40)) || []).some(p => Math.hypot(p[0] - x, p[2] - z) < 27 && p[1] < top + 9), palms = [], fp = [], fq = [], lat = (x, z) => { const s = Math.sin(x * .031 + 1.3) * Math.cos(z * .027 - .7) + .6 * Math.sin(x * .011 - z * .017); return s; };
  for (let t = 0; t < 700000 && palms.length < 1500; t++) {
    const i = (r() * n) | 0, j = (r() * n) | 0, h = H[j * n + i]; if (h < .95) continue; const x = x0 + (i + r()) * K, z = z0 + (j + r()) * K, rk = bed.rock(x, z); if (rk < 4 || r() > .36 + .7 * lat(x, z) + (h - 1) * .35) continue; const near = cell.get(key(x, z)); if (near && near > 1) continue; const H0 = lerp(8, 15.5, r() ** .8); if (!clear(x, z, h + H0)) continue;
    const gx = bed.height(x + 6, z) - bed.height(x - 6, z), gz = bed.height(x, z + 6) - bed.height(x, z - 6), gl = Math.hypot(gx, gz), out = gl > .35 ? Math.atan2(-gz, -gx) + (r() - .5) * 1.5 : r() * 6.28; cell.set(key(x, z), (near || 0) + 1); palms.push([x, bed.height(x, z) - .15, z, H0, out, lerp(.05, .34, r() ** 1.6) * (gl > .35 ? 1.25 : .7), r(), lerp(.86, 1.1, r())]);
    for (let q = (r() * 3.4) | 0; q > 0; q--) { const a = r() * 6.28, e = 1.5 + r() * 5, u = x + Math.cos(a) * e, w = z + Math.sin(a) * e, y = bed.height(u, w); if (y < 1.05 || !clear(u, w, y + 6)) continue; const tree = r() < .16; fp.push(u, y - .25, w, tree ? lerp(.55, .95, r()) : lerp(.45, .95, r())); fq.push(tree ? (r() * 3) | 0 : 4 + ((r() * 4) | 0), r(), .9); }
  }
  // scrub thickets behind the beaches, where sand meets rock
  for (let t = 0, k = 0; t < 120000 && k < 1500; t++) { const i = (r() * n) | 0, j = (r() * n) | 0, h = H[j * n + i]; if (h < 1.35) continue; const x = x0 + (i + r()) * K, z = z0 + (j + r()) * K, rk = bed.rock(x, z); if (rk > 9 && r() > .30 + .55 * lat(x + 90, z) || rk < .8 || !clear(x, z, h + 6)) continue; const tree = rk < 9 && r() < .35; fp.push(x, bed.height(x, z) - .3, z, tree ? lerp(.7, 1.25, r()) : lerp(.55, 1.15, r())); fq.push(tree ? (r() * 4) | 0 : 4 + ((r() * 4) | 0), r(), .85); k++; }
  const cap = palms.length, mk = (fine, name) => { const [P, T, I] = palmGeometry(fine), G = new THREE.InstancedBufferGeometry(); G.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); G.setAttribute('aT', new THREE.Float32BufferAttribute(T, 4)); G.setIndex(I); const a = new THREE.InstancedBufferAttribute(new Float32Array(cap * 4), 4), b = new THREE.InstancedBufferAttribute(new Float32Array(cap * 4), 4); a.setUsage(THREE.DynamicDrawUsage); b.setUsage(THREE.DynamicDrawUsage); G.setAttribute('iP', a); G.setAttribute('iR', b); G.instanceCount = 0; const m = new THREE.Mesh(G, mk.mat ||= palmMaterial(Q.msaa > 0)); m.frustumCulled = false; m.name = name; m.layers.enable(LAYER.STATIC); m.renderOrder = 3; g.add(m); return { m, G, a, b, n: 0 }; }, near = mk(true, 'palms'), far = mk(false, 'palms_far'), depth = palmDepth(); if (Q.refl > .3) far.m.layers.enable(LAYER.REFLECT), near.m.layers.enable(LAYER.REFLECT);
  const put = (L, p) => { L.a.array.set([p[0], p[1], p[2], p[3]], L.n * 4); L.b.array.set([p[4], p[5], p[6], p[7]], L.n * 4); L.n++; }, flush = () => { for (const L of [near, far]) { L.G.instanceCount = L.n; L.m.visible = L.n > 0; L.a.needsUpdate = L.b.needsUpdate = true; } };
  /** cull(null): every palm, in the light form, for the baked sun shadow */
  const cull = cam => { near.n = far.n = 0; if (!cam) for (const p of palms) put(far, p); else { const e = cam.matrixWorld.elements, half = Math.atan(Math.tan(cam.fov * Math.PI / 360) * Math.hypot(1, cam.aspect)) + .12, ch = Math.cos(half), reach = Q.lite ? 900 : 1700, step = Q.lite ? 60 : 130; for (const p of palms) { const x = p[0] - e[12], y = p[1] + 6 - e[13], z = p[2] - e[14], D = Math.hypot(x, y, z); if (D > reach) continue; if (D > 30 && -(x * e[8] + y * e[9] + z * e[10]) / D < ch - 14 / D) continue; put(D < step ? near : far, p); } } flush(); };
  return { group: g, cull, casters: [[near.m, depth], [far.m, depth]], scrub: { P: fp, Q: fq }, palms };
}
