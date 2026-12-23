// What a race does to a hull: dents where it was hit, paint scraped to primer and bare metal, soot, a glow that cools; parts that come away for good;
// and a bar of light across the tail that says how much of the hull is left. The pieces come from tools/parts.mjs.
import { THREE, U, material } from './lib.js';
import { SCALE } from '../ships.js';
export const NH = 8, NP = 24, NC = 8;
const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), f1 = x => (+x).toFixed(4);
/** where big components break: signed distance from the ragged line, along x (0) or z (2) */
export const RIP = `float ripAt(vec3 p,float ax,float cut){vec2 q=ax<1.?p.zy:vec2(p.x,p.y*1.4);float s=(ax<1.?p.x:p.z)-cut;return s+(vnoise(q*3.1+cut*7.)-.5)*.46+(abs(vnoise(q*8.7+cut*3.)-.5)-.25)*.26+(vnoise(q*31.)-.5)*.05;}`;
/** unpack parts.json onto the decoded geometry of a craft, and measure each piece */
export function fitParts(entry, P) {
  const cuts = [], T = P.table.map(([a, b, ax, c]) => { let k = 0; if (a !== b) { k = cuts.findIndex(q => q === c); if (k < 0) k = cuts.push(c) - 1; } return [a, b, ax, k]; }); while (cuts.length < NC) cuts.push(0);
  entry.lods.forEach((g, i) => { const n = g.attributes.position.count, A = new Uint8Array(n * 4); let o = 0; const R = P.lods[i]; for (let k = 0; k < R.length; k += 2) for (let j = 0; j < R[k + 1]; j++) A.set(T[R[k]], 4 * o++); g.setAttribute('aPart', new THREE.BufferAttribute(A, 4)); });
  const box = Array.from({ length: NP }, () => new THREE.Box3()), g = entry.lods[1], p = g.attributes.position.array, A = g.attributes.aPart.array; for (let i = 0; i < p.length / 3; i++) { const v = V(p[i * 3], p[i * 3 + 1], p[i * 3 + 2]), a = A[i * 4], b = A[i * 4 + 1]; if (a === b) box[a].expandByPoint(v); else { const s = v.getComponent(A[i * 4 + 2]) - cuts[A[i * 4 + 3]]; if (s < .15) box[a].expandByPoint(v); if (s > -.15) box[b].expandByPoint(v); } }
  // a long component whose vertices sit far from the cut still reaches it
  P.table.forEach(([a, b, ax, c]) => { if (a !== b) { const k = 'xyz'[ax]; box[a].max[k] = Math.max(box[a].max[k], c); box[b].min[k] = Math.min(box[b].min[k], c); } });
  entry.pieces = box.map((b, id) => b.isEmpty() ? null : { id, c: b.getCenter(V()), e: b.getSize(V()).multiplyScalar(.5) }); entry.cuts = cuts; entry.table = T;
  // the outline of the hull, both sides and both ends, so that a blow lands on the bodywork and not in the air beside it
  const S = entry.skin = { n: 24, z0: g.boundingBox?.min.z, side: [[], []], end: [[], []] }; g.computeBoundingBox(); const B = g.boundingBox; S.z0 = B.min.z; S.z1 = B.max.z; S.x1 = B.max.x;
  for (let i = 0; i < p.length / 3; i++) { const x = p[i * 3], y = p[i * 3 + 1], z = p[i * 3 + 2], sd = x > 0 ? 1 : 0, k = Math.min(S.n - 1, Math.floor((z - S.z0) / (S.z1 - S.z0) * S.n)), q = S.side[sd][k]; if (y > .3 && y < 1.12 && (!q || Math.abs(x) + y * .75 > Math.abs(q[0]) + q[1] * .75)) S.side[sd][k] = [x, y, z]; const j = Math.min(11, Math.floor((x + S.x1) / (2 * S.x1) * 12)); for (const e of [0, 1]) { const r = S.end[e][j]; if (!r || (e ? z > r[2] : z < r[2])) S.end[e][j] = [x, y, z]; } }
}
/** uniforms and code that the paint shader needs */
export const damageUniforms = cuts => ({ uHit: { value: Array.from({ length: NH }, () => new THREE.Vector4(0, 0, 0, 1)) }, uHitN: { value: Array.from({ length: NH }, () => new THREE.Vector4(1, 0, 0, 0)) }, uHitS: { value: Array.from({ length: NH }, () => new THREE.Vector4()) }, uHitC: { value: 0 }, uGone: { value: 0 }, uCuts: { value: cuts } });
export const DMG_V = `in vec4 aPart;flat out vec4 vPart;uniform vec4 uHit[${NH}],uHitN[${NH}],uHitS[${NH}];uniform int uHitC;
  float n3(vec3 p){return vnoise(p.xz+p.y*vec2(1.7,2.3))*.5+vnoise(p.zy*1.3+p.x*vec2(2.1,1.1)+9.)*.5;}
  /* metal gives way inwards, and buckles as it goes */
  void dent(inout vec3 pos,vec3 nor){for(int i=0;i<uHitC;i++){vec3 q=pos-uHit[i].xyz;q.z/=1.+uHitS[i].z;float d=dot(q,q)/(uHit[i].w*uHit[i].w);if(d<1.){float k=(1.-d)*(1.-d)*uHitS[i].x;pos+=uHitN[i].xyz*k*uHit[i].w*.30+nor*(n3(pos*7.)-.55)*k*.30;}}}`;
