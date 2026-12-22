// Where the road runs into the sea and out of it again. The surface closes across the tube like water across a slipway; whatever goes through tears it open.
// The ocean shader draws the surface and the foam a hit leaves on it (uHit); this file throws the water: a crown that stands where each craft went in, and sheets that ride on the player's bow.
import { THREE, material } from './lib.js';
const HITS = 8;
/** x, z, when, how hard */
export const HU = { uHit: { value: Array.from({ length: HITS }, () => new THREE.Vector4(0, 0, -1e4, 0)) } };
/** needs: tube (inside the glass), rim (metres to the glass), ax (unit axis on the map). Adds to s (slope) and gives hf (foam) */
export const HIT_GLSL = `float hf=0.;if(tube>.5)for(int i=0;i<${HITS};i++){float a=uTime-uHit[i].z;if(a<0.||a>4.5)continue;vec2 d=vX-uHit[i].xy;float l=dot(d,ax),w=dot(d,vec2(-ax.y,ax.x));l-=a*9.*exp(-a*.5);vec2 q=vec2(l*.62,w);float r=length(q)+(vnoise(vX*.7+uTime*.4)-.5)*2.4,R=2.+13.*(1.-exp(-a*2.5)),z=exp(-a*.95)*uHit[i].w;hf=max(hf,(smoothstep(R,R*.30,r)*.95*(1.-.85*exp(-sq(r/(1.2+5.*a)))*exp(-a*2.2))+exp(-sq((r-R)/1.3))*.5)*z);s+=normalize(d+1e-3)*cos((r-R)*2.1)*exp(-sq((r-R)/3.2))*.55*z;}`;
const KEEP = { blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendEquation: THREE.AddEquation, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, transparent: true, depthWrite: false, side: THREE.DoubleSide };
const LIT = `vec3 wet(vec3 P,float thick,float sp){vec3 V=normalize(uCam-P);float ph=.55+1.6*pow(sat(dot(-V,uSunDir)),4.);vec3 E=irradiance(vec3(0,1,0))*.85+uSunE*.17*ph*(P.y>-2.?1.:.45);E=mix(E,vec3(dot(E,vec3(.3,.5,.2))),.72);return mix(vec3(.42,.72,.76),vec3(.94,.98,1.),thick)*E*(1.+.5*sp);}`;

