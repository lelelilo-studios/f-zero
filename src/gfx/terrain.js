// Karst towers: triplanar scanned limestone over sculpted meshes, with water
// streaks, iron staining, scrub ground cover and a wet tidal band.
import { THREE, U, litMaterial } from './lib.js';
import { decode, inflate } from '../meshpack.js';
export function rockMaterial(tex, far = false) {
  return litMaterial({
    defines: { USE_C: '', ...(far ? { FAR: '' } : {}) }, uniforms: { tR: { value: tex.rock_d }, tRN: { value: tex.rock_n }, tR2: { value: tex.rock2_d }, tR2N: { value: tex.rock2_n }, tG: { value: tex.scrub_d }, tGN: { value: tex.scrub_n } },
    decl: `uniform sampler2D tR,tRN,tR2,tR2N,tG,tGN;
    vec3 tri(sampler2D t,vec3 p,vec3 w){return texture(t,p.zy).rgb*w.x+texture(t,p.xz).rgb*w.y+texture(t,p.xy).rgb*w.z;}
    vec3 triN(sampler2D t,vec3 p,vec3 w,vec3 N,float k){vec3 a=texture(t,p.zy).xyz*2.-1.,b=texture(t,p.xz).xyz*2.-1.,c=texture(t,p.xy).xyz*2.-1.;a.xy*=k;b.xy*=k;c.xy*=k;
      return normalize(vec3(0,a.y,a.x)*w.x+vec3(b.x,0,b.y)*w.y+vec3(c.x,c.y,0)*w.z+N);}
    float n3(vec3 p,vec3 w){return vnoise(p.zy)*w.x+vnoise(p.xz)*w.y+vnoise(p.xy)*w.z;}`,
    surf: `vec3 N=s.N,w=pow(abs(N),vec3(5.));w/=w.x+w.y+w.z;vec3 P=vW;float d=length(uCam-P);float ao=vC.r,veg=vC.g,rust=vC.b,over=vC.a;
    // vertical stretch follows the way limestone weathers
    vec3 q=P*vec3(.058,.052,.058);vec3 r1=tri(tR,q,w);
    #ifdef FAR
    vec3 r2=r1;vec3 Nn=triN(tRN,q,w,N,.8);
    #else
    vec3 q2=P*vec3(.023,.021,.023)+.37;vec3 r2=tri(tR2,q2,w);vec3 Nn=triN(tRN,q,w,N,mix(1.25,.7,sat(d/900.)));Nn=triN(tR2N,q2*1.0,w,Nn,.80);
    if(d<140.){vec3 q3=P*.21;Nn=triN(tR2N,q3,w,Nn,.55*smoothstep(140.,30.,d));r1*=mix(vec3(1),tri(tR2,q3,w)*1.75,.55*smoothstep(140.,30.,d));}
    #endif
    float g=dot(r1,vec3(.33)),big=n3(P*vec3(.017,.011,.017),w),mid=n3(P*vec3(.09,.05,.09)+7.,w);
    float bigA=n3(P*vec3(.031,.019,.031)+11.,w),g2=dot(r2,vec3(.33));
    // exposed limestone skins over dark grey; only fresh breaks and undercuts stay pale or iron-stained
    vec3 alb=mix(vec3(g),r1,.45)*vec3(1.,.985,.955);alb=mix(alb,mix(vec3(g2),r2,.35)*vec3(.80,.80,.81),.45);
    float skin=smoothstep(.34,.66,bigA*.62+big*.26+(mid-.5)*.42+(g2-.3)*.5+.10-over*.25);alb*=mix(vec3(1.12,1.09,1.03),vec3(.46,.48,.50),skin);
    // runs of algae start under ledges and die out: a patch mask keeps them from combing the whole face
    float cs=n3(P*vec3(.42,.026,.42),w)*.55+n3(P*vec3(1.25,.07,1.25)+3.,w)*.45,run=smoothstep(.46,.70,n3(P*vec3(.045,.030,.045)+31.,w));float st=smoothstep(.52,.74,cs+(big-.5)*.4)*(1.-.75*w.y)*run;alb*=mix(vec3(1),vec3(.34,.35,.37),st*.72);
    float tufa=smoothstep(.62,.80,n3(P*vec3(.33,.030,.33)+19.,w)+(mid-.5)*.3)*(1.-w.y)*(1.-run);alb=mix(alb,vec3(.54,.51,.45)*(.55+g*1.1),tufa*.30*(1.-skin*.6));
    float ru=smoothstep(.42,.80,rust*.85+(mid-.5)*.75+(cs-.5)*.5);alb=mix(alb,alb*vec3(1.42,1.0,.70)+vec3(.026,.011,0),ru*.62);
    // crevices hold dirt
    alb*=mix(.42,1.,smoothstep(.15,.75,ao));
    // living cover
    vec3 gq=P*.045;vec3 gc=tri(tG,gq,w);float gv=dot(gc,vec3(.33));float fine=n3(P*vec3(.55),w),lump=n3(P*vec3(.21),w);
    #ifdef FAR
    float v=smoothstep(.16,.66,veg*1.35+(lump-.5)*.55+(mid-.5)*.5);
    #else
    float v=smoothstep(.24,.70,veg*1.12+(gv-.28)*.8+(mid-.5)*.45+(lump-.5)*.35);
    #endif
    
    // close up the scrub breaks into tufts: leaf-scale colour, holes that show rock, and its own relief
    float tuft=0.;if(d<260.){float kd=smoothstep(260.,60.,d);vec3 g3=tri(tG,P*.21,w);tuft=(dot(g3,vec3(.33))-.27)*kd;float bl=n3(P*vec3(.95)+5.,w);v=sat(v+(tuft*1.5+(bl-.5)*.7)*kd*(1.-abs(v*2.-1.)*.75));gv=mix(gv,gv*.5+dot(g3,vec3(.33))*.6,kd);}
    vec3 green=mix(vec3(.040,.058,.021),vec3(.105,.112,.044),n3(P*.11+4.,w))*(.55+2.2*gv)*(.62+.42*smoothstep(.2,.8,lump)+.34*fine);alb=mix(alb,green,v*.94);
    #ifndef FAR
    Nn=normalize(mix(Nn,triN(tGN,gq,w,N,1.3),v*.8));if(d<260.)Nn=normalize(mix(Nn,triN(tGN,P*.21,w,Nn,1.9),v*.75*smoothstep(260.,60.,d)));ao*=mix(1.,smoothstep(-.20,.10,tuft)*.7+.35,v*smoothstep(260.,60.,d));
    #endif
    { // crowns of the scrub canopy: gradient of the lump field bends the normal
      const float e=.9;vec3 q=P*.21;float l0=lump;vec3 gN=vec3(n3((P+vec3(e,0,0))*.21,w)-l0,n3((P+vec3(0,e,0))*.21,w)-l0,n3((P+vec3(0,0,e))*.21,w)-l0)/e;Nn=normalize(Nn-(gN-N*dot(gN,N))*3.2*v*exp(-d*.0006));ao*=mix(1.,.50+.62*smoothstep(.15,.6,lump),v);}
    // tide line: dark, wet, barnacled
    float tide=smoothstep(5.4,3.0,P.y+(mid-.5)*2.6);alb*=mix(vec3(1),vec3(.20,.21,.18),tide);float oys=smoothstep(2.2,3.4,P.y)*smoothstep(5.6,4.2,P.y)*smoothstep(.45,.75,n3(P*1.4,w));alb=mix(alb,vec3(.36,.34,.29),oys*.4);
    alb*=mix(.92,1.,v);s.albedo=max(alb,vec3(.004));s.rough=mix(mix(.86,.93,v),.38,tide*.85);s.rough=mix(s.rough,.55,st*.35*(1.-v));s.ao=mix(.34,1.,ao)*mix(1.,.85,v);s.N=Nn;s.trans=0.;s.sky=1.12;s.shadow=smoothstep(.03,.30,dot(N,uSunDir));
    s.extra=uSunE*vec3(.80,1.,1.32)*(.008+.024*sat(-N.y*.6+.4)*(1.-sat(P.y/70.)))*mix(.5,1.,ao);/* light bounced off sea and neighbouring sunlit rock */`,
  });
}
export async function buildTerrain(meta, buf, tex) {
  const all = [...meta.near.flat(), ...meta.isles.flat()], D = new Map(await Promise.all(all.map(async m => [m, decode(m, await inflate(buf, m.off, m.len))])));
  const near = new THREE.Group(), far = new THREE.Group(), mat = rockMaterial(tex), matF = rockMaterial(tex, true);
  const geo = m => { const g = new THREE.BufferGeometry(); const d = D.get(m); g.setAttribute('position', new THREE.BufferAttribute(d.pos, 4, true)); g.setAttribute('normal', new THREE.BufferAttribute(d.nor, 4, true)); g.setAttribute('color', new THREE.BufferAttribute(d.col, 4, true)); g.setIndex(new THREE.BufferAttribute(d.idx, 1));
    g.boundingBox = new THREE.Box3(new THREE.Vector3(0, 0, 0), new THREE.Vector3(1, 1, 1)); g.boundingSphere = new THREE.Sphere(new THREE.Vector3(.5, .5, .5), Math.sqrt(3) / 2); return g; };
  const S = m => [m.hi[0] - m.lo[0], m.hi[1] - m.lo[1], m.hi[2] - m.lo[2]];
  for (const lods of meta.near) {
    const l = new THREE.LOD(); const s = S(lods[0]); const c = [0, 1, 2].map(i => lods[0].lo[i] + s[i] / 2); l.position.set(...c); l.name = lods[0].name;
    lods.forEach((m, i) => { const g = geo(m), k = S(m), me = new THREE.Mesh(g, mat); me.scale.set(...k); me.position.set(m.lo[0] - c[0], m.lo[1] - c[1], m.lo[2] - c[2]); me.name = m.name; l.addLevel(me, [0, 420, 1100][i], .06); }); near.add(l);
  }
  const lists = {}; for (const i of meta.inst) { const lod = i[6] > 1 ? 1 : 0; (lists[i[0] + '_' + lod] ??= []).push(i); }
  for (const k in lists) { const [a, l] = k.split('_').map(Number), m = meta.isles[a][l], g = geo(m), s = S(m), im = new THREE.InstancedMesh(g, l ? matF : mat, lists[k].length), M = new THREE.Matrix4(), R = new THREE.Matrix4(), B = new THREE.Matrix4().makeScale(...s).setPosition(...m.lo);
    lists[k].forEach((i, j) => { R.makeRotationY(i[5]); M.makeScale(i[3], i[4], i[3]); const Q = new THREE.Matrix4().makeTranslation(i[1], 0, i[2]).multiply(R).multiply(M).multiply(B); im.setMatrixAt(j, Q); }); im.frustumCulled = false; im.name = 'isle' + k; far.add(im); }
  return { near, far };
}