export const DMG_F = `flat in vec4 vPart;uniform vec4 uHit[${NH}],uHitN[${NH}],uHitS[${NH}];uniform int uHitC,uGone;uniform float uCuts[${NC}];${RIP}
  float n3(vec3 p){return vnoise(p.xz+p.y*vec2(1.7,2.3))*.5+vnoise(p.zy*1.3+p.x*vec2(2.1,1.1)+9.)*.5;}
  vec3 h33(vec3 p){return vec3(hash12(p.xy+p.z*7.1),hash12(p.yz+p.x*5.3+17.),hash12(p.zx+p.y*3.7+31.))-.5;}
  /* sheet metal that has been crushed: flat facets with hard creases between them */
  vec3 crush(vec3 p,out float crease){vec3 i=floor(p),f=p-i;float a=9.,b=9.;vec3 id=vec3(0);for(int z=-1;z<2;z++)for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec3 g=vec3(x,y,z),h=h33(i+g),r=g+h+.5-f;float d=dot(r,r);if(d<a){b=a;a=d;id=h33(i+g+91.);}else if(d<b)b=d;}crease=sqrt(b)-sqrt(a);return id;}
  /* bare inner structure: skin with stringers along it and frames across, seen where the outer skin is gone */
  vec3 ribs(vec3 p,out float h){vec2 q=vec2(p.z*5.4,(p.x+p.y)*7.4),a=abs(fract(q)-.5);float f=smoothstep(.415,.44,a.x),g=smoothstep(.435,.46,a.y),sh=smoothstep(.43,.26,a.x)*smoothstep(.45,.30,a.y);h=max(f,g);float o=f*smoothstep(.20,.16,a.y);/* frames lightened with holes */return mix(vec3(.075,.072,.064)*(.35+.65*sh),vec3(.23,.225,.205),h*(1.-.85*o))*(.55+.8*n3(p*6.));}`;
