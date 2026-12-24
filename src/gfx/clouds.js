// The cloud the Ladder climbs through. A real volume: its shape and the way light soaks into it are baked once into two small 3-D maps, then every frame a
// low-resolution pass walks through it and keeps how much light and how much veil there is at four distances. Every material asks for its own share
// (veil() in lib.js), so road, craft, sparks and sky all sit properly inside the cloud. Craft push it aside: each leg of the road carries a tunnel that
// opens ahead of a nose, billows out behind it, curls and slowly closes.
import { THREE, U, GLSL_COMMON } from './lib.js';
import { draw, later } from './fullscreen.js';
import { rng } from '../sim.js';
const NT = 64, VX = 128, VY = 72, Y0 = 262, YH = 752, HALF = 760, RANGE = 160, BIAS = 64, LEGS = 256;
const H = `precision highp float;precision highp int;precision highp sampler2D;precision highp sampler3D;in vec2 vUv;`;
const VS = 'precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}';
const raw = (fs, uniforms, outs = 'layout(location=0) out vec4 o;') => new THREE.RawShaderMaterial({ glslVersion: THREE.GLSL3, uniforms, depthTest: false, depthWrite: false, vertexShader: VS, fragmentShader: H + outs + fs });
const S = value => ({ value }), V4 = () => new THREE.Vector4();

