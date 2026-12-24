// Frame graph: shadows -> sea reflection -> HDR scene (MSAA) -> motion blur -> bloom -> exposure -> grade -> FXAA
import { THREE, U, material } from './lib.js';
import { pass, draw, warmer } from './fullscreen.js';
import { altitude, OU, AIR } from './orbit.js';
import { gpu } from '../gpu.js';
export const LAYER = { MAIN: 0, STATIC: 1, DYNAMIC: 2, REFLECT: 3, NEARCAST: 4, LOW: 5 };   // LOW: sea, islands and everything near sea level, drawn first and from the height the road stands for
export const QUALITY = {
  low:    { lite: true, heaps: [.34, 26], cloud: [.22, 34], scale: .72, msaa: 0, near: 1024, refl: .25, mb: 6,  bloom: 5, foliage: .45, shadowS: [4096, 1024], aniso: 4 },
  medium: { heaps: [.40, 36], cloud: [.25, 46], scale: .9,  msaa: 2, near: 1536, refl: .33, mb: 10,  bloom: 6, foliage: .75, shadowS: [8192, 2048], aniso: 8 },
  high:   { wreck: 1, heaps: [.5, 52], cloud: [.34, 60], scale: 1,   msaa: 4, near: 2048, refl: .5,  mb: 16, bloom: 6, foliage: 1,   shadowS: [8192, 2048], aniso: 12 },
  ultra:  { wreck: 1, heaps: [.6, 72], cloud: [.4, 76], scale: 1.25, msaa: 4, near: 3072, refl: .6, mb: 16, bloom: 6, foliage: 1.2, shadowS: [8192, 3072], aniso: 16 },
};
const depthDefault = material({ vs: `void main(){mat4 M=modelMatrix;
#ifdef USE_INSTANCING
M=M*instanceMatrix;
#endif
gl_Position=projectionMatrix*viewMatrix*M*vec4(position,1);}`, fs: 'void main(){oCol=vec4(1);}', side: THREE.DoubleSide, colorWrite: false });

