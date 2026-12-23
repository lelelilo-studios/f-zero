// Spectral ocean. JONSWAP spectrum -> inverse FFT on the GPU -> displacement +
// slope maps in three wavelength bands. Slope variance lost to mip filtering is
// fed back into roughness, so distant water becomes a glitter path, not noise.
import { THREE, U, material } from './lib.js';
import { pass, draw } from './fullscreen.js';
import { rng } from '../sim.js';
import { BU, SWASH } from './shoals.js';
import { HU, HIT_GLSL } from './splash.js';
const N = 256, BANDS = [421, 67, 11.3], C = 3, CHOP = 1.05;

// where each sea comes from (radians), its share of the energy, and its peak against the wind chop's
const SEAS = [[.67, .50, 1], [2.35, .42, 1.12], [-1.15, .30, .86]];
function spectrum() {
  const r = rng(4242), a = new Float32Array(N * N * C * 4), g = 9.81, U10 = 4.2, fetch = 2.4e3, gam = 1;
  const al = .076 * Math.pow(U10 * U10 / (fetch * g), .22), wp = 22 * Math.pow(g * g / (U10 * fetch), 1 / 3);
  const gauss = () => Math.sqrt(-2 * Math.log(1 - r())) * Math.cos(2 * Math.PI * r()), h0 = new Float32Array(N * N * C * 2);
  for (let c = 0; c < C; c++) {
    const L = BANDS[c], dk = 2 * Math.PI / L, lo = c ? 2 * Math.PI / BANDS[c] * 6 : 0, hi = c < C - 1 ? 2 * Math.PI / BANDS[c + 1] * 6 : 1e9;
    for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
      const n = x < N / 2 ? x : x - N, m = y < N / 2 ? y : y - N, kx = n * dk, kz = m * dk, k = Math.hypot(kx, kz), i = ((c * N + y) * N + x) * 2, g1 = gauss(), g2 = gauss();
      if (k < 1e-6 || k < lo || k >= hi || Math.abs(n) === N / 2 || Math.abs(m) === N / 2) continue;
      const w = Math.sqrt(g * k * (1 + k * k * 7.4e-5));
      // sheltered water: a young wind chop, and the same chop coming back off the cliffs and piers from two other quarters. Crossing seas break one
      // another's crests into short facets; a single system, however wide, still rules the water with parallel lines
      let S = 0; for (const [ang, e, pk] of SEAS) {
        const p = wp * pk, sg = w <= p ? .07 : .09, rr = Math.exp(-((w - p) ** 2) / (2 * sg * sg * p * p)), sp = Math.max(.35, (w / p) ** (w < p ? 2 : -1.1)), ct = (kx * Math.cos(ang) + kz * Math.sin(ang)) / k, D = (ct > 0 ? ct ** (2 * sp) : 0) * .52 + .10;
        S += e * al * g * g / w ** 5 * Math.exp(-1.25 * (p / w) ** 4) * gam ** rr * D;
      }
      S *= (g / (2 * w)) / k * Math.exp(-k * k * 1.2e-4);
      const ws = .92, cs = (kx * -.35 + kz * .94) / k; S += .0010 * Math.exp(-((w - ws) ** 2) / .012) * (cs > 0 ? cs ** 6 : 0) * (g / (2 * w)) / k;
      const A = Math.sqrt(S / 2) * dk; h0[i] = g1 * A; h0[i + 1] = g2 * A;
    }
  }
  for (let c = 0; c < C; c++) for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const i = (c * N + y) * N + x, j = (c * N + (N - y) % N) * N + (N - x) % N; a[i * 4] = h0[i * 2]; a[i * 4 + 1] = h0[i * 2 + 1]; a[i * 4 + 2] = h0[j * 2]; a[i * 4 + 3] = -h0[j * 2 + 1];
  }
  const t = new THREE.DataTexture(a, N, N * C, THREE.RGBAFormat, THREE.FloatType); t.minFilter = t.magFilter = THREE.NearestFilter; t.needsUpdate = true; return t;
}
const MRT = 'layout(location=0) out vec4 o0;layout(location=1) out vec4 o1;';

