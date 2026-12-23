// The heads of cloud that hang across the Ladder. Each one is in the way until a nose comes within a few lengths of it; then it is thrown aside, rolls over and
// drifts out in the wake. clouds.js draws the cloud they belong to; these give it a face one can hit. Everything moves in the vertex shader, from where the craft are.
import { THREE, material } from './lib.js';
import { rng } from '../sim.js';
const KEEP = { blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendEquation: THREE.AddEquation, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, transparent: true, depthWrite: false, side: THREE.DoubleSide };
const N = 6;
export class Billows {
  constructor(scene, track, clouds, fine = 1) {
    const { s0: a, s1: b } = this.C = clouds, r = rng(77), f = track.newFrame(), all = [], step = 3.4 - 1.5 * fine;
    for (let s = a; s < b; s += step) { track.surface(s, 0, f); const k = clouds.fog(f.p[1]); if (k < .06) continue; if (r() > k * 1.1) continue; const side = r() < .5 ? -1 : 1, u = side * 21 * r() ** .75, h = .5 + 15 * r() ** 1.15; all.push([...f.p, s, ...f.r, u, ...f.u, h, r(), r(), r(), k]); }
    all.sort((x, y) => y[3] - x[3]); // farthest first: the road is only ever flown one way
    const n = all.length, g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], 3)); g.setIndex([0, 1, 2, 0, 2, 3]);
    ['iP', 'iR', 'iU', 'iK'].forEach((nm, j) => { const A = new Float32Array(n * 4); all.forEach((q, i) => A.set(q.slice(j * 4, j * 4 + 4), i * 4)); g.setAttribute(nm, new THREE.InstancedBufferAttribute(A, 4)); }); g.instanceCount = n; this.n = n;
    this.u = { uS: { value: Array.from({ length: N }, () => new THREE.Vector4(-1e5, 0, 0, 0)) }, uAt: { value: -1e5 }, uGl: clouds.uni.uGl, uGlC: clouds.uni.uGlC, tN3: clouds.uni.tN3 };
    this.mesh = new THREE.Mesh(g, material({ ...KEEP, uniforms: this.u, vs: `in vec4 iP,iR,iU,iK;uniform vec4 uS[${N}];uniform float uAt;out vec2 vQ;out vec3 vW,vX,vY;out vec4 vK;out float vH;
      void main(){float s=iP.w,da=s-uAt;if(da<-46.||da>330.){gl_Position=vec4(2.,2.,2.,1.);return;}vec3 T=cross(iU.xyz,iR.xyz);vec2 o=vec2(iR.w,iU.w);float sz=(4.6+6.2*iK.x)*mix(.8,1.,iK.w),hit=0.,sp=0.,tear=0.,pull=0.;
        for(int k=0;k<${N};k++){float d=s-uS[k].x;if(d<-420.||d>120.)continue;float R=d>0.?11.*exp(-d/(12.+uS[k].z*.05)):(11.+21.*(1.-exp(d/34.)))*smoothstep(-420.,-190.,d); /* close past the hull first, then flung out behind it */vec2 c=vec2(uS[k].y,-.6),e=o-c;float l=max(length(e),.35);vec2 q=c+e/l*sqrt(l*l+R*R);float w=smoothstep(.4,7.,R);o=q;hit=max(hit,w*exp(min(d,0.)/150.));sp+=w*exp(min(d,0.)/60.)*sign(e.x+.01);float cl=exp(-l*l/140.);tear=max(tear,w*cl*exp(-abs(d+6.)/26.));pull=max(pull,w*(.35+.65*cl)*(1.-exp(min(d-8.,0.)/34.))*exp(min(d,0.)/190.));}
        o.y=max(o.y,-2.+sz*.25);float drift=hit*6.+pull*24.; /* what the hull has torn loose is dragged along behind it, the nearest the furthest */vec3 P=iP.xyz+iR.xyz*o.x+iU.xyz*o.y+T*drift;sz*=1.+.22*hit;vec3 V=uCam-P;float D=length(V);V/=D;vec3 x=normalize(cross(vec3(iU.xyz),V)+1e-4),y=cross(V,x);float a=iK.y*6.2832+sp*.9+uTime*.05,c=cos(a),n=sin(a);vX=x*c+y*n;vY=y*c-x*n;vQ=position.xy;
        vec3 of=(vX*position.x+vY*position.y)*sz;of+=T*dot(of,T)*2.1*tear; /* and drawn out into shreds as the hull goes by */vW=P+of;vH=dot(vW-iP.xyz,iU.xyz);vK=vec4(iK.z*37.,hit,smoothstep(330.,230.,da)*iK.w*smoothstep(2.5,11.,D),sz);gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`,
      fs: `precision highp sampler3D;uniform sampler3D tN3;uniform vec4 uGl[4];uniform vec3 uGlC[4];in vec2 vQ;in vec3 vW,vX,vY;in vec4 vK;in float vH;
      // how much cloud there is at a point of the disc: round heads on round heads, from the same tile of billows as the great cloud
      vec2 vF;float body(vec2 v,float fine){vec3 q=vec3(v*.30,0.)+vec3(vK.x*.37,vK.x*.71,vK.x*.13);vec4 a=textureLod(tN3,q+vec3(0.,0.,vK.y*.05),0.);q.xy+=(a.r-.5)*.10;float d=(1.-dot(v,v))*.95+(a.r-.5)*1.1+(textureLod(tN3,q*1.15+.3,0.).g-.44)*2.1;if(fine>0.)d+=(textureLod(tN3,q*2.9+.6,0.).g-.44)*.95*vF.x+(textureLod(tN3,q*6.7,0.).b-.42)*.40*vF.y; /* each size of detail comes in only once a pixel can hold it: finer than that it would crawl */return d-.26-.16*vK.y;}
      void main(){float r2=dot(vQ,vQ),px=length(vec2(length(dFdx(vQ)),length(dFdy(vQ))));vF=vec2(smoothstep(.050,.014,px),smoothstep(.021,.006,px));if(r2>1.||vK.z<.004)discard;float den=body(vQ,1.);float al=smoothstep(.0,.55,den)*vK.z*smoothstep(1.,.80,r2)*smoothstep(-.4,3.4,vH);al*=al*(3.-2.*al)*.4+.6;if(al<.006)discard;
        vec3 V=normalize(uCam-vW),L=normalize(uSunDir+vec3(0.,.55,0.));vec2 l2=vec2(dot(L,vX),dot(L,vY));float d1=body(vQ+l2*.09,1.),d2=body(vQ+l2*.30,0.);
        float rel=sat(.52+(den-d1)*.75),big=sat(.55-(d2-.35)*.62),l=rel*.55+big*.45,bk=pow(sat(dot(-V,uSunDir)),3.);
        vec3 E=irradiance(vec3(0,1,0));float eL=dot(E,vec3(.3,.55,.15)),sL=dot(uSunE,vec3(.33));vec3 c=eL*mix(vec3(.31,.38,.50),vec3(1.10,1.13,1.19),l*l*.55+l*.45);c+=mix(uSunE,vec3(sL),.58)*(.21*l*l*l+.26*bk*exp(-max(den,0.)*4.5));
        for(int k=0;k<4;k++){vec3 z=uGl[k].xyz-vW;float d2=dot(z,z);vec2 g2=vec2(dot(z,vX),dot(z,vY))/sqrt(d2+1.);c+=uGlC[k]*uGl[k].w*1.1/(d2+30.)*sat(.35+(den-.3)*.3+.5*dot(g2,vQ));}
        oCol=vec4(applyFog(c,vW)*al,al);}` })); const m = this.mesh; m.frustumCulled = false; m.renderOrder = 34; m.name = 'billows'; m.visible = false; scene.add(m); this.track = track;
  }
  /** craft: [{s,u,v}] nearest first; at: where the eye is along the road */
  update(craft, at) { const { s0: a, s1: b } = this.C, on = at > a - 330 && at < b + 60; this.mesh.visible = on; if (!on) return; this.u.uAt.value = at; this.u.uS.value.forEach((q, i) => { const c = craft[i]; c ? q.set(c.s, c.u, c.v, 1) : q.set(-1e5, 0, 0, 0); }); }
}
