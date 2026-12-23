// The craft: clearcoat paint, twill carbon, heat-tinted alloy, an open cockpit edged in leather, animated airbrakes.
import { THREE, U, litMaterial, material } from './lib.js';
import { decode, inflate } from '../meshpack.js';
import { LAYER } from './pipeline.js';
import { makeLiveries, digitAtlas, PALETTES, RIVAL_PALETTES, LV, LS, LZ, LX } from './livery.js';
import { SHIPS, SCALE } from '../ships.js';
import { PilotVisual, CockpitGlass } from './pilot.js';
import { NP, DMG_V, DMG_F, DMG_S, WRECK_V, WRECK_M, WRECK_F, WRECK_0, WRECK_S, damageUniforms, fitParts, Damage } from './damage.js';
export const ORIGIN_Y = -.56 * SCALE;                                          // hull floor relative to the simulated hover point
const f1 = x => (+x).toFixed(4);
const HOOK = `uniform vec3 uDP,uDN,uDT,uDR,uDCol;uniform vec4 uDW;uniform vec2 uRing; // deck point, normal, tangent, right, colour; half width, lateral, sky, rail on
vec3 craftRefl(vec3 R,vec3 P,float r,vec3 c){vec3 q=P-uDP;float up=dot(R,uDN),h=max(dot(q,uDN),.02),lat=dot(R,uDR),u0=dot(q,uDR)+uDW.y,w=r*.75+.015;
  if(uDW.w>.5){float t=h/max(-up,.012);vec3 H=q+R*t;float hu=dot(H,uDR),ht=dot(H,uDT);float on=smoothstep(w,-w,up)*smoothstep(uDW.x+2.,uDW.x-.5,abs(hu+uDW.y));vec3 dc=uDCol*(1.-.85*exp(-hu*hu/1.4-ht*ht/4.9));dc=mix(dc,horizonColor(R)*.8,1.-exp(-t*.004));c=mix(c,dc,on);
  float sd=lat<0.?-1.:1.;t=(sd*uDW.x-u0)/(abs(lat)<1e-3?sd*1e-3:lat);if(t>0.&&t<120.){float y=h+t*up,e=r*r*t*.5+.03;float wl=smoothstep(1.15+e,1.15-e,y)*smoothstep(-.05-e,.05+e,y);c=mix(c,vec3(.16,.17,.18)*uDW.z+uDCol*.5,wl);vec3 L=sd<0.?vec3(.10,.72,1.):vec3(1.,.42,.08);float g=exp(-sq((y-.80)/(e+.05)))*.05/(e+.05);c+=L*g*8.*exp(-t*.02);}}
  // under rock the sky is gone: what the paint mirrors is a dim vault and the hoop lights sweeping past
  if(uRing.x>.002){float cl=max(dot(R,uDN),0.),t=(12.6-h)/max(cl,.10),x=uRing.y+dot(q,uDT)+t*dot(R,uDT),d=abs(fract(x/24.+.5)-.5)*24.,w=.20+t*(r*r*1.1+.012);float ring=exp(-d*d/(w*w))*.20/w;c+=uRing.x*(vec3(.115,.092,.070)*(.35+.65*smoothstep(-.4,.7,dot(R,uDN)))+vec3(1.,.82,.60)*15.*ring*smoothstep(.02,.22,cl));}
  return c;}
#define REFLECT_HOOK(R,P,r,c) craftRefl(R,P,r,c)
`;
/** wreck: the same paint on a hull in pieces, each with its own place and attitude (see wreck.js) */
export function craftMaterial(spec, hinge, liv, digits, pal, num, cuts, wreck = false) {
  const { numT: nt, numS: ns } = spec;
  return litMaterial({
    defines: wreck ? { USE_C: 1, WRECK: 1 } : { USE_C: 1 }, side: THREE.DoubleSide,
    uniforms: { ...(wreck ? { uFade: { value: 1 }, ...Object.fromEntries(['uCc', 'uCq', 'uCp'].map(k => [k, { value: Array.from({ length: NP }, () => new THREE.Vector4(0, k === 'uCp' ? -500 : 0, 0, k === 'uCq' ? 1 : 0)) }])) } : {}), uNz: { value: Array.from({ length: 4 }, (_, i) => new THREE.Vector4(...(spec.noz[i] || [0, 99, 0, 1]))) }, tLiv: { value: liv }, tDig: { value: digits }, uBase: { value: pal.base }, uA: { value: pal.a }, uB: { value: pal.b }, uNumC: { value: pal.num }, uPM: { value: pal.metal }, uDigit: { value: new THREE.Vector2(num >= 10 ? Math.floor(num / 10) : -1, num % 10) }, uFlap: { value: new THREE.Vector2() }, uThr: { value: 0 }, uHeat: { value: 0 }, uFlame: { value: new THREE.Color(...(pal.flame || [.30, .52, 1.])) }, uRot: { value: new THREE.Matrix3() }, uSkyV: { value: 1 }, uWarm: { value: 0 }, uFlash: { value: 0 }, uSeat: { value: new THREE.Vector3(...spec.seat) }, ...damageUniforms(cuts), uNear: { value: 0 }, uEye: { value: new THREE.Vector3() },
      uDP: { value: new THREE.Vector3() }, uDN: { value: new THREE.Vector3(0, 1, 0) }, uDT: { value: new THREE.Vector3(0, 0, 1) }, uDR: { value: new THREE.Vector3(1, 0, 0) }, uDCol: { value: new THREE.Vector3(.1, .1, .1) }, uDW: { value: new THREE.Vector4(16, 0, 1, 1) }, uRing: { value: new THREE.Vector2() } },
    vdecl: 'uniform vec2 uFlap;out vec3 vP,vPN;flat out int vMat;' + DMG_V + (wreck ? WRECK_V : ''),
    vmain: `int part=int(color.g*255.+.5);vMat=int(color.r*255.+.5);vP=pos;vPN=nor;vPart=aPart;if(uHitC>0){dent(pos,nor);w=M*vec4(pos,1);}
      if(part>0){float a=-(part==1?uFlap.x:uFlap.y)*.95;vec2 q=pos.yz-vec2(${f1(hinge[0])},${f1(hinge[1])});float cs=cos(a),sn=sin(a);pos.yz=vec2(q.x*cs-q.y*sn,q.x*sn+q.y*cs)+vec2(${f1(hinge[0])},${f1(hinge[1])});nor.yz=vec2(nor.y*cs-nor.z*sn,nor.y*sn+nor.z*cs);w=M*vec4(pos,1);vN=normalize(mat3(M)*nor);}${wreck ? WRECK_M : ''}`,
    decl: `in vec3 vP,vPN;flat in int vMat;uniform sampler2D tLiv,tDig;uniform vec3 uBase,uA,uB,uNumC,uFlame;uniform vec3 uSeat;uniform float uPM,uThr,uHeat,uSkyV,uWarm,uFlash,uNear;uniform vec2 uDigit;uniform vec4 uNz[4];${wreck ? 'mat3 uRot;vec3 uEye;' + WRECK_F : 'uniform mat3 uRot;uniform vec3 uEye;'}
      ${DMG_F}
      float lm(vec3 c){return dot(c,vec3(.3,.6,.1));}
      float dig(vec2 q,vec2 ga,vec2 gb){ // q in 0..1 box; the mip level is worked out here, because the cell jumps between digits and at the box edge
        float in1=step(0.,q.x)*step(q.x,1.)*step(0.,q.y)*step(q.y,1.),two=step(0.,uDigit.x),k=step(.5,q.x),x=mix((q.x-.25)*2.,q.x*2.-k,two),d=mix(uDigit.y,mix(uDigit.x,uDigit.y,k),two);in1*=step(0.,x)*step(x,1.);
        vec2 a=ga*vec2(238.,241.),b=gb*vec2(238.,241.);float A=dot(a,a),B=dot(b,b),l=.5*log2(max(mix(min(A,B),max(A,B),.35),1e-6));
        return in1*textureLod(tDig,vec2((d+mix(.035,.965,clamp(x,0.,1.)))/10.,mix(.03,.97,clamp(q.y,0.,1.))),max(0.,l-.3)).r;}
      vec3 heat(float t){return mix(mix(mix(vec3(.50,.48,.45),vec3(.52,.38,.20),smoothstep(.0,.35,t)),vec3(.34,.20,.34),smoothstep(.35,.62,t)),vec3(.16,.24,.38),smoothstep(.62,1.,t));}`,
    hook: HOOK,
    surf: `${wreck ? WRECK_0 : ''}vec3 p=vP,n=normalize(vPN);float ao=vC.b,cv=vC.a,d=length(uCam-vW);if(uNear>0.&&d<6.*uNear){float ig=fract(52.9829189*fract(dot(floor(gl_FragCoord.xy),vec2(.06711056,.00583715))));if(ig>smoothstep(2.2*uNear,5.6*uNear,d)*1.02)discard;}s.ao=ao;s.sky=uSkyV;s.mask=1.;float grime=fbm(p.xz*2.3+p.y*3.),fine=vnoise(p.xz*31.+p.y*17.);if(uRing.x>.002){float rx=abs(fract((uRing.y+dot(vW-uDP,uDT))/24.+.5)-.5)*24.;s.extra=vec3(1.,.80,.56)*uRing.x*.62*(.10+.90*sq(sat(dot(s.N,uDN)*.5+.5)))*(.22+1.2/(1.+rx*rx*.07))*ao;}else s.extra=vec3(0);${wreck ? 's.extra+=(irradiance(s.N)*.45+vec3(dot(uSunE,vec3(.33)))*.035*(1.-.6*s.N.y))*ao;' : ''}
    vec3 fl=uFlame*uThr;s.extra+=fl*2.2*smoothstep(2.3,3.9,p.z)*step(vPN.z,.999)*sat(n.z*.6+.35);
    if(vMat==0){ // paint
      vec3 an=abs(n);bool top=an.y>an.x*.72;float sd=n.x<0.?1.:0.;vec2 uv=top?vec2((p.x+${f1(LX)}),p.z+${f1(LZ)}):vec2(${f1(LX * 2)}+sd*1.8+clamp(p.y,.01,1.79),p.z+${f1(LZ)});uv*=${f1(LS / LV)};
      vec2 g0=vec2(p.x,p.z),g1=vec2(p.y,p.z);vec2 dx=(top?dFdx(g0):dFdx(g1))*${f1(LS / LV)},dy=(top?dFdy(g0):dFdy(g1))*${f1(LS / LV)};vec4 L=textureGrad(tLiv,uv,dx,dy);
      vec3 c=mix(mix(uBase,uA,L.r),uB,L.g);float dk=sat(1.-L.b*2.),wt=sat(L.b*2.-1.008);float pl=lm(c);const vec3 iD=vec3(.02,.022,.026),iL=vec3(.82,.81,.78);c=mix(c,pl<.115?iL*.86:iD,dk*.95);c=mix(c,pl>.30?iD:iL,wt*.95); // lettering takes whichever ink the paint under it can carry
      vec2 q=top?(p.xz-vec2(${f1(nt[0])},${f1(nt[1])}))/vec2(${f1(nt[2])},${f1(nt[3])})+.5:(vec2(n.x<0.?p.z:-p.z,-p.y)-vec2(n.x<0.?${f1(ns[0])}:${f1(-ns[0])},${f1(-ns[1])}))/vec2(${f1(ns[2])},${f1(ns[3])})+.5;
      vec2 nm=top?vec2(${f1(nt[2])},${f1(nt[3])}):vec2(${f1(ns[2])},${f1(ns[3])});float sg=n.x<0.?1.:-1.;vec2 ga=(top?dFdx(g0):vec2(sg*dFdx(p.z),-dFdx(p.y)))/nm,gb=(top?dFdy(g0):vec2(sg*dFdy(p.z),-dFdy(p.y)))/nm;
      if(top?n.y>0.:n.y>-.86)c=mix(c,distance(c,uNumC)<.16?uBase:uNumC,dig(q,ga,gb));
      if(n.y<-.55)c=mix(c,vec3(.05),.7);
      s.metal=uPM*(1.-max(dk,wt));s.rough=mix(.42,.34,s.metal);s.coat=1.;s.coatRough=.045+.09*smoothstep(.45,.8,grime);
      if(uPM>.0||true){float fk=hash12(floor(vP.xz*260.+vP.y*180.));c*=1.+(fk-.5)*.18*exp(-d*.12)*(.4+uPM);}
      float seam=L.a*exp(-d*.004);c*=1.-.82*seam;s.coat*=1.-.9*seam;
      // soot aft, dust in the recesses, chipped leading edges
      float soot=smoothstep(2.4,3.7,p.z+grime*.8)*.55;c*=1.-soot*.6;s.coatRough+=soot*.25;c=mix(c,c*vec3(.55,.52,.48),smoothstep(.75,.25,ao)*.55);
      float chip=smoothstep(.52,.60,cv*.50+vnoise(p.xz*74.+p.y*41.)*.26+grime*.12+smoothstep(1.,-4.2,p.z)*.16)*exp(-d*.03);c=mix(c,vec3(.36,.355,.34),chip*.75);s.coat*=1.-chip;s.metal=mix(s.metal,.8,chip*.6);
      s.albedo=c;s.rough=max(s.rough,.05);
    }else if(vMat==1){ // 2x2 twill
      vec3 an=abs(n);vec2 q=(an.y>an.x&&an.y>an.z?p.xz:an.x>an.z?p.yz:p.xy)/.026;vec2 i=floor(q),f=fract(q)-.5;float wv=mod(i.x+i.y,4.)<2.?1.:0.;vec2 fq=fwidth(q);float fade=smoothstep(.55,.12,max(fq.x,fq.y));float ph=wv>.5?f.y:f.x;float sh=mix(.5,.5+.5*cos(ph*3.1),fade);
      s.albedo=mix(vec3(.014,.015,.017),vec3(.052,.055,.062),mix(.42,wv,fade)*sh);s.rough=.36;s.coat=.85;s.coatRough=.09+.12*grime;vec3 b=normalize(cross(n,vec3(.31,.9,.2)));s.N=normalize(s.N+uRot*b*(wv-.5)*.16*fade);
    }else if(vMat==2){s.metal=1.;s.albedo=vec3(.50,.49,.47)*(.75+.35*fine);s.rough=.30+.22*grime;
    }else if(vMat==4){ // heat-worked petals
      float e=0.;float z=p.z;float t=sat((z-2.95)/.95);s.metal=1.;s.albedo=heat(sat(t*1.05+grime*.35-.18))*(.72+.45*fine);s.rough=.34+.15*grime;vec3 inw=fl*(n.z<.2?1.:.35);float inside=gl_FrontFacing?0.:1.;s.emissive=uFlame*uHeat*(.10+.9*smoothstep(.9,.35,ao))*.55;
    }else if(vMat==13){ // the leather roll round the cockpit: stitched into sections, polished where elbows rest
      float a=atan(p.x,-(p.z-uSeat.z)),q=a*26./6.2832,e=abs(fract(q)-.5),f=fwidth(q);vec3 lc=mix(vec3(.23,.085,.030),vec3(.34,.14,.055),grime);float cr=vnoise(p.xz*55.+p.y*40.),gr=smoothstep(.44-f,.49,e);s.albedo=lc*(.72+.45*cr)*(1.-.75*gr);s.rough=.40+.2*cr;s.spec=vec3(.045);s.coat=.25;s.coatRough=.28;s.N=normalize(s.N+uRot*vec3((cr-.5)*.22,0.,(fine-.5)*.22));float st=smoothstep(.030+f,.014,abs(e-.405))*step(.35,fract(p.y*42.+length(p.xz)*3.));s.albedo=mix(s.albedo,vec3(.72,.62,.44),st*.8*smoothstep(.25,.05,f));
    }else if(vMat==5){s.albedo=vec3(.02);float fr=smoothstep(35.,120.,d);s.emissive=uFlame*(.6+uThr*6.)*mix(.85+.3*vnoise(p.xy*24.+uTime*30.),1.,fr);
    }else if(vMat==6){s.albedo=vec3(.012);s.rough=.8;
    }else if(vMat==7){s.albedo=vec3(.1);s.emissive=vec3(.10,.72,1.)*14.;
    }else if(vMat==8){s.albedo=vec3(.1);s.emissive=vec3(1.,.40,.08)*14.;
    }else{s.albedo=vec3(.03);s.emissive=vec3(.18,.80,1.)*(1.6+uThr*3.);}
    // burner glow: hot in the middle, coloured at the lip; from a distance it also swallows the flame-holder struts, which would otherwise shimmer as black specks
    if(${wreck ? 'false' : 'p.z>2.5'}){float fz=smoothstep(8.,20.,d);for(int i=0;i<4;i++){float rr=length(p.xy-uNz[i].xy)/uNz[i].w;if(rr<1.&&p.z>uNz[i].z-1.5&&(vMat==5||!gl_FrontFacing||rr<.80)){float g=exp(-rr*rr*5.5);vec3 hot=mix(uFlame*1.1,vec3(1.,.90,.76),g*.9)*(.25+uThr*(.9+7.5*g));if(vMat==5)s.emissive=mix(s.emissive*g,hot,max(.7,fz));else if(rr<.80){s.emissive=mix(s.emissive,hot,fz);s.albedo*=1.-fz;s.coat*=1.-fz;}}}}
    if(n.y<-.5&&vMat<2){/* the belly: plates of ceramic and heat-stained titanium, their fasteners, louvres, a keel, soot dragged aft */
      float bw=smoothstep(-.5,-.62,n.y),row=floor(p.z/1.02),ox=mod(row,2.)*.41;vec2 bc=vec2((p.x+ox)/.82,p.z/1.02),bi=floor(bc),bf=bc-bi,bd=min(bf,1.-bf)*vec2(.82,1.02);float ed=min(bd.x,bd.y),px=max(fwidth(p.x),fwidth(p.z)),r1=hash12(bi+3.),r2=hash12(bi+41.),keel=smoothstep(.15,.135,abs(p.x)),kl=smoothstep(.004+px,.0,abs(abs(p.x)-.142)),ln=smoothstep(.005+px,.001,ed)*(1.-keel);
      vec2 fs=abs(fract(vec2(p.x,p.z)/.058)-.5)*.058;float rv=smoothstep(.0085+px,.004,length(fs))*step(abs(ed-.030),.016)*(1.-keel)*smoothstep(.02,.006,px),ti=step(.70,r1),lv=step(.86,r2)*step(.10,bf.x)*step(bf.x,.90)*step(.12,bf.y)*step(bf.y,.88)*(1.-keel);
      vec3 bcA=mix(vec3(.050,.052,.056)*(.85+.4*r2),heat(sat(.20+.35*r2+.5*(fbm(p.xz*3.1)-.4)))*.40,ti);bcA=mix(bcA,heat(sat(.35+.32*sin(p.z*2.1)+.4*(grime-.5)))*.6,keel);float so2=smoothstep(.40,.95,fbm(vec2(p.x*7.,p.z*.8))+smoothstep(-2.,3.2,p.z)*.38);bcA*=1.-.72*so2;
      float lz=fract(p.z/.052);bcA=mix(bcA,mix(vec3(.004),vec3(.16),smoothstep(.45,.95,lz)),lv);bcA*=1.-.70*max(ln,kl)*min(1.,.010/(.004+px)+.35);bcA=mix(bcA,vec3(.30,.29,.27),rv*.8);
      s.albedo=mix(s.albedo,bcA,bw);s.metal=mix(s.metal,max(ti,keel)*.9,bw);s.rough=mix(s.rough,mix(.55,.36,max(ti,keel))+.2*so2,bw);s.coat*=1.-bw;s.ao*=1.-.5*bw*lv*(1.-lz);}
    ${DMG_S}
    ${wreck ? WRECK_S : ''}
    s.emissive+=uFlash*vec3(1.);`,
  });
}
const depthMat = material({ vs: 'void main(){gl_Position=projectionMatrix*viewMatrix*modelMatrix*vec4(position,1);}', fs: 'void main(){oCol=vec4(1);}', side: THREE.DoubleSide, colorWrite: false });
export async function loadShips(metaP, bufP, partsP) {
  const meta = await metaP, buf = await bufP, parts = await partsP, out = {}; const liv = await makeLiveries(SHIPS.map(s => s.id)), dig = digitAtlas();
  await Promise.all(SHIPS.map(async s => { const m = meta[s.id]; const lods = await Promise.all(m.lods.map(async L => { const d = decode(L, await inflate(buf, L.off, L.len)), g = new THREE.BufferGeometry(); const sc = L.hi.map((h, i) => h - L.lo[i]), P = new Float32Array(L.nv * 3); for (let i = 0; i < L.nv; i++) for (let a = 0; a < 3; a++) P[i * 3 + a] = L.lo[a] + d.pos[i * 4 + a] / 65535 * sc[a];
    g.setAttribute('position', new THREE.BufferAttribute(P, 3)); g.setAttribute('normal', new THREE.BufferAttribute(d.nor, 4, true)); g.setAttribute('color', new THREE.BufferAttribute(d.col, 4, true)); g.setIndex(new THREE.BufferAttribute(d.idx, 1)); g.computeBoundingSphere(); return g; })); const e = out[s.id] = { ws: m.ws, lods, hinge: m.hinge, liv: liv[s.id], dig }; fitParts(e, parts[s.id]); }));
  return out;
}
const v3 = () => new THREE.Vector3(), damp = (r, dt) => 1 - Math.exp(-r * dt);
/** energy that clings to the bodywork: green crawling arcs while it charges, a magenta sheath off a pad, a white flash when struck, a red warning on the side a rival will ram from */
const auraMaterial = () => material({ transparent: true, depthWrite: false, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, uniforms: { uE: { value: new THREE.Vector4() }, uF: { value: new THREE.Vector4() }, uFR: { value: 0 } },
  vs: 'uniform vec4 uE;out vec3 vL,vN,vW,vNl;void main(){vec3 p=position+normal*(.05+.05*uE.y);vL=p;vNl=normal;vN=mat3(modelMatrix)*normal;vec4 w=modelMatrix*vec4(p,1.);vW=w.xyz;gl_Position=projectionMatrix*viewMatrix*w;}',
  fs: `uniform vec4 uE,uF;uniform float uFR;in vec3 vL,vN,vW,vNl;void main(){vec3 N=normalize(vN),V=normalize(uCam-vW);float f=pow(1.-abs(dot(N,V)),2.6),t=uTime;vec3 c=vec3(0);
    if(uE.x>.01){float k=floor(t*12.),a=0.;for(int i=0;i<3;i++){float fi=float(i),n=vnoise(vec2(vL.z*1.1+fi*17.,vL.x*1.3+vL.y*1.5+k*3.7+fi*9.))-.5+.4*(vnoise(vec2(vL.z*4.5+k,vL.x*3.5+vL.y*4.+fi*5.))-.5);a+=exp(-abs(n)*46.);}float q=(vL.z+4.2)/8.4,b=exp(-sq((q-fract(t*1.35)*1.5+.25)/.055));c+=(vec3(.03,1.,.46)*(f*1.35+b*(.20+f*1.4))+vec3(.45,1.,.78)*(a*(.012+.75*f)+b*.10))*uE.x;}
    // under full power the air itself lights up where it is squeezed: along every leading edge, then in threads that run back over the skin
    if(uF.w>.01){vec3 L=vec3(vL.x,vL.y,vL.z);float nose=pow(max(0.,-normalize(vNl).z),2.2),z=(vL.z+4.4)/8.4,q=vL.x*5.5+vL.y*4.,l1=vnoise(vec2(q*2.1,vL.z*.55-uFR*.55)),l2=vnoise(vec2(q*4.7+9.,vL.z*.95-uFR*.85)),th=smoothstep(.62,.90,l1*.62+l2*.50)*(1.-.75*z),w=exp(-sq((fract(uFR*.045)*1.5-.2-z)/.09));
      c+=mix(uF.rgb,vec3(1.),.35*nose)*uF.w*(nose*(.55+1.3*(1.-z))+th*(.16+.55*f)+f*(.20+.75*w)*(1.-.5*z));}
    if(uE.y>.01){float z=1.-(vL.z+4.)/8.,sw=exp(-sq((z-(1.-uE.y)*1.9+.2)/.16));c+=vec3(1.,.05,.40)*(f*1.5*uE.y+sw*.34)+vec3(1.,.6,.8)*sw*(f*1.6+.10);}
    if(abs(uE.z)>.01){float k=abs(uE.z),x=vL.x*sign(uE.z),w=1.-k,near=smoothstep(-.6,1.9,x);vec2 r=vec2(1.,1.732),h=r*.5,p=vec2(vL.z,vL.x*.8+vL.y*1.3)*2.1,a=mod(p,r)-h,b=mod(p-h,r)-h,g=abs(dot(a,a)<dot(b,b)?a:b);float cell=smoothstep(.10,.02,.5-max(dot(g,h),g.x)),wave=exp(-sq((1.9-x-w*5.)/.55));c+=mix(vec3(1.,.20,.06),vec3(1.,.86,.70),k*k)*(near*(f*2.6+.55*k*k*k)+wave*(cell*1.5+.10)+f*.5)*k;}
    if(abs(uE.w)>.01)c+=vec3(1.,.045,.02)*smoothstep(-.4,1.6,vL.x*sign(uE.w))*(.9+f*3.2)*abs(uE.w);
    c*=mix(1.,.30,smoothstep(-2.,-14.,vW.y));oCol=vec4(c*smoothstep(1.,3.,length(uCam-vW)),0.);}` });