/** runs last in the hull's surf(): p hull space, n hull normal */
export const DMG_S = `if(uGone!=0){float sd=vPart.x==vPart.y?-1.:ripAt(p,vPart.z,uCuts[int(vPart.w+.5)]);int me=int((sd<0.?vPart.x:vPart.y)+.5),ot=int((sd<0.?vPart.y:vPart.x)+.5);if((uGone>>me&1)==1)discard;
      if(me!=ot&&(uGone>>ot&1)==1){float e=abs(sd),b=smoothstep(.34,.05,e+(n3(p*9.)-.5)*.16);s.albedo=mix(s.albedo,vec3(.03,.028,.026),b);s.coat*=1.-b;s.rough=mix(s.rough,.7,b);float l=smoothstep(.035,.012,e);s.albedo=mix(s.albedo,vec3(.62,.60,.57),l);s.metal=mix(s.metal,1.,l);s.rough=mix(s.rough,.35,l);}
      if(!gl_FrontFacing&&vMat==0){float h;s.albedo=ribs(p,h);s.metal=.7;s.rough=.5;s.coat=0.;}}
    if(uHitC>0){float W=0.,heat=0.,along=0.,near=0.;vec3 Nh=vec3(0);for(int i=0;i<uHitC;i++){vec3 q=p-uHit[i].xyz;float st=uHitS[i].z;vec3 r=q;r.z/=1.+st;float d=length(r)/uHit[i].w,k=uHitS[i].x*smoothstep(1.15,.10,d);if(k>W){along=st>.2?1.:0.;}W=max(W,k);near=max(near,uHitS[i].x*smoothstep(3.0,.7,d));heat=max(heat,uHitS[i].y*smoothstep(.85,.1,d));}
      if(near>.004&&vMat!=3&&vMat!=5){float cr;vec3 id=crush(p*vec3(5.2,5.2,3.6),cr);float n1=n3(p*vec3(5.,5.,3.)),sc=vnoise(vec2(p.y*46.+p.x*31.,p.z*1.9)),sc2=vnoise(vec2(p.y*120.+p.x*70.,p.z*4.5)),fine=n3(p*23.);
        float dent=smoothstep(.10,.50,W);vec3 t=id*.95*dent+vec3(0.,(sc-.5)*.25,0.)*along*W;s.N=normalize(s.N+uRot*(t-n*dot(t,n)));float fold=smoothstep(.10,.0,cr)*dent;
        if(vMat==0||vMat==1){
          // thinly at first, in lines; then down to primer; then to the metal under it
          float drag=vnoise(vec2(p.y*9.+p.x*6.,p.z*.7)),v=W*1.22+(n1-.5)*.24+(drag-.5)*(.18+.40*along)+(fine-.5)*.16+fold*.22,line=smoothstep(.60,.74,sc*.62+sc2*.38+W*.34*(.4+along)-(1.-smoothstep(.02,.25,W))),prim=smoothstep(.42,.50,v),bare=max(smoothstep(.47,.60,v),line*.85);
          float ds=near*1.2+(n1-.5)*.7+(vnoise(vec2(p.z*1.3,p.y*5.+p.x*4.))-.5)*.5,soot=smoothstep(.42,1.05,ds);
          s.albedo=mix(s.albedo,vMat==0?vec3(.27,.255,.235):vec3(.10),prim*(1.-bare));s.coat*=(1.-prim)*(1.-.8*soot);
          vec3 al=vMat==0?vec3(.46,.45,.435)*(.26+.52*sc2+.34*sc)*(.62+.6*fine):vec3(.035)+.05*sc2;s.albedo=mix(s.albedo,al,bare);s.metal=mix(s.metal,vMat==0?.62:0.,bare);s.rough=mix(s.rough,vMat==0?.46+.26*fine:.8,max(bare,prim));
          s.albedo*=1.-.88*soot*(1.-.40*bare);s.rough=mix(s.rough,.85,soot*.6);
          float hv=W*1.12+(n1-.5)*.34+(fine-.5)*.12,hole=smoothstep(.70,.735,hv);if(hole>0.){/* torn right through: the skin ends in a bright bent lip, and behind it is a black hollow with the frames across it */float h,dp=smoothstep(.72,.98,hv);vec3 rb=mix(vec3(.012),ribs(p*1.35,h)*.62,h)*(1.-.60*dp);float lip=smoothstep(.69,.72,hv)*smoothstep(.79,.735,hv);s.albedo=mix(mix(s.albedo,rb,hole),vec3(.60,.585,.56)*(.5+.7*fine),lip);s.metal=mix(mix(s.metal,.6,hole),.8,lip);s.rough=mix(mix(s.rough,.66,hole),.44,lip);s.coat*=1.-hole;s.sky*=1.-.80*hole*(1.-lip);s.ao*=1.-.82*hole*(1.-lip);s.emissive+=vec3(1.,.20,.03)*(lip*1.6+.5*hole*fine)*sq(heat)*(.4+1.2*fine);}
          s.ao*=1.-.35*fold;float g=heat*(smoothstep(.45,1.05,v+.25)*(.35+.9*fold)+line*.35);s.emissive+=vec3(1.,.23,.035)*g*g*9.+vec3(1.,.55,.2)*g*g*g*g*7.;
        }else{s.albedo*=1.-.6*W;s.rough=mix(s.rough,.7,W);}
      }}`;
