// Light standing up off the road beside every boost pad and charging strip. A plate lying flat is a sliver at 900 km/h; these can be read from far off, and they answer when a craft goes through.
import { THREE, material } from './lib.js';
import { TU } from './trackmesh.js';
import { PAD } from '../sim.js';
export function buildBeacons(track) {
  const P = [], A = [], B = [], I = [], f = track.newFrame();
  /** a wall of light along the road from s0 to s1 at lateral u. kind 0 pad, 1 strip; id into uPadT / unused */
  const wall = (s0, s1, u, H, kind, id, side, step) => { const n = Math.max(2, Math.ceil((s1 - s0) / step)), b = P.length / 3; for (let i = 0; i <= n; i++) { const s = s0 + (s1 - s0) * i / n; track.surface(track.wrap(s), u, f); for (const e of [0, 1]) { P.push(f.p[0] + f.u[0] * (.04 + H * e) + f.r[0] * side * .5 * e, f.p[1] + f.u[1] * (.04 + H * e) + f.r[1] * side * .5 * e, f.p[2] + f.u[2] * (.04 + H * e) + f.r[2] * side * .5 * e); A.push(s - s0, H * e, s1 - s0, H); B.push(kind, id, s, side); } } for (let i = 0; i < n; i++) { const a = b + i * 2; I.push(a, a + 2, a + 1, a + 1, a + 2, a + 3); } };
  track.pads.forEach(([s, u], i) => { for (const e of [-1, 1]) wall(s - PAD[0], s + PAD[0], u + e * PAD[1], 2.5, 0, i, e, 2); });
  for (const [a, b, u0, u1] of track.charge) { wall(a, b, u0, 2.3, 1, 0, -1, 4); wall(a, b, u1, 2.3, 1, 0, 1, 4); }
  const G = new THREE.BufferGeometry(); G.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); G.setAttribute('aA', new THREE.Float32BufferAttribute(A, 4)); G.setAttribute('aB', new THREE.Float32BufferAttribute(B, 4)); G.setIndex(I);
  const m = new THREE.Mesh(G, material({
    transparent: true, depthWrite: false, side: THREE.DoubleSide, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, uniforms: { uPadT: TU.uPadT, uOn: TU.uOn, uPace: TU.uPace },
    vs: `in vec4 aA,aB;uniform float uPadT[${track.pads.length}];uniform vec4 uOn;out vec4 vA,vB;out float vH,vD;void main(){vA=aA;vB=aB;vH=0.;if(aB.x<.5){float h=uTime-uPadT[int(aB.y+.5)];vH=h>0.?exp(-h*2.6):0.;}else vH=uOn.z*exp(-pow((aB.z-uOn.x-3.)/16.,2.));vec4 p=vec4(position,1.);vD=length(uCam-position);gl_Position=projectionMatrix*viewMatrix*p;}`,
    fs: `in vec4 vA,vB;in float vH,vD;uniform float uPace;void main(){float x=vA.x,y=vA.y/vA.w,end=min(x,vA.z-x);vec3 c;float near=smoothstep(2.,9.,vD),far=1./(1.+vD*.006);
      if(vB.x<.5){float q=(x-abs(y-.42)*2.2)/3.5-uTime*2.4,ch=fract(q),w=fwidth(q)+uPace*.06,cv=smoothstep(0.,.08+w,ch)*smoothstep(.55+w,.42-w*.5,ch);cv=mix(cv,.45,smoothstep(.4,1.,w));float fade=pow(max(0.,1.-y),1.5-vH)*smoothstep(0.,.8,end),foot=exp(-y*16.);
        c=vec3(1.,.045,.38)*(cv*(.75+1.6*vH)+.10+.35*vH)*fade+vec3(1.,.35,.60)*foot*(1.1+3.*vH)*smoothstep(0.,.3,end);}
      else{float s=vB.z,wv=pow(.5+.5*sin(s*.16-uTime*8.),4.),fade=pow(max(0.,1.-y),1.7)*smoothstep(0.,3.,end),foot=exp(-y*14.);
        // beads of charge climbing the curtain
        vec2 g=vec2(s*1.1,y*3.2-uTime*(.9+.5*hash12(vec2(floor(s*1.1),3.))));vec2 id=floor(g),f=fract(g)-.5;float px=fwidth(s)*1.1+uPace*.5,b=smoothstep(.16+px*.6,.04,abs(f.x))*smoothstep(.5,.1,abs(f.y))*step(.62,hash12(id))/(1.+px*4.);
        c=vec3(.03,1.,.50)*((.07+.42*wv+1.5*vH)*fade+b*(1.6+5.*vH)*(1.-y))+vec3(.30,1.,.72)*foot*(.55+1.1*wv+3.*vH);}
      oCol=vec4(c*near*far,0.);}`,
  })); m.frustumCulled = false; m.renderOrder = 18; m.matrixAutoUpdate = false; m.name = 'beacons'; return m;
}
