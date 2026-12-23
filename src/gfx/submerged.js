// Going fast under water. A hull at this speed tears a hole in the sea: the water parts at the nose, runs round the craft as a bright glassy skin and falls
// shut behind it in a boil of bubbles that hang in the wake. Two lamps come on at the nose and the murk shows their beams. The beams also work in cloud.
import { THREE, material } from './lib.js';
const N = 8, KEEP = { blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendEquation: THREE.AddEquation, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, transparent: true, depthWrite: false, side: THREE.DoubleSide };
const ADD = { ...KEEP, blendDst: THREE.OneFactor };
export class Submerged {
  constructor(scene) {
    const grid = (n, m) => { const P = [], I = []; for (let j = 0; j <= m; j++) for (let i = 0; i <= n; i++) P.push(i / n, j / m, 0); for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) { const a = j * (n + 1) + i; I.push(a, a + 1, a + n + 2, a, a + n + 2, a + n + 1); } const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setIndex(I); return g; };
    const at = (g, o, n) => { const a = {}; for (const [k, s] of Object.entries(o)) { a[k] = new THREE.InstancedBufferAttribute(new Float32Array(n * s), s); a[k].setUsage(THREE.DynamicDrawUsage); g.setAttribute(k, a[k]); } g.instanceCount = 0; return a; };
    const add = (g, m, order, name) => { const o = new THREE.Mesh(g, m); o.frustumCulled = false; o.renderOrder = order; o.name = name; scene.add(o); return o; }; this.uRun = { value: 0 };
    const FR = `in vec4 iA,iB,iC;in vec2 iD;`; // place + strength, right + half width, up + run of its own, length + brightness
    { const g = grid(44, 40); this.a = at(g, { iA: 4, iB: 4, iC: 4, iD: 2 }, N); this.g = g;
      this.shell = add(g, material({ ...KEEP, vs: FR + `out vec2 vQ;out vec3 vW,vN;out vec3 vD;
        vec3 shape(float a,float l,float k,float hw,float run,float L){float z=2.95-l*L,b=min(l*L/3.6,1.),r=sqrt(max(0.,1.-sq(1.-b))),tl=smoothstep(.30,1.,l);float n=vnoise(vec2(a*1.9+run*.02,z*.55+run))+.6*vnoise(vec2(a*4.1,z*1.3+run*1.7))-.8;r*=1.+tl*.55+n*(.04+.34*tl);float x=cos(a)*r*(hw*1.16+.10),y=sin(a)*r*.80;return vec3(x,max(y,-.52)+.06+tl*tl*.5,z);}
        void main(){float a=position.x*6.2831853,l=position.y,k=iA.w,L=6.5+11.*k;vec3 F=cross(iC.xyz,iB.xyz),p=shape(a,l,k,iB.w,iC.w,L),pa=shape(a+.08,l,k,iB.w,iC.w,L)-p,pl=shape(a,l+.012,k,iB.w,iC.w,L)-p,n=normalize(cross(pl,pa)+1e-6);mat3 M=mat3(iB.xyz,iC.xyz,F);vW=iA.xyz+M*p;vN=M*n;vQ=vec2(a,l);vD=vec3(k,iC.w,iD.y);gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`,
        fs: `in vec2 vQ;in vec3 vW,vN,vD;void main(){vec3 V=uCam-vW;float D=length(V);V/=D;vec3 n=normalize(vN);float nv=abs(dot(n,V)),f=pow(1.-nv,2.6),l=vQ.y,k=vD.x,run=vD.y;float z=l*(6.5+11.*k);
          float wrap=smoothstep(5.9,6.2831,vQ.x);vec2 q=vec2(vQ.x*2.2,z*.33-run*.9);float s0=vnoise(vec2(q.x*2.1,q.y))*.55+vnoise(vec2(q.x*5.3,q.y*2.3))*.45,q2=vQ.x-6.2831853,s1=vnoise(vec2(q2*2.2*2.1,q.y))*.55+vnoise(vec2(q2*2.2*5.3,q.y*2.3))*.45,st=mix(s0,s1,wrap);
          float tail=smoothstep(.34,.98,l),tear=smoothstep(.62+.25*tail,.40+.30*tail,1.-st+.0)*1.,foam=smoothstep(.50,.78,st+.22*tail);
          vec3 up=irradiance(vec3(0,1,0)),lit=vec3(.34,.80,.86)*vD.z;vec3 R=reflect(-V,n);float glint=smoothstep(.35,.95,R.y)*f;
          float al=(f*.62+foam*(.12+.42*tail)*(.45+.55*f)+.02)*smoothstep(0.,.05,l)*(1.-smoothstep(.72,1.,l+.22*(st-.5)))*smoothstep(1.6,4.6,D)*sat(k*1.6);al*=mix(.42+.58*f,1.,smoothstep(.34,.62,l));
          vec3 c=lit*(.55+.9*foam+1.3*glint)+vec3(.75,1.,1.)*vD.z*pow(f,3.)*.8;c+=vec3(.8,1.,1.)*vD.z*exp(-l*26.)*1.4;if(al<.004)discard;oCol=vec4(c*al,al*.72);}` }), 37, 'cavity'); }
    { const g = grid(20, 12); this.b = at(g, { iA: 4, iB: 4, iC: 4, iD: 2 }, 6); this.gb = g;
      this.beam = add(g, material({ ...ADD, vs: `in vec4 iA,iB,iC;in vec2 iD;out vec2 vQ;out vec3 vW,vN;out float vI;void main(){float a=position.x*6.2831853,l=position.y;vec3 F=cross(iC.xyz,iB.xyz);float r=.07+l*l*.4+l*2.7,z=l*iD.x;vec3 n=iB.xyz*cos(a)+iC.xyz*sin(a);vW=iA.xyz+F*z+n*r*vec3(1.);vN=n;vQ=vec2(a,l);vI=iD.y;gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`,
        fs: `in vec2 vQ;in vec3 vW,vN;in float vI;void main(){vec3 V=normalize(uCam-vW);float f=pow(abs(dot(normalize(vN),V)),2.2),l=vQ.y;float n=.62+.75*vnoise(vW.xz*.55+vW.y*.4+uTime*.3);oCol=vec4(vec3(.62,.95,1.)*vI*f*n*exp(-l*3.4)*(1.-l)*smoothstep(0.,.03,l),0.);}` }), 39, 'beams'); }
  }
  /** list: [{pos, right, up, half, k (0..1), run}] of craft in the water; beams: k of the player's lamps, noses [Vector3], light: how bright it is down here */
  update(list, beams, light) {
    const A = this.a; let n = 0; for (const c of list) { if (n >= N) break; A.iA.array.set([c.pos.x, c.pos.y, c.pos.z, c.k], n * 4); A.iB.array.set([c.right.x, c.right.y, c.right.z, c.half], n * 4); A.iC.array.set([c.up.x, c.up.y, c.up.z, c.run], n * 4); A.iD.array.set([0, light], n * 2); n++; }
    this.g.instanceCount = n; this.shell.visible = n > 0; if (n) for (const a of Object.values(A)) a.needsUpdate = true; const B = this.b; n = 0; if (beams && beams.k > .01) for (const p of beams.at) { B.iA.array.set([p.x, p.y, p.z, 1], n * 4); B.iB.array.set([beams.right.x, beams.right.y, beams.right.z, 1], n * 4); B.iC.array.set([beams.up.x, beams.up.y, beams.up.z, 1], n * 4); B.iD.array.set([beams.len, beams.k], n * 2); n++; }
    this.gb.instanceCount = n; this.beam.visible = n > 0; if (n) for (const a of Object.values(B)) a.needsUpdate = true;
  }
}