// ---- the same hull in pieces: every piece has a place, an attitude, a temperature and a coat of soot
export const WRECK_V = `in vec4 aCk;flat out vec2 vCk;uniform vec4 uCc[${NP}],uCq[${NP}],uCp[${NP}];uniform float uCuts[${NC}];${RIP}vec3 qrot(vec4 q,vec3 v){return v+2.*cross(q.xyz,cross(q.xyz,v)+q.w*v);}`;
export const WRECK_M = `{int k=int(aCk.x+.5);vCk=aCk.xy;if(vMat<9||vMat>12){float e=aCk.y<.5?9.:abs(ripAt(pos,aPart.z,uCuts[int(aPart.w+.5)])),b=exp(-e*3.2);pos+=nor*((n3(pos*4.1+float(k))-.45)*.42*b+(n3(pos*2.2+float(k)*3.)-.5)*.13);}
  vec3 r=qrot(uCq[k],pos-uCc[k].xyz)*${SCALE};w=vec4(uCp[k].xyz+r,1.);vN=qrot(uCq[k],normalize(nor));if(uCp[k].w<.01)w=vec4(0.,-900.,0.,1.);}`;
export const WRECK_F = `flat in vec2 vCk;uniform vec4 uCc[${NP}],uCq[${NP}],uCp[${NP}];uniform float uFade;vec3 qrot(vec4 q,vec3 v){return v+2.*cross(q.xyz,cross(q.xyz,v)+q.w*v);}`;
export const WRECK_0 = `int ck=int(vCk.x+.5);vec4 cq=uCq[ck];uRot=mat3(qrot(cq,vec3(1,0,0)),qrot(cq,vec3(0,1,0)),qrot(cq,vec3(0,0,1)));uEye=qrot(vec4(-cq.xyz,cq.w),uCam-uCp[ck].xyz)/${SCALE}+uCc[ck].xyz;if(uFade<.999&&hash12(gl_FragCoord.xy)>uFade)discard;`;
export const WRECK_S = `{float hot=uCp[ck].w,ch=uCc[ck].w,sd=9.;if(vCk.y>.5){sd=ripAt(p,vPart.z,uCuts[int(vPart.w+.5)]);if((sd<0.)!=(vCk.y<1.5))discard;}float e=abs(sd),n1=n3(p*vec3(6.,6.,4.)),fine=n3(p*27.);
      if(vMat==10){float h=smoothstep(.40,.44,abs(fract((p.x+p.z)*5.5)-.5));s.albedo=mix(vec3(.30,.32,.17),vec3(.52,.50,.47),smoothstep(.35,.6,n1))*(1.-.5*h)*(.35+.5*fine)*mix(.12,1.,smoothstep(.30,.62,n1+.25*(fine-.5)));s.metal=.55;s.rough=.62;s.coat=0.;s.ao=1.;s.emissive=vec3(1.,.20,.03)*hot*hot*.5*smoothstep(.45,.8,n1);}
      else if(vMat==11){float t=vC.a;s.albedo=t<.3?vec3(.015):t<.55?vec3(.75,.20,.02):t<.75?vec3(.60,.33,.17):vec3(.55,.52,.05);s.metal=t>.55&&t<.75?1.:0.;s.rough=.5;s.coat=0.;s.ao=1.;s.emissive=vec3(0);}
      else if(vMat==12){float a=atan(n.y,n.x);s.albedo=heat(sat(.25+.5*n1+.3*sin(p.z*9.)))*(.45+.6*fine);s.metal=1.;s.rough=.36;s.coat=0.;s.ao=.75+.25*sin(p.z*40.);s.emissive=vec3(1.,.24,.035)*hot*hot*1.6*smoothstep(.40,.75,n1+.15*sin(p.z*17.));}
      else{
        // the inside of the skin, then the torn lip: bent bare metal, glowing while it is fresh
        if(!gl_FrontFacing&&(vMat==0||vMat==1)){float h;s.albedo=ribs(p,h);if(vMat==1)s.albedo=vec3(.03)+.05*h;s.metal=.65*float(vMat==0);s.rough=.5;s.coat=0.;s.ao=.65+.35*h;s.emissive=vec3(0);}
        if(vMat==2){float so=smoothstep(.34,.72,n1*.75+fine*.35);s.albedo*=mix(.10,.62,so);s.rough=mix(.75,.46,so);s.metal=mix(.25,1.,so);}
        if(vMat==3){float cr;vec3 id=crush(p*vec3(6.,6.,5.),cr);float l=smoothstep(.05,.0,cr)*step(.30,n1);s.albedo=mix(s.albedo,vec3(.75,.80,.82),l*.8);s.rough=mix(s.rough,.5,l);s.N=normalize(s.N+uRot*id*.10);}
        float b=smoothstep(.30,.02,e+(n1-.5)*.34)*(.35+.65*ch);s.albedo=mix(s.albedo,vec3(.030,.028,.026),b*.92);s.coat*=1.-b;s.rough=mix(s.rough,.8,b);
        float l=smoothstep(.050+.05*n1,.018+.03*n1,e);if(vMat==1)l*=.25;s.albedo=mix(s.albedo,vec3(.62,.60,.56)*(.5+.6*fine),l);s.metal=mix(s.metal,1.,l);s.rough=mix(s.rough,.38,l);
        float so=smoothstep(.70-.62*ch,1.0-.55*ch,n3(p*vec3(2.1,2.1,1.1)+float(ck)*1.7)*.62+n1*.26+fine*.14+.18*smoothstep(.5,.05,e));if(vMat==4||vMat==2)so*=.45;if(vMat!=5){s.albedo*=1.-.90*so*step(.01,ch);s.coat*=1.-so*step(.01,ch);s.rough=mix(s.rough,.85,so*.7*step(.01,ch));}
        float gl=smoothstep(.42,.74,n3(p*vec3(3.1,3.1,2.3)+float(ck))+.25*(hot-.9));s.emissive=s.emissive*(vMat==4?.35*hot:.0)+(vec3(1.,.20,.025)*(3.2*l+1.3*exp(-e*11.))*(.3+1.4*fine)+vec3(1.,.5,.16)*l*hot*hot*2.2)*hot*hot*gl;}}`;
