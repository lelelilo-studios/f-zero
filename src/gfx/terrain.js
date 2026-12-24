// Karst towers: triplanar scanned limestone over sculpted meshes, with water
// streaks, iron staining, scrub ground cover and a wet tidal band.
import { THREE, U, litMaterial } from './lib.js';
import { mesh } from '../load.js';
import { FU } from './falls.js';
export function rockMaterial(tex, far = false) {
  return litMaterial({
    defines: { USE_C: '', ...(far ? { FAR: '' } : {}) }, uniforms: { tR: { value: tex.rock_d }, tRN: { value: tex.rock_n }, tR2: { value: tex.rock2_d }, tR2N: { value: tex.rock2_n }, tG: { value: tex.scrub_d }, tGN: { value: tex.scrub_n }, ...FU },
    decl: `uniform vec4 uFall[3];uniform sampler2D tR,tRN,tR2,tR2N,tG,tGN;
    // planes that barely contribute are skipped, so most of a cliff costs one fetch instead of three
    vec3 tri(sampler2D t,vec3 p,vec3 w){vec3 dx=dFdx(p),dy=dFdy(p),c=vec3(0);if(w.x>0.)c+=textureGrad(t,p.zy,dx.zy,dy.zy).rgb*w.x;if(w.y>0.)c+=textureGrad(t,p.xz,dx.xz,dy.xz).rgb*w.y;if(w.z>0.)c+=textureGrad(t,p.xy,dx.xy,dy.xy).rgb*w.z;return c;}
    vec3 triN(sampler2D t,vec3 p,vec3 w,vec3 N,float k){vec3 dx=dFdx(p),dy=dFdy(p),o=N;if(w.x>0.){vec2 a=textureGrad(t,p.zy,dx.zy,dy.zy).xy*2.-1.;o+=vec3(0,a.y,a.x)*w.x*k;}if(w.y>0.){vec2 b=textureGrad(t,p.xz,dx.xz,dy.xz).xy*2.-1.;o+=vec3(b.x,0,b.y)*w.y*k;}if(w.z>0.){vec2 c=textureGrad(t,p.xy,dx.xy,dy.xy).xy*2.-1.;o+=vec3(c.x,c.y,0)*w.z*k;}return normalize(o);}
    float n3(vec3 p,vec3 w){float c=0.;if(w.x>0.)c+=vnoise(p.zy)*w.x;if(w.y>0.)c+=vnoise(p.xz)*w.y;if(w.z>0.)c+=vnoise(p.xy)*w.z;return c;}`,
    surf: `if(uCam.y<-1.&&vW.y<.4)discard;/* from under water the foot of a rock belongs to the sea floor's own mesh */vec3 N=s.N,w=pow(abs(N),vec3(5.));w=max(w/(w.x+w.y+w.z)-.03,0.);w/=w.x+w.y+w.z;vec3 P=vW;float d=length(uCam-P);float ao=vC.r,veg=vC.g,rust=vC.b,over=vC.a;
    // vertical stretch follows the way limestone weathers
    vec3 q=P*vec3(.058,.052,.058);vec3 r1=tri(tR,q,w);
    #ifdef FAR
    vec3 r2=r1;vec3 Nn=triN(tRN,q,w,N,.8);
    #else
    vec3 q2=P*vec3(.023,.021,.023)+.37;vec3 r2=tri(tR2,q2,w);vec3 Nn=triN(tRN,q,w,N,mix(.95,.65,sat(d/900.)));Nn=triN(tR2N,q2*1.0,w,Nn,.62);
    #ifndef LITE
    if(d<140.){vec3 q3=P*.21;Nn=triN(tR2N,q3,w,Nn,.40*smoothstep(140.,30.,d));r1*=mix(vec3(1),tri(tR2,q3,w)*1.75,.55*smoothstep(140.,30.,d));}
    #endif
    #endif
    float g=dot(r1,vec3(.33)),big=n3(P*vec3(.017,.011,.017),w),mid=n3(P*vec3(.09,.05,.09)+7.,w);
    float bigA=n3(P*vec3(.031,.019,.031)+11.,w),g2=dot(r2,vec3(.33));
    // exposed limestone skins over dark grey; only fresh breaks and undercuts stay pale or iron-stained
    vec3 alb=mix(vec3(g),r1,.45)*vec3(1.,.985,.955);alb=mix(alb,mix(vec3(g2),r2,.35)*vec3(.80,.80,.81),.45);
    float skin=smoothstep(.34,.66,bigA*.62+big*.26+(mid-.5)*.42+(g2-.3)*.5+.10-over*.25);alb*=mix(vec3(1.22,1.17,1.08),vec3(.58,.60,.62),skin);
    // runs of algae start under ledges and die out: a patch mask keeps them from combing the whole face
    float cs=n3(P*vec3(.42,.026,.42),w)*.55+n3(P*vec3(1.25,.07,1.25)+3.,w)*.45,run=smoothstep(.46,.70,n3(P*vec3(.045,.030,.045)+31.,w));float st=smoothstep(.52,.74,cs+(big-.5)*.4)*(1.-.75*w.y)*run;alb*=mix(vec3(1),vec3(.40,.405,.42),st*.55);
    float tufa=smoothstep(.62,.80,n3(P*vec3(.33,.030,.33)+19.,w)+(mid-.5)*.3)*(1.-w.y)*(1.-run);alb=mix(alb,vec3(.54,.51,.45)*(.55+g*1.1),tufa*.30*(1.-skin*.6));
    float ru=smoothstep(.42,.80,rust*.85+(mid-.5)*.75+(cs-.5)*.12-.05);alb=mix(alb,alb*vec3(1.50,.98,.64)+vec3(.030,.011,0),ru*.62);
    #ifndef LITE
    if(d<260.){vec3 fq=P*vec3(.13,.26,.13)+(mid-.5)*.8+(g2-.3)*1.1;float f1=abs(n3(fq+43.,w)-.5),pk=smoothstep(.52,.74,n3(P*.06+23.,w)),ck=smoothstep(.10,.0,f1+(g-.3)*.10)*pk*smoothstep(260.,90.,d);alb*=1.-.26*ck;ao*=1.-.22*ck;}
    #endif
    // crevices hold dirt
    alb*=mix(.42,1.,smoothstep(.15,.75,ao));
    // living cover
    vec3 gq=P*vec3(.0625);vec3 gc=tri(tG,gq,w);float gv=dot(gc,vec3(.33));float fine=n3(P*vec3(.55),w),lump=n3(P*vec3(.21),w);
    #ifdef FAR
    float v=smoothstep(.30,.60,veg*1.35+(lump-.5)*.45+(mid-.5)*.5+(gv-.088)*1.4);
    #else
    float v=smoothstep(.50,.66,veg*1.12+(gv-.088)*2.4+(mid-.5)*.45+(lump-.5)*.35);
    #endif
    
    // the canopy is crowns stacked by height: its dark gaps let rock through, a finer copy of itself supplies leaves close up
    float tuft=1.;
    #ifndef LITE
    if(d<170.){float kd=smoothstep(170.,40.,d);vec3 g3=tri(tG,P*.23+.4,w);tuft=mix(1.,.45+6.2*dot(g3,vec3(.33)),kd*.8);}
    #endif
    vec3 green=mix(gc,vec3(gv)*vec3(1.02,1.10,.80),.52)*mix(vec3(.34,.44,.32),vec3(.62,.66,.42),n3(P*.11+4.,w))*(.78+.45*smoothstep(.2,.8,lump)+.25*fine)*tuft;alb=mix(alb,green,v);
    #ifndef FAR
    Nn=normalize(mix(Nn,triN(tGN,gq,w,N,1.5),v*.92));
    #ifndef LITE
    if(d<170.)Nn=normalize(mix(Nn,triN(tGN,P*.23+.4,w,Nn,1.2),v*.5*smoothstep(170.,40.,d)));
    #endif
    #endif
    { // crowns of the scrub canopy: gradient of the lump field bends the normal
      #ifdef FAR
      const float e=2.4,K=.075,A=7.5;float l0=n3(P*K,w); // whole tree crowns: the smallest thing still a pixel or two wide out there
      #else
      const float e=.9,K=.21,A=2.2;float l0=lump;
      #endif
      vec3 gN=vec3(n3((P+vec3(e,0,0))*K,w)-l0,n3((P+vec3(0,e,0))*K,w)-l0,n3((P+vec3(0,0,e))*K,w)-l0)/e;
      #ifdef FAR
      Nn=normalize(Nn-(gN-N*dot(gN,N))*A*v);float cr=smoothstep(.22,.62,l0);ao*=mix(1.,.38+.80*cr,v);alb*=mix(1.,.55+.75*cr,v);
      #else
      Nn=normalize(Nn-(gN-N*dot(gN,N))*A*v*exp(-d*.0006));ao*=mix(1.,.50+.62*smoothstep(.15,.6,lump),v);
      #endif
      }
    // tide line: dark, wet, barnacled
    float tide=smoothstep(5.4,3.0,P.y+(mid-.5)*2.6);alb*=mix(vec3(1),vec3(.20,.21,.18),tide);float oys=smoothstep(2.2,3.4,P.y)*smoothstep(5.6,4.2,P.y)*smoothstep(.45,.75,n3(P*1.4,w));alb=mix(alb,vec3(.36,.34,.29),oys*.4);
    alb*=mix(.92,1.,v);s.albedo=max(alb,vec3(.004));s.rough=mix(mix(.86,.93,v),.38,tide*.85);s.rough=mix(s.rough,.55,st*.35*(1.-v));s.ao=mix(.34,1.,ao)*mix(1.,.85,v);s.N=Nn;s.trans=0.;s.sky=1.12;s.shadow=smoothstep(.03,.30,dot(N,uSunDir));
    #ifndef FAR
    for(int i=0;i<3;i++){vec4 F=uFall[i];vec2 e=P.xz-F.xy,a=vec2(cos(F.z),sin(F.z));if(F.w<1.||dot(e,e)>22000.||dot(e,a)<0.||P.y>F.w+3.)continue;float f=1.-P.y/F.w,l=abs(dot(e,vec2(-a.y,a.x)))+(mid-.5)*5.,wt=smoothstep(8.+7.*f,3.+3.*f,l);s.albedo*=mix(vec3(1),mix(vec3(.36,.37,.36),vec3(.62,.74,.55),v),wt);s.rough=mix(s.rough,.30,wt*.8);}/* spray keeps the rock beside a fall dark and wet */
    #else
    s.shadow*=mix(1.,smoothstep(.02,.45,dot(N,uSunDir)),smoothstep(700.,1500.,d)); // beyond the shadow maps, ridges that only graze the sun would otherwise draw bright worms down a dark face
    #endif
    s.extra=uSunE*vec3(.84,1.,1.24)*(.013+.036*sat(-N.y*.6+.4)*(1.-sat(P.y/80.)))*mix(.5,1.,ao);/* light bounced off sea and neighbouring sunlit rock */`,
  });
}
export async function buildTerrain(meta, buf, tex, lite) {
  const all = [...meta.near.flat(), ...meta.isles.flat()].filter(m => m.f === 'cliffs'), D = new Map(await Promise.all(all.map(async m => [m, await mesh(m, buf)]))), wait = [];
  const near = new THREE.Group(), far = new THREE.Group(), mat = rockMaterial(tex), matF = rockMaterial(tex, true); if (lite) mat.defines.LITE = '';
  const geo = m => { const g = new THREE.BufferGeometry(); const d = D.get(m); g.setAttribute('position', new THREE.BufferAttribute(d.pos, 4, true)); g.setAttribute('normal', new THREE.BufferAttribute(d.nor, 4, true)); g.setAttribute('color', new THREE.BufferAttribute(d.col, 4, true)); g.setIndex(new THREE.BufferAttribute(d.idx, 1));
    g.boundingBox = new THREE.Box3(new THREE.Vector3(0, 0, 0), new THREE.Vector3(1, 1, 1)); g.boundingSphere = new THREE.Sphere(new THREE.Vector3(.5, .5, .5), Math.sqrt(3) / 2); return g; };
  const S = m => [m.hi[0] - m.lo[0], m.hi[1] - m.lo[1], m.hi[2] - m.lo[2]];
  for (const lods of meta.near) {
    const l = new THREE.LOD(); const s = S(lods[0]); const c = [0, 1, 2].map(i => lods[0].lo[i] + s[i] / 2); l.position.set(...c); l.name = lods[0].name;
    const G = lods.map(m => D.has(m) ? geo(m) : null), put = (me, m, g) => { me.geometry = g; me.scale.set(...S(m)); me.position.set(m.lo[0] - c[0], m.lo[1] - c[1], m.lo[2] - c[2]); }; // where the full mesh is still to come the second one stands in for it
    lods.forEach((m, i) => { const me = new THREE.Mesh(G[i] || G[1], mat); put(me, G[i] ? m : lods[1], G[i] || G[1]); me.name = m.name; if (!G[i]) wait.push([m, g => put(me, m, g)]); l.addLevel(me, [0, 300, 800][i], .06); }); near.add(l);
  }
  // every island gets both meshes; each frame the ones in view go to the detailed or the light list by distance
  const lists = {}; for (const i of meta.inst) { const k = i[0] + '_' + (i[6] > 1 ? 1 : 0); (lists[k] ??= []).push(i); }
  const packs = Object.entries(lists).map(([k, list]) => { const [a, l] = k.split('_').map(Number); return { list, lods: (l ? [1] : [0, 1]).map(q => { const m = meta.isles[a][q], s = S(m), im = new THREE.InstancedMesh(geo(m), l ? matF : mat, list.length), M = new THREE.Matrix4(), R = new THREE.Matrix4(), B = new THREE.Matrix4().makeScale(...s).setPosition(...m.lo); list.forEach((i, j) => { R.makeRotationY(i[5]); M.makeScale(i[3], i[4], i[3]); im.setMatrixAt(j, new THREE.Matrix4().makeTranslation(i[1], 0, i[2]).multiply(R).multiply(M).multiply(B)); }); im.frustumCulled = false; im.name = 'isle' + a + '_' + q; far.add(im); return { im, all: im.instanceMatrix.array.slice(), m, s }; }),
    get ball() { const { m, s } = this.lods[0], hx = (m.lo[0] + m.hi[0]) / 2, hz = (m.lo[2] + m.hi[2]) / 2, v = list.map(i => { const c = Math.cos(i[5]), n = Math.sin(i[5]); return [i[1] + (hx * c + hz * n) * i[3], m.hi[1] * i[4] / 2, i[2] + (-hx * n + hz * c) * i[3], Math.hypot(s[0] * i[3], s[2] * i[3], s[1] * i[4]) / 2, 0]; }); Object.defineProperty(this, 'ball', { value: v }); return v; } }; });
  /** keep only the islands the camera, or its mirror image in the sea, can see. cull(null) draws every one, for the baked sun shadow */
  far.cull = cam => {
    const put = (L, j) => { L.im.instanceMatrix.array.set(L.all.subarray(j * 16, j * 16 + 16), L.n++ * 16); }; for (const p of packs) for (const L of p.lods) L.n = 0;
    if (!cam) for (const p of packs) p.list.forEach((_, j) => put(p.lods[0], j)); else {
      const e = cam.matrixWorld.elements, half = Math.atan(Math.tan(cam.fov * Math.PI / 360) * Math.hypot(1, cam.aspect)) + (cam.view?.enabled ? .16 : .04), sees = (x, y, z, r) => { const D = Math.hypot(x, y, z); return D < r * 1.02 || Math.acos(Math.max(-1, Math.min(1, -(x * e[8] + y * e[9] + z * e[10]) / D))) < half + Math.asin(Math.min(1, r / D)); };
      for (const p of packs) p.ball.forEach((b, j) => { const x = b[0] - e[12], z = b[2] - e[14]; if (!sees(x, b[1] - e[13], z, b[3]) && !sees(x, -b[1] - e[13], z, b[3])) return; const D = Math.hypot(x, z) - b[3]; b[4] = D > (b[4] ? 330 : 380) * Math.max(1, b[3] / 110) ? 1 : 0; put(p.lods[Math.min(b[4], p.lods.length - 1)], j); });
    }
    for (const p of packs) for (const L of p.lods) { L.im.count = L.n; L.im.visible = L.n > 0; L.im.instanceMatrix.needsUpdate = true; }
  };
  /** unpack the meshes that came after the title and put each in its place. seen(geometry) is called with every one */
  const late = async (buf, seen) => { for (const [m, put] of wait) { D.set(m, await mesh(m, buf)); const g = geo(m); await seen(g); put(g); D.delete(m); } };
  return { near, far, late, mats: [mat] };
}