export class Ocean {
  constructor(gl, { segs = 300, rings = 190 } = {}) {
    this.gl = gl; this.h0 = spectrum();
    const FT = gl.extensions.has('EXT_color_buffer_float') ? THREE.FloatType : THREE.HalfFloatType; // some phones can only draw into half floats
    const mk = () => new THREE.WebGLRenderTarget(N, N * C, { count: 2, type: FT, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter, depthBuffer: false, generateMipmaps: false });
    this.a = mk(); this.b = mk();
    this.maps = BANDS.map(() => { const t = new THREE.WebGLRenderTarget(N, N, { count: 2, type: THREE.HalfFloatType, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping, depthBuffer: false, generateMipmaps: true, anisotropy: 12 }); return t; });
    const cm = 'vec2 cm(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}';
    this.mSpec = pass(`uniform sampler2D tH;uniform float t;${cm}
      void main(){ivec2 p=ivec2(gl_FragCoord.xy);int c=p.y/${N};int y=p.y-c*${N};float L=c==0?${BANDS[0].toFixed(1)}:c==1?${BANDS[1].toFixed(1)}:${BANDS[2].toFixed(1)};
      vec2 n=vec2(p.x<${N / 2}?p.x:p.x-${N},y<${N / 2}?y:y-${N}),k=n*6.2831853/L;float kl=length(k);if(kl<1e-6){o0=o1=vec4(0);return;}
      vec4 h=texelFetch(tH,p,0);float w=sqrt(9.81*kl*(1.+kl*kl*7.4e-5))*t;vec2 e=vec2(cos(w),sin(w));vec2 H=cm(h.xy,e)+cm(h.zw,vec2(e.x,-e.y)),iH=vec2(-H.y,H.x);
      vec2 Dx=-iH*k.x/kl,Dz=-iH*k.y/kl,hx=iH*k.x,hz=iH*k.y,Dxx=H*k.x*k.x/kl,Dzz=H*k.y*k.y/kl,Dxz=H*k.x*k.y/kl;
      #define PK(A,B) vec2(A.x-B.y,A.y+B.x)
      o0=vec4(PK(H,Dx),PK(Dz,Dxz));o1=vec4(PK(hx,hz),PK(Dxx,Dzz));}`, { tH: { value: this.h0 }, t: { value: 0 } }, { outs: MRT });
    this.mFFT = pass(`uniform sampler2D a,b;uniform float S;uniform int V;${cm}
      void main(){ivec2 p=ivec2(gl_FragCoord.xy);int c=p.y/${N};int y=p.y-c*${N};float i=float(V==1?y:p.x);float e=floor(i/S)*(S*.5)+mod(i,S*.5);int e0=int(e+.5),e1=e0+${N / 2};
      ivec2 P=V==1?ivec2(p.x,c*${N}+e0):ivec2(e0,p.y),Q=V==1?ivec2(p.x,c*${N}+e1):ivec2(e1,p.y);float w=6.28318530718*(i/S);vec2 t=vec2(cos(w),sin(w));
      vec4 q=texelFetch(a,Q,0),r=texelFetch(b,Q,0);o0=texelFetch(a,P,0)+vec4(cm(t,q.xy),cm(t,q.zw));o1=texelFetch(b,P,0)+vec4(cm(t,r.xy),cm(t,r.zw));}`, { a: { value: null }, b: { value: null }, S: { value: 2 }, V: { value: 0 } }, { outs: MRT });
    this.mOut = pass(`uniform sampler2D a,b;uniform int c;void main(){ivec2 p=ivec2(gl_FragCoord.xy)+ivec2(0,c*${N});vec4 A=texelFetch(a,p,0),B=texelFetch(b,p,0);
      float l=${CHOP.toFixed(2)};float jx=1.+l*B.z,jz=1.+l*B.w,J=jx*jz-l*l*A.w*A.w;vec2 s=B.xy/max(vec2(jx,jz),vec2(.35));o0=vec4(A.y*l,A.x,A.z*l,J);o1=vec4(s,dot(s,s),clamp((.62-J)*1.8,0.,1.));}`, { a: { value: null }, b: { value: null }, c: { value: 0 } }, { outs: MRT });
    // camera-centred radial sheet, dense near, reaching the horizon
    const pos = [], idx = []; for (let r = 0; r <= rings; r++) { const q = r / rings, R = r === 0 ? 0 : 6 * Math.pow(6500, Math.pow(q, 1.05)); for (let s = 0; s < segs; s++) { const a = s / segs * Math.PI * 2; pos.push(Math.cos(a) * R, 0, Math.sin(a) * R); } }
    for (let r = 0; r < rings; r++) for (let s = 0; s < segs; s++) { const a = r * segs + s, b = r * segs + (s + 1) % segs, c = a + segs, d = b + segs; idx.push(a, b, c, b, d, c); }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setIndex(idx);
    this.uni = { D0: { value: null }, D1: { value: null }, D2: { value: null }, G0: { value: null }, G1: { value: null }, G2: { value: null }, tRefl: { value: null }, uMe: { value: new THREE.Vector4() }, uRamp: { value: [new THREE.Vector4(0, 1e5, 1, 0), new THREE.Vector4(0, 1e5, 1, 0)] }, uRampB: { value: [new THREE.Vector2(1, 1), new THREE.Vector2(1, 1)] }, uReflM: { value: new THREE.Matrix4() }, uReflOn: { value: 0 }, tShore: { value: null }, uShoreR: { value: new THREE.Vector4(0, 0, 1, 0) }, uCentre: { value: new THREE.Vector2() }, ...BU, ...HU };
    this.maps.forEach((m, i) => { this.uni['D' + i].value = m.textures[0]; this.uni['G' + i].value = m.textures[1]; });
    const B = BANDS.map(x => (1 / x).toFixed(8));
    // the chop is looked up through a slow warp, so crests bend and no two reaches of water face quite the same way
    const WARP = 'vec2 bend(vec2 x){vec2 q=x*.0185;return x+(vec2(vnoise(q+3.1),vnoise(q+41.7))-.5)*17.+(vec2(vnoise(q*2.7+11.3),vnoise(q*2.7+67.9))-.5)*4.6;}uniform sampler2D tBed;uniform vec4 uBedR;const vec2 OFF=vec2(-16.,0.);';
    // the sea floor: x metres above the surface (so mostly negative), y how much coral and grass grows there
    const BED = f => `vec2 bedAt(vec2 x){vec2 u=(x-uBedR.xy)*uBedR.z,e=abs(u-.5);return mix(OFF,${f}.rg,smoothstep(.498,.47,max(e.x,e.y))*uBedR.w);}`;
    this.mat = material({
      uniforms: this.uni, side: THREE.DoubleSide,
      vs: `uniform sampler2D D0,D1;uniform vec2 uCentre;out vec3 vW;out vec2 vX;out float vH;${WARP}${BED('textureLod(tBed,u,1.)')}
      void main(){vec2 x=position.xz+uCentre;float d=length(vec3(x.x-uCam.x,uCam.y,x.y-uCam.z));float f=smoothstep(900.,250.,d);vec3 D=vec3(0);if(f>0.){D+=textureLod(D0,x*${B[0]},clamp(log2(d*.012),0.,6.)).xyz;D+=textureLod(D1,bend(x)*${B[1]},clamp(log2(d*.05),0.,7.)).xyz*smoothstep(260.,60.,d);}
      f*=mix(.10,1.,smoothstep(.0,4.5,-bedAt(x).x));vec3 w=vec3(x.x,0,x.y)+D*f;vX=x;vH=D.y*f;vW=w;gl_Position=projectionMatrix*viewMatrix*vec4(w,1);}`,
      fs: `in vec3 vW;in vec2 vX;in float vH;uniform sampler2D G0,G1,G2,tRefl,tShore,tFar;uniform mat4 uReflM;uniform float uReflOn;uniform vec4 uMe,uRamp[2];uniform vec2 uRampB[2];uniform vec4 uShoreR,uHoleP[2];uniform vec3 uHoleA[2];uniform vec4 uHit[8];${WARP}
      vec2 farBed(vec2 x){vec2 u=(x+(vec2(vnoise(x*.0061),vnoise(x*.0061+40.))-.5)*230.)/26000.;if(max(abs(u.x),abs(u.y))>.495)return OFF;vec2 q=textureLod(tFar,vec2(.5-u.x,.5+u.y),0.).rg;/* the shelf is wide in the lee and drops straight off where the swell comes in, so no island wears an even rim */vec2 e=vec2(${(1 / 1024).toFixed(6)},0.);float gx=textureLod(tFar,vec2(.5-u.x,.5+u.y)+e*3.,0.).r-textureLod(tFar,vec2(.5-u.x,.5+u.y)-e*3.,0.).r,gz=textureLod(tFar,vec2(.5-u.x,.5+u.y)+e.yx*3.,0.).r-textureLod(tFar,vec2(.5-u.x,.5+u.y)-e.yx*3.,0.).r,lee=dot(normalize(vec2(gx,-gz)+1e-4),vec2(-.62,.78))*.5+.5;float s=q.x*.55+q.y*1.05;if(s<.01)return OFF;s*=mix(.34,1.12,smoothstep(.15,.85,lee*.62+vnoise(x*.0016+9.)*.38));s+=(fbm(x*.013+7.)-.47)*.38*smoothstep(.0,.10,s)+(fbm(x*.0037+3.)-.47)*.30*smoothstep(.0,.16,s);return vec2(mix(-16.,-1.1,smoothstep(.05,.62,s)),smoothstep(.45,.62,vnoise(x*.019+3.)));}
      vec2 bedAt(vec2 x){vec2 u=(x-uBedR.xy)*uBedR.z,e=abs(u-.5);float k=smoothstep(.498,.47,max(e.x,e.y))*uBedR.w;return k>.999?texture(tBed,u).rg:mix(farBed(x),texture(tBed,u).rg,k);}${SWASH}
      void main(){vec3 V=uCam-vW;float dist=length(V);V/=dist;
      // the glass tube goes through here. The surface carries on across it, and the road runs down under it like a slipway: how deep it is, and how far one can see into it, follow from the round of the tube
      float tube=0.,rim=0.,tubeD=0.,thru=0.;vec2 ax=vec2(1,0);if(uDive>.5)for(int i=0;i<2;i++){vec3 A=uHoleA[i],q=vW-uHoleP[i].xyz;float l=dot(q,A),r=length(q-A*l),R=uHoleP[i].w-.12;if(abs(l)<140.&&r<R+.12){tube=1.;rim=max(R-r,0.);ax=normalize(A.xz);vec3 pe=q-A*l,dn=vec3(0,-1,0)+A*A.y,de=-V+A*dot(V,A);float cc=min(dot(pe,pe)-R*R,0.),b0=dot(pe,dn),a0=dot(dn,dn),b1=dot(pe,de),a1=max(dot(de,de),1e-3);tubeD=(-b0+sqrt(b0*b0-a0*cc))/a0;thru=(-b1+sqrt(b1*b1-a1*cc))/a1;}}
      float ringF=0.;if(uDive>.5)for(int i=0;i<2;i++){vec3 q=vW-uHoleP[i].xyz;float l=dot(q,uHoleA[i]);if(abs(l)<140.)ringF+=exp(-abs(length(q-uHoleA[i]*l)-uHoleP[i].w+1.6*vnoise(vX*.55+uTime*.3)-.5)/(.35+1.5*vnoise(vX*.23-uTime*.2)))*smoothstep(.2,.6,vnoise(vX*.41+uTime*.12));}
      // the open road goes through here: churned water along the line where it does, dragged out on the side it runs down, and the drowned road showing for as far as the light carries
      float wash=0.,road=0.;for(int i=0;i<2;i++){vec2 q=vX-uRamp[i].xy,D=uRamp[i].zw;if(dot(q,q)>14400.)continue;float l=dot(q,D),b=abs(dot(q,vec2(-D.y,D.x))),hw=uRampB[i].x,la=max(b-hw,0.),z=max(l,0.)*uRampB[i].y,n=vnoise(vX*.16+uTime*.21)*.6+vnoise(vX*.47-uTime*.38)*.4;
        float e=length(vec2(l<0.?l*1.3:l*mix(.62,.24,exp(-sq((b-hw)/3.4))),la*.62));wash=max(wash,smoothstep(12.5,1.,e+15.*(n-.42)));road=max(road,smoothstep(.9,-.6,b-hw)*smoothstep(-1.2,.4,l)*exp(-z*.040)*smoothstep(46.,24.,z));}
      // wind lanes: glassy slicks and ruffled patches break up any repetition
      vec2 wx=mat2(.78,-.62,.62,.78)*vX;float lane=fbm(wx*vec2(.0021,.0065)+uTime*.004),lane2=fbm(vX*.011+5.-uTime*.01);float ruf=mix(.22,1.3,smoothstep(.34,.66,lane*.72+lane2*.28));
      vec2 bd=bedAt(vX);float dep=tube>.5?tubeD:-bd.x,shal=smoothstep(6.,.3,dep);ruf*=mix(1.,.62,shal);
      vec2 bx=bend(vX);float cat=smoothstep(.26,.74,vnoise(wx*vec2(.0125,.021)-uTime*.006)*.58+vnoise(vX*.0047+8.)*.42),grp=mix(.20,1.,cat)*mix(.62,1.25,vnoise(wx*vec2(.034,.060)-uTime*.02)); // cat's-paws: the chop stands up where a gust touches down and dies to a skin of ripples between, and what there is travels in groups
      vec4 g0=texture(G0,vX*${B[0]}),g1=texture(G1,bx*${B[1]}),g2=texture(G2,(mat2(.8,.6,-.6,.8)*bx)*${B[2]});g2.xy=mat2(.8,-.6,.6,.8)*g2.xy;
      float gm=mix(.70,1.02,ruf)*grp*mix(1.,.40,shal);vec2 s=g0.xy+g1.xy*gm+g2.xy*ruf;${HIT_GLSL}float var=max(0.,g0.z-dot(g0.xy,g0.xy))+max(0.,g1.z-dot(g1.xy,g1.xy))*gm*gm+max(0.,g2.z-dot(g2.xy,g2.xy))*ruf*ruf;
      vec4 sh=vec4(1,0,0,0);vec2 su=(vX-uShoreR.xy)*uShoreR.z;if(uShoreR.w>.5&&su.x>0.&&su.x<1.&&su.y>0.&&su.y<1.)sh=texture(tShore,su);float shore=sh.r*64.;
      vec3 N=normalize(vec3(-s.x,1.,-s.y));float a2=var+.0011+ruf*.0016;a2+=min(.02,dist*1.2e-6);float a=sqrt(a2);
      // seen from below: everything above the sea squeezed into one bright, trembling window overhead; outside it the surface is a mirror of the deep
      if(V.y<0.&&uCam.y<1.){vec2 sb=g0.xy*1.1+g1.xy*.75+g2.xy*.22*smoothstep(60.,15.,dist);float soft=smoothstep(15.,120.,dist);sb*=1.-.45*soft;N=normalize(vec3(-sb.x,1.,-sb.y));vec3 I=-V,Nd=-N,T=refract(I,Nd,1.333);float ci=sat(dot(V,Nd));vec3 deepc=seaGlow(reflect(I,Nd))*.85,c=deepc;if(dot(T,T)>.1){float ct=abs(dot(T,Nd)),rs=(1.333*ci-ct)/(1.333*ci+ct),rp=(ci-1.333*ct)/(ci+1.333*ct),Fr=sat(.5*(rs*rs+rp*rp));vec3 up=envSample(T,.10)*1.15;float m=sat(dot(T,uSunDir));up+=uSunE*(18.*pow(m,420.)+1.6*pow(m,40.));c=mix(up*vec3(.62,.93,.95),deepc,Fr);}{float ed=smoothstep(.56,.78,ci);c=mix(c,mix(deepc,envSample(normalize(vec3(I.x,max(I.y,.2),I.z)),.3)*vec3(.55,.90,.95),ed),.35+.45*soft);}
        c+=vec3(.05,.16,.19)*pow(sat(length(sb)*1.8),2.);if(wash>.0){float w0=vnoise(vX*.8+uTime*.35)*.6+vnoise(vX*2.3-uTime*.6)*.4,wf=sat(smoothstep(.62-.5*wash,.95-.45*wash,w0+wash*.25)*wash*1.25);c=mix(c,vec3(.16,.52,.56)*(irradiance(vec3(0,1,0))+uSunE*.14),wash*.55);c=mix(c,(irradiance(vec3(0,1,0))+uSunE*.22)*vec3(.50,.68,.68)*(.55+.75*w0),wf);}if(tube>.5||hf>.0){c+=vec3(.006,.045,.060)*tube;c=mix(c,vec3(.10,.46,.52)*(irradiance(vec3(0,1,0))+uSunE*.12),ha*.6);float fo=sat(max(hf,tube*exp(-rim/.8)*.7))*smoothstep(.25,.75,fbm(vX*.9+uTime*.1));c=mix(c,(irradiance(vec3(0,1,0))+uSunE*.22)*.55,fo);}/* the mouth of the tube is the way back into the day: from down here a shaking disc of light, brightest where the waves gather it */if(tube>.5){vec2 q=vX*.16;q+=(vec2(vnoise(q*.8+uTime*.5),vnoise(q*.8+9.-uTime*.45))-.5)*1.8;float px=max(fwidth(q.x),fwidth(q.y)),w=.17+px,a1=w/(w+abs(2.*vnoise(q*1.2+uTime*.5)-1.)),a2=w/(w+abs(2.*vnoise(mat2(.8,.6,-.6,.8)*q*1.9-uTime*.4)-1.)),web=mix((a1*a1+a2*a2*.7+2.*a1*a2),.55,smoothstep(.3,1.,px)),swell=.45+1.1*vnoise(q*.35+uTime*.25);vec3 day=(irradiance(vec3(0,1,0))+uSunE*.16)*vec3(.52,.95,1.);float away=smoothstep(40.,150.,dist);c=mix(c,day*(.13*swell+.55*web),.86*away*(1.-.5*exp(-rim/1.5)));c+=day*.35*exp(-rim*rim*.35)*away;dist=14.+max(0.,dist-14.)*mix(1.,.34,away);}oCol=vec4(min(waterFog(c,vW,max(0.,dist-14.)*mix(1.,.45,sat(wash*1.4))),vec3(30.)),1.);return;}
      float nv=max(dot(N,V),.012);float F=.02+.98*pow(1.-nv,5.*exp(-2.69*a))/(1.+22.7*pow(a,1.5));F=min(F,.93);
      vec3 R=reflect(-V,N);R.y=abs(R.y)+a*.22;R=normalize(R);vec3 sky=envSample(R,sqrt(a)*.8);
      float shd=sunShadow(vec3(vW.x,max(vW.y,-2.),vW.z),vec3(0,1,0)),shb=shd;
      /* light spreads sideways under water, so what comes back up has a much softer shadow than what glints off the top; it only shows from high up */
      {float w=clamp((uCam.y-22.)*.16,0.,18.);if(w>.5){vec2 o=vec2(vnoise(vW.xz*.31),vnoise(vW.xz*.31+17.))-.5;vec3 q=vec3(vW.x,0.,vW.z)+vec3(o.x,0.,o.y)*w*1.2,a=vec3(w,0.,w*.35),b=vec3(-w*.4,0.,w);shb=(shd+sunShadow(q+a,vec3(0,1,0))+sunShadow(q-a,vec3(0,1,0))+sunShadow(q+b,vec3(0,1,0))+sunShadow(q-b,vec3(0,1,0)))*.2;}shb=mix(.34,1.,shb);}
      if(uReflOn>.01){float tl=clamp(dist*.0009,0.,1.);vec3 Q=vec3(vW.x,0.,vW.z)+vec3(N.x,0,N.z)*min(dist,900.)*.55*(1.-.55*tl);vec4 q=uReflM*vec4(Q,1);vec2 uv=q.xy/q.w;float e=a*.33/(.35+dist*.0006);vec4 r=vec4(0);
        float j=hash12(gl_FragCoord.xy)-.5;for(int i=0;i<5;i++){float o=(float(i)-2.+j)/2.5;r+=textureLod(tRefl,clamp(uv+vec2(o*e*.12,o*e),.001,.999),clamp(log2(1.+e*90.),0.,4.));}r/=5.;sky=mix(sky,r.rgb/max(r.a,1e-3),clamp(r.a,0.,1.)*uReflOn*smoothstep(-.02,.02,uv.y));}
      // refracted light: what the floor sends back through the water above it, red lost first, over the blue-green of deep water
      vec3 E=irradiance(vec3(0,1,0))*PI*.32+uSunE*uSunDir.y*shb;float op=1.;vec3 body=vec3(.0026,.0225,.0375)*E;if(tube>.5){op=1.-exp(-thru*.075);body=(vec3(.0030,.030,.040)*E+vec3(.006,.050,.066))*op;}else if(dep<15.){
        vec3 Tr=refract(-V,normalize(vec3(-s.x*.55,1.,-s.y*.55)),.75);float tz=max(-Tr.y,.3);vec2 q=vX+Tr.xz/tz*clamp(dep,0.,8.),w2=vec2(vnoise(q*.31+5.),vnoise(q*.31+51.))-.5,fd=bedAt(q+w2*7.);float d=max(mix(dep,-fd.x,.75),0.),far=smoothstep(420.,60.,dist);
        float n1=vnoise(q*.23),n2=vnoise(q*.71),n3=mix(.5,vnoise(q*2.3),far),gp=vnoise(q*.115+31.),cov=smoothstep(.16,1.02,fd.y*.95+((n2-.5)*.85+(n3-.5)*.55+(gp-.5)*.9)*smoothstep(0.,.30,fd.y))*.92,rp=mix(.5,vnoise(vec2(q.x*1.5+n1*4.,q.y*.42)),far*smoothstep(4.,.8,d));
        float wade=smoothstep(.42,0.,d),sf=sunShadow(vec3(q.x,0.,q.y)+vec3(uSunW.x,0.,uSunW.z)/uSunW.y*min(d,7.),vec3(0,1,0));vec3 al=mix(vec3(.80,.78,.72),vec3(.76,.70,.58),wade)*(.80+.24*n1+.16*rp)*mix(1.,.88,wade);al=mix(al,mix(vec3(.050,.100,.072),mix(vec3(.19,.165,.095),vec3(.12,.19,.125),n1),sat(n3*n2*2.6)),cov);
        vec2 cq=q*.30+w2*.9;float cw=1.-abs(2.*vnoise(cq*1.9+uTime*.33)-1.),cv=1.-abs(2.*vnoise(mat2(.76,.65,-.65,.76)*cq*2.3-uTime*.29)-1.),cm=min(cw,cv),ca=mix(.28,cm*cm*cm*1.35,smoothstep(150.,25.,dist))*smoothstep(0.,1.2,d)*exp(-d*.14);vec3 Eb=irradiance(vec3(0,1,0))+uSunE*uSunDir.y*mix(shb,min(shb,sf),max(wade,.85*exp(-d*.12)))*(.72+1.25*ca)/PI,T=exp(-d*(1.2+1./tz)*vec3(.46,.070,.034))*smoothstep(15.,6.5,d);
        body=al*Eb*T*.86+body*(1.-T);/* from high up there is more air and more sea in it: greener, duller, never a glow */float hk=smoothstep(200.,1300.,uCam.y);body=mix(body,vec3(dot(body,vec3(.2,.55,.25)))*vec3(.62,1.02,.86),.42*hk)*mix(1.,.80,hk);}
      float back=pow(sat(dot(normalize(vec3(V.x,0,V.z)),-normalize(vec3(uSunDir.x,0,uSunDir.z)))),3.);body+=vec3(.010,.062,.052)*uSunE*shd*back*sat(vH*.9+.25)*sat(length(s)*2.2)*.55*(1.-.8*shal);
      if(uPit>.5){body*=1.-road;op*=1.-road;}
      vec3 c=mix(body,sky,F);op=mix(op,1.,F);
      vec3 H=normalize(V+uSunDir);float nh=sat(dot(N,H)),vh=sat(dot(V,H)),nl=max(dot(N,uSunDir),.02);float ag=max(a,.028);float Fs=.02+.98*pow(1.-vh,5.);
      c+=uSunE*shd*nl*Fs*min(D_GGX(nh,ag)*V_Sm(nv,nl,ag),900.);
      // foam: sparse caps offshore, a broken surge line where swell meets rock
      vec2 fq=vX*.55;float n1=fbm(fq*1.7+s*1.5+uTime*.05),n2=fbm(fq*.33-uTime*.03);float cap=(g0.w*.5+g1.w*.55)*smoothstep(.45,.8,n1)*ruf*smoothstep(700.,120.,dist);
      float sw=sin(shore*.55-uTime*1.15+n2*7.);float surf=sat(exp(-shore/2.6)*1.5+exp(-shore/7.)*(.45+.55*sw)*.9)*sh.g;
      // foam is a torn net, not a sheet: strands are the ridges of a warped noise, thick rafts only where the surge has just broken
      vec2 fw=vX*.42+vec2(n2,n1)*2.6-s*.8+uTime*.02;float r1=1.-abs(2.*vnoise(fw)-1.),r2=1.-abs(2.*vnoise(fw*2.7+9.)-1.),r3=1.-abs(2.*vnoise(fw*6.9+4.)-1.);float net=mix(r1*r1*.46+r2*r2*.34+r3*r3*.20,.36,smoothstep(120.,900.,dist));
      surf*=.35+.95*smoothstep(.25,.75,n2+.25*sw);
      // little waves that walk in over the sand, stand up in the last knee-deep water and run out on the beach
      if(dep<2.2&&dep>-.6){float ph=(uTime*.62+vnoise(vX*.045)*6.28+vnoise(vX*.012)*11.)/6.2832,f0=fract(ph),w0=.75+.35*vnoise(vec2(floor(ph)*3.7,vX.x*.02+vX.y*.03)),e0=dep-w0*(1.-f0),br=smoothstep(.10,.0,abs(e0))*smoothstep(.12,.5,f0)+smoothstep(.55,0.,e0)*step(0.,e0)*.42*f0+exp(-sq((dep+swash(vX))/.07))*.5;surf=max(surf,br*.85*smoothstep(.30,.62,n1*.5+vnoise(vX*.09+3.)*.62)*(1.-.62*tube));}surf=max(max(max(surf,sat(ringF)*.9),hf),wash);float thin=smoothstep(1.02-surf*1.05,1.22-surf*.70,net+n1*.34),thick=smoothstep(.62,1.25,surf*(.55+.75*n1)+net*.18);float lace=sat(thin*(.34+.4*net)+thick*.75);float foam=sat(cap*.6+lace*step(.004,surf));
      foam*=mix(1.,.55,sat(dist/2500.));vec3 fc=(irradiance(vec3(0,1,0))+uSunE*sat(dot(normalize(N+vec3(0,.6,0)),uSunDir))*shd/PI)*(.40+.34*net+.12*n1);fc=mix(fc,vec3(dot(fc,vec3(.3,.55,.15)))*mix(vec3(1.,1.02,1.03),vec3(.90,1.,1.05),sat(hf*2.+wash)),.65+.3*sat(hf*2.+wash))*(1.+.75*sat(hf*2.));if(ha>0.){float bub=vnoise(vX*.9-uTime*.8)*.6+vnoise(vX*2.3+uTime)*.4;c=mix(c,(irradiance(vec3(0,1,0))*.9+uSunE*.10*shd)*mix(vec3(.030,.36,.42),vec3(.26,.80,.82),smoothstep(.25,.80,bub+hf*.3)),ha*.88);op=mix(op,1.,ha);}c=mix(c,fc*(1.+.35*ha),foam);op=mix(op,1.,foam);
      {vec4 f=fogAt(vW);vec3 T=exp(-f.w*vec3(.86,1.,1.22));c=veil(c*T+f.rgb*(1.-T),dist);}
      /* a craft that has just gone in is at the bottom of the hole it has punched: one looks down that hole after it, through white water that is still falling shut */if(uMe.w>.01){vec3 sd=uMe.xyz-uCam;float L=length(sd);vec3 rd=normalize(vW-uCam);float w=smoothstep(7.4,2.2,length(rd*L-sd)+3.2*(vnoise(vX*.55+uTime*2.3)-.5))*uMe.w*.97;op*=1.-w;c*=1.-w;}oCol=vec4(min(c,vec3(48.)),op);}`,
      blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneMinusSrcAlphaFactor, // alpha is how solid the water is; it wipes the blur mask underneath as far as it covers it
    });
    this.mesh = new THREE.Mesh(g, this.mat); this.mesh.frustumCulled = false; this.mesh.name = 'ocean'; this.mesh.renderOrder = 5;
  }
  update(t) {
    const { gl } = this; this.mSpec.uniforms.t.value = t % 3600; draw(gl, this.mSpec, this.a); let s = this.a, d = this.b;
    for (let v = 0; v < 2; v++) for (let S = 2; S <= N; S *= 2) { const u = this.mFFT.uniforms; u.a.value = s.textures[0]; u.b.value = s.textures[1]; u.S.value = S; u.V.value = v; draw(gl, this.mFFT, d); [s, d] = [d, s]; }
    const u = this.mOut.uniforms; u.a.value = s.textures[0]; u.b.value = s.textures[1]; for (let c = 0; c < C; c++) { u.c.value = c; draw(gl, this.mOut, this.maps[c]); }
    this.uni.uCentre.value.set(Math.round(U.uCam.value.x / 2) * 2, Math.round(U.uCam.value.z / 2) * 2);
  }
}