export class CraftVisual {
  constructor(lib, spec, pal, num, seed = 0, pilots = null, who = 0) {
    const L = lib[spec.id]; this.spec = spec; this.seed = seed; this.root = new THREE.Group(); this.root.name = 'craft'; this.root.matrixAutoUpdate = false; this.lib = L; this.pal = pal; this.num = num; this.mat = craftMaterial(spec, L.hinge, L.liv, L.dig, pal, num, L.cuts); this.dmg = new Damage(this, L); this.lods = L.lods.map(g => { const m = new THREE.Mesh(g, this.mat); m.visible = false; this.root.add(m); return m; });
    this.shadow = new THREE.Mesh(L.lods[1], this.mat); this.shadow.layers.set(LAYER.DYNAMIC); this.shadow.userData.depthMat = depthMat; this.root.add(this.shadow);
    this.aura = new THREE.Mesh(L.lods[1], auraMaterial()); this.aura.visible = false; this.aura.renderOrder = 43; this.root.add(this.aura);
    if (pilots) { this.pilots = pilots; this.who = who; this.pilot = new PilotVisual(pilots, who, this.mat.uniforms, spec.seat, this.root, seed); this.glass = new CockpitGlass(L, spec.seat, spec.rim, this.mat.uniforms, this.root); } this.roll = 0; this.rollV = 0; this.pitchV = 0; this.yawV = 0; this.yawVV = 0; this.hit0 = 0; this.pos = v3(); this.fwd = v3(); this.up = v3(); this.right = v3(); this.flap = [0, 0]; this.bob = 0; this.spin = 0; this.vis = { pos: this.pos, fwd: v3(), up: v3(), right: v3(), vel: v3(), s: 0, u: 0, h: 0, head: 0, steer: 0, slip: 0, grounded: true }; this.thr = 0; this.hidden = false; this.spinDir = 1;
  }
  /** c: sim craft; a: interpolation 0..1 between previous and current sim state */
  update(c, pv, a, dt, t, cam) {
    const V = this.vis, lp = (o, k) => o.set(pv[k][0] + (c[k][0] - pv[k][0]) * a, pv[k][1] + (c[k][1] - pv[k][1]) * a, pv[k][2] + (c[k][2] - pv[k][2]) * a); lp(this.pos, 'pos'); lp(V.fwd, 'fwd').normalize(); lp(V.up, 'up'); V.up.addScaledVector(V.fwd, -V.up.dot(V.fwd)).normalize(); V.right.crossVectors(V.fwd, V.up); lp(V.vel, 'vel');
    V.s = c.track.wrap(pv.s + c.track.delta(c.s, pv.s) * a); { let d = c.head - pv.head; d -= Math.round(d / 6.28318531) * 6.28318531; V.head = pv.head + d * a; } for (const k of ['u', 'h', 'steer', 'slip']) V[k] = pv[k] + (c[k] - pv[k]) * a; V.grounded = c.grounded;
    // the hull shows two things at once: what the thumb is doing this instant, and how hard the craft is really cornering. It points into the bend and leans on it
    const sp = Math.min(1.3, c.speed / 168), ab = c.abR - c.abL, lean = Math.min(1, .35 + .65 * sp), load = c.grounded ? Math.max(-1, Math.min(1, c.yawRate / (1.75 - 1.09 * Math.min(1, c.speed / 165)))) : 0, want = ((c.in.steer * .38 + V.steer * .20 + load * .42) * .34 + ab * .15 + V.slip * -.22) * lean + (c.shuntT > 0 ? c.shuntDir * .42 : 0);
    let point = ((c.in.steer * .42 + V.steer * .20 + load * .38) * .17 + ab * .03) * lean; if (c.scrape > .2 && point * c.scrapeSide > 0) point *= .2;      // never through the rail
    if (c.hit > this.hit0 + .02) { const k = Math.min(1, c.hit * 1.7); this.rollV -= c.hitSide * k * 5; this.yawVV -= c.hitSide * k * 2.4; this.pitchV -= c.hitSide ? 0 : .03 * k; } this.hit0 = c.hit;       // a knock rocks the hull, not the picture
    if (dt > 0) { const w = 13, x = this.roll - want, q = this.rollV + w * x, e = Math.exp(-w * dt); this.roll = want + (x + q * dt) * e; this.rollV = (this.rollV - q * w * dt) * e; }
    for (let n = Math.ceil(dt * 240), h = dt / Math.max(1, n); n > 0; n--) { this.yawVV += (225 * (point - this.yawV) - 21 * this.yawVV) * h; this.yawV += this.yawVV * h; }           // a shade under critical: each tap shows
    const acc = (c.surgeT > 0 ? .035 : 0) - c.in.brake * .04 * Math.min(1, sp * 2); this.pitchV += ((c.grounded ? acc : c.pitch * .9) - c.landQ * .05 - this.pitchV) * damp(8, dt);
    const s = this.seed, bob = ((Math.sin(t * 2.1 + s) * .035 + Math.sin(t * 3.7 + s * 2.) * .018) * (1.15 - Math.min(1, sp)) + Math.sin(t * 41 + s) * .004 * sp) * SCALE;
    const yaw = this.yawV + (c.spinT > 0 ? this.spinDir * 12.56637 * (1 - (1 - c.spinA) ** 2.2) : 0), f = this.fwd.copy(V.fwd).multiplyScalar(Math.cos(yaw)).addScaledVector(V.right, Math.sin(yaw)), r0 = v3().crossVectors(f, V.up), u0 = V.up; f.multiplyScalar(Math.cos(this.pitchV)).addScaledVector(u0, Math.sin(this.pitchV)); const u1 = v3().crossVectors(r0, f), cr = Math.cos(this.roll), sr = Math.sin(this.roll);
    this.up.copy(u1).multiplyScalar(cr).addScaledVector(r0, sr); this.right.crossVectors(f, this.up); const o = this.pos.clone().addScaledVector(V.up, ORIGIN_Y + bob + Math.abs(sr) * .62); const back = v3().copy(f).negate(), M = this.root.matrix.makeBasis(this.right, this.up, back); this.mat.uniforms.uRot.value.setFromMatrix4(M); M.scale(v3().setScalar(SCALE)).setPosition(o); this.root.matrixWorldNeedsUpdate = true; this.origin = o;
    const dist = cam.position.distanceTo(o), fovK = Math.tan(cam.fov * Math.PI / 360) / .75, ld = dist * fovK < 19 ? 0 : dist * fovK < 60 ? 1 : 2; const show = !this.hidden && !(c.dead > 0) && !(c.invuln > 0 && Math.sin(t * 40) > .4); this.lods.forEach((m, i) => m.visible = show && i === ld); this.shadow.visible = show;
    const u = this.mat.uniforms, k = damp(12, dt); this.flap[0] += (Math.max(c.abL, c.in.brake * .8) - this.flap[0]) * k; this.flap[1] += (Math.max(c.abR, c.in.brake * .8) - this.flap[1]) * k; u.uFlap.value.set(...this.flap); this.thr += (c.thrustVis - this.thr) * damp(14, dt); u.uThr.value = this.thr; u.uHeat.value += (Math.max(.25 * this.thr, this.thr - .55) - u.uHeat.value) * damp(1.4, dt); this.dmg.update(dt, c.hull / c.spec.hull);
    u.uEye.value.copy(cam.position).applyMatrix4(M.clone().invert());
    if (this.pilot) { // what the seat does to a cushion: it leans out of a bend, sinks back under power, is squashed by a landing
      const lon = dt > 0 ? Math.max(-1, Math.min(1, (c.speed - (this.sp1 ?? c.speed)) / dt / 55)) : this.lon || 0; this.sp1 = c.speed; this.lon = (this.lon || 0) + (lon - (this.lon || 0)) * damp(9, dt); const near = dist * fovK; const seal = c.wet || o.y > 420 || c.diving ? 1 : 0;
      this.pilot.update(dt, { lat: load * .9 + V.slip * .5 + (c.spinT > 0 ? this.spinDir * 1.2 : 0) + (c.shuntT > 0 ? c.shuntDir : 0), lon: this.lon + (c.surgeT > 0 ? .55 : 0), speed: sp, vert: c.grounded ? c.landQ * 1.2 : -.5, steer: V.steer, wind: seal ? .06 : undefined, cheer: this.cheer, wet: this.drip > 0 && !seal ? 1 : 0 }, near < 13 ? 0 : near < 46 ? 1 : 2, show && near < 420, u.uRot.value); this.glass.update(dt, seal, show && near < 90); }
  }
  /** where the deck is, so the bodywork can reflect it */
  deck(f, u, sky, warm, lit, on, ring = 0) { const m = this.mat.uniforms; m.uRing.value.set(warm * 2, ring); m.uDP.value.set(...f.p); m.uDN.value.set(...f.u); m.uDT.value.set(...f.t); m.uDR.value.set(...f.r); m.uDW.value.set(f.hw, u, sky, on ? 1 : 0); m.uSkyV.value = sky; m.uWarm.value = warm; m.uDCol.value.set(.075 * sky + .06 * lit, .078 * sky + .05 * lit, .088 * sky + .032 * lit).addScalar(.004).add(v3().set(1, .8, .56).multiplyScalar(warm * .035)); }
}
export const paletteFor = (spec, player, i) => player ? { pal: PALETTES[spec.id], num: spec.number } : (() => { const p = RIVAL_PALETTES[i % RIVAL_PALETTES.length]; return { pal: p, num: p.n }; })();
/** time-trial ghost: a pale shell of the craft that set the best lap, drawn additively so it never hides the road */
export class Ghost {
  constructor(lib, id) {
    this.mat = new THREE.ShaderMaterial({ glslVersion: THREE.GLSL3, transparent: true, depthWrite: false, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, uniforms: { uFade: { value: 0 }, uT: { value: 0 } },
      vertexShader: 'out vec3 vN,vP;void main(){vec4 p=modelMatrix*vec4(position,1.);vP=p.xyz-cameraPosition;vN=mat3(modelMatrix)*normal;gl_Position=projectionMatrix*viewMatrix*p;}',
      fragmentShader: 'in vec3 vN,vP;out vec4 o;uniform float uFade,uT;void main(){vec3 V=normalize(-vP);float f=1.-abs(dot(normalize(vN),V));float l=.72+.28*sin(gl_FragCoord.y*.9-uT*9.);o=vec4(vec3(.16,.62,.95)*(f*f*f*2.1+.055)*l*uFade,0.);}' });
    this.mesh = new THREE.Mesh(lib[id].lods[1], this.mat); this.mesh.matrixAutoUpdate = false; this.mesh.frustumCulled = false; this.mesh.renderOrder = 50; this.mesh.visible = false;
  }
  /** d: flat list of s,u,h sampled every `step` seconds of the lap */
  update(d, step, lapT, track, cam, t) {
    const n = d.length / 3, x = lapT / step, i = Math.floor(x); if (!(i >= 0 && i < n - 1)) { this.mesh.visible = false; return; } const q = x - i, L = track.length; let a = d[i * 3], b = d[i * 3 + 3]; if (b < a - L / 2) b += L; else if (b > a + L / 2) a += L;
    const s = a + (b - a) * q, u = d[i * 3 + 1] + (d[i * 3 + 4] - d[i * 3 + 1]) * q, h = d[i * 3 + 2] + (d[i * 3 + 5] - d[i * 3 + 2]) * q, f = this.f ??= track.newFrame(); track.ride(track.wrap(s), u, f); const U = v3().set(...f.u), T = v3().set(...f.t).addScaledVector(v3().set(...f.r), (d[i * 3 + 4] - d[i * 3 + 1]) / Math.max(4, b - a)).normalize(), R = v3().crossVectors(T, U).normalize(), P = v3().set(...f.p).addScaledVector(U, h + ORIGIN_Y); this.mesh.matrix.makeBasis(R, U, T.clone().negate()).scale(v3().setScalar(SCALE)).setPosition(P); this.mesh.matrixWorldNeedsUpdate = true;
    this.mat.uniforms.uT.value = t; this.mat.uniforms.uFade.value = Math.max(0, Math.min(1, (P.distanceTo(cam.position) - 5) / 12)); this.mesh.visible = true;
  }
}
