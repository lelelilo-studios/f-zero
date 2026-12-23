// The pilots: stuffed cushions in racing kit. Cloth, seams and gear come from tools/pilot_kit.py; here they are lit, and given a life of their own.
import { THREE, U, material, litMaterial, loadImage } from './lib.js';
import { decode, inflate } from '../meshpack.js';
import { LAYER } from './pipeline.js';
import { SCALE } from '../ships.js';
import { PILOTS } from '../pilots.js';
export const SIZE = 1.06;                                                      // cushion units to hull units
const v3 = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), lin = h => { const c = new THREE.Color(h); return [c.r, c.g, c.b]; }, clamp = (x, a, b) => Math.max(a, Math.min(b, x));
/** the cloths as layers of one texture, so that no weave bleeds into its neighbour far off */
async function clothArray(url) {
  const img = await loadImage(url), N = 512, c = document.createElement('canvas'); c.width = img.width; c.height = img.height; const g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(img, 0, 0); const out = new Uint8Array(N * N * 4 * 12);
  for (let k = 0; k < 12; k++) out.set(g.getImageData((k % 4) * N, (k >> 2) * N, N, N).data, k * N * N * 4);
  const t = new THREE.DataArrayTexture(out, N, N, 12); t.format = THREE.RGBAFormat; t.wrapS = t.wrapT = THREE.RepeatWrapping; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.generateMipmaps = true; t.anisotropy = 8; t.needsUpdate = true; return t;
}
export async function loadPilots(metaP, bufP, clothUrl) {
  const [meta, buf, cloth] = await Promise.all([metaP, bufP, clothArray(clothUrl)]), out = { cloth, mats: meta.mats, ids: meta.cloth, list: [] };
  out.list = await Promise.all(PILOTS.map(async P => {
    const m = meta.pilots[P.id], lods = await Promise.all(m.lods.map(async L => { const d = decode(L, await inflate(buf, L.off, L.len)), g = new THREE.BufferGeometry(), p = new Float32Array(L.nv * 3); for (let i = 0; i < L.nv; i++) for (let a = 0; a < 3; a++) p[i * 3 + a] = L.lo[a] + d.pos[i * 4 + a] / 65535 * (L.hi[a] - L.lo[a]);
      g.setAttribute('position', new THREE.BufferAttribute(p, 3)); g.setAttribute('normal', new THREE.BufferAttribute(d.nor, 4, true)); g.setAttribute('color', new THREE.BufferAttribute(d.col, 4, true)); g.setIndex(new THREE.BufferAttribute(d.idx, 1)); g.computeBoundingSphere(); g.boundingSphere.radius *= 1.4; return g; }));
    return { ...m, id: P.id, lods }; }));
  return out;
}
//             felt   knit   flannel burlap velvet cord   sail   leather quilt  web    rib    fleece
const CL = [[4.4, .22, .95, .60, .36], [1.5, .66, .95, .45, 1.], [2.6, .36, .95, .55, .6], [1.7, .62, .95, .25, 1.], [1.6, .34, .80, 1.5, .5], [1.35, .60, .90, .8, 1.], [1.7, .30, .62, .1, .7], [3.2, .34, .40, 0, .7], [1.05, .40, .34, .05, 1.], [5., .5, .7, 0, .7], [2.1, .62, .95, .45, 1.], [2.4, .55, 1., .7, 1.]];
function look(lib, P) {
  const L = P.look, ids = lib.ids, K = Object.fromEntries(lib.mats.map((m, i) => [m, i])), C = lib.mats.map(() => new THREE.Vector4(.5, .5, .5, -1)), set = (m, h, cl) => C[K[m]].set(...lin(h), cl === undefined ? -1 : ids[cl]);
  set('body', L.body[1], L.body[0]); set('suit', (L.suit || L.body)[1], (L.suit || L.body)[0]); set('scarf', (L.scarf || L.trim)[1], (L.scarf || L.trim)[0]); set('trim', L.trim[1], L.trim[0]); set('hat', L.hat?.[1] || '#efe2c4', L.hat?.[0] || 'fleece'); set('patch', L.hat2 || '#f3ead6', 'felt'); set('mitt', L.mitt, 'felt'); set('leather', L.leather, 'leather'); set('belt', L.belt, 'web'); set('thread', L.thread);
  for (const m of ['smile', 'openm', 'wobble', 'squint']) set(m, '#2a1512', 'felt'); set('mouth', '#1b1a1c', 'felt'); set('opent', '#e0685f', 'felt'); set('white', '#ffffff'); set('eye', '#010101'); set('metal', L.metal); set('glass', L.lens || (L.shade ? '#1f9a5a' : '#cfe6ee')); set('plastic', L.plastic || '#888888'); set('plastic2', L.plastic2 || '#333333'); set('lamp', P.id === 'pip' ? '#fff0c4' : '#4fd8ff'); set('lid', L.body[1], L.body[0]); C[K.lid].multiplyScalar(.8).setW(ids[L.body[0]]);
  return { C, K };
}
function pilotMaterial(lib, P, share, pane = false) {
  const { C, K } = look(lib, P), L = P.look, pat = L.plaid ? 1 : L.panels ? 2 : 0, p2 = (L.plaid || L.panels || ['#000', '#000']).map(h => new THREE.Vector3(...lin(h))), is = (...m) => m.map(k => `vMat==${K[k]}`).join('||');
  return litMaterial({
    defines: { USE_C: 1 }, side: THREE.DoubleSide, ...(pane ? { transparent: true, depthWrite: false, blending: THREE.CustomBlending, blendSrc: THREE.SrcAlphaFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor } : {}),
    uniforms: { ...share, tCloth: { value: lib.cloth }, uMC: { value: C }, uPat: { value: pat }, uP1: { value: p2[0] }, uP2: { value: p2[1] }, uGlow: { value: L.glow ? 1 : 0 }, uEyes: { value: new THREE.Vector3(...P.eyes[0]) }, uSway: { value: new THREE.Vector4() }, uPose: { value: new THREE.Vector4() }, uAirP: { value: new THREE.Vector4(0, 0, 0, 0) }, uFace: { value: new THREE.Vector4() }, uRotP: { value: new THREE.Matrix3() }, uWet: { value: 0 }, uClear: { value: L.clear ? 1 : 0 } },
    vdecl: `uniform vec4 uSway,uPose,uAirP,uFace;uniform vec3 uEyes;out vec3 vP,vPN;flat out int vMat;
      // uSway: how far the top leans (x, z), squash, bounce; uPose: head turn, body turn, nod, tilt; uAirP: wind 0..1, clock, seed, hands off; uFace: which mouth, eyes shut 0..1, squint, look`,
    vmain: `vMat=int(color.r*255.+.5);vP=pos;vPN=nor;float t=uAirP.y,wd=uAirP.x,sd=uAirP.z;bool cloth=vMat==0;
      if((${is('smile')})&&uFace.x>.5||(${is('openm', 'opent')})&&abs(uFace.x-1.)>.5||(${is('wobble')})&&abs(uFace.x-2.)>.5||(${is('squint')})&&uFace.z<.5||(${is('eye', 'white', 'lid')})&&uFace.z>.5)pos=vec3(0.);
      if(${is('eye', 'white')}){pos.y=mix(pos.y,uEyes.y-.012,uFace.y*.93);if(vMat==${K.white}){pos.x+=uFace.w*.012;}}
      // loose ends: streaming in the wind, hanging when there is none
      float ld=cloth?0.:color.g;if(ld>.001){float q=ld*ld;pos.y-=q*.62*(1.-wd);pos.z-=ld*(1.-wd)*.42*step(.12,pos.z);float ph=pos.z*7.-t*(9.+15.*wd)+sd;pos+=vec3(sin(ph+pos.y*3.)*.085,sin(ph*1.31+1.)*.060,0.)*ld*(.25+.75*wd);}
      // the corners of the cushion flap
      float ear=smoothstep(.34,.60,abs(pos.x))*smoothstep(.30,.58,pos.y);if(ear>0.&&vMat!=${K.metal}){pos.z+=ear*(.10*wd+(.030*sin(t*31.+sd+pos.x*4.)+.018*sin(t*47.+pos.x*9.))*wd);pos.y-=ear*.05*wd;pos.x-=ear*sign(pos.x)*(.03*wd+.012*wd*sin(t*37.+sd));}
      float yoke=color.a*step(.5,color.a),h=clamp((pos.y+.60)/1.2,0.,1.15),keep=1.-yoke*(1.-uAirP.w);if(uAirP.w>.5&&yoke>.5)pos=vec3(0.);
      {float a=(uPose.x*smoothstep(-.30,.10,pos.y)+uPose.y)*keep,c=cos(a),s=sin(a);pos.xz=mat2(c,-s,s,c)*pos.xz;nor.xz=mat2(c,-s,s,c)*nor.xz;}
      {float a=uPose.z*h*keep,c=cos(a),s=sin(a);vec2 q=vec2(pos.y+.45,pos.z);pos.yz=vec2(q.x*c-q.y*s-.45,q.x*s+q.y*c);nor.yz=vec2(nor.y*c-nor.z*s,nor.y*s+nor.z*c);a=uPose.w*h*keep;c=cos(a);s=sin(a);q=vec2(pos.x,pos.y+.45);pos.xy=vec2(q.x*c-q.y*s,q.x*s+q.y*c-.45);nor.xy=vec2(nor.x*c-nor.y*s,nor.x*s+nor.y*c);}
      pos.xz+=uSway.xy*h*h*keep;pos.y-=dot(uSway.xy,uSway.xy)*h*.35;pos.y=(pos.y+.60)*(1.-uSway.z*keep)-.60;pos.xz*=1.+uSway.z*.55*keep*(1.-abs(h-.45));pos.y+=uSway.w*keep;
      w=M*vec4(pos,1);vN=normalize(mat3(M)*nor);`,
    decl: `in vec3 vP,vPN;flat in int vMat;uniform mediump sampler2DArray tCloth;uniform vec4 uMC[${C.length}];uniform int uPat;uniform vec3 uP1,uP2;uniform float uGlow,uSkyV,uWarm,uWet,uClear;uniform mat3 uRotP;uniform vec2 uRing;uniform vec3 uDP,uDN,uDT,uFlame;uniform float uThr;
      const float CL[60]=float[60](${CL.flat().map(x => x.toFixed(2)).join(',')});
      float bnd(float x,float per,float w,float o){float q=abs(fract(x/per+o)-.5),f=fwidth(x/per);return smoothstep(w+f,w-f,q);}`,
    surf: `${pane ? `if(vMat!=${K.glass})discard;` : `if(uClear>.5&&vMat==${K.glass})discard;`}vec3 p=vP,n=normalize(vPN),an=abs(n);float ao=vC.b;s.sky=uSkyV;s.mask=1.;s.ao=ao;vec4 mc=uMC[vMat];vec3 col=mc.rgb;int cl=int(floor(mc.w+.5));float big=vnoise(p.xy*3.1+p.z*2.7)*.6+vnoise(p.xy*7.3-p.z*5.)*.4;vec3 V=normalize(uCam-vW);
      if(uRing.x>.002){float rx=abs(fract((uRing.y+dot(vW-uDP,uDT))/24.+.5)-.5)*24.;s.extra=vec3(1.,.80,.56)*uRing.x*.62*(.10+.90*sq(sat(dot(s.N,uDN)*.5+.5)))*(.22+1.2/(1.+rx*rx*.07))*ao;}else s.extra=vec3(0);
      if(cl>=0){
        bool side=an.x>an.z*1.05,top=an.y>.78&&vMat!=0;vec2 q=top?p.xz:side?vec2(p.z,p.y):p.xy;float k=CL[cl*5],dep=CL[cl*5+1],ns=CL[cl*5+4];if(vMat!=0&&vMat!=1&&vMat!=${K.lid})k*=1.25;vec3 gx=dFdx(p),gy=dFdy(p);vec2 dx=(top?gx.xz:side?gx.zy:gx.xy)*k,dy=(top?gy.xz:side?gy.zy:gy.xy)*k;vec4 tx=textureGrad(tCloth,vec3(q*vec2(k,-k),float(cl)),dx*vec2(1,-1),dy*vec2(1,-1));
        vec2 nm=(tx.xy*2.-1.)*ns;vec3 tl=top?vec3(nm.x,0.,-nm.y):side?vec3(0.,-nm.y,nm.x):vec3(nm.x,-nm.y,0.);tl-=n*dot(n,tl);s.N=normalize(s.N+uRotP*tl);
        if(vMat==0||vMat==${K.lid}){
          if(uPat==1){float g=(bnd(p.x,.36,.20,.5)+bnd(p.y,.36,.20,.5))*.36;col=mix(col,uP2,g);col=mix(col,uP1,max(bnd(p.x,.36,.020,0.),bnd(p.y,.36,.020,0.))*.8);col=mix(col,vec3(1.,.9,.72),max(bnd(p.x,.36,.012,.5),bnd(p.y,.36,.012,.5))*.75);}
          else if(uPat==2){float dg=-p.x*.42+p.y,lo=p.y+p.x*.25,zz=(abs(fract(p.x*15.)-.5)-.25)*.05,f=fwidth(p.y)+fwidth(p.x);col=mix(col,uP1,smoothstep(.43-f,.43+f,dg));col=mix(col,uP2,smoothstep(-.33+f,-.33-f,lo));col=mix(col,vec3(.93,.85,.64),max(smoothstep(.007+f,.007,abs(dg-.43+zz)),smoothstep(.007+f,.007,abs(lo+.33+zz)))*min(1.,.012/(f+.004)));}
          if(vMat==0)col=mix(col,vec3(.86,.15,.19),vC.g*.62);}
        float lum=(1.-dep+tx.z*dep*1.35)*(cl==4?.82+.36*big:.90+.20*big);col*=lum;col=max(vec3(0),mix(vec3(dot(col,vec3(.3,.6,.1))),col,1.14))*1.16;s.albedo=min(col,vec3(.92));s.rough=CL[cl*5+2];s.spec=vec3(cl==7||cl==8?.05:.028);if(cl==8)s.coat=.25,s.coatRough=.3;
        // the pile stands up from the cloth and catches what light comes from behind it
        float sh=CL[cl*5+3],nv=sat(dot(s.N,V)),fz=pow(1.-nv,cl==4?2.2:3.2)*sh;s.emissive+=(col*.55+.10)*irradiance(s.N)*fz*uSkyV*ao*.55;s.trans=.35*min(1.,sh);s.ao=ao*(1.-dep*.55*(1.-tx.z));
        s.albedo*=1.-.45*uWet;s.rough=mix(s.rough,.42,uWet*.7);
        if(uGlow>.5&&vMat==0)s.emissive+=vec3(1.,.33,.045)*(.16+.14*big)*lum*(.6+.4*ao);if(uGlow>.5&&vMat==${K.trim})s.emissive+=vec3(1.,.62,.20)*.5;
      }else if(${is('eye')}){s.albedo=vec3(.004);s.rough=.05;s.spec=vec3(.05);s.coat=1.;s.coatRough=.02;s.ao=1.;
      }else if(${is('white')}){s.albedo=vec3(.92);s.rough=.3;s.emissive=vec3(.9)*(.10+.35*dot(irradiance(vec3(0,1,0)),vec3(.33))*uSkyV);s.ao=1.;
      }else if(${is('thread')}){s.albedo=col*(.75+.5*vnoise(p.xy*160.+p.z*90.));s.rough=.7;s.albedo*=1.-.4*uWet;
      }else if(${is('metal')}){s.metal=1.;s.albedo=min(max(col,vec3(.12))*1.25,vec3(.95));s.rough=.30+.14*big;
      }else if(${is('glass')}){s.albedo=uClear>.5?col*.8:col*.30;s.rough=.06;s.spec=vec3(.06);s.coat=1.;s.coatRough=.02;if(uClear>.5){s.trans=.6;s.mask=mix(.30,.85,pow(1.-abs(dot(s.N,V)),2.));}
      }else if(${is('lamp')}){s.albedo=vec3(.1);s.emissive=col*(vMat==${K.lamp}?5.:1.);
      }else{s.albedo=col;s.rough=.30;s.coat=.7;s.coatRough=.08;}
      // the cowl round the cushion keeps the sky off its lower half
      s.ao*=mix(.45,1.,smoothstep(-.58,-.36,p.y));s.sky*=mix(.6,1.,smoothstep(-.56,-.34,p.y));`,
  });
}
/** the windscreen, and a bubble that swings shut before water and space */
const glassMaterial = share => material({ transparent: true, depthWrite: false, side: THREE.DoubleSide, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, uniforms: { ...share, uShut: { value: 0 } },
  vs: 'in float aB;uniform float uShut;out vec3 vN,vW;out float vB,vA;void main(){vec3 p=position;vB=aB;vA=1.;if(aB>.5){vA=atan(p.y-uv.x,-(p.z-uv.y))/PI;}vec4 w=modelMatrix*vec4(p,1.);vN=mat3(modelMatrix)*normal;vW=w.xyz;gl_Position=projectionMatrix*viewMatrix*w;}',
  fs: `uniform float uShut,uSkyV;in vec3 vN,vW;in float vB,vA;void main(){if(vB>.5&&vA>uShut)discard;vec3 V=normalize(uCam-vW),N=normalize(vN);if(dot(N,V)<0.)N=-N;float nv=max(dot(N,V),.001),f=.04+.96*pow(1.-nv,5.);vec3 R=reflect(-V,N);bool deep=vW.y<0.;vec3 L=deep?uSunW:uSunDir,c=envSample(R,.03)*uSkyV*sub(vW)*f;c+=uSunE*uSunK*pow(sat(dot(R,L)),900.)*(.5+4.*f)*sub(vW);float lip=vB>.5?smoothstep(.022,.0,uShut-vA)*step(uShut,.985):0.;c+=vec3(.9,.72,.42)*lip*.5*uSkyV;float a=f*.55+.030+lip*.5;c+=vec3(.5,.8,.85)*.02*(1.-nv)*uSkyV;oCol=vec4(applyFog(c/max(a,.001),vW)*a,a);}` });