const forms = gl => { const mk = (w, h, d, wrap) => { const t = new THREE.WebGL3DRenderTarget(w, h, d, { depthBuffer: false, format: THREE.RGBAFormat, type: THREE.UnsignedByteType, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false }); t.texture.wrapS = t.texture.wrapT = t.texture.wrapR = wrap; return t; }, slices = (m, t, d) => later(m, () => { for (let z = 0; z < d; z++) { m.uniforms.uZ.value = (z + .5) / d; draw(gl, m, t, z); } }); return { mk, slices }; };
/** a tile of billows, 64 a side: every thing here that is made of smoke, dust or cloud takes its shape from it */
export function billowNoise(gl) {
    // a tile of billows: cells at three scales, and a softer rolling field in the first channel
    const { mk, slices } = forms(gl), n = mk(NT, NT, NT, THREE.RepeatWrapping); slices(raw(`uniform float uZ;vec3 h3(vec3 p){uvec3 q=uvec3(ivec3(p))*uvec3(1597334673u,3812015801u,2798796415u);uint n=(q.x^q.y^q.z);uvec3 r=n*uvec3(1597334673u,3812015801u,2798796415u);r=r^(r>>15);r*=2246822519u;r^=r>>13;return vec3(r)*(1./4294967295.);}
      float cell(vec3 p,float f){p*=f;vec3 i=floor(p),q=p-i;float d=1.;for(int x=-1;x<2;x++)for(int y=-1;y<2;y++)for(int z=-1;z<2;z++){vec3 o=vec3(x,y,z),r=o+h3(mod(i+o,f)+f*7.)-q;d=min(d,dot(r,r));}return 1.-min(sqrt(d),1.);}
      float val(vec3 p,float f){p*=f;vec3 i=floor(p),q=p-i;q=q*q*q*(q*(q*6.-15.)+10.);float s=0.;for(int k=0;k<8;k++){vec3 o=vec3(k&1,(k>>1)&1,k>>2),w=mix(1.-q,q,o);s+=h3(mod(i+o,f)+f*13.).x*w.x*w.y*w.z;}return s;}
      void main(){vec3 p=vec3(vUv,uZ);float a=cell(p,4.),b=cell(p,8.),c=cell(p,15.);o=vec4(val(p,4.)*.5+val(p,8.)*.27+val(p,16.)*.15+val(p,31.)*.08,a*.60+b*.28+c*.12,b*.66+c*.34,c);}`, { uZ: S(0) }), n, NT); return n;
}
export class Clouds {
  constructor(gl, track) {
    this.gl = gl; this.track = track; const { a, turn1 } = track.sky; this.on = true;
    // ---- where the road is at each height, and how far along it. (The maps have room for a second road through the cloud; it is parked out of the way.)
    const leg = (s0, s1, dir) => { const out = []; let s = s0; for (let j = 0; j < LEGS; j++) { const i = dir > 0 ? j : LEGS - 1 - j, y = Y0 + (i + .5) / LEGS * YH; while (s < s1 && (track.frame(s).p[1] - y) * dir < 0) s += 2; const f = track.frame(s).p; out[i] = [f[0], f[2], s]; } return out; };
    this.legs = [leg(a, turn1, 1)]; const L0 = this.legs[0], C = this.C = new THREE.Vector3((L0[0][0] + L0[LEGS - 1][0]) / 2, Y0 + YH / 2, (L0[0][1] + L0[LEGS - 1][1]) / 2); this.s0 = L0[0][2]; this.s1 = L0[LEGS - 1][2];
    const h = v => THREE.DataUtils.toHalfFloat(v), tex = d => { const t = new THREE.DataTexture(d, LEGS, 1, THREE.RGBAFormat, THREE.HalfFloatType); t.minFilter = t.magFilter = THREE.LinearFilter; t.needsUpdate = true; return t; };
    const L = new Uint16Array(LEGS * 4); for (let i = 0; i < LEGS; i++) L.set([h(this.legs[0][i][0] - C.x), h(this.legs[0][i][1] - C.z), h(3e4), h(3e4)], i * 4);
    this.open = new Uint16Array(LEGS * 4); this.age = this.legs.map(() => new Float32Array(LEGS).fill(99)); this.uni = { ...U, tN3: S(null), tVol: S(null), tLeg: S(tex(L)), tOpen: S(tex(this.open)), uC: S(C), uInv: S(new THREE.Matrix4()), uSteps: S(48), uPx: S(new THREE.Vector2()), uGl: S(Array.from({ length: 4 }, V4)), uGlC: S(Array.from({ length: 4 }, () => new THREE.Vector3())), uThin: S(1), uFar: S(0), uIn: S(0), uOut: S(0), uGrain: S(1) };
    this.bake(); this.box = new THREE.Box3(new THREE.Vector3(C.x - HALF, Y0, C.z - HALF), new THREE.Vector3(C.x + HALF, Y0 + YH, C.z + HALF)); this.fr = new THREE.Frustum(); this.initMarch();
  }
  bake() {
    const { gl } = this, { mk, slices } = forms(gl), n = this.n3 = billowNoise(gl); this.uni.tN3.value = n.texture;
    // ---- shape: a crowd of domes on a flat base, thickest round the road, split by a canyon a third of the way up where the sun gets in
    const r = rng(41), C = this.C, SP = []; const dome = (x, z, R, y0, top) => { let y = y0 + R * .55, q = R; while (y < top && SP.length < 96) { SP.push(new THREE.Vector4(x + (r() - .5) * q * .7, y, z + (r() - .5) * q * .7, q)); y += q * .78; q *= .80 + r() * .10; } }, puff = (x, y, z, R, n) => { for (let i = 0; i < n && SP.length < 96; i++) { const a = r() * 6.28, k = i ? .5 + r() * .7 : 0; SP.push(new THREE.Vector4(x + Math.cos(a) * R * k, y + (r() - .35) * R * .5 * (i > 0), z + Math.sin(a) * R * k * .8, R * (i ? .42 + r() * .3 : 1))); } };
    dome(30, 210, 185, 262, 760); dome(-10, -40, 190, 262, 930); dome(-60, -270, 175, 262, 960); dome(-250, 90, 165, 262, 690); dome(250, 20, 165, 262, 740); dome(170, -330, 150, 262, 640); dome(-290, -230, 150, 262, 640); dome(-420, 220, 125, 262, 470); dome(405, 230, 130, 262, 480); dome(410, -230, 125, 262, 500); dome(130, 420, 130, 262, 450); dome(-150, 430, 115, 262, 430); dome(-80, -500, 125, 262, 520); dome(110, -140, 145, 560, 940); dome(-170, -90, 140, 560, 880); /* its children, drifting off by themselves */ puff(600, 372, -430, 66, 5); puff(-585, 452, 360, 60, 5); puff(560, 560, 330, 44, 4); puff(-600, 640, -240, 40, 4); puff(300, 420, 640, 50, 4);
    while (SP.length < 96) SP.push(new THREE.Vector4(0, -1e4, 0, 1)); const v0 = mk(VX, VY, VX, THREE.ClampToEdgeWrapping), P = `vec3 P=vec3((vUv.x-.5)*${2 * HALF}.,${Y0}.+vUv.y*${YH}.,(uZ-.5)*${2 * HALF}.);`;
    slices(raw(`uniform float uZ;uniform sampler3D tN;uniform vec4 SP[96];void main(){${P}vec4 w=texture(tN,P/900.);vec3 Q=P+(w.rgr-.5)*vec3(120.,50.,120.);float e=0.;for(int i=0;i<96;i++){vec3 d=Q-SP[i].xyz;d.y*=d.y>0.?1.:.8;e+=exp(-(length(d)-SP[i].w)/20.);}float d=-20.*log(max(e,1e-9));
      d=max(d,${Y0 + 24}.+(w.r-.5)*46.+(texture(tN,P/vec3(520.,900.,520.)+.7).r-.5)*70.*smoothstep(150.,420.,length(P.xz))-P.y);vec3 c=(P-vec3(0,512,0))/vec3(330.,34.+30.*w.r,560.);d=max(d,(1.-length(c+vec3(0.,(w.g-.5)*.8,0.)))*42.);
      float b1=texture(tN,P/430.+.3).g,b2=texture(tN,P/165.).g,b3=texture(tN,P/80.+.6).b;d-=(b1-.42)*95.+(b2-.42)*46.+(b3-.42)*18.;
      vec3 bx=vec3(${HALF}.-abs(P.x),${Y0 + YH}.-P.y,${HALF}.-abs(P.z));d=max(d,30.-min(min(bx.x,bx.z),bx.y)*.8);/* the strays are thin: the sun comes through them */d=max(d,-mix(300.,9.,smoothstep(540.,640.,length(P.xz))));o=vec4(clamp((${BIAS}.-d)/${RANGE}.,0.,1.),0,0,1);}`, { uZ: S(0), tN: S(n.texture), SP: S(SP) }), v0, VX);
    // ---- light: how much sun and how much open sky reaches each point through the rest of the cloud
    const v1 = this.vol = mk(VX, VY, VX, THREE.ClampToEdgeWrapping), sz = `vec3(${2 * HALF}.,${YH}.,${2 * HALF}.)`; slices(raw(`uniform float uZ;uniform sampler3D tV;uniform vec3 uL;vec3 B=${sz};float dn(vec3 u){return smoothstep(0.,34.,texture(tV,u).r*${RANGE}.-${BIAS}.);}
      float run(vec3 u,vec3 d,float s0,float g,int n){float t=s0*.6,o=0.,s=s0;for(int i=0;i<n;i++){vec3 q=u+d*t/B;if(q.y>1.||q.y<0.)break;o+=dn(q)*s;s*=g;t+=s;}return o;}
      void main(){vec3 u=vec3(vUv,uZ);float sun=exp(-run(u,uL,13.,1.13,18)*.0105),am=0.;vec3 D[5]=vec3[](vec3(0,1,0),vec3(.8,.6,0),vec3(-.8,.6,0),vec3(0,.6,.8),vec3(0,.6,-.8));for(int i=0;i<5;i++)am+=exp(-run(u,D[i],16.,1.4,6)*.017);o=vec4(texture(tV,u).r,sun,am*.2,1.);}`, { uZ: S(0), tV: S(v0.texture), uL: S(U.uSunDir.value) }), v1, VX); v0.dispose(); this.uni.tVol.value = v1.texture;
  }
  initMarch() {
    const u = this.uni; this.mMarch = raw(GLSL_COMMON + `
      uniform sampler3D tN3,tVol;uniform sampler2D tLeg,tOpen;uniform vec3 uC,uGlC[4];uniform vec4 uGl[4];uniform mat4 uInv;uniform int uSteps;uniform vec2 uPx;uniform float uThin,uFar,uIn,uOut,uGrain;uniform vec4 uClD;
      const vec3 B=${`vec3(${2 * HALF}.,${YH}.,${2 * HALF}.)`};
      float hg(float m,float g){return (1.-g*g)/(12.566*pow(1.+g*g-2.*g*m,1.5));}
      /* the craft have pushed the cloud away from the road: look up what was there before, and how clear it is now */
      vec3 part(vec3 p,vec3 n,out float clear,out float wall,out float lum){clear=1.;wall=0.;lum=0.;float y=(p.y-${Y0}.)/${YH}.;vec4 L=texture(tLeg,vec2(y,.5)),O=texture(tOpen,vec2(y,.5));vec2 d0=p.xz-uC.xz-L.xy,d1=p.xz-uC.xz-L.zw,d;float l0=dot(d0,d0),l1=dot(d1,d1),R,w;if(l0<l1){d=d0;R=O.x;w=O.y;}else{d=d1;R=O.z;w=O.w;l0=l1;}
        if(R<1.||l0>R*R*9.)return p;float r=sqrt(l0);vec2 e0=d/max(r,1e-3);vec3 q=p/27.-vec3(0.,uTime*.10,0.),lt=vec3(-e0.x*.5,.45,-e0.y*.5)+uSunDir*.6;vec4 m=texture(tN3,q);
        // the wall is cauliflower, and rolled into rings by the blast that made it
        float roll=sin(p.y*.17+n.g*7.+m.r*2.)*w,rr=R*(.66+.30*n.g+.36*m.g)+R*.09*roll;clear=smoothstep(rr*.97,rr*1.03+1.2,r);wall=exp(-max(0.,r-rr)/(3.+rr*.16));lum=(m.g-texture(tN3,q+lt*.13).g)*3.2+roll*.25;float a=w*exp(-r/R)*(n.b-.35)*5.;vec2 e=mat2(cos(a),sin(a),-sin(a),cos(a))*d;p.xz+=e/max(r,1e-3)*sqrt(max(r*r-rr*rr,0.))-d;return p;}
      void main(){vec4 a4=uInv*vec4(vUv*2.-1.,1,1);vec3 d=normalize(a4.xyz/a4.w-uCam),iv=1./(d+vec3(1e-6)),lo=uC-B*.5,ta=(lo-uCam)*iv,tb=(lo+B-uCam)*iv,mn=min(ta,tb),mx=max(ta,tb);float t0=max(max(mn.x,mn.y),max(mn.z,0.)),t1=min(mx.x,min(mx.y,mx.z));
        const float BY[16]=float[16](0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);ivec2 pp=ivec2(gl_FragCoord.xy)&3;float j=uGrain*(BY[pp.y*4+pp.x]+.5)/16.;
        vec4 A=vec4(0,0,0,1);o0=o1=o2=o3=A;if(t1<=t0)return;
        float mu=dot(d,uSunDir),ph=hg(mu,.62)*.62+hg(mu,-.18)*.38,t=t0+j*(t0>1.?16.:3.),mt=0.,mw=0.;vec3 cool=vec3(.92,1.,1.12),top=irradiance(vec3(0,1,0))*.46*cool,bot=mix(irradiance(vec3(0,-1,0)),vec3(.60),.65)*.46*cool,sunC=mix(uSunE,dot(uSunE,vec3(.3,.6,.1))*vec3(1.07,.995,.91),.72);{float hi=smoothstep(.9,3.,uOrb.x);/* from above, one sees the side that the whole sky shines on */top*=1.+1.5*hi;bot*=1.+1.1*hi;top=mix(top,vec3(dot(top,vec3(.3,.5,.2)))*vec3(1.05,1.,.93),.8*hi);bot=mix(bot,vec3(dot(bot,vec3(.3,.5,.2)))*vec3(1.03,1.,.95),.8*hi);}
        for(int i=0;i<uSteps;i++){if(t>t1||A.a<.012)break;vec3 p=uCam+d*t,u=(p-lo)/B;vec3 nn=t<700.?texture(tN3,(p-vec3(0.,uTime*2.2,0.))/74.).gba:vec3(.42);float cl=1.,wl=0.,lm=0.;vec3 q=t<900.?part(p,nn,cl,wl,lm):p;vec3 uq=(q-lo)/B;vec4 v=texture(tVol,uq);float hz=uIn*(.062+.15*sat((nn.x-.28)*1.5)),hs=sat(1.-cl/max(hz,1e-3));cl=max(cl,hz);/* the cut is never quite clean: a thin haze hangs in it, so that the road goes off into white and not into a black hole */float f=v.r*${RANGE}.-${BIAS}.,st=clamp(t*.030+2.2,2.6,uFar);
          if(f<-18.-16.*uOut){st=max(st,-f*.62);t+=st;continue;}
          vec3 dt=texture(tN3,(q-vec3(0.,uTime*1.6,0.))/61.).gba;f+=(dt.x-.42)*34.+(dt.y-.42)*13.;if(uOut>.5){if(t<1300.&&f<44.){vec4 e1=texture(tN3,q/33.+.2),e2=texture(tN3,q/12.7);f+=((e1.g-.42)*21.+(e2.g-.42)*10.*smoothstep(900.,300.,t))*smoothstep(1300.,800.,t);}if(t>850.&&f<60.){/* far off, heads of a size that can still be told apart */vec4 e3=texture(tN3,q/118.+.35);f+=((e3.g-.44)*52.+(e3.b-.42)*24.)*smoothstep(850.,1500.,t);}}else if(t<260.)f+=(texture(tN3,q/15.5+vec3(0.,-uTime*.09,0.)).g-.42)*7.5*smoothstep(260.,60.,t);
          float den=smoothstep(0.,mix(16.,8.,uOut),f)*cl*(1.+2.6*wl)*uThin;if(den>.003){float s=den*.042*st,al=1.-exp(-s);
            // the sun as it comes through the cloud, a finer shading from the shape of the billow itself, and bounced light from sky and sea
            float g=texture(tVol,uq+uSunDir*17./B).r*${RANGE}.-${BIAS}.+(texture(tN3,(q+uSunDir*9.-vec3(0.,uTime*1.6,0.))/61.).g-.42)*34.,rel=mix(sat(.62-(g-f)*.021),sat(.52+lm*1.15),wl*.85),pw=1.-.55*exp(-max(f,0.)*.07)*(1.-sat(mu));
            float side=mix(1.,smoothstep(.55,1.,mu)*.85+.15,uOut);vec3 c=sunC*(v.g*mix(.150,.075,uOut)+pow(v.g,3.)*ph*1.25*side+uOut*(pow(v.g,.42)*hg(mu,.36)*.62+pow(v.g,.18)*.034))*(mix(.34,.10,uOut)+mix(.86,.92,uOut)*rel)*pw;c+=mix(bot,top,sat(.30+.75*v.b+u.y*.2))*mix(vec3(1.),vec3(1.04,1.20,1.46)*1.18,uOut)*(.42+.74*v.b)*mix(.66+.52*rel,.40+1.05*rel,wl*(1.-uOut)); /* the sides of the cut are lit by the sky alone, but they still have a shape */
            c+=sunC*uOut*v.g*v.g*hg(mu,.80)*.34*(1.-.8*sat(f*.05));/* thin edges in front of the sun catch fire */c*=mix(1.,.38+1.25*rel,wl*.9)*(1.+.75*u.y*u.y*uIn)*(1.+.22*uIn);/* light that has already been round the houses: warm where the sun stands, and stronger where only haze is in the way */c+=uIn*(sunC*vec3(.95,1.,1.06)*(.004+.17*hg(mu,.45))*(.35+.65*u.y)*(.30+1.1*rel)+hs*(.55*top+.45*bot)*vec3(.96,1.,1.05)*.30);if(t<420.)for(int k=0;k<4;k++){vec3 z=uGl[k].xyz-p;c+=uGlC[k]*(uGl[k].w*.62/(dot(z,z)+22.))*(.5+rel);}
            A.rgb+=c*(A.a*al);mt+=t*A.a*al;mw+=A.a*al;A.a*=1.-al;}
          if(t<uClD.y)o0=A;if(t<uClD.z)o1=A;if(t<uClD.w)o2=A;t+=st;}
        if(t<uClD.y)o0=A;if(t<uClD.z)o1=A;if(t<uClD.w)o2=A;o3=A;
        // the same air lies between the cloud and the eye as between the eye and anything else
        if(mw>.001){vec4 fg=fogAt(uCam+d*(mt/mw));vec3 T=exp(-fg.w*vec3(.86,1.,1.22));o0.rgb=o0.rgb*T+fg.rgb*(1.-T)*(1.-o0.a);o1.rgb=o1.rgb*T+fg.rgb*(1.-T)*(1.-o1.a);o2.rgb=o2.rgb*T+fg.rgb*(1.-T)*(1.-o2.a);o3.rgb=o3.rgb*T+fg.rgb*(1.-T)*(1.-o3.a);}}`, { ...u }, 'layout(location=0) out vec4 o0;layout(location=1) out vec4 o1;layout(location=2) out vec4 o2;layout(location=3) out vec4 o3;');
    this.mPack = raw(`uniform sampler2D a,b,c,d;uniform float uSoft;void main(){vec2 q=vUv*2.,h=floor(q),u=q-h;vec2 px=1./vec2(textureSize(a,0));u=clamp(u,px,1.-px);vec4 s=vec4(0);for(int k=0;k<4;k++){vec2 v=u+(vec2(k&1,k>>1)*2.-.5)*px*uSoft;s+=h.y<.5?(h.x<.5?textureLod(a,v,0.):textureLod(b,v,0.)):(h.x<.5?textureLod(c,v,0.):textureLod(d,v,0.));}o=s*.25;}`, { a: S(null), b: S(null), c: S(null), d: S(null), uSoft: S(1) }); this.rt = {};
  }
  target(key, w, h) { let q = this.rt[key]; if (q && q.w === w && q.h === h) return q; q?.m.dispose(); q?.p.dispose(); const O = { type: THREE.HalfFloatType, format: THREE.RGBAFormat, depthBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false }; return this.rt[key] = { w, h, m: new THREE.WebGLRenderTarget(w, h, { ...O, count: 4 }), p: new THREE.WebGLRenderTarget(w * 2, h * 2, O) }; }
  /** craft: [{s, x, y, z, glow:[r,g,b], power}], nearest the player first */
  move(dt, craft) {
    const { s0, s1 } = this; let any = false; for (const c of craft) if (c.s > s0 - 320 && c.s < s1 + 320) { any = true; break; }
    for (let l = 0; l < this.legs.length; l++) { const L = this.legs[l], A = this.age[l]; for (let i = 0; i < LEGS; i++) { A[i] += dt; let R = 0; const s = L[i][2]; if (any) for (const c of craft) { const ds = s - c.s; if (ds > 0 && ds < 260) R = Math.max(R, 23 * Math.exp(-ds / 46) * Math.min(1, (260 - ds) / 60)); /* it gives way late, close to the nose */ else if (ds <= 0 && ds > -40) A[i] = Math.min(A[i], -ds / 200); }
      const t = A[i], shut = Math.min(1, Math.max(0, (t - 3.5) / 9)); if (t < 13) R = Math.max(R, (22 + 24 * (1 - Math.exp(-t * 1.7))) * (1 - shut * shut * (3 - 2 * shut))); const w = t < 13 ? Math.min(1, t * .9) * Math.exp(-t * .22) : 0; this.open[i * 4 + l * 2] = THREE.DataUtils.toHalfFloat(R); this.open[i * 4 + l * 2 + 1] = THREE.DataUtils.toHalfFloat(w); } }
    this.uni.tOpen.value.needsUpdate = true; for (let k = 0; k < 4; k++) { const c = craft[k], g = this.uni.uGl.value[k]; if (c) { g.set(c.x, c.y, c.z, c.power); this.uni.uGlC.value[k].set(...c.glow); } else g.w = 0; }
  }
  /** how deep inside the cloud the road is at height y, 0..1 */
  fog(y) { const k = (a, b) => { const x = Math.min(1, Math.max(0, (y - a) / (b - a))); return x * x * (3 - 2 * x); }; return k(290, 335) * (1 - k(870, 920)) * (1 - .8 * k(490, 520) * (1 - k(560, 590))); }
  reset() { for (const a of this.age) a.fill(99); }
  /** walk the cloud for this camera; key keeps the mirror picture of the sea apart from the real one. w, h: size of the picture that will ask for it */
  render(cam, key, w, h, scale, steps) {
    if (key === 'main') { const y = cam.position.y, k = (a, b) => { const x = Math.min(1, Math.max(0, (y - a) / (b - a))); return x * x * (3 - 2 * x); }; U.uSunK.value = this.box.distanceToPoint(cam.position) > 60 ? 1 : 1 - .82 * k(190, 285) * (1 - k(865, 925)); }
    const D = U.uClD.value, R = U.uClR.value, p = cam.getWorldPosition(new THREE.Vector3()); this.fr.setFromProjectionMatrix(new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse)); const thin = 1 - Math.min(1, Math.max(0, (p.y - 14e3) / 16e3)); if (!this.on || this.away || thin <= 0 || p.y < -1.5 && key === 'main' || !this.fr.intersectsBox(this.box)) { R.z = 0; return false; }
    const near = Math.max(0, this.box.distanceToPoint(p) - 1), high = p.y > Y0 + YH, out = key === 'main' && near > 20; /* seen from outside it is a thing with an edge, and gets the sharper picture */ if (out) { scale = near > 2200 ? 1 : Math.min(.66, scale * (high ? 1.7 : 1.35)); /* far off it covers a small part of the picture, so it can have every pixel of it */ steps = Math.round(steps * (high ? 1.35 : 1.2)); } const W = Math.max(64, Math.round(w * scale)), Hh = Math.max(36, Math.round(h * scale)), q = this.target(out ? 'above' : key, W, Hh), u = this.mMarch.uniforms; u.uOut.value = out ? 1 : 0; { const g = out ? 1 - .75 * Math.min(1, near / 1600) : 1; /* a long way off the grain that hides the steps is not needed, and nor is the blur that hides the grain */ u.uGrain.value = g; this.mPack.uniforms.uSoft.value = g; } D.set(near, near + 46, near + 130, near + 420); U.uClF.value = near + 1500; u.uSteps.value = steps; u.uThin.value = thin; u.uFar.value = out ? (high ? 11 : 14) : near > 60 ? 21 : 26; u.uIn.value = key === 'main' ? this.fog(p.y) * Math.exp(-near / 60) : 0; u.uPx.value.set(1 / W, 1 / Hh); u.uInv.value.multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).invert();
    const old = U.uClT.value; U.uClT.value = null; draw(this.gl, this.mMarch, q.m); const v = this.mPack.uniforms;['a', 'b', 'c', 'd'].forEach((k, i) => v[k].value = q.m.textures[i]); draw(this.gl, this.mPack, q.p); U.uClT.value = q.p.texture; R.set(1 / w, 1 / h, 1); U.uClE.value.set(1 / W, 1 / Hh); return true;
  }
}