const LOSABLE = [16, 17, 18, 19, 12, 13, 1], PRIZE = { 1: 4 };
/** the state of one hull: up to eight wounds, and which pieces are gone */
export class Damage {
  constructor(visual, entry) { this.v = visual; this.e = entry; this.w = []; this.gone = 0; this.lost = 0; this.hull = 1; this.lag = 1; this.scr = null; }
  /** a point on the bodywork from a rough direction: side -1/1 with z along the craft, or end -1 (nose) / 1 (tail) with x across */
  at(side, z) { const S = this.e.skin, L = S.side[side > 0 ? 1 : 0]; let k = Math.max(0, Math.min(S.n - 1, Math.round((z - S.z0) / (S.z1 - S.z0) * S.n - .5))), best = null; for (let d = -1; d <= 1; d++) { const q = L[k + d]; if (q && (!best || Math.abs(q[0]) + q[1] * .75 > Math.abs(best[0]) + best[1] * .75)) best = q; } return best || [side * S.x1 * .9, .5, z]; }
  tip(end, x) { const S = this.e.skin, L = S.end[end > 0 ? 1 : 0]; let k = Math.max(0, Math.min(11, Math.floor((x + S.x1) / (2 * S.x1) * 12))); for (let d = 0; d < 12; d++) for (const j of [k - d, k + d]) if (L[j]) return L[j]; return [x, .5, end * 3]; }
  /** p: hull space; n: which way the blow went; str 0..1; streak: how much longer than wide */
  hit(p, n, str, streak = 0, R = .5) {
    if (str <= 0) return; let h = this.w.find(q => Math.hypot(q.p[0] - p[0], (q.p[1] - p[1]) * .7, (q.p[2] - p[2]) / (1 + Math.max(q.s, streak))) < .55 * (q.R + .15));
    if (h) { const a = str / (h.a + str); for (let i = 0; i < 3; i++) h.p[i] += (p[i] - h.p[i]) * a * .5; h.a = Math.min(1, h.a + str * .8); h.R = Math.min(1.25, Math.max(h.R, R) + str * .14); h.s = Math.max(h.s, streak); } else { h = { p: [...p], n: [...n], a: Math.min(1, str), R, s: streak, h: 0 }; if (this.w.length >= NH) { let k = 0; this.w.forEach((q, i) => { if (q.a < this.w[k].a) k = i; }); this.w.splice(k, 1); } this.w.push(h); }
    h.h = Math.min(1.2, Math.max(h.h, .45 + str * 1.6)); h.n = [...n]; return h;
  }
  /** the worst of it, for smoke and for deciding what falls off next */
  get worst() { let b = null; for (const h of this.w) if (!b || h.a > b.a) b = h; return b; }
  /** a piece that gives way near a wound, or -1 */
  shed(p, hull) { const may = Math.min(5, Math.floor((1 - hull) * 5.6)); if (this.lost >= may) return -1; let b = -1, bd = 2.1; for (const id of LOSABLE) { const q = this.e.pieces[id]; if (!q || this.gone >> id & 1) continue; if (this.lost < (PRIZE[id] || 0)) continue; const d = Math.hypot(Math.max(0, Math.abs(p[0] - q.c.x) - q.e.x), Math.max(0, Math.abs(p[1] - q.c.y) - q.e.y) * .6, Math.max(0, Math.abs(p[2] - q.c.z) - q.e.z)); if (d < bd) { bd = d; b = id; } } if (b >= 0) { this.gone |= 1 << b; this.lost++; } return b; }
  heal() { this.w.length = 0; this.gone = 0; this.lost = 0; this.hull = this.lag = 1; }
  update(dt, hull) {
    if (hull > this.hull + 1e-5) { const k = Math.max(0, (1 - hull) / Math.max(1e-4, 1 - this.hull)); for (const h of this.w) h.a *= k; this.w = this.w.filter(h => h.a > .015); if (this.gone && hull > .80) { this.gone = 0; this.lost = 0; } } this.hull = hull; this.lag = hull > this.lag ? hull : Math.max(hull, this.lag - dt * .42);
    const u = this.v.mat.uniforms, n = Math.min(NH, this.w.length); for (let i = 0; i < n; i++) { const h = this.w[i]; h.h *= Math.exp(-dt * 1.15); u.uHit.value[i].set(h.p[0], h.p[1], h.p[2], h.R); u.uHitN.value[i].set(h.n[0], h.n[1], h.n[2], 0); u.uHitS.value[i].set(h.a, h.h, h.s, 0); } u.uHitC.value = n; u.uGone.value = this.gone;
  }
}
/* ---- the gauge: a strip of cells in a machined housing along the trailing edge, where whoever is behind cannot miss it */
const GAUGE = { kestrel: { from: 0, to: 1.80, z0: 3.0, y0: 1.38, half: 12, h: .20 }, mantis: { from: 0, to: 1.0, z0: 2.4, y0: 1.40, half: 7, h: .21 }, ironwood: { from: 0, to: 1.98, z0: 3.3, y0: 1.5, half: 12, h: .21 }, sable: { from: 1.36, to: 2.36, z0: 2.4, y0: .40, y1: .70, half: 7, h: .20 } };
export function gaugeGeometry(id, entry) {
  const G = GAUGE[id], g = entry.lods[0], p = g.attributes.position.array, n = p.length / 3, N = 24, run = []; for (let i = 0; i <= N; i++) { const x = G.from + (G.to - G.from) * i / N; let z = -9, y = 0; for (let k = 0; k < n; k++) { const X = p[k * 3], Y = p[k * 3 + 1], Z = p[k * 3 + 2]; if (Math.abs(X - x) < .055 + (G.to - G.from) / N * .8 && Y > G.y0 && Y < (G.y1 ?? 9) && Z > G.z0) { if (Z > z) { z = Z; y = Y; } else if (Z > z - .004) y = Math.max(y, Y); } } run.push([x, y, z]); }
  for (let i = 0; i <= N; i++) if (run[i][2] < 0) run[i] = run.find(r => r[2] > 0) ? [...run.reduce((a, b) => b[2] > 0 && Math.abs(b[0] - run[i][0]) < Math.abs(a[0] - run[i][0]) ? b : a, [99, 0, 0])].map((c, k) => k ? c : run[i][0]) : [run[i][0], 1.4, 3.4]; for (let q = 0; q < 3; q++) for (let i = 1; i < N; i++) for (const a of [1, 2]) run[i][a] = (run[i - 1][a] + 2 * run[i][a] + run[i + 1][a]) / 4;
  const P = [], Nn = [], Q = [], I = [], H = G.h, prof = [[.0, -.55, 0], [.050, -.52, 0], [.066, -.40, 1], [.066, .40, 1], [.050, .52, 0], [-.05, .60, 0]]; // out from the edge, up; 1: the lit face
  for (const sd of G.from ? [-1, 1] : [1]) { const line = G.from ? run.map(([x, y, z]) => [x * sd, y, z]) : [...run.slice(1).reverse().map(([x, y, z]) => [-x, y, z]), ...run]; const base = P.length / 3; line.forEach(([x, y, z], i) => { const e = i === 0 || i === line.length - 1; for (let j = 0; j < prof.length - 1; j++) for (const q of [prof[j], prof[j + 1]]) { const [o, h] = q, dx = prof[j + 1][0] - prof[j][0], dy = (prof[j + 1][1] - prof[j][1]) * H, l = Math.hypot(dx, dy) || 1; const tilt = .42; let ny = -dx / l * -1, nz = dy / l; ny = dx / l * -1; P.push(x, y + h * H * Math.cos(tilt) + o * Math.sin(tilt) + H * .30, z - h * H * Math.sin(tilt) + o * Math.cos(tilt) - .012); Nn.push(0, ny * Math.cos(tilt) + nz * Math.sin(tilt), -ny * Math.sin(tilt) + nz * Math.cos(tilt)); Q.push(G.from ? (Math.abs(x) - G.from) / (G.to - G.from) * (sd < 0 ? -1 : 1) : x / G.to, h, prof[j][2] && prof[j + 1][2] ? 1 : 0); } });
    const W = (prof.length - 1) * 2; for (let i = 0; i < line.length - 1; i++) for (let j = 0; j < prof.length - 1; j++) { const a = base + i * W + j * 2, b = a + 1, c = a + W, d = c + 1; I.push(a, c, b, b, c, d); } }
  const o = new THREE.BufferGeometry(); o.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); o.setAttribute('normal', new THREE.Float32BufferAttribute(Nn, 3)); o.setAttribute('aQ', new THREE.Float32BufferAttribute(Q, 3)); o.setIndex(I); o.userData.n = G.half; return o;
}
export const gaugeMaterial = n => material({ side: THREE.DoubleSide, uniforms: { uB: { value: new THREE.Vector4(1, 1, 0, 0) } }, vs: 'in vec3 aQ;out vec3 vQ,vN,vW;void main(){vQ=aQ;vN=mat3(modelMatrix)*normal;vec4 w=modelMatrix*vec4(position,1.);vW=w.xyz;gl_Position=projectionMatrix*viewMatrix*w;}',
  fs: `in vec3 vQ,vN,vW;uniform vec4 uB;/* hull, hull a moment ago, charging, flash */void main(){vec3 N=normalize(vN),V=normalize(uCam-vW);if(dot(N,V)<0.)N=-N;float D=length(uCam-vW);
    vec3 c=vec3(.016)*irradiance(N)+envSample(reflect(-V,N),.25)*(.035+.5*pow(max(0.,1.-dot(N,V)),5.));
    if(vQ.z>.5){float t=abs(vQ.x),x=t*${f1(n)},w=fwidth(x),i=floor(x),f=x-i,fr=(i+.5)/${f1(n)};
      // each cell is a slanted lozenge behind glass; from afar the gaps between them close up
      float gap=.13,sl=vQ.y*.16,cell=smoothstep(gap*.5-w*.7,gap*.5+w*.7,f+sl)*smoothstep(1.-gap*.5+w*.7,1.-gap*.5-w*.7,f+sl);cell=mix(cell,.86,smoothstep(.30,.9,w));float v=smoothstep(.40,.30,abs(vQ.y));
      float h=uB.x,on=smoothstep(-.5,.5,(h-fr)*${f1(n)}+.5),was=smoothstep(-.5,.5,(uB.y-fr)*${f1(n)}+.5)*(1.-on);if(h>0.&&i<.5)on=1.;
      vec3 good=vec3(.0,1.,.42),mid=vec3(1.,.36,.0),bad=vec3(1.,.012,.006),col=h>.5?mix(mid,good,smoothstep(.5,.72,h)):mix(bad,mid,smoothstep(.22,.46,h));
      float beat=h<.26?.35+.65*step(.45,fract(uTime*2.6)):1.;on*=beat;float run=uB.z*exp(-sq((fract(uTime*1.6)-t)/.10));
      c+=(col*on*(1.75+.75*exp(-vQ.y*vQ.y*22.))+vec3(1.,.10,.05)*was*6.+vec3(.5,1.,.8)*run*4.+vec3(1.,.8,.7)*uB.w*on*5.+col*.035)*cell*v;}
    oCol=vec4(applyFog(c,vW),1.);}` });
