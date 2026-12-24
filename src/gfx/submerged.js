// Going fast under water. A hull at this speed tears a hole in the sea: the water parts at the nose, runs round the craft as a bright glassy skin and falls
// shut behind it in a boil of bubbles that hang in the wake.
import { THREE, material } from './lib.js';
const N = 8, KEEP = { blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendEquation: THREE.AddEquation, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, transparent: true, depthWrite: false, side: THREE.DoubleSide };
export class Submerged {
  constructor(scene) {
    const grid = (n, m) => { const P = [], I = []; for (let j = 0; j <= m; j++) for (let i = 0; i <= n; i++) P.push(i / n, j / m, 0); for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) { const a = j * (n + 1) + i; I.push(a, a + 1, a + n + 2, a, a + n + 2, a + n + 1); } const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setIndex(I); return g; };
    const at = (g, o, n) => { const a = {}; for (const [k, s] of Object.entries(o)) { a[k] = new THREE.InstancedBufferAttribute(new Float32Array(n * s), s); a[k].setUsage(THREE.DynamicDrawUsage); g.setAttribute(k, a[k]); } g.instanceCount = 0; return a; };
    const add = (g, m, order, name) => { const o = new THREE.Mesh(g, m); o.frustumCulled = false; o.renderOrder = order; o.name = name; o.userData.rare = true; scene.add(o); return o; }; this.uRun = { value: 0 };
    const FR = `in vec4 iA,iB,iC;in vec2 iD;`; // place + strength, right + half width, up + run of its own, length + brightness
    { const g = grid(44, 40); this.a = at(g, { iA: 4, iB: 4, iC: 4, iD: 2 }, N); this.g = g;
      this.shell = add(g, material({ ...KEEP, vs: FR + `out vec2 vQ;out vec3 vW,vN;out vec3 vD;out float vH;
        vec3 shape(float a,float l,float k,float hw,float run,float L){float z=2.95-l*L,b=min(l*L/3.6,1.),r=sqrt(max(0.,1.-sq(1.-b))),tl=smoothstep(.30,1.,l);float n=vnoise(vec2(a*1.9+run*.02,z*.55+run))+.6*vnoise(vec2(a*4.1,z*1.3+run*1.7))-.8;r*=1.+tl*.55+n*(.04+.34*tl);float x=cos(a)*r*(hw*1.16+.10),y=sin(a)*r*.80;return vec3(x,max(y,-.52)+.06+tl*tl*.5,z);}
        void main(){float a=position.x*6.2831853,l=position.y,k=iA.w,L=6.5+11.*k;vec3 F=cross(iC.xyz,iB.xyz),p=shape(a,l,k,iB.w,iC.w,L),pa=shape(a+.08,l,k,iB.w,iC.w,L)-p,pl=shape(a,l+.012,k,iB.w,iC.w,L)-p,n=normalize(cross(pl,pa)+1e-6);mat3 M=mat3(iB.xyz,iC.xyz,F);vW=iA.xyz+M*p;vN=M*n;vQ=vec2(a,l);vD=vec3(k,iC.w,iD.y);vH=iD.x;gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`,
        fs: `in vec2 vQ;in vec3 vW,vN,vD;in float vH;void main(){vec3 V=uCam-vW;float D=length(V);V/=D;vec3 n=normalize(vN);float nv=abs(dot(n,V)),f=pow(1.-nv,mix(5.2,2.6,smoothstep(.25,.75,vQ.y))),l=vQ.y,k=vD.x,run=vD.y;float z=l*(6.5+11.*k);
          float wrap=smoothstep(5.9,6.2831,vQ.x);vec2 q=vec2(vQ.x*2.2,z*.33-run*.9);float s0=vnoise(vec2(q.x*2.1,q.y))*.55+vnoise(vec2(q.x*5.3,q.y*2.3))*.45,q2=vQ.x-6.2831853,s1=vnoise(vec2(q2*2.2*2.1,q.y))*.55+vnoise(vec2(q2*2.2*5.3,q.y*2.3))*.45,st=mix(s0,s1,wrap);
          /* the same skin, but of glowing air: coming back from space the craft drives a bow of fire before it */
          if(vH>.001){float fl=vnoise(vec2(vQ.x*3.,z*.8-run*2.6))*.6+vnoise(vec2(vQ.x*8.,z*2.-run*4.))*.4;fl=mix(fl,vnoise(vec2((vQ.x-6.2831853)*3.,z*.8-run*2.6))*.6+vnoise(vec2((vQ.x-6.2831853)*8.,z*2.-run*4.))*.4,wrap);float g=exp(-l*7.)*1.2+f*exp(-l*3.7)*(.22+1.75*smoothstep(.34,.72,fl))+smoothstep(.55,.95,fl)*exp(-l*3.2)*.5;g*=smoothstep(0.,.006,l)*smoothstep(1.6,4.6,D)*vH*(.35+.65*pow(1.-nv,1.2));vec3 c=mix(vec3(1.,.16,.02),vec3(1.,.62,.30),smoothstep(.10,.9,g))*g*5.5;oCol=vec4(c,sat(g)*.30);return;}
          float tail=smoothstep(.34,.98,l),tear=smoothstep(.62+.25*tail,.40+.30*tail,1.-st+.0)*1.,foam=smoothstep(.50,.78,st+.22*tail);
          vec3 up=irradiance(vec3(0,1,0)),lit=vec3(.46,.82,.88)*vD.z;vec3 R=reflect(-V,n);float glint=smoothstep(.35,.95,R.y)*f;
          float al=(f*.60+foam*(.05+.40*tail)*(.40+.60*f)+.008)*smoothstep(0.,.05,l)*(1.-smoothstep(.72,1.,l+.22*(st-.5)))*smoothstep(1.6,4.6,D)*sat(k*1.6);al*=mix(.42+.58*f,1.,smoothstep(.34,.62,l));
          vec3 c=lit*(.55+.9*foam+1.3*glint)+vec3(.75,1.,1.)*vD.z*pow(f,3.)*.8;c+=vec3(.8,1.,1.)*vD.z*exp(-l*26.)*1.4;if(al<.004)discard;oCol=vec4(c*al,al*.72);}` }), 37, 'cavity'); }
    // where the pressure falls lowest the water boils: a white rope of bubbles spins off each wing tip, and a softer one out of each pod
    { const P = [], I = [], m = 72; for (let j = 0; j < 4; j++) { const b = P.length / 3; for (let i = 0; i <= m; i++) P.push(-1, i / m, j, 1, i / m, j); for (let i = 0; i < m; i++) { const a = b + i * 2; I.push(a, a + 1, a + 3, a, a + 3, a + 2); } }
      const g = this.gR = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setIndex(I); for (const k in this.a) g.setAttribute(k, this.a[k]); g.instanceCount = 0;
      this.ropes = add(g, material({ ...KEEP, uniforms: { uT2: { value: 0 } }, vs: FR + `out vec3 vQ;out vec4 vK;out vec3 vW;
        vec3 line(float l,float e,float tp,float k){float z=mix(-2.05,-2.75,1.-tp)-l*(9.+13.*k),r=(.03+.34*smoothstep(0.,.8,l))*tp+.05*l,a=e*(l*(9.+13.*k)*1.15+iC.w*2.2);vec2 wob=vec2(vnoise(vec2(l*7.+iC.w*.9,e*3.+tp))-.5,vnoise(vec2(l*7.+iC.w*.9+9.,e*5.+tp))-.5)*l*1.5;return iA.xyz+iB.xyz*(e*iB.w*mix(.60,1.06-.10*l,tp)+cos(a)*r+wob.x)+iC.xyz*(mix(.02,.20,tp)+sin(a)*r+wob.y+l*.5)+cross(iC.xyz,iB.xyz)*z;}
        void main(){float j=position.z,l=position.y,e=mod(j,2.)<.5?-1.:1.,tp=step(j,1.5),k=iA.w;vec3 p=line(l,e,tp,k),t=normalize(line(l+.01,e,tp,k)-line(max(l-.01,0.),e,tp,k)+1e-5),V=normalize(uCam-p),x=normalize(cross(t,V)+1e-5);float w=mix(.10+.62*smoothstep(0.,.7,l),.035+.30*smoothstep(0.,.55,l),tp);p+=x*position.x*w;vW=p;vQ=vec3(position.x,l,j);vK=vec4(iD.x>.001?0.:k,iC.w,iD.y,tp);gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}`,
        fs: `in vec3 vQ;in vec4 vK;in vec3 vW;void main(){float D=length(uCam-vW),l=vQ.y,L=9.+13.*vK.x,z=l*L-vK.y*1.6;vec2 q=vec2(vQ.x*1.5+vQ.z*7.,z*1.1);float n=vnoise(q)*.45+vnoise(q*vec2(2.7,2.3)+3.)*.33+vnoise(q*vec2(6.,5.)+9.)*.22,e=1.-abs(vQ.x);float a=smoothstep(0.,.55,e+(n-.5)*.9)*smoothstep(mix(.30,.18,vK.w)+.34*l,.72,n+.30*(1.-l));a*=smoothstep(0.,.02,l)*smoothstep(1.,.45,l)*smoothstep(2.,4.6,D)*sat(vK.x*1.5)*mix(.55,.92,vK.w);if(a<.004||vK.x<.001)discard;vec3 c=vec3(.62,.97,1.)*vK.z*(.55+1.0*smoothstep(.35,.75,n))*(.75+.35*vQ.x*.0+.35*e);oCol=vec4(c*a,a*.85);}` }), 38, 'ropes'); }
  }
  /** list: [{pos, right, up, half, k (0..1), run}] of craft in the water; light: how bright it is down here */
  update(list, light) {
    const A = this.a; let n = 0; for (const c of list) { if (n >= N) break; A.iA.array.set([c.pos.x, c.pos.y, c.pos.z, c.k], n * 4); A.iB.array.set([c.right.x, c.right.y, c.right.z, c.half], n * 4); A.iC.array.set([c.up.x, c.up.y, c.up.z, c.run], n * 4); A.iD.array.set([c.heat || 0, light], n * 2); n++; }
    this.g.instanceCount = this.gR.instanceCount = n; this.shell.visible = this.ropes.visible = n > 0; if (n) for (const a of Object.values(A)) a.needsUpdate = true;
  }
}