export class Splash {
  constructor(scene, uShip) {
    const grid = (n, m) => { const P = [], I = []; for (let j = 0; j <= m; j++) for (let i = 0; i <= n; i++) P.push(i / n, j / m, 0); for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) { const a = j * (n + 1) + i; I.push(a, a + 1, a + n + 2, a, a + n + 2, a + n + 1); } const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setIndex(I); return g; };
    const add = (g, m, order, name) => { const o = new THREE.Mesh(g, m); o.frustumCulled = false; o.renderOrder = order; o.name = name; scene.add(o); return o; };
    // ---- crowns: a wall of water thrown up all round the hole, thinning into fingers and drops as it falls
    { const n = this.n = 36, g = grid(56, 9), G = new THREE.InstancedBufferGeometry(); G.index = g.index; G.setAttribute('position', g.attributes.position); this.a = {}; for (const k of ['iP', 'iD']) { const a = this.a[k] = new THREE.InstancedBufferAttribute(new Float32Array(n * 4), 4); a.setUsage(THREE.DynamicDrawUsage); G.setAttribute(k, a); } for (let i = 0; i < n; i++) this.a.iP.array[i * 4 + 3] = -1e4; G.instanceCount = n; this.i = 0; this.G = G;
      this.crown = add(G, material({ ...KEEP, vs: `in vec4 iP,iD;out vec2 vQ;out vec3 vW;out float vA,vS;void main(){float a=uTime-iP.w,L=1.55;vA=a/L;if(a<0.||a>L){gl_Position=vec4(2.,2.,2.,1.);return;}float th=position.x*6.2831853,h=position.y,k=iD.w,sd=fract(iP.w*7.31+iD.w*3.7);
        vec2 o=vec2(cos(th),sin(th)),fw=iD.xz,sw=vec2(-fw.y,fw.x);float n=vnoise(o*2.2+sd*50.)*.6+vnoise(o*5.5+sd*90.)*.4;
        float v0=(9.+21.*n)*k*mix(1.,.62,h*sd),H=max(0.,v0*(a+.035)-10.5*a*a),rb=(1.+8.5*(1.-exp(-a*3.1)))*k,lean=(.6+4.2*a)*h*h;
        vec2 p=o*(rb+lean);p=fw*(p.x*1.75+a*22.*exp(-a*.9)*k)+sw*p.y;vec3 P=iP.xyz+vec3(p.x,0.,p.y)+vec3(0.,H*h-.25,0.)+iD.xyz*0.;vQ=vec2(position.x,h);vS=sd;vW=P;gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);}`,
        pre: '', fs: LIT + `in vec2 vQ;in vec3 vW;in float vA,vS;float tex(float x,float h){return vnoise(vec2(x+vS*40.,h*2.2-vA*3.))*.55+vnoise(vec2(x*2.7,h*5.-vA*6.+vS*9.))*.30+vnoise(vec2(x*6.1,h*13.-vA*9.))*.15;}void main(){float x=vQ.x*30.,h=vQ.y,nr=smoothstep(1.5,5.,length(uCam-vW));float st=mix(tex(x,h),tex(x-30.,h),smoothstep(.8,1.,vQ.x));/* closes on itself without a seam */float tear=mix(.20,.80,smoothstep(0.,.9,vA*.75+h*.45));float al=smoothstep(tear,tear+.16,st+.22*(1.-h)*(1.-vA));al*=smoothstep(.02,.26,h+(st-.5)*.42)*smoothstep(1.,.78,h+.25*(st-.5))*smoothstep(1.,.55,vA)*smoothstep(0.,.04,vA)*nr;if(al<.01)discard;oCol=vec4(applyFog(wet(vW,smoothstep(.30,.95,st+.25*h),smoothstep(.72,.9,st))*(.52+.75*st)*mix(.75,1.,h),vW)*al,al);}` }), 35, 'crowns'); }
    // ---- bow sheets, in the player's own axes: water peeling off to either side for the second after a hit
    { const g = grid(26, 9), P = [], I = [], q = g.attributes.position.array, m = q.length / 3; for (const e of [-1, 1]) for (let i = 0; i < m; i++) P.push(q[i * 3], q[i * 3 + 1], e); for (const o of [0, m]) for (const i of g.index.array) I.push(i + o); const G = new THREE.BufferGeometry(); G.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); G.setIndex(I);
      this.uW = { value: new THREE.Vector4(0, 9, 0, 1.4) }; // strength, age, travel, half width
      this.wings = add(G, material({ ...KEEP, uniforms: { uShip, uW: this.uW }, vs: `uniform mat4 uShip;uniform vec4 uW;out vec2 vQ;out vec3 vW;out float vD;void main(){float l=position.x,w=position.y,e=position.z,k=uW.x,gr=1.-exp(-uW.y*7.);float z=2.1-l*(3.+11.*gr),sp=(.25+l*(1.+3.6*gr))*k;float n=vnoise(vec2(l*7.-uW.z*.10,e*9.+w*1.3));float x=e*(uW.w*(.35+.65*smoothstep(0.,.25,l))+sp*(w*.75+.55*w*w)*(.7+.6*n)),y=-.52+sin(w*2.35)*(.30+2.5*l*(1.-.62*l))*k*(.65+.7*n);vec3 P=(uShip*vec4(x,y,z,1.)).xyz;vQ=vec2(l,w);vD=e;vW=P;gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);}`,
        fs: LIT + `uniform vec4 uW;in vec2 vQ;in vec3 vW;in float vD;void main(){float l=vQ.x,w=vQ.y,run=uW.z*.16;float st=vnoise(vec2(w*5.+vD*11.,l*7.+run*.7+w*2.))*.46+vnoise(vec2(w*12.+vD*5.,l*17.+run*1.5+w*4.))*.32+vnoise(vec2(w*27.,l*36.+run*2.6))*.22;float tear=mix(.08,.68,sat(l*.60+w*.30+(1.-uW.x)*.55));float al=smoothstep(tear,tear+.20,st)*smoothstep(0.,.10,l)*smoothstep(1.,.45,l+(st-.5)*.7)*smoothstep(1.,.60,w+(st-.5)*.5)*smoothstep(0.,.26,w-.04+(vnoise(vec2(l*13.+run*1.9,vD*9.))-.55)*.55*smoothstep(.05,.3,l))*smoothstep(0.,.35,uW.x)*smoothstep(2.,6.5,length(uCam-vW))*.95;if(al<.01)discard;oCol=vec4(applyFog(wet(vW,smoothstep(.35,.8,st),smoothstep(.70,.9,st)),vW)*al,al);}` }), 37, 'wings'); }
    this.h = 0; this.wings.visible = false;
  }
  /** a craft goes through the surface at p, heading d (unit); k: how hard */
  hit(t, p, d, k) {
    HU.uHit.value[this.h = (this.h + 1) % HITS].set(p.x, p.z, t, Math.min(1.15, k)); const l = Math.hypot(d.x, d.z) || 1;
    for (const [q, dt] of [[1, 0], [.62, .06]]) { const i = this.i = (this.i + 1) % this.n; this.a.iP.array.set([p.x, 0, p.z, t + dt], i * 4); this.a.iD.array.set([d.x / l, 0, d.z / l, k * q], i * 4); } for (const a of Object.values(this.a)) a.needsUpdate = true;
  }
  bow(k, half, lead = 0) { this.uW.value.set(k, -lead, this.uW.value.z, half); this.k0 = k; }
  update(dt, speed) { const w = this.uW.value; w.y += dt; w.z += speed * dt; w.x = w.y < 0 ? 0 : (this.k0 || 0) * Math.max(0, 1 - w.y / 1.05) ** 1.2; this.wings.visible = w.x > .02; let on = false; for (let i = 0; i < this.n; i++) if (this.t - this.a.iP.array[i * 4 + 3] < 1.7) { on = true; break; } this.crown.visible = on; }
  reset() { for (let i = 0; i < this.n; i++) this.a.iP.array[i * 4 + 3] = -1e4; this.a.iP.needsUpdate = true; HU.uHit.value.forEach(h => h.set(0, 0, -1e4, 0)); this.k0 = 0; this.uW.value.x = 0; }
}