/** what gl.compile() needs to know of a scene, for just these meshes and not their children */
const only = L => ({ traverse(f) { L.forEach(f); }, traverseVisible() { } });
export class Pipeline {
  constructor(canvas, q = 'high') {
    this.gl = new THREE.WebGLRenderer({ canvas, context: gpu(canvas).ctx });
    const gl = this.gl; gl.autoClear = false; gl.info.autoReset = false; gl.outputColorSpace = THREE.LinearSRGBColorSpace; gl.toneMapping = THREE.NoToneMapping; gl.shadowMap.enabled = false;
    this.scene = new THREE.Scene(); this.scene.matrixWorldAutoUpdate = true; this.cam = new THREE.PerspectiveCamera(75, 16 / 9, .5, 42000); this.scene.add(this.cam); this.vcam = new THREE.PerspectiveCamera(); this.fcam = new THREE.PerspectiveCamera(); this.low = [];
    this.casters = []; this.q = { ...QUALITY[q] }; this.qname = q; this.dyn = 1; this.prevVP = new THREE.Matrix4(); this.first = true; this.exposureBias = 1; this.fade = 0; this.staticDirty = true; this.blurScale = 1; this.lens = { ca: 1, grain: 1, vig: 1, scrim: [0, 1, 0, 1] };
    this.initShadows(); this.initPost();
  }
  /** Start building every shader these objects use, and wait for none of them. The driver then works on several at once, and while files are still coming in; asked for one by one in the middle of the first pictures, each holds up everything behind it.
   *  Takes scene objects, and anything that keeps full-screen passes among its properties. What is marked rare (space, the sea bed, a splash, an explosion: nothing the title shows) is only noted, for rest() */
  warm(...list) {
    for (const o of list) { if (!o.isObject3D) { this.gl.compile(warmer(Object.values(Array.isArray(o) ? { ...o } : o).filter(m => m?.isMaterial)), this.cam); continue; } const L = []; o.traverse(m => { if (m.material && !m.userData.rare) L.push(m); }); this.build(L); this.note(o); }
  }
  build(L, mat = null) {
    const { gl, scene, cam } = this, D = L.filter(m => m.userData.depthMat), was = L.map(m => m.material); if (mat) L[0].material = mat; gl.compile(only(L), cam, scene); if (D.length) { for (const m of D) m.material = m.userData.depthMat; gl.compile(only(D), cam, scene); } L.forEach((m, i) => { m.material = was[i]; });
  }
  /** Every race brings new craft and throws the old ones away, and with the last of them three.js would throw away their shaders too and build the same ones again. So one empty copy of each sort of material is kept for good. later: note only, whatever it is */
  note(o, later = false) {
    const H = this.held ||= new Map(), W = this.wait ||= [], seen = this.seen ||= new WeakSet(); o.traverse(m => {
      const a = m.material; if (!a?.isShaderMaterial || seen.has(a)) return; seen.add(a); let q = H.get(a.fragmentShader); if (!q) H.set(a.fragmentShader, q = new Set()); const id = a.vertexShader + JSON.stringify(a.defines) + a.side + a.transparent + a.blending; if (q.has(id)) return; q.add(id);
      const u = a.uniforms; a.uniforms = {}; const k = a.clone(); a.uniforms = u; if (later || m.userData.rare) W.push(() => this.build([m], k)); else this.build([m], k);
    });
  }
  /** build what was only noted, one after another. breath: how to let the picture move on in between */
  async rest(breath) { this.warm(...[this.air, this.cumulus].filter(Boolean)); await breath(); for (const f of this.wait.splice(0)) { f(); await breath(); } this.rested = true; }
  /** are the shaders of just these materials ready? */
  ready(mats) { return mats.every(m => this.gl.properties.get(m).currentProgram?.isReady() ?? true); }
  /** how much of what warm() began is finished, 0..1 */
  built() { const P = this.gl.info.programs; let n = 0; for (const p of P) { if (p.isReady()) n++; } return P.length ? n / P.length : 1; }
  /** hand a mesh to the graphics card now, so that the first sight of it costs nothing */
  touch(g) { const T = this.tch ||= (() => { const m = new THREE.Mesh(g, depthDefault), s = new THREE.Scene(); m.frustumCulled = false; s.add(m); return { m, s, rt: new THREE.WebGLRenderTarget(1, 1) }; })(), { start, count } = g.drawRange; T.m.geometry = g; g.setDrawRange(0, 3); this.gl.setRenderTarget(T.rt); this.gl.render(T.s, this.cam); g.setDrawRange(start, count); T.m.geometry = null; }
  addCaster(m, mat) { m.userData.depthMat = mat || depthDefault; this.casters.push(m); }
  removeCaster(m) { const i = this.casters.indexOf(m); if (i >= 0) this.casters.splice(i, 1); }
  initShadows() {
    const mk = (w, h) => { const d = new THREE.DepthTexture(w, h, THREE.UnsignedIntType); d.format = THREE.DepthFormat; d.compareFunction = THREE.LessEqualCompare; d.minFilter = d.magFilter = THREE.LinearFilter; const t = new THREE.WebGLRenderTarget(w, h, { format: THREE.RedFormat, type: THREE.UnsignedByteType, depthTexture: d, generateMipmaps: false }); return t; };
    const max = this.gl.capabilities.maxTextureSize, [w, h] = this.q.shadowS; this.sS = mk(Math.min(w, max), h); this.s0 = mk(this.q.near, this.q.near); this.s1 = mk(1024, 1024);
    U.uShadowS.value = this.sS.depthTexture; U.uShadow0.value = this.s0.depthTexture; U.uShadow1.value = this.s1.depthTexture; this.scam = new THREE.OrthographicCamera(); this.scam.matrixAutoUpdate = false;
  }
  /** aim an ortho light camera; box in light space */
  aim(cx, cy, cz, hw, hh, zn, zf, rt, M, Tx, bias, snap) {
    const L = U.uSunDir.value, r = new THREE.Vector3(0, 1, 0).cross(L).normalize(), u = L.clone().cross(r), c = new THREE.Vector3(cx, cy, cz); const tw = 2 * hw / rt.width, th = 2 * hh / rt.height;
    if (snap) { const a = c.dot(r), b = c.dot(u); c.addScaledVector(r, Math.round(a / tw) * tw - a).addScaledVector(u, Math.round(b / th) * th - b); }
    const m = new THREE.Matrix4().makeBasis(r, u, L).setPosition(c), s = this.scam; s.left = -hw; s.right = hw; s.top = hh; s.bottom = -hh; s.near = zn; s.far = zf; s.updateProjectionMatrix(); s.matrixWorld.copy(m); s.matrixWorldInverse.copy(m).invert(); s.matrix.copy(m); s.matrixWorldAutoUpdate = false;
    M.value.set(.5, 0, 0, .5, 0, .5, 0, .5, 0, 0, .5, .5, 0, 0, 0, 1).multiply(s.projectionMatrix).multiply(s.matrixWorldInverse); Tx.value.set(1 / rt.width, 1 / rt.height, Math.max(tw, th), bias);
  }
  depthPass(rt, layers, cull) {
    const { gl, scene, scam } = this, sw = []; for (const m of this.casters) { sw.push(m.material); m.material = m.userData.depthMat; } const bg = U.uShadowS.value; U.uShadowS.value = U.uShadow0.value = U.uShadow1.value = null;
    scam.layers.disableAll(); for (const l of layers) scam.layers.enable(l); gl.setRenderTarget(rt); gl.setClearColor(0xffffff, 1); gl.clear(true, true, false); gl.render(scene, scam);
    this.casters.forEach((m, i) => m.material = sw[i]); U.uShadowS.value = this.sS.depthTexture; U.uShadow0.value = this.s0.depthTexture; U.uShadow1.value = this.s1.depthTexture;
  }
  renderShadows(focus) {
    if (this.staticDirty && this.sunBox) { /* a world too long for one sun map: the map covers the stretch ahead, and whoever moved sunBox asked for a new one */ const b = this.sunBox; this.aim(b.x, b.y, b.z, b.w, b.h, -b.d, b.d, this.sS, U.uShadowMS, U.uShadowTS, .22, true); this.depthPass(this.sS, [LAYER.STATIC]); this.staticDirty = false; }
    if (this.staticDirty) { const B = this.bounds || [-1500, 1500, -1500, 1500, 0, 190], L = U.uSunDir.value, r = new THREE.Vector3(0, 1, 0).cross(L).normalize(), u = L.clone().cross(r); let a = [1e9, -1e9], b = [1e9, -1e9], z = [1e9, -1e9], p = new THREE.Vector3(); for (const x of [B[0], B[1]]) for (const y of [B[4], B[5]]) for (const zz of [B[2], B[3]]) { p.set(x, y, zz); for (const [q, v] of [[a, p.dot(r)], [b, p.dot(u)], [z, p.dot(L)]]) { q[0] = Math.min(q[0], v); q[1] = Math.max(q[1], v); } }
      const c = new THREE.Vector3().addScaledVector(r, (a[0] + a[1]) / 2).addScaledVector(u, (b[0] + b[1]) / 2).addScaledVector(L, z[1] + 10); this.aim(c.x, c.y, c.z, (a[1] - a[0]) / 2, (b[1] - b[0]) / 2, 0, z[1] - z[0] + 20, this.sS, U.uShadowMS, U.uShadowTS, .5, false); this.depthPass(this.sS, [LAYER.STATIC]); this.staticDirty = false; }
    this.aim(focus.x, focus.y, focus.z, 26, 26, -120, 160, this.s0, U.uShadowM0, U.uShadowT0, .035, true); this.depthPass(this.s0, [LAYER.DYNAMIC, LAYER.NEARCAST]);
    this.aim(focus.x, focus.y, focus.z, 210, 60, -400, 400, this.s1, U.uShadowM1, U.uShadowT1, .15, true); this.depthPass(this.s1, [LAYER.DYNAMIC]);
  }
  /** change tier live; only the big static sun map keeps its size */
  setQuality(q) { const o = this.q; this.q = { ...QUALITY[q] }; this.qname = q; if (this.q.near !== o.near) { const d = this.s0; d.depthTexture.image.width = d.depthTexture.image.height = this.q.near; d.depthTexture.needsUpdate = true; d.setSize(this.q.near, this.q.near); } if (this.foliageDens) this.foliageDens.value = this.q.foliage; for (const m of this.terrainMats || []) { if (this.q.lite) m.defines.LITE = ''; else delete m.defines.LITE; m.needsUpdate = true; } this.staticDirty = true; this.rw = 0; if (this.W) this.alloc(); }
  size(w, h) { this.W = w; this.H = h; this.gl.setPixelRatio(1); this.gl.setSize(w, h, false); this.alloc(); }
  alloc() {
    const s = this.q.scale * this.dyn * (this.q.lite || this.dyn < 1 || this.q.scale > 1 ? 1 : this.ss || 1), w = Math.max(320, Math.round(this.W * s) & ~1), h = Math.max(180, Math.round(this.H * s) & ~1); if (this.rw === w && this.rh === h && this.rtMs === this.q.msaa) return; this.rw = w; this.rh = h; this.rtMs = this.q.msaa; U.uRH.value = h;
    for (const k of ['hdr', 'mb', 'mb2', 'vel', 'tile', 'nbr', 'ldr', 'ldr2', 'refl']) this[k]?.dispose(); this.bl?.forEach(t => t.dispose()); this.bu?.forEach(t => t.dispose());
    const H = { type: THREE.HalfFloatType, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false }, d = new THREE.DepthTexture(w, h, THREE.UnsignedIntType);
    this.hdr = new THREE.WebGLRenderTarget(w, h, { ...H, samples: this.q.msaa, depthTexture: d }); this.mb = new THREE.WebGLRenderTarget(w, h, { ...H, depthBuffer: false }); this.mb2 = new THREE.WebGLRenderTarget(w, h, { ...H, depthBuffer: false }); { const N = { type: THREE.HalfFloatType, depthBuffer: false, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter, generateMipmaps: false }, K = this.tileK = Math.max(16, Math.round(h / 1080 * 32 / 8) * 8); this.vel = new THREE.WebGLRenderTarget(w, h, N); this.tile = new THREE.WebGLRenderTarget(Math.ceil(w / K), Math.ceil(h / K), N); this.nbr = new THREE.WebGLRenderTarget(Math.ceil(w / K), Math.ceil(h / K), N); } this.ldr = new THREE.WebGLRenderTarget(w, h, { depthBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false }); this.ldr2 = this.ldr.clone();
    const rs = this.q.refl; this.refl = new THREE.WebGLRenderTarget(Math.round(w * rs), Math.round(h * rs), { ...H, minFilter: THREE.LinearMipmapLinearFilter, generateMipmaps: true }); this.bl = []; this.bu = [];
    let a = w >> 1, b = h >> 1; for (let i = 0; i < this.q.bloom; i++) { this.bl.push(new THREE.WebGLRenderTarget(a, b, { ...H, depthBuffer: false })); this.bu.push(new THREE.WebGLRenderTarget(a, b, { ...H, depthBuffer: false })); a = Math.max(2, a >> 1); b = Math.max(2, b >> 1); }
    this.cam.aspect = this.W / this.H; this.first = true;
  }
  initPost() {
    const S = v => ({ value: v }), v2 = () => S(new THREE.Vector2());
    this.exp = [0, 1].map(() => new THREE.WebGLRenderTarget(1, 1, { type: THREE.HalfFloatType, depthBuffer: false, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter }));
    // motion blur by gathering along the fastest motion nearby, so a pylon that crosses 100 pixels in a frame smears over the calm cliff behind it instead of keeping a hard edge
    this.pVel = pass(`uniform sampler2D tC,tD;uniform mat4 uInv,uPrev;uniform vec2 uPx;uniform float uAmt,uMax;
      void main(){float d=texture(tD,vUv).r,a=texture(tC,vUv).a;vec4 p=uInv*vec4(vUv*2.-1.,d*2.-1.,1);vec4 q=uPrev*vec4(p.xyz/p.w,1);vec2 v=q.w<=0.?vec2(0):(vUv-(q.xy/q.w*.5+.5))*uAmt;v*=1.-smoothstep(0.,.6,a);/* the vapour round the craft flies along with it: it must not be smeared as if it lay on the road */
      float l=length(v/uPx);if(l>uMax)v*=uMax/l;o=vec4(v/uPx,min(1./max(p.w,1e-5),6e4),a);}`, { tC: S(null), tD: S(null), uInv: S(new THREE.Matrix4()), uPrev: S(new THREE.Matrix4()), uPx: v2(), uAmt: S(.5), uMax: S(60) });
    this.pTile = pass(`uniform sampler2D t;uniform int uK;void main(){ivec2 b=ivec2(gl_FragCoord.xy)*uK,m=textureSize(t,0)-1;vec2 r=vec2(0);float q=0.;int s=uK/8;for(int y=0;y<8;y++)for(int x=0;x<8;x++){vec2 v=texelFetch(t,min(b+ivec2(x,y)*s+s/2,m),0).xy;float l=dot(v,v);if(l>q){q=l;r=v;}}o=vec4(r,0,0);}`, { t: S(null), uK: S(32) });
    this.pNbr = pass(`uniform sampler2D t;void main(){ivec2 p=ivec2(gl_FragCoord.xy),m=textureSize(t,0)-1;vec2 r=vec2(0);float q=0.;for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 v=texelFetch(t,clamp(p+ivec2(x,y),ivec2(0),m),0).xy;float l=dot(v,v);if(l>q){q=l;r=v;}}o=vec4(r,0,0);}`, { t: S(null) });
    this.pMB = pass(`uniform sampler2D tC,tV,tN;uniform vec2 uPx;uniform int uN,uFill,uK;
      float ign(vec2 p){return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
      vec3 sq(vec3 c){c=min(c,vec3(40.));return c/(1.+max(c.r,max(c.g,c.b)));} // averaged compressed, so one bright tap cannot leave a dot pattern
      float cov(float T,float l){return 1.-smoothstep(.85,1.15,T/(l*.5+.4));}
      void main(){vec4 c=texture(tC,vUv);if(c.a>.6){o=c;return;}ivec2 p=ivec2(gl_FragCoord.xy);vec4 V=texelFetch(tV,p,0);float j=ign(gl_FragCoord.xy)-.5,j2=ign(gl_FragCoord.yx+17.)-.5;
      vec2 vn=texelFetch(tN,clamp(ivec2((gl_FragCoord.xy+vec2(j,j2)*float(uK)*.7)/float(uK)),ivec2(0),textureSize(tN,0)-1),0).xy;float ln=length(vn),lc=length(V.xy);if(ln<.7){o=c;return;}
      int n=uFill>0?6:uN;float sp=uFill>0?2.2/float(uN):1.;if(uFill>0)j*=.5;vec3 s=vec3(0),c0=sq(c.rgb);vec2 vo=lc>.7?V.xy:vn;
      for(int i=0;i<n;i++){float t=((float(i)+.5+j)/float(n)-.5)*sp;vec2 d=((i&1)==0?vn:vo)*t,u=vUv+d*uPx;float T=length(d)/(uFill>0?sp:1.);vec4 Q=textureLod(tV,u,0.);vec3 q=sq(textureLod(tC,u,0.).rgb);
        float r=(V.z-Q.z)/min(V.z,Q.z),fr=smoothstep(.02,.12,r),bk=smoothstep(.02,.12,-r),ct=cov(T,length(Q.xy)),cc=cov(T,lc);float k=(fr*ct+bk*cc+(1.-fr-bk)*(uFill>0?1.:max(ct,cc)))*(1.-smoothstep(0.,.14,Q.a));s+=mix(c0,q,k);}
      s/=float(n);o=vec4(s/max(1.-max(s.r,max(s.g,s.b)),.02),c.a);}`,
      { tC: S(null), tV: S(null), tN: S(null), uPx: v2(), uN: S(12), uFill: S(0), uK: S(32) });
    this.pDown = pass(`uniform sampler2D t;uniform vec2 uPx;uniform float uFirst;vec3 S(float x,float y){vec3 c=textureLod(t,vUv+vec2(x,y)*uPx,0.).rgb;return dot(c,c)<1e9?min(max(c,0.),vec3(200.)):vec3(0);}float K(vec3 c){return 1./(1.+dot(c,vec3(.25,.5,.25))*.55);}
      void main(){vec3 a=S(-2.,2.),b=S(0.,2.),c=S(2.,2.),d=S(-2.,0.),e=S(0.,0.),f=S(2.,0.),g=S(-2.,-2.),h=S(0.,-2.),i=S(2.,-2.),j=S(-1.,1.),k=S(1.,1.),l=S(-1.,-1.),m=S(1.,-1.);
      if(uFirst>.5){vec3 A=(j+k+l+m)*.25,B=(a+b+d+e)*.25,C=(b+c+e+f)*.25,D=(d+e+g+h)*.25,E=(e+f+h+i)*.25;float wa=K(A)*.5,wb=K(B)*.125,wc=K(C)*.125,wd=K(D)*.125,we=K(E)*.125;o=vec4((A*wa+B*wb+C*wc+D*wd+E*we)/(wa+wb+wc+wd+we),1);}
      else o=vec4(e*.125+(a+c+g+i)*.03125+(b+d+f+h)*.0625+(j+k+l+m)*.125,1);}`, { t: S(null), uPx: v2(), uFirst: S(0) });
    this.pUp = pass(`uniform sampler2D t,u;uniform vec2 uPx;uniform float uW;vec3 S(float x,float y){return textureLod(t,vUv+vec2(x,y)*uPx,0.).rgb;}
      void main(){vec3 c=S(0.,0.)*4.+(S(-1.,0.)+S(1.,0.)+S(0.,1.)+S(0.,-1.))*2.+S(-1.,-1.)+S(1.,-1.)+S(-1.,1.)+S(1.,1.);o=vec4(textureLod(u,vUv,0.).rgb+c/16.*uW,1);}`, { t: S(null), u: S(null), uPx: v2(), uW: S(1) });
    this.pExp = pass(`uniform sampler2D t,p;uniform float uDt,uFirst;uniform vec3 uKey;void main(){float s=0.,w=0.;for(int y=0;y<9;y++)for(int x=0;x<16;x++){vec2 q=(vec2(x,y)+.5)/vec2(16,9);vec3 c=textureLod(t,q,0.).rgb;float l=log2(clamp(dot(c,vec3(.2126,.7152,.0722)),.004,2.2));vec2 z=q-vec2(.5,.45);float k=exp(-dot(z,z)*5.);s+=l*k;w+=k;}
      float L=exp2(s/w),e=clamp(uKey.x/pow(L,uKey.y),.40,uKey.z);float q=texelFetch(p,ivec2(0),0).r;o=vec4(uFirst>.5?e:mix(q,e,1.-exp(-uDt*(e<q?2.6:1.5))),0,0,1);}`, { t: S(null), p: S(null), uDt: S(.016), uFirst: S(1), uKey: S(new THREE.Vector3(.46, .61, 4.5)) });
    this.pComp = pass(`uniform sampler2D tC,tB,tE,tS;uniform vec2 uPx;uniform float uT,uBias,uFade,uCA,uGrain,uVig,uSpeed;uniform vec3 uSun;uniform vec3 uFlash,uTint,uGr;uniform vec4 uScr;uniform vec3 uWet,uKeep;uniform vec4 uBoom,uGlare;
      float h(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
      float vn(vec2 p){vec2 i=floor(p),f=p-i;f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+1.),f.x),f.y);}
      float sat(float x){return clamp(x,0.,1.);}vec3 sat(vec3 x){return clamp(x,0.,1.);}
      vec3 agx(vec3 v){const mat3 M=mat3(.842479062253094,.0423282422610123,.0423756549057051,.0784335999999992,.878468636469772,.0784336,.0792237451477643,.0791661274605434,.879142973793104);v=M*v;v=clamp((log2(max(v,1e-10))+12.47393)/16.5,0.,1.);vec3 x=v*v,y=x*x;return 15.5*y*x-40.14*y*v+31.96*y-6.868*x*v+.4298*x+.1191*v-.00232;}
      // Uchimura curve: linear mid-section, firm toe, long shoulder; mixed with a luminance-preserving pass so skies keep their hue
      vec3 gt(vec3 x){const float P=1.,a=1.06,m=.20,l=.38,c=1.70;const float l0=((P-m)*l)/a,S0=m+l0,S1=m+a*l0,C2=(a*P)/(P-S1);vec3 w0=1.-smoothstep(0.,m,x),w2=step(m+l0,x),w1=1.-w0-w2;return m*pow(x/m,vec3(c))*w0+(m+a*(x-m))*w1+(P-(P-S1)*exp(-(C2/P)*(x-S0)))*w2;}
      vec3 film(vec3 c){c=max(c*uTint,0.);float l=dot(c,vec3(.2126,.7152,.0722));vec3 a=gt(c);float L=gt(vec3(l)).x;vec3 b=c*(L/max(l,1e-4));float o=max(b.r,max(b.g,b.b));b=mix(b,vec3(L),sat((o-1.)/max(o-L,1e-3)));vec3 r=mix(a,b,.35);float q=dot(r,vec3(.2126,.7152,.0722));r=max(q+(r-q)*uGr.y,0.);return pow(sat(r),vec3(uGr.x/2.2));}
      vec3 look(vec3 c){float l=dot(c,vec3(.2126,.7152,.0722));c=pow(max(c*uTint,0.),vec3(uGr.x));l=dot(c,vec3(.2126,.7152,.0722));return l+(c-l)*uGr.y;}
      vec3 eotf(vec3 v){const mat3 M=mat3(1.19687900512017,-.0528968517574562,-.0529716355144438,-.0980208811401368,1.15190312990417,-.0980434501171241,-.0990297440797205,-.0989611768448433,1.15107367264116);return M*v;}
      void main(){vec2 q=vUv-.5;float r2=dot(q,q);vec2 ca=q*r2*uCA*.0030,U=vUv;float mist=0.;
      // looking through moving water: the picture swims a little, more towards the edges
      if(uWet.z>.01){float w=uWet.z*(.35+3.*r2);U+=vec2(sin(vUv.y*21.+uT*2.3)+.7*sin(vUv.y*43.-uT*3.7+vUv.x*9.),cos(vUv.x*17.+uT*1.9)+.7*cos(vUv.x*35.+vUv.y*13.-uT*3.1))*.00125*w;ca*=1.+1.6*uWet.z;}
      // water on the lens: for an instant a running sheet, then a few beads that shrink away; nothing streams at the eye
      if(uWet.x>.002){float k=uWet.x,t=uWet.y;vec2 as=vec2(uPx.y/uPx.x,1.),p=q*as;float sh=exp(-t*17.),l=length(p);vec2 w=vec2(p.x*4.5,p.y*2.2+t*5.);float n1=vn(w+vec2(vn(w*1.7)*.9,0.)),n2=vn(w*vec2(2.1,1.6)+vec2(7.,t*3.));U+=vec2(n1-.5,(n2-.5)*.6)*.085*sh*mix(.10,1.,smoothstep(1.1,3.0,length((vUv-uKeep.xy)*as/max(uKeep.z,1e-3))));/* the sheet runs round the craft, not across it */mist=exp(-t*24.)*k*.07*smoothstep(.40,.85,n1*.6+n2*.4);
        for(int L=0;L<2;L++){float g=L==0?7.:13.;vec2 z=(p+vec2(0.,t*.035))*g+float(L)*31.,id=floor(z),f=z-id;float r1=h(id+3.7),r2=h(id+17.1),r3=h(id+41.9);vec2 cn=vec2(.28+.44*r1,.28+.44*r2),d=(f-cn)*vec2(1.,.82);float rr=(.05+.20*r3*r3*r3)*smoothstep(0.,.5,k*1.2-r1*.75)*smoothstep(.10,.34,l)*step(.35,r2);if(rr>.01){float m=smoothstep(rr,rr*.55,length(d));U-=d/g/as*m*1.5;mist+=m*(smoothstep(-.2*rr,rr,d.y)*.05);}}}
      // a blast: the wave it sends through the air bends what is seen through it, and the light streaks across the glass
      float wv=0.,bl=0.;vec2 bd=vec2(9.);if(uBoom.w>.001||uGlare.w>.001){vec2 as=vec2(uPx.y/uPx.x,1.);bd=(vUv-uBoom.xy)*as;bl=length(bd);float x=(bl-uBoom.z)/(.016+uBoom.z*.10);wv=exp(-x*x)*uBoom.w;U-=bd/max(bl,1e-3)/as*wv*.030;}
      vec3 c;c.r=textureLod(tC,U+ca,0.).r;c.g=textureLod(tC,U,0.).g;c.b=textureLod(tC,U-ca,0.).b;vec3 b=textureLod(tB,vUv,0.).rgb;
      c=max(mix(c,b,uGr.z),0.);
      if(wv>0.)c*=1.+.45*wv;if(uGlare.w>.001)c+=uGlare.rgb*uGlare.w*(smoothstep(.62,.10,abs(bd.x))*(exp(-abs(bd.y)*(70.+160.*abs(bd.x)))*exp(-abs(bd.x)*4.6)*1.5+exp(-abs(bd.y)*(260.+500.*abs(bd.x)))*exp(-abs(bd.x)*3.4)*2.)+exp(-bl*6.)*.8);
      // veiling glare and faint ghosts when the sun is in shot
      if(uSun.z>0.){vec2 d=(vUv-uSun.xy)*vec2(uPx.y/uPx.x,1.);float R=length(d);float vis=uSun.z;c+=vec3(1.,.78,.46)*vis*(.055*exp(-R*2.2));vec2 g=.5-(uSun.xy-.5);for(int i=0;i<4;i++){float k=float(i)*.36-.35;vec2 p=mix(vec2(.5),g,k*1.6);float z=length((vUv-p)*vec2(uPx.y/uPx.x,1.));float rr=.035+.03*float(i);c+=vec3(.55+.1*float(i),.75,.9-.15*float(i))*vis*.012*smoothstep(rr,rr*.72,z)*(.4+.6*smoothstep(rr*.5,rr,z));}}
      float e=texelFetch(tE,ivec2(0),0).r*uBias*mix(1.,.86,uSun.z);c*=e;c=mix(c,vec3(.42,.66,.72),sat(mist));c*=1.-uVig*smoothstep(.12,.62,r2)*.46;c+=uFlash;
      // menu backing: the picture is stopped down like a graduated filter, so a bright sky deepens instead of going grey
      if(uScr.x+uScr.z>0.){float a=1.-smoothstep(0.,uScr.y,vUv.x),b2=1.-smoothstep(0.,uScr.w,vUv.y);c*=exp2(-uScr.x*a-uScr.z*b2);}
      c=film(c);c=clamp((c-.034)/.966,0.,1.);float l=dot(c,vec3(.3,.6,.1));
      float n=h(gl_FragCoord.xy+fract(uT)*vec2(311.7,173.3))+h(gl_FragCoord.xy*1.31+fract(uT*1.7)*vec2(97.1,211.3))-1.;c+=n*uGrain*.017*(1.-.6*l)+(n)*.0022;c=mix(c,vec3(0),uFade);o=vec4(c,l);}`,
      { tC: S(null), tB: S(null), tE: S(null), uPx: v2(), uT: S(0), uBias: S(1), uFade: S(0), uCA: S(1), uGrain: S(1), uVig: S(1), uSpeed: S(0), uSun: S(new THREE.Vector3()), uFlash: S(new THREE.Vector3()), uScr: S(new THREE.Vector4(0, 1, 0, 1)), uWet: S(new THREE.Vector3(0, 9, 0)), uKeep: S(new THREE.Vector3(.5, .27, 0)), uBoom: S(new THREE.Vector4()), uGlare: S(new THREE.Vector4(1, .72, .45, 0)), uTint: S(new THREE.Vector3(1.025, 1, .965)), uGr: S(new THREE.Vector3(1.0, 1.10, .013)) });
    this.pFX = pass(`uniform sampler2D t;uniform vec2 uPx;uniform float uSharp,uStar;float L(vec2 o){return dot(textureLod(t,vUv+o*uPx,0.).rgb,vec3(.299,.587,.114));}
      void main(){vec3 m=textureLod(t,vUv,0.).rgb;float M=dot(m,vec3(.299,.587,.114)),nw=L(vec2(-1,1)),ne=L(vec2(1,1)),sw=L(vec2(-1,-1)),se=L(vec2(1,-1));float lo=min(M,min(min(nw,ne),min(sw,se))),hi=max(M,max(max(nw,ne),max(sw,se)));
      vec3 blur=(textureLod(t,vUv+vec2(1,0)*uPx,0.).rgb+textureLod(t,vUv-vec2(1,0)*uPx,0.).rgb+textureLod(t,vUv+vec2(0,1)*uPx,0.).rgb+textureLod(t,vUv-vec2(0,1)*uPx,0.).rgb)*.25;
      if(uStar>.5&&lo<.020){o=vec4(m,1);return;}/* stars are single points: smoothing would turn each into a little cross */if(hi-lo<max(.06,hi*.14)){o=vec4(clamp(m+(m-blur)*uSharp,0.,1.),1);return;}
      vec2 d=vec2(-((nw+ne)-(sw+se)),((nw+sw)-(ne+se)));float red=max((nw+ne+sw+se)*.03125,.0078125),rc=1./(min(abs(d.x),abs(d.y))+red);d=clamp(d*rc,-6.,6.)*uPx;
      vec3 A=.5*(textureLod(t,vUv+d*(1./3.-.5),0.).rgb+textureLod(t,vUv+d*(2./3.-.5),0.).rgb),B=A*.5+.25*(textureLod(t,vUv-d*.5,0.).rgb+textureLod(t,vUv+d*.5,0.).rgb);float lb=dot(B,vec3(.299,.587,.114));o=vec4(lb<lo||lb>hi?A:B,1);}`, { t: S(null), uPx: v2(), uSharp: S(.22), uStar: S(0) });
    // below native resolution the smoothed picture is enlarged with a Catmull-Rom kernel held to its neighbours' range: crisp, and no stars around bright points
    this.pBig = pass(`uniform sampler2D t;void main(){vec2 R=vec2(textureSize(t,0)),p=vUv*R,c=floor(p-.5)+.5,f=p-c;vec2 w0=f*(-.5+f*(1.-.5*f)),w1=1.+f*f*(-2.5+1.5*f),w2=f*(.5+f*(2.-1.5*f)),w3=f*f*(-.5+.5*f),w12=w1+w2;vec2 a=(c-1.)/R,b=(c+w2/w12)/R,d=(c+2.)/R;
      vec4 s=vec4(textureLod(t,vec2(b.x,a.y),0.).rgb,1.)*(w12.x*w0.y)+vec4(textureLod(t,vec2(a.x,b.y),0.).rgb,1.)*(w0.x*w12.y)+vec4(textureLod(t,b,0.).rgb,1.)*(w12.x*w12.y)+vec4(textureLod(t,vec2(d.x,b.y),0.).rgb,1.)*(w3.x*w12.y)+vec4(textureLod(t,vec2(b.x,d.y),0.).rgb,1.)*(w12.x*w3.y);vec3 q=s.rgb/s.a;
      ivec2 i=ivec2(c-.5),m=ivec2(R)-1;vec3 k0=texelFetch(t,clamp(i,ivec2(0),m),0).rgb,k1=texelFetch(t,clamp(i+ivec2(1,0),ivec2(0),m),0).rgb,k2=texelFetch(t,clamp(i+ivec2(0,1),ivec2(0),m),0).rgb,k3=texelFetch(t,clamp(i+1,ivec2(0),m),0).rgb;o=vec4(clamp(q,min(min(k0,k1),min(k2,k3)),max(max(k0,k1),max(k2,k3))),1.);}`, { t: S(null) });
  }
  renderReflection() {
    const { cam, vcam, gl, scene } = this, on = 1 - Math.min(1, Math.max(0, (cam.position.y - AIR + 90) / 80)); this.ocean.uni.uReflOn.value = 0; if (U.uOrb.value.z > .5 || on <= 0) return false; const e = cam.matrixWorld.elements, p = new THREE.Vector3(e[12], e[13], e[14]); if (p.y < .5) return false;
    const f = new THREE.Vector3(-e[8], -e[9], -e[10]), u = new THREE.Vector3(e[4], e[5], e[6]); f.y *= -1; u.y *= -1; p.y *= -1;
    vcam.position.copy(p); vcam.up.copy(u); vcam.lookAt(p.clone().add(f)); vcam.projectionMatrix.copy(cam.projectionMatrix); vcam.projectionMatrixInverse.copy(cam.projectionMatrixInverse); vcam.updateMatrixWorld(true);
    this.clouds?.render(vcam, 'mirror', this.refl.width, this.refl.height, .3, 26); vcam.layers.set(LAYER.REFLECT); const c0 = U.uCam.value.clone(); U.uCam.value.copy(p); U.uRefl.value = 1; U.uClipY.value = -.4;
    gl.setRenderTarget(this.refl); gl.setClearColor(0, 0); gl.clear(true, true, false); gl.render(scene, vcam); U.uCam.value.copy(c0); U.uRefl.value = 0; U.uClipY.value = -1e4;
    this.ocean.uni.uReflM.value.set(.5, 0, 0, .5, 0, .5, 0, .5, 0, 0, .5, .5, 0, 0, 0, 1).multiply(vcam.projectionMatrix).multiply(vcam.matrixWorldInverse); this.ocean.uni.tRefl.value = this.refl.texture; this.ocean.uni.uReflOn.value = on; return true;
  }
  render(dt, t, focus, at = -1e9) {
    const { gl, cam, scene } = this; this.alloc(); gl.info.reset(); cam.updateProjectionMatrix(); cam.updateMatrixWorld(true); U.uTime.value = t; U.uCam.value.setFromMatrixPosition(cam.matrixWorld); scene.updateMatrixWorld(); if (this.staticDirty) this.world?.(this.cam, -1e9);
    // the eye as the ground sees it: the same place on the map, but as high up as this piece of road stands for
    const far = this.fcam, y = cam.getWorldPosition(new THREE.Vector3()), vy = altitude(y.y); far.copy(cam, false); far.matrixAutoUpdate = far.matrixWorldAutoUpdate = false; far.near = y.y > 430 && this.air ? Math.min(300, (y.y - 420) * .7) : cam.near; far.updateProjectionMatrix(); far.matrixWorld.copy(cam.matrixWorld); far.matrixWorld.elements[13] = vy; far.matrix.copy(far.matrixWorld); far.position.set(y.x, vy, y.z); far.matrixWorldInverse.copy(far.matrixWorld).invert();
    const dirty = this.staticDirty; if (dirty) this.cull?.(null); this.renderShadows(focus); if (this.air && !this.air.ready && y.y > AIR - 260) { /* the ground from above is only photographed when it is about to be seen from there */ if (!dirty) { this.world?.(cam, -1e9); this.cull?.(null); } this.ocean?.update(t); this.air.capture(this, this.q.lite ? 1024 : 2048); } this.cull?.(far); this.world?.(cam, at); this.ocean?.update(t); if (this.ocean && this.q.refl > 0) this.renderReflection();
    const VP = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse), iVP = VP.clone().invert(); { const v = far.matrixWorldInverse.clone().setPosition(0, 0, 0); OU.uRay.value.multiplyMatrices(cam.projectionMatrix, v).invert(); }
    this.clouds?.render(far, 'main', this.rw, this.rh, ...this.q.cloud); cam.layers.set(LAYER.MAIN); gl.setRenderTarget(this.hdr); gl.setClearColor(0, 0); gl.clear(true, true, false);
    if (U.uOrb.value.z > .5) { const g = this.air.mesh, L = this.low, on = L.map(o => o.visible), u = U.uCam.value.clone(); this.air.uVP.value.multiplyMatrices(far.projectionMatrix, far.matrixWorldInverse); U.uCam.value.copy(far.position); this.cumulus.render(this.rw, this.rh, ...this.q.heaps); gl.setRenderTarget(this.hdr); far.layers.set(LAYER.LOW); g.visible = true; gl.render(scene, far); g.visible = false;
      U.uCam.value.copy(u); U.uSink.value = 1; L.forEach(o => o.visible = false); this.sky.visible = false; gl.clear(false, true, false); gl.render(scene, cam); this.sky.visible = true; L.forEach((o, i) => o.visible = on[i]); U.uSink.value = 0; } else gl.render(scene, cam);
    const px = [1 / this.rw, 1 / this.rh]; let src = this.hdr; if (this.first) this.prevVP.copy(VP);
    if (this.q.mb && this.blurScale > 0) { const v = this.pVel.uniforms, u = this.pMB.uniforms, K = this.tileK; v.tC.value = this.hdr.texture; v.tD.value = this.hdr.depthTexture; v.uInv.value.copy(iVP); v.uPrev.value.copy(this.prevVP); v.uPx.value.set(...px); v.uAmt.value = this.blurScale * .5 * (1 - .5 * this.pComp.uniforms.uWet.value.z) /* the web of light on the road has to stay readable under water */ * Math.min(2.2, (1 / 60) / Math.max(dt, 1 / 400)); v.uMax.value = Math.min(K * 1.6, this.q.mb * 4.6 + 6);
      draw(gl, this.pVel, this.vel); this.pTile.uniforms.t.value = this.vel.texture; this.pTile.uniforms.uK.value = K; draw(gl, this.pTile, this.tile); this.pNbr.uniforms.t.value = this.tile.texture; draw(gl, this.pNbr, this.nbr);
      u.tC.value = this.hdr.texture; u.tV.value = this.vel.texture; u.tN.value = this.nbr.texture; u.uPx.value.set(...px); u.uN.value = this.q.mb; u.uK.value = K; u.uFill.value = 0; draw(gl, this.pMB, this.mb); u.tC.value = this.mb.texture; u.uFill.value = 1; draw(gl, this.pMB, this.mb2); src = this.mb2; }
    this.prevVP.copy(VP);
    let s = src; this.bl.forEach((b, i) => { const u = this.pDown.uniforms; u.t.value = s.texture; u.uPx.value.set(1 / s.width, 1 / s.height); u.uFirst.value = i === 0 ? 1 : 0; draw(gl, this.pDown, b); s = b; });
    let up = this.bl[this.bl.length - 1]; for (let i = this.bl.length - 2; i >= 0; i--) { const u = this.pUp.uniforms; u.t.value = up.texture; u.u.value = this.bl[i].texture; u.uPx.value.set(1 / up.width, 1 / up.height); u.uW.value = 1; draw(gl, this.pUp, this.bu[i]); up = this.bu[i]; }
    { const u = this.pExp.uniforms, k = Math.min(3, this.bl.length - 1); u.t.value = this.bl[k].texture; u.p.value = this.exp[0].texture; u.uDt.value = dt; u.uFirst.value = this.first ? 1 : 0; u.uKey.value.z = (4.5 - 1.3 * U.uOrb.value.w - 2.1 * (this.space || 0)) * (1 - .45 * (this.fall || 0)); draw(gl, this.pExp, this.exp[1]); this.exp.reverse(); }
    const u = this.pComp.uniforms; u.tC.value = src.texture; u.tB.value = up.texture; u.tE.value = this.exp[0].texture; u.uPx.value.set(...px); u.uT.value = t; u.uBias.value = this.exposureBias * (1 + (this.gleam || 0)); u.uFade.value = this.fade; { const b = this.boom, a = b ? t - b.t : 9, B = u.uBoom.value, G = u.uGlare.value; B.w = G.w = 0; u.uFlash.value.set(0, 0, 0); if (a >= 0 && a < .6) { const q = b.p.clone().addScaledVector(b.v, (1 - Math.exp(-.62 * a)) / .62), D = Math.max(1, q.distanceTo(U.uCam.value)), w = 1 / (1 + (D / 45) ** 2), z = q.applyMatrix4(VP), f = z.z < 1 ? 1 : 0, r = (3 + 175 * a) / D * cam.projectionMatrix.elements[5] * .5; B.set(z.x * .5 + .5, z.y * .5 + .5, r, f * b.k * Math.max(0, 1 - a / .42) ** 1.5 * Math.min(1, Math.max(0, (1.9 - r) / .5)) * Math.min(1, w * 2)); G.w = f * b.k * Math.exp(-a * (b.me ? 26 : 15)) * Math.max(0, 1 - a / (b.me ? .07 : .13)) * (.35 + w); const h = b.k * w * Math.exp(-a * (b.me ? 80 : 36)) * (b.me ? .50 : .36); if (b.wet) { u.uFlash.value.set(h * .30, h * .62, h * .66); G.set(.5, .95, 1, G.w * .5); B.w *= 1.5; } else { u.uFlash.value.set(h, h * .86, h * .66); G.x = 1; G.y = .72; G.z = .45; } } } u.uCA.value = this.lens.ca; u.uGrain.value = this.lens.grain; u.uVig.value = this.lens.vig; u.uScr.value.set(...this.lens.scrim);
    const L = U.uSunDir.value.clone().multiplyScalar(1e4).add(U.uCam.value).applyMatrix4(VP), fw = new THREE.Vector3(0, 0, -1).transformDirection(cam.matrixWorld).dot(U.uSunDir.value); u.uSun.value.set(L.x * .5 + .5, L.y * .5 + .5, fw > 0 ? (this.sunVis ?? 1) * Math.max(0, 1 - Math.max(Math.abs(L.x), Math.abs(L.y)) * .75) : 0);
    draw(gl, this.pComp, this.ldr); this.pFX.uniforms.t.value = this.ldr.texture; this.pFX.uniforms.uPx.value.set(...px); this.pFX.uniforms.uStar.value = this.q.msaa && U.uOrb.value.y > .3 ? 1 : 0; gl.setViewport(0, 0, this.W, this.H); if (this.rw < this.W * .98) { draw(gl, this.pFX, this.ldr2); this.pBig.uniforms.t.value = this.ldr2.texture; draw(gl, this.pBig, null); } else draw(gl, this.pFX, null); this.first = false;
  }
}