function glassGeometry(ws, seat, rim) {
  const P = [], N = [], B = [], C = [], I = [], [a, b] = ws, n = a.length, add = (p, m, k) => { P.push(...p); N.push(...m); B.push(k); C.push(rim, seat[2]); };
  for (let i = 0; i < n; i++) { const t = v3(...a[Math.min(n - 1, i + 1)]).sub(v3(...a[Math.max(0, i - 1)])), u = v3(...b[i]).sub(v3(...a[i])), m = t.cross(u).normalize().toArray(); add(a[i], m, 0); add(b[i], m, 0); if (i) I.push(i * 2 - 2, i * 2 - 1, i * 2, i * 2, i * 2 - 1, i * 2 + 1); }
  const o = P.length / 3, nu = 40, nv = 18, R = [.80, 1.30, .86]; for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) { const t = j / nv * Math.PI * .5, q = i / nu * Math.PI * 2, d = [Math.sin(t) * Math.sin(q), Math.cos(t), Math.sin(t) * Math.cos(q)]; add([d[0] * R[0], rim + d[1] * R[1], seat[2] - .02 + d[2] * R[2]], v3(d[0] / R[0], d[1] / R[1], d[2] / R[2]).normalize().toArray(), 1); if (j && i) { const x = o + j * (nu + 1) + i; I.push(x, x - 1, x - nu - 1, x - 1, x - nu - 2, x - nu - 1); } }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(N, 3)); g.setAttribute('aB', new THREE.Float32BufferAttribute(B, 1)); g.setAttribute('uv', new THREE.Float32BufferAttribute(C, 2)); g.setIndex(I); return g;
}
const depthMat = material({ vs: 'void main(){gl_Position=projectionMatrix*viewMatrix*modelMatrix*vec4(position,1);}', fs: 'void main(){oCol=vec4(1);}', side: THREE.DoubleSide, colorWrite: false });
const spring = (s, k, want, w, z, dt) => { const n = Math.ceil(dt * 180); for (let i = 0; i < n; i++) { const h = dt / n; s.v[k] += (w * w * (want - s.x[k]) - 2 * z * w * s.v[k]) * h; s.x[k] += s.v[k] * h; } return s.x[k]; };
export class PilotVisual {
  /** share: the uniforms of the craft it sits in, so that both stand in the same light. root: what it moves with */
  constructor(lib, index, share, seat, root, seed = 0) {
    const P = this.P = lib.list[index]; this.index = index; this.seed = seed; const U0 = {}; for (const k of ['uSkyV', 'uWarm', 'uRing', 'uDP', 'uDN', 'uDT', 'uFlame', 'uThr']) U0[k] = share[k] || { value: 0 }; this.mat = pilotMaterial(lib, P, U0); this.node = new THREE.Group(); this.node.matrixAutoUpdate = false; this.node.matrix.makeScale(SIZE, SIZE, SIZE).setPosition(...seat); root?.add(this.node);
    this.lods = P.lods.map(g => { const m = new THREE.Mesh(g, this.mat); m.visible = false; m.frustumCulled = true; this.node.add(m); return m; }); if (P.look.clear) { this.pane = new THREE.Mesh(P.lods[0], pilotMaterial(lib, P, U0, true)); for (const k in this.mat.uniforms) if (this.pane.material.uniforms[k] && !U[k]) this.pane.material.uniforms[k] = this.mat.uniforms[k]; this.pane.renderOrder = 40; this.node.add(this.pane); } this.shadow = new THREE.Mesh(P.lods[2], this.mat); this.shadow.layers.set(LAYER.DYNAMIC); this.shadow.userData.depthMat = depthMat; this.node.add(this.shadow);
    this.s = { x: new Float64Array(8), v: new Float64Array(8) }; this.t = seed * 3.1; this.blinkT = 1 + seed % 2; this.look = 0; this.lookT = 0; this.mood = 'smile'; this.moodT = 0; this.air = 0; this.sp0 = null;
  }
  /** 'open' joy, 'hurt' eyes shut, 'worry' */
  feel(m, secs) { if (this.moodT > 0 && this.mood === 'hurt' && m === 'worry') return; this.mood = m; this.moodT = secs; }
  kick(x, z, sq = 0) { this.s.v[0] += x; this.s.v[1] += z; this.s.v[2] += sq; }
  glance(a, secs) { if (this.lookT <= 0) { this.look = a; this.lookT = secs; } }
  /** st: { lat: sideways load, lon: how it speeds up, speed 0..1.3, vert, wind, bubble } */
  update(dt, st, ld, show, rot) {
    const s = this.s, u = this.mat.uniforms, z = this.seed; this.t += dt; if (this.moodT > 0 && (this.moodT -= dt) <= 0) this.mood = 'smile'; if (this.lookT > 0) this.lookT -= dt; const look = this.lookT > 0 ? this.look : 0, wob = Math.sin(this.t * 1.7 + z) * .012;
    if (dt > 0) { const d = Math.min(dt, .1); spring(s, 0, -st.lat * .17 + wob, 13, .30, d); spring(s, 1, clamp(st.lon, -1, 1) * .20 + .05 * st.speed, 12, .32, d); spring(s, 2, clamp(st.vert, -1, 1) * .16 + (st.cheer ? .09 * Math.sin(this.t * 13) : 0), 19, .28, d); spring(s, 3, look * .62 - st.steer * .30, 9, .85, d); spring(s, 4, look * .55, 8, .9, d); spring(s, 5, clamp(st.lon, -1, 1) * .10 - .10 * st.speed, 10, .5, d); spring(s, 6, -st.lat * .10 + st.steer * -.09, 11, .45, d); spring(s, 7, st.cheer ? .10 * Math.abs(Math.sin(this.t * 6.5)) : 0, 16, .5, d); this.air += ((st.wind ?? Math.min(1, st.speed * 1.15)) - this.air) * (1 - Math.exp(-d * 3)); }
    const lim = (k, m) => clamp(s.x[k], -m, m); u.uSway.value.set(lim(0, .32), lim(1, .34), lim(2, .26), lim(7, .2)); u.uPose.value.set(lim(3, 1.5), lim(4, 1.9), lim(5, .4), lim(6, .35)); u.uAirP.value.set(this.air, this.t % 1000, z, st.free ? 1 : 0);
    this.blinkT -= dt; if (this.blinkT < -.16) this.blinkT = 1.6 + 3.4 * Math.random(); const b = this.blinkT < 0 ? Math.sin(Math.min(1, -this.blinkT / .16) * Math.PI) : 0; u.uFace.value.set(this.mood === 'open' || st.cheer ? 1 : this.mood === 'smile' ? 0 : 2, b, this.mood === 'hurt' ? 1 : 0, clamp(look * .7 - st.steer * .8, -1, 1)); u.uWet.value += ((st.wet || 0) - u.uWet.value) * (1 - Math.exp(-dt * (st.wet > u.uWet.value ? 9 : .35)));
    this.lods.forEach((m, i) => m.visible = show && i === ld); this.shadow.visible = show && ld < 2; if (this.pane) { this.pane.visible = show && ld < 2; if (ld < 2) this.pane.geometry = this.P.lods[ld]; } if (rot) u.uRotP.value.copy(rot);
  }
  dispose() { this.mat.dispose(); this.pane?.material.dispose(); this.node.removeFromParent(); }
}
/** windscreen and bubble of one hull */
export class CockpitGlass {
  constructor(entry, seat, rim, share, root) { entry.glass ??= glassGeometry(entry.ws, seat, rim); this.mat = glassMaterial({ uSkyV: share.uSkyV }); this.mesh = new THREE.Mesh(entry.glass, this.mat); this.mesh.renderOrder = 41; root.add(this.mesh); this.k = 0; }
  update(dt, shut, show) { this.k = clamp(this.k + Math.sign(shut - this.k) * Math.min(Math.abs(shut - this.k), dt * 2.6), 0, 1); const e = this.k * this.k * (3 - 2 * this.k); this.mat.uniforms.uShut.value = e * 1.02 - .02; this.mesh.visible = show; }
  dispose() { this.mat.dispose(); }
}
// ---- when the ship goes, the pilot does not go with it
const feathers = n => { const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute([-1, 0, 0, 1, 0, 0, 1, 1, 0, -1, 1, 0], 3)); g.setIndex([0, 1, 2, 0, 2, 3]); for (const k of ['iP', 'iV']) { const a = new THREE.InstancedBufferAttribute(new Float32Array(n * 4).fill(-99), 4); a.setUsage(THREE.DynamicDrawUsage); g.setAttribute(k, a); } g.instanceCount = n; return g; };
export class Down {
  constructor(scene, n = 220) { this.n = n; this.i = 0; this.g = feathers(n); this.u = { uT: { value: 0 }, uSkyV: { value: 1 } }; this.last = -99; this.mesh = new THREE.Mesh(this.g, material({ transparent: true, depthWrite: false, side: THREE.DoubleSide, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, uniforms: this.u,
      vs: `in vec4 iP,iV;uniform float uT;out vec2 q;out vec3 vN,vW;out float vA;void main(){float a=uT-iP.w,s=iV.w;q=vec2(position.x,position.y);if(a<0.||a>4.5){gl_Position=vec4(0,0,9,1);vA=0.;return;}float r=fract(s*17.31),k=1.6+1.4*r,L=.10+.12*fract(s*7.7);vec3 c=iP.xyz+iV.xyz*(1.-exp(-k*a))/k+vec3(sin(a*2.1+s*40.)*.5,-1.1*a*(1.-exp(-a)),cos(a*1.7+s*60.)*.5)*min(1.,a);
        float t1=a*(3.+5.*r)*exp(-a*.4)+s*90.,t2=sin(a*2.6+s*50.)*1.1+s*20.;vec3 X=normalize(vec3(cos(t1),sin(t2)*.6,sin(t1))),Z=normalize(cross(X,vec3(sin(t2),1.,cos(t2)))),Y=cross(Z,X);float bend=q.y*q.y*.35;vec3 p=X*(q.x*L*.30)+Y*(q.y*L*(1.-bend*.3))+Z*(bend*L+abs(q.x)*L*.07);vN=normalize(Z-Y*q.y*.6);vW=c+p;vA=smoothstep(4.5,3.2,a)*smoothstep(0.,.04,a);gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`,
      fs: `in vec2 q;in vec3 vN,vW;in float vA;uniform float uSkyV;void main(){float y=q.y,w=smoothstep(.0,.30,y)*sqrt(max(0.,1.-y))*1.25,x=abs(q.x),fr=.10*vnoise(vec2(y*26.+x*9.,3.))+.35*(1.-smoothstep(.08,.35,y))*vnoise(vec2(y*60.,x*9.));float a=smoothstep(w,w-.18,x+fr)*vA;a=max(a,smoothstep(.09,.04,x)*step(y,.96)*vA);if(a<.01)discard;vec3 N=normalize(vN);float bar=.86+.14*sin((y*2.-x*1.1)*46.);vec3 c=vec3(.93,.90,.84)*bar*(irradiance(N)*.6+irradiance(-N)*.4)*uSkyV+vec3(.93,.88,.78)*uSunE*uSunK*(.10+.12*abs(dot(N,uSunDir)));oCol=vec4(applyFog(c,vW)*a,a);}` })); this.mesh.frustumCulled = false; this.mesh.renderOrder = 42; this.mesh.visible = false; scene.add(this.mesh); }
  burst(t, p, v, n, spread) { const P = this.g.attributes.iP, V = this.g.attributes.iV; for (let k = 0; k < n; k++) { const i = this.i = (this.i + 1) % this.n, a = Math.random() * 6.283, c = Math.random() * 2 - 1, q = Math.sqrt(1 - c * c), r = spread * (.3 + .7 * Math.random()); P.setXYZW(i, p.x, p.y, p.z, t); V.setXYZW(i, v.x * .35 + Math.cos(a) * q * r, v.y * .35 + c * r * .8 + spread * .3, v.z * .35 + Math.sin(a) * q * r, Math.random()); } P.needsUpdate = V.needsUpdate = true; this.last = t; }
  update(t) { this.u.uT.value = t; this.mesh.visible = t - this.last < 4.6; }
}
function chuteGeometry() {
  const P = [], C = [], I = [], n = 48, m = 12; for (let j = 0; j <= m; j++) for (let i = 0; i <= n; i++) { const a = i / n * Math.PI * 2, t = j / m * 1.42, seg = Math.abs(Math.sin(a * 4)), r = Math.sin(t) * (1 - .07 * (1 - seg) * t), y = Math.cos(t) * .80 - .06 * (1 - seg) * t * t; P.push(Math.cos(a) * r, y, Math.sin(a) * r); C.push(i / n, j / m); if (i && j) { const x = j * (n + 1) + i; I.push(x, x - 1, x - n - 1, x - 1, x - n - 2, x - n - 1); } }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(C, 2)); g.setIndex(I); g.computeVertexNormals(); return g;
}
let CHUTE;
/** the pilot, thrown clear: up out of the smoke, a handkerchief of its own cloth opens over it, and it sails down waving. Under water and above the air it rides in its bubble */
export class Bail {
  constructor(scene, lib, index, share, o, q, v, t, mode) {
    this.root = new THREE.Group(); this.root.matrixAutoUpdate = false; scene.add(this.root); this.scene = scene; const U0 = {}; for (const [k, x] of Object.entries(share)) U0[k] = x; U0.uRing = { value: new THREE.Vector2() }; U0.uSkyV = { value: 1 }; this.pv = new PilotVisual(lib, index, U0, [0, 0, 0], this.root, index * 1.3); this.p = o.clone(); this.v = v.clone(); this.q = q.clone(); this.w = v3((Math.random() - .5) * 7, (Math.random() - .5) * 5, (Math.random() - .5) * 7); this.t = 0; this.mode = mode; this.open = 0; this.pv.feel('hurt', .9);
    const L = lib.list[index].look, c1 = lin('#fff1d6'), c2 = lin({ lumina: '#d23b2a', nori: '#ff7a2f', pip: '#f0801f', tansy: '#8fb814', mochi: '#d8605a', wren: '#2f7f86', biscuit: '#c2412d', juno: '#1f6f63', quill: '#d8383a', sorrel: '#6f5b8c', moss: '#a33b35', marlow: '#e8622a' }[lib.list[index].id]); CHUTE ??= chuteGeometry(); this.cu = { uA: { value: new THREE.Vector3(...c1) }, uB: { value: new THREE.Vector3(...c2) }, tCloth: { value: lib.cloth }, uK: { value: 0 }, uRotP: { value: new THREE.Matrix3() } };
    this.cm = litMaterial({ side: THREE.DoubleSide, uniforms: this.cu, vdecl: 'uniform float uK;', vmain: 'float k=uK;pos.xz*=.10+.90*k;pos.y=pos.y*(.6+.4*k)+sin(uTime*9.+uv.x*25.)*.03*uv.y+.02*sin(uTime*5.+uv.x*12.)*uv.y;w=M*vec4(pos,1);', decl: 'uniform vec3 uA,uB;uniform mediump sampler2DArray tCloth;', surf: `float g=vUv.x*8.,e=abs(fract(g)-.5),pn=mod(floor(g),2.),f=fwidth(g);vec4 tx=texture(tCloth,vec3(vUv.x*14.,vUv.y*3.,6.));vec3 c=mix(uA,uB,pn);float hem=smoothstep(.93,.94,vUv.y);c=mix(c,c*.6,smoothstep(.47-f,.49,e)*.8);c=mix(c,vec3(.95,.9,.78),hem*step(.5,fract(vUv.x*96.))*.8);s.albedo=c*(.75+.35*tx.z);s.rough=.75;s.trans=.9;s.ao=gl_FrontFacing?1.:.7;s.mask=.9;` });
    this.chute = new THREE.Mesh(CHUTE, this.cm); this.chute.position.y = 2.7; this.chute.scale.setScalar(1.55); this.chute.visible = false; this.root.add(this.chute); const A = [], B = [], E = []; for (let i = 0; i < 8; i++) { const a = (i + .5) / 8 * 6.283, p = [i % 4 < 2 ? .42 : -.42, .10, 0], q = [Math.cos(a) * 1.5, 2.85, Math.sin(a) * 1.5]; for (const [e, d] of [[0, -1], [0, 1], [1, 1], [0, -1], [1, 1], [1, -1]]) { A.push(...p); B.push(...q); E.push(e, d); } } const lg = new THREE.BufferGeometry(); lg.setAttribute('position', new THREE.Float32BufferAttribute(A, 3)); lg.setAttribute('aQ', new THREE.Float32BufferAttribute(B, 3)); lg.setAttribute('aE', new THREE.Float32BufferAttribute(E, 2)); lg.boundingSphere = new THREE.Sphere(v3(0, 1.5, 0), 3); /* the lines are drawn as slim ribbons, never thinner than a pixel and a bit */ this.lines = new THREE.Mesh(lg, material({ side: THREE.DoubleSide, uniforms: { uRes: { value: this.res = new THREE.Vector2(1600, 900) } }, vs: 'uniform vec2 uRes;in vec3 aQ;in vec2 aE;out vec3 vW;void main(){mat4 PV=projectionMatrix*viewMatrix;vec4 a=modelMatrix*vec4(position,1.),b=modelMatrix*vec4(aQ,1.),c=PV*a,d=PV*b;vec2 n=(d.xy/d.w-c.xy/c.w)*uRes;n=normalize(n+1e-5);n=vec2(-n.y,n.x);vec4 q=aE.x<.5?c:d;vW=mix(a,b,aE.x).xyz;float px=max(1.3,.016*projectionMatrix[1][1]*uRes.y*.5/q.w);gl_Position=q+vec4(n*aE.y*px/uRes*q.w,0,0);}', fs: 'in vec3 vW;void main(){oCol=vec4(applyFog(vec3(.80,.76,.66)*irradiance(vec3(0,1,0))*.8,vW),1.);}' })); this.lines.visible = false; this.root.add(this.lines);
    if (mode) { const g = new THREE.SphereGeometry(.98, 40, 28); g.setAttribute('aB', new THREE.Float32BufferAttribute(new Float32Array(g.attributes.position.count), 1)); this.ball = new THREE.Mesh(g, glassMaterial({ uSkyV: U0.uSkyV })); this.ball.renderOrder = 41; this.root.add(this.ball); }
  }
  update(dt, cam, ground, by) {
    if (dt <= 0) return true; this.t += dt; if (by && this.t > .12) { /* your own stays beside what is left of the ship, so that you see it is all right */ const n = Math.ceil(dt * 120), h = dt / n; for (let i = 0; i < n; i++) for (const k of ['x', 'y', 'z']) this.v[k] += (20 * (by.p[k] - this.p[k]) - 8 * (this.v[k] - by.v[k])) * h; } const t = this.t, m = this.mode, up = v3(0, 1, 0), sw = t > (this.me ? .70 : .42) && !m; this.open += ((sw ? 1 : 0) - this.open) * (1 - Math.exp(-dt * 5)); const g = m === 'water' ? 5 : m === 'space' ? 0 : -9, k = by ? 0 : m === 'water' ? 1.1 : m === 'space' ? .25 : .06 + (this.me ? .34 : .42) * this.open; if (!by) this.v.y += g * dt; const e = Math.exp(-k * dt); this.v.x *= e; this.v.z *= e; this.v.y = m ? this.v.y * e : this.v.y * Math.exp(-(by ? 0 : .06 + 2.6 * this.open) * dt); this.p.addScaledVector(this.v, dt); const h = ground?.(this.p); if (h !== undefined && h !== null && this.p.y < h + .5) { this.p.y = h + .5; this.v.y = Math.abs(this.v.y) * .35; }
    const ww = this.w.length(); if (ww > 1e-4) this.q.premultiply(new THREE.Quaternion().setFromAxisAngle(this.w.clone().divideScalar(ww), ww * dt)); this.w.multiplyScalar(Math.exp(-dt * (m ? .6 : 1.2 + 4 * this.open))); if (!m) { const a = Math.atan2(cam.position.x - this.p.x, cam.position.z - this.p.z) + Math.PI, want = new THREE.Quaternion().setFromEuler(new THREE.Euler(Math.sin(t * 2.2) * .16, a, Math.cos(t * 1.9) * .16, 'YXZ')); this.q.slerp(want, 1 - Math.exp(-dt * 4 * this.open)); } this.root.matrix.compose(this.p, this.q, v3().setScalar(SCALE * (this.me ? 1.02 + .5 * Math.min(1, t) : 1.2))); this.root.matrixWorldNeedsUpdate = true;
    this.chute.visible = this.lines.visible = !m && this.open > .06; if (this.view) this.res.set(this.view.rw, this.view.rh); this.cu.uK.value = Math.min(1, this.open * 1.05); this.lines.scale.set(.15 + .85 * this.open, 1, .15 + .85 * this.open); if (t > .95 && this.pv.mood === 'smile') this.pv.feel('open', 2); const d = cam.position.distanceTo(this.p); this.pv.update(dt, { lat: Math.sin(t * 2.2) * .5, lon: 0, speed: 0, vert: 0, steer: 0, wind: m ? .1 : .55, free: 1 }, d < 25 ? 0 : d < 70 ? 1 : 2, true, new THREE.Matrix3().setFromMatrix4(new THREE.Matrix4().makeRotationFromQuaternion(this.q)));
    return t < 9 && d < 500;
  }
  dispose() { this.scene.remove(this.root); this.pv.dispose(); this.cm.dispose(); this.lines.geometry.dispose(); this.lines.material.dispose(); if (this.ball) { this.ball.geometry.dispose(); this.ball.material.dispose(); } }
}
