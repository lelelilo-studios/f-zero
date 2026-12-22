// Scanned trees and shrubs as 16-angle impostors: per-pixel normals, translucency, canopy shadowing.
import { THREE, U, material } from './lib.js';
import { inflate } from '../meshpack.js';
export const SIZE = [5.6, 4.7, 6.0, 7.0, 3.6, 3.4, 3.7, 4.2];                       // metres tall in the world
const VS = `in vec4 iP;in vec3 iQ;uniform vec2 uCell[8];uniform float uSize[8];uniform float uDens;out vec2 vA,vB,vC2;out vec4 vK;out vec3 vR,vU,vF,vW;flat out float vAo,vHt;flat out vec3 vTint,vTone;uniform vec3 uTone[8];
void main(){int t=int(iQ.x+.5);float h=uSize[t]*iP.w,S=h*uCell[t].x/uCell[t].y;vec3 c=iP.xyz+vec3(0,h*.5,0);
#ifdef SHADOW
vec3 F=uSunDir;
#else
vec3 F=normalize(uCam-c);
#endif
vec3 Fh=normalize(vec3(F.x,0,F.z));vec3 R=vec3(Fh.z,0,-Fh.x);float el=clamp(F.y,-.1,.92);vec3 Fv=normalize(Fh*sqrt(1.-el*el)+vec3(0,el,0));vec3 Uv=cross(Fv,R);
float az=atan(-Fh.z,Fh.x)-iQ.y*6.2831853;float k=mod(az/.785398+64.,8.),i0=floor(k),f=k-i0;float i1=mod(i0+1.,8.);float ev=smoothstep(.10,.50,el);
vec2 q=position.xy;vec2 uv=vec2(q.x+.5,.5-q.y);float row=float(t);vec2 g=vec2(1./16.,1./8.);uv=clamp(uv,.004,.996);
float e=ev>.5?8.:0.;vA=(uv+vec2(i0+e,row))*g;vB=(uv+vec2(i1+e,row))*g;vC2=(uv+vec2((f>.5?i1:i0)+8.-e,row))*g;vK=vec4(smoothstep(.2,.8,f),0,0,0);
float sway=(q.y+.5)*(q.y+.5)*.035*h*sin(uTime*1.7+iP.x*.31+iP.z*.17);vec3 w=c+R*(q.x*S+sway)+Uv*(q.y*S);float keep=step(fract(iP.x*7.13+iP.z*3.71),uDens);
#ifndef SHADOW
float d=length(uCam-c);keep*=step(4.5,d);
#endif
w=mix(iP.xyz,w,keep);vR=R;vU=Uv;vF=Fv;vW=w;vAo=iQ.z;vHt=h;vTone=uTone[t];vTint=vec3(.82+.36*fract(iP.x*1.37),.85+.30*fract(iP.z*2.11),.80+.4*fract(iP.w*91.7));gl_Position=projectionMatrix*viewMatrix*vec4(w,1);}`;
/** extra: { P: x y z scale.., Q: type yaw openness.. } more plants to batch with the baked ones */
export async function buildFoliage(meta, buf, vegMeta, tex, dens, extra = { P: [], Q: [] }) {
  const v = meta.veg, b = await inflate(buf, v.off, v.len), n = v.n, P = new Float32Array(n * 4 + extra.P.length), Q = new Float32Array(n * 3 + extra.Q.length), k = v.hi.map((h, i) => (h - v.lo[i]) / 65535);
  for (let a = 0; a < 4; a++) { let p = 0; const lo = a * 2 * n; for (let i = 0; i < n; i++) { const z = b[lo + i] | b[lo + n + i] << 8; p = (p + ((z >> 1) ^ -(z & 1))) & 65535; P[i * 4 + a] = v.lo[a] + p * k[a]; } }
  for (let i = 0; i < n; i++) { Q[i * 3] = b[8 * n + i]; Q[i * 3 + 1] = b[9 * n + i] / 255; Q[i * 3 + 2] = b[10 * n + i] / 255; }
  P.set(extra.P, n * 4); Q.set(extra.Q, n * 3); return makeFoliage(P, Q, vegMeta, tex, dens);
}
export function makeFoliage(P, Q, vegMeta, tex, dens) {
  const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute([-.5, -.5, 0, .5, -.5, 0, .5, .5, 0, -.5, .5, 0], 3)); g.setIndex([0, 1, 2, 0, 2, 3]); g.setAttribute('iP', new THREE.InstancedBufferAttribute(P, 4)); g.setAttribute('iQ', new THREE.InstancedBufferAttribute(Q, 3)); g.instanceCount = P.length / 4;
  const uni = { tC: { value: tex.veg_c }, tN: { value: tex.veg_n }, uCell: { value: vegMeta.map(m => new THREE.Vector2(...m)) }, uSize: { value: SIZE }, uTone: { value: [[.86, .95, .92], [.84, .95, .95], [.78, .66, .66], [1.15, 1.2, 1.1], [.86, 1.02, .95], [.82, 1.0, .92], [.80, .95, .85], [.88, 1.02, .95]].map(c => new THREE.Vector3(...c)) }, uDens: { value: dens } };
  const cut = `float mip(vec2 u){vec2 a=dFdx(u*vec2(4096,2048)),b=dFdy(u*vec2(4096,2048));return max(0.,.5*log2(max(dot(a,a),dot(b,b))));}`;
  const mat = material({
    uniforms: uni, side: THREE.DoubleSide, vs: VS, alphaToCoverage: true, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.ZeroFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.ZeroFactor, // coverage must not leak into the motion-blur mask
    fs: `in vec2 vA,vB,vC2;in vec4 vK;in vec3 vR,vU,vF,vW;flat in float vAo,vHt;flat in vec3 vTint,vTone;uniform sampler2D tC,tN;${cut}
    void main(){if(vW.y<uClipY)discard;float m=min(mip(vA),5.);vec4 a=textureLod(tC,vA,max(0.,m-.4)),b=textureLod(tC,vB,max(0.,m-.4));float k=vK.x;vec4 c=mix(a,b,k);float al=c.a,sf=smoothstep(1.6,3.8,m);c.rgb=(a.rgb*a.a*(1.-k)+b.rgb*b.a*k)/max(al,1e-3);// leaves average away with distance; clumps of them do not. A noise in the tree's own metres carries the holes, the ragged rim and the light on each clump
    vec2 cq=vec2(dot(vW,vR),dot(vW,vU));float pw=max(length(dFdx(cq)),length(dFdy(cq))),cm=smoothstep(.7,2.2,m)*(1.-smoothstep(.30,.75,pw));vec2 ld=vec2(dot(uSunDir,vR),dot(uSunDir,vU))+vec2(0.,.55);ld*=.42/max(length(ld),.3);
    float h1=vnoise(cq*1.05+vTint.xy*90.),h2=vnoise(cq*2.7+vTint.zx*90.),h0=h1*.60+h2*.40,g1=vnoise((cq+ld)*1.05+vTint.xy*90.),g2=vnoise((cq+ld)*2.7+vTint.zx*90.),dl=(h0-g1*.60-g2*.40);
    al=sat(al-(.55-h0)*cm*1.35*smoothstep(.06,.34,al)*(1.-smoothstep(.80,1.,al)*.45));al=mix((al*(1.+m*.22)-.42)/max(fwidth(al),.02)+.5,smoothstep(.10,.78,al),sf);if(al<.06)discard;
    vec3 n=mix(texture(tN,vA).rgb,texture(tN,vB).rgb,k);vec2 q=n.xy*2.-1.;vec3 Nl=normalize(vR*q.x+vU*q.y+vF*sqrt(max(.05,1.-dot(q,q))));
    // canopy-scale normal keeps the crown round when leaves drop below a pixel
    vec2 cu=fract(vA*vec2(16,8))*2.-1.;vec3 Nc=normalize(vR*cu.x*.9-vU*(cu.y*.8-.25)+vF*.55);float L=length(uCam-vW);Surf s=newSurf(normalize(mix(Nl,Nc,.35+.4*sat(m/4.))));s.Ng=uSunDir;
    vec3 alb=c.rgb*vec3(.80,.88,.66)*vTint*vTone;float gr=dot(alb,vec3(.3,.5,.2));alb=mix(alb,vec3(gr)*vec3(1.02,1.03,.84),.34);s.albedo=alb*vec3(1.14,1.20,1.08)+vec3(.006,.010,.003);s.rough=.72;s.spec=vec3(.028);s.trans=.52*smoothstep(.0,.05,alb.g-alb.b);s.ao=mix(.30,1.,n.b)*mix(.45,1.,vAo)*mix(.55,1.,smoothstep(-1.,.35,-cu.y));s.sky=mix(.5,1.,vAo);float cl=mix(1.,clamp(1.+dl*2.4+(h0-.5)*1.1,.40,1.45),cm);s.ao*=mix(1.,min(cl,1.15),.9);
    vec3 P=vW+uSunDir*(vHt*.62+.6);s.shadow=sunShadow(P,uSunDir)*mix(.58,1.,smoothstep(.15,.75,n.b))*cl;vec3 V0=vW;vec3 col;{float so=uShadowOn;col=shadeLeaf(s,vW);}
    col=applyFog(col,vW);oCol=vec4(min(col,vec3(40.)),uRefl>.5?1.:clamp(al,0.,1.));}`.replace('void main(){if(vW.y<uClipY)', `vec3 shadeLeaf(Surf s,vec3 P){vec3 V=normalize(uCam-P),N=s.N,L=uSunDir,E=uSunE*s.shadow;float nl=dot(N,L);vec3 c=E*s.albedo/PI*sat(nl*.8+.2);float g=pow(sat(dot(-V,L)),3.);c+=E*s.albedo/PI*vec3(1.02,1.00,.46)*s.trans*(sat(-nl*.75+.25)*1.4+g*1.5);c+=s.albedo*mix(irradiance(N),irradiance(vec3(0,1,0)),.35)*2.5*s.sky*s.ao;vec3 H=normalize(V+L);c+=E*.035*pow(sat(dot(N,H)),22.)*sat(nl);return c;}\nvoid main(){if(vW.y<uClipY)`),
  });
  const depth = material({ uniforms: uni, side: THREE.DoubleSide, defines: { SHADOW: '' }, vs: VS, colorWrite: false, fs: `in vec2 vA,vB,vC2;in vec4 vK;in vec3 vR,vU,vF,vW;flat in float vAo,vHt;flat in vec3 vTint,vTone;uniform sampler2D tC;void main(){float a=mix(textureLod(tC,vA,1.5).a,textureLod(tC,vB,1.5).a,vK.x);if(a<.45)discard;oCol=vec4(1);}` });
  const mesh = new THREE.Mesh(g, mat); mesh.frustumCulled = false; mesh.name = 'foliage'; mesh.userData.depth = depth; mesh.renderOrder = 3; return mesh;
}
