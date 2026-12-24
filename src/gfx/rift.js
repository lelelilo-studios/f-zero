// The land of Redwake Rift. Its shape, and the light that reaches every point of it by way of other rock, were worked out beforehand (tools/build_ochra.py) and lie in the vertices.
// What is painted here is the stone itself: beds whose colour goes by height, finer and finer leaves within them, joints, varnish, dust, and wind-blown sand.
import { THREE, U, litMaterial, material } from './lib.js';
import { mesh } from '../load.js';
/** the same slow swell of the beds as dip() in tools/ochra_land.py */
export const BEDS = `float dip(vec2 p){float q=(p.x*.42+p.y*.91)/390.+.13*sin(p.x*.0041+p.y*.0017),i=floor(q),t=min((q-i)*110.,1.);return 6.*sin(p.x*.0021+1.3)+5.*sin(p.y*.0027+.4)+4.*sin((p.x+p.y)*.0013+2.)+.004*p.x-4.+6.5*mix(sin((i-1.)*2.4),sin(i*2.4),t);}
vec4 bed(float h,float w){float x=(h+60.)/700.5;return textureGrad(tBeds,vec2(x,.5),vec2(w/700.5,0.),vec2(0.));}`;
export const STONE = `uniform sampler2D tBeds,tCliff,tSmooth,tSand;uniform float uTop;
${BEDS}
vec3 lean(sampler2D t,vec3 p,vec3 w,out vec3 g){vec3 dx=dFdx(p),dy=dFdy(p);vec3 c=vec3(0);g=vec3(0);if(w.x>0.){vec3 a=textureGrad(t,p.zy,dx.zy,dy.zy).rgb;g+=vec3(0,a.y-.5,a.x-.5)*w.x;c+=a*w.x;}if(w.y>0.){vec3 a=textureGrad(t,p.xz,dx.xz,dy.xz).rgb;g+=vec3(a.x-.5,0,a.y-.5)*w.y;c+=a*w.y;}if(w.z>0.){vec3 a=textureGrad(t,p.xy,dx.xy,dy.xy).rgb;g+=vec3(a.x-.5,a.y-.5,0)*w.z;c+=a*w.z;}return c;}
float n3(vec3 p,vec3 w){float c=0.;if(w.x>0.)c+=vnoise(p.zy)*w.x;if(w.y>0.)c+=vnoise(p.xz)*w.y;if(w.z>0.)c+=vnoise(p.xy)*w.z;return c;}
float line1(float x,float s){return vnoise(vec2(x,s));}
/* one set of leaves: thin beds, light and dark, seen from as far as they are still wider than a pixel */
float leaves(float x,float s,float f){return (line1(x*f,s)-.5)*smoothstep(.9,.25,fwidth(x)*f);}
/* stones lying close, each with its own size, tone and tilt. xy: which way its skin leans here, z: tone, w: 0 in the gaps between them */
vec4 scree(vec2 p){p+=(vec2(vnoise(p*3.1),vnoise(p*3.1+19.))-.5)*.34;vec2 n=floor(p),f=p-n;float m=9.;vec4 o=vec4(0);for(int j=-1;j<2;j++)for(int i=-1;i<2;i++){vec2 g=vec2(i,j),c=n+g;float h=hash12(c+3.),h2=hash12(c+71.);vec2 r=g+vec2(hash12(c),hash12(c+57.))*.8+.1-f;float an=h2*6.283;vec2 q=vec2(r.x*cos(an)+r.y*sin(an),r.y*cos(an)-r.x*sin(an))*vec2(1.,1.35);float R=.34+.42*h*h,d=max(abs(q.x)*.86+abs(q.y)*.5,max(abs(q.y),abs(q.x)*.92))/R;if(d<m){m=d;o=vec4(-r/R*(.35+.65*smoothstep(.35,1.,d))+(vec2(h,h2)-.5)*.7,h2,smoothstep(1.16,.74,d));}}return o;}
/* sand: broad soft tone, ripples that run across the wind and wander, a few larger waves under them. N0 the lie of the land */
void sandy(vec3 P,vec3 N0,float d,out vec3 alb,out vec3 N,out float rough){
  float big=fbm(P.xz*.011),mid=vnoise(P.xz*.09+3.);alb=mix(vec3(.545,.275,.140),vec3(.690,.415,.250),smoothstep(.25,.75,big))*(.90+.20*mid);
  float lee=smoothstep(.80,.93,N0.y);vec2 wd=normalize(vec2(-.86,.5)),q=P.xz;q+=vec2(vnoise(P.xz*.07),vnoise(P.xz*.07+31.))*9.;float a=dot(q,wd)+1.6*vnoise(q*.23+7.)+.35*vnoise(q*1.1);
  N=N0;float px=max(fwidth(a),1e-4);
  {float f=.62,ph=a*f+.8*vnoise(P.xz*.05),k=smoothstep(.7,.2,px*f)*lee;float s=sin(ph*6.2832),c=cos(ph*6.2832);N.xz-=wd*c*.085*k;alb*=1.+.085*s*k;}
  if(d<150.){float f=3.1,ph=a*f+1.7*vnoise(q*.9),k=smoothstep(.55,.14,px*f)*lee*smoothstep(.2,.55,vnoise(P.xz*.035+11.)+.25);float t=fract(ph),s=t<.68?t/.68:(1.-t)/.32;N.xz-=wd*(t<.68?.17:-.36)*k;alb*=1.+(s-.5)*.13*k;
    vec3 g=texture(tSand,P.xz*.41).rgb;float kn=smoothstep(150.,25.,d);N.xz+=(g.rg-.5)*.55*kn;alb*=mix(1.,.45+1.1*g.b,.5*kn);}
  // where the wind has carried off the sand it leaves what it could not lift: a pavement of gravel and small stones, darker than the sand between
  float open=smoothstep(-2620.,-2380.,P.z)+smoothstep(700.,1250.,P.x),gv=smoothstep(.50,.70,fbm(P.xz*.017+5.)+.16*(mid-.5))*lee*(.25+.75*sat(open));if(gv>.01){vec2 q2=P.xz*1.05;float pq=fwidth(q2.x)+fwidth(q2.y),k2=smoothstep(1.1,.3,pq),k1=smoothstep(1.1,.3,pq*.27);vec4 c2=k2>0.?scree(q2):vec4(0,0,.5,.6),c1=k1>0.?scree(q2*.27+3.):vec4(0,0,.5,.6);float st=step(.38,fract(c2.z*5.3))*c2.w*k2,b1=step(.70,fract(c1.z*7.7))*c1.w*k1;vec3 g=mix(vec3(.30,.175,.13),vec3(.42,.29,.23),fract(c2.z*3.1));alb=mix(alb,mix(vec3(.40,.245,.165),g,st)*(1.-.35*k2*(1.-st)*c2.w),gv*.8);alb=mix(alb,vec3(.34,.185,.13)*(.6+.8*fract(c1.z*3.3)),b1*gv);N.xz+=(c2.xy*.5*st+c1.xy*.9*b1)*gv;}
  N=normalize(N);rough=.93;}
`;
/** how high the water stands in the Well */
const POOL = 50.8;
/** the way the cave goes, for its lining. ochra.js fills it in */
export const CAVE = { uCave: { value: Array.from({ length: 6 }, () => new THREE.Vector3(0, -9e3, 0)) }, uWell: { value: new THREE.Vector2(2580.3, -2711.7) } };
export function riftMaterial(tex, extra = {}) {
  return litMaterial({
    defines: { USE_C: '' }, uniforms: { tBeds: { value: tex.beds }, tCliff: { value: tex.cliff }, tSmooth: { value: tex.smooth }, tSand: { value: tex.sand }, uTop: { value: 1.6 }, ...CAVE, ...extra },
    vdecl: 'in float aSand;out float vSand;out float vCave;uniform vec3 uCave[6];uniform vec2 uWell;', vmain: 'vN=nor;vSand=aSand*2.-1.;{vec3 q=(modelMatrix*vec4(pos,1.)).xyz;float m=1e9;for(int i=0;i<5;i++){vec3 a=q-uCave[i],b=uCave[i+1]-uCave[i];a-=b*clamp(dot(a,b)/max(dot(b,b),1.),0.,1.);m=min(m,dot(a,a));}vCave=smoothstep(106.,82.,sqrt(m))*(1.-color.a)*smoothstep(232.,262.,length(q.xz-uWell));}', // the box a tile is stored in is squeezed, its normals are not
    decl: `in float vSand;in float vCave;uniform vec2 uWell;
/* the nearest crystal of a crust: which one it is, and how far its edge is */
vec3 crust(vec2 p){vec2 n=floor(p),f=p-n;float a=9.,b=9.;vec2 h=vec2(0);for(int j=-1;j<2;j++)for(int i=-1;i<2;i++){vec2 g=vec2(i,j),o=vec2(hash12(n+g),hash12(n+g+57.)),r=g+o-f;float d=max(abs(r.x*.87+r.y*.5),max(abs(r.y),abs(r.x*.87-r.y*.5)));if(d<a){b=a;a=d;h=vec2(hash12(n+g+13.),o.x);}else b=min(b,d);}return vec3(h,b-a);}
` + STONE,
    surf: `vec3 N=s.N,P=vW,w=pow(abs(N),vec3(5.));w=max(w/(w.x+w.y+w.z)-.03,0.);w/=w.x+w.y+w.z;float d=length(uCam-P);
    vec3 E=vC.rgb*vC.rgb*uTop;E=mix(vec3(dot(E,vec3(.3,.6,.1))),E,.72);/* red on red on red: eight bits and three bands make it redder than rock gets */
    float big=n3(P*vec3(.013,.016,.013),w),mid=n3(P*vec3(.075,.06,.075)+7.,w);
    float h=P.y+dip(P.xz),hw=h+(big-.5)*2.6+(mid-.5)*1.1,px=max(length(vec3(dFdx(P.y),dFdy(P.y),0.)),d*.0004);vec4 b=bed(hw,px*1.2);vec3 alb=b.rgb;float mass=b.a,steep=1.-smoothstep(.45,.80,abs(N.y));
    // leaves within the beds. In the massive sandstones they lie in tilted sets, one on another, as the dunes they once were
    float st=hw/7.3+.6*big,si=floor(st);vec2 tl=(vec2(hash12(vec2(si,3.)),hash12(vec2(si,8.)))-.5)*mix(.10,.75,mass);float l=P.y+dot(P.xz,tl)+(mid-.5)*1.4+1.2*vnoise(P.xz*.11+si*7.);
    float lf=leaves(l,si,.42)*.55+leaves(l,si+9.,1.35)*.55+leaves(l,si+17.,3.9)*.50+leaves(l,si+23.,10.5)*.42;
    alb*=exp(vec3(.55,.72,.80)*lf*mix(.75,1.15,mass));
    // where a leaf is a little harder it stands out: the slope of its edge bends the light
    vec3 tn=normalize(vec3(tl.x,1.,tl.y));float k1=smoothstep(.5,.12,fwidth(l)*3.9);float e=.10;float dl=(line1((l+e)*1.35,si+9.)-line1((l-e)*1.35,si+9.))*.55+((line1((l+e*.4)*3.9,si+17.)-line1((l-e*.4)*3.9,si+17.))*.8+(line1((l+e*.15)*10.5,si+23.)-line1((l-e*.15)*10.5,si+23.))*.9*smoothstep(90.,20.,d))*k1;
    vec3 Nn=N-(tn-N*dot(tn,N))*dl*(.55+.35*mass)*steep*smoothstep(700.,60.,d);
    // broken rock, from a scan: blocks and ledges in the thin beds, sound skin with hairline cracks in the thick ones
    vec3 g1,g2;float pale=smoothstep(.36,.60,dot(b.rgb,vec3(.3,.6,.1))),fr=(1.-smoothstep(.35,.75,mass+(mid-.5)*.5))*(1.-.65*pale);vec3 q=vec3(P.x,h,P.z);float tone=1.;
    if(fr>.02){vec3 t1=lean(tCliff,q*vec3(.043,.050,.043),w,g1);tone=mix(1.,.30+1.42*t1.b,fr*.85);Nn+=g1*2.1*fr*smoothstep(2600.,300.,d);}
    if(d<900.){vec3 t2=lean(tSmooth,q*vec3(.085,.085,.085)+.3,w,g2);float k=smoothstep(900.,150.,d);tone*=mix(1.,.42+1.18*t2.b,(.65-.35*fr)*k);Nn+=g2*(1.25-.5*fr)*k;}
    if(d<130.){vec3 t3=lean(tSmooth,P*.37+.7,w,g2);float k=smoothstep(130.,25.,d);tone*=mix(1.,.45+1.12*t3.b,.55*k);Nn+=g2*.9*k;}
    alb*=tone;Nn=normalize(Nn);
    // desert varnish: water that ran once in a hundred years left dark manganese runs under the ledges
    float col=n3(P*vec3(.33,.010,.33)+vec3(0,big*2.,0),w)*.55+n3(P*vec3(1.05,.028,1.05)+5.,w)*.45,pat=smoothstep(.44,.66,n3(P*vec3(.021,.013,.021)+31.,w)+(mass-.5)*.18),va=smoothstep(.50,.68,col)*pat*steep*(1.-max(vSand,0.));alb*=mix(vec3(1),vec3(.42,.36,.40),va*.72);
    // skyward skin is bleached, and dust settles on whatever is not steep
    float upw=smoothstep(.10,.55,N.y)*(1.-max(vSand,0.));alb=mix(alb,mix(alb,vec3(dot(alb,vec3(.33)))*vec3(1.10,1.,.98)+.05,.45),upw*.6);
    float dst=smoothstep(.42,.86,N.y+(mid-.5)*.5+(tone-1.)*.12)*(1.-max(vSand,0.));alb=mix(alb,vec3(.60,.345,.205)*(.75+.5*mid),dst*.62);
    alb*=mix(vec3(.93,1.01,1.20),vec3(1.09,1.,.85),smoothstep(.30,.68,n3(P*vec3(.017,.042,.017)+13.,w)));alb=mix(vec3(dot(alb,vec3(.3,.6,.1))),alb,.88);float rough=mix(.86,.62,va);
    // what lies at the foot of a wall, and on any bed too soft to stand upright: broken stone from above, in chutes, with dust between
    float lies=smoothstep(.95,.86,N.y)*smoothstep(.50,.68,N.y),loose=smoothstep(.885,.82,N.y)*sat(smoothstep(-2620.,-2380.,P.z)+smoothstep(700.,1250.,P.x)),scr=max(smoothstep(.05,.55,-vSand),lies*max((1.-smoothstep(.30,.62,mass))*(1.-smoothstep(0.,.25,vSand)),loose*smoothstep(.15,.45,vSand)));/* blown sand lies no steeper than one in one and a half: above that there is only broken stone */if(scr>.01){vec2 q2=P.xz;float ch=vnoise(vec2(q2.x*.045+q2.y*.02,q2.y*.045-q2.x*.02)+40.),cover=smoothstep(.22,.55,ch*.7+mid*.45),pq=max(length(dFdx(q2)),length(dFdy(q2)));float k1=smoothstep(.85,.25,pq*.36),k2=smoothstep(.85,.25,pq*1.15);
      vec3 from=mix(bed(hw+14.+10.*big,2.).rgb,bed(hw+38.,3.).rgb,.35);from=mix(from,vec3(.40,.275,.215),.60);float rag=.62+.75*tone*.5;vec4 c1=k1>0.?scree(q2*.36):vec4(0,0,.5,.6),c2=k2>0.?scree(q2*1.15+9.):vec4(0,0,.5,.6);float big1=step(.42-.30*cover,fract(c1.z*7.31))*c1.w;
      vec3 sm=from*(.68+.50*fract(c2.z*3.7))*mix(1.,mix(.55,1.,c2.w),k2)*rag,lg=from*(.66+.55*fract(c1.z*13.1))*rag,sc=mix(sm,lg,big1*k1);sc=mix(sc,from*.86,(1.-k2)*(1.-big1*k1)*.7);float gap=(1.-big1)*smoothstep(.0,.6,1.-c1.w)*k1;sc*=1.-.35*gap*cover;vec3 dust=vec3(.52,.315,.205)*(.80+.35*mid);float dw=(1.-cover)*.75;sc=mix(sc,dust,dw*(1.-big1*k1*.8));
      vec3 n3_=N;n3_.xz+=(c2.xy*.55*k2*(1.-big1)+c1.xy*.85*big1*k1)*(1.-dw*.6);alb=mix(alb,sc,scr);Nn=normalize(mix(Nn,n3_,scr*.9));rough=mix(rough,.90,scr);}
    float sd=smoothstep(.30,.70,vSand+(mid-.5)*.45+(tone-1.)*.25+.15*smoothstep(.75,.95,N.y))*(1.-loose);if(sd>.003){vec3 sa,sn;float sr;sandy(P,N,d,sa,sn,sr);alb=mix(alb,sa,sd);Nn=normalize(mix(Nn,sn,sd));rough=mix(rough,sr,sd);}
    // the floor of the Well: the water that is left stands at POOL, and every time it sank it left its line of salt on whatever stood in it. Below the lines the mud has dried and split
    float wr=length(P.xz-uWell);if(P.y<76.&&wr<226.){float lv=P.y-${POOL}+.55*(mid-.5)+.25*(tone-1.),in1=smoothstep(226.,205.,wr),wv=fract(lv/1.45+.25*big),salt=smoothstep(0.,.10,wv)*smoothstep(.62,.12,wv)*exp(-max(lv,0.)*.16)*step(0.,lv)*(.35+.65*smoothstep(.30,.65,n3(P*vec3(.21,.05,.21),w))),crust1=smoothstep(3.4,.6,lv)*smoothstep(.30,.62,big*.5+mid*.5);
      if(d<420.){vec2 q3=P.xz*.42;q3+=(vec2(vnoise(q3*1.7),vnoise(q3*1.7+9.))-.5)*.7;vec3 cr=crust(q3);float kp=smoothstep(.9,.25,fwidth(q3.x)+fwidth(q3.y)),ck=smoothstep(.16,.03,cr.z)*kp*smoothstep(9.,2.,lv)*smoothstep(.70,.92,N.y)*in1;alb*=(1.-.62*ck)*mix(1.,.86+.28*cr.x,kp);}
      alb=mix(alb,vec3(.74,.70,.66)*(.75+.35*tone),max(salt*.74,crust1*.80)*in1);float wet=smoothstep(.75,-.15,lv)*in1;alb*=mix(1.,.38,wet);rough=mix(rough,.24,wet);}
    // the cave is lined with small crystals, as the inside of a geode is: a crust of points no two of which lean the same way, with bare rock showing between the patches
    float gl=0.,face=1.;if(vCave>.004){vec2 q2=w.x>max(w.y,w.z)?P.zy:w.y>w.z?P.xz:P.xy;float pa=sat(smoothstep(.36,.60,big*.55+mid*.45+.10*N.y)*1.1)*vCave;vec3 c1=crust(q2*.62),c2=crust(q2*1.9+7.);float k2=smoothstep(.55,.16,fwidth(q2.x+q2.y)*1.9),k0=smoothstep(.75,.22,fwidth(q2.x+q2.y)*.62);/* once a crystal is no wider than a pixel or two only its average is left, or the wall would boil as one flies by */vec2 tl=((c1.xy-.5)*1.15+(c2.xy-.5)*.75*k2)*k0;
      vec3 a1=normalize(cross(N,vec3(.31,.2,.93))),a2=cross(N,a1),cn=normalize(N+a1*tl.x+a2*tl.y);float ed=smoothstep(0.,.16,c1.z)*mix(1.,smoothstep(0.,.2,c2.z),.6*k2);vec3 V=(uCam-P)/d;
      vec3 stone=vec3(dot(alb,vec3(.4,.4,.2)))*vec3(1.10,.92,.98)*.8+.03,dz=mix(vec3(.40,.35,.46),vec3(.72,.68,.80),c1.x*.6+c2.y*.4)*mix(.42,1.,ed);
      alb=mix(alb,mix(stone,dz,pa),vCave);Nn=normalize(mix(Nn,cn,pa));rough=mix(rough,.22,pa);face=mix(1.,.45+1.1*fract(c1.x*7.3+c2.x*3.1+dot(V,cn)*.9),pa*k0);gl=pa*pow(sat(1.-abs(fract(c2.x*9.+dot(V,cn)*2.6)-.5)*2.2),9.)*k2+pa*.5*pow(sat(1.-abs(fract(c1.x*5.+dot(V,cn)*1.7)-.5)*2.2),10.)*k0;}
    s.albedo=clamp(alb,vec3(.012),vec3(.80));s.N=Nn;s.rough=rough;s.spec=vec3(.032);
    // the light worked out beforehand arrives square to the coarse surface; what the grain does to it is guessed from how far it leans
    float ln=dot(Nn,N);gAmb=E*(.70+.30*ln+.22*(Nn.y-N.y))*mix(.62,1.06,sat(tone*.5+.25))*face;gWall0=E;if(gl>0.)s.emissive+=E*gl*1.9;s.sky=.15;
    // the sun map covers the stretch ahead; beyond it the vertices know whether the sun reaches them
    vec3 sp=(uShadowMS*vec4(P,1.)).xyz;vec2 ed=min(sp.xy,1.-sp.xy);float in1=smoothstep(.0,.035,min(ed.x,ed.y))*step(sp.z,1.);s.shadow=smoothstep(-.02,.22,dot(N,uSunDir))*mix(vC.a,1.,in1);`,
  });
}
/** the last open water on Ochra: a pool on the floor of the Well, still enough to hold the whole round of sky above it */
export function buildPool() {
  const g = new THREE.CircleGeometry(168, 96).rotateX(-Math.PI / 2).translate(2580.3, POOL, -2711.7), m = new THREE.Mesh(g, material({ transparent: true, depthWrite: false, uniforms: { uWell: CAVE.uWell }, vs: 'out vec3 vP;void main(){vP=position;gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}', pre: '', fs: `in vec3 vP;uniform vec2 uWell;
    float hw(vec2 p){return vnoise(p*.55+uTime*vec2(.21,.13))*.5+vnoise(p*1.7-uTime*vec2(.17,.33))*.22+vnoise(p*4.6+uTime*.6)*.06;}
    void main(){vec3 e=uCam-vP;float d=length(e);vec3 V=e/d;vec2 q=vP.xz;float h0=hw(q),k=smoothstep(520.,60.,d)*.045+.010;vec3 n=normalize(vec3((h0-hw(q+vec2(.35,0)))*k/.35*3.,1.,(h0-hw(q+vec2(0,.35)))*k/.35*3.)),r=reflect(-V,n);r.y=max(r.y,.02);
      /* up to the rim the mirror holds the wall, red below and gold where the sun is on it, and above it the sky */
      float t=(300.-vP.y)/r.y;vec2 x=vP.xz+r.xz*t-uWell;float rad=length(x),up=smoothstep(262.,226.,rad);vec2 o=vP.xz-uWell,rx=normalize(r.xz+1e-5);float b=dot(o,rx),s=-b+sqrt(max(0.,b*b-dot(o,o)+222.*222.)),y=vP.y+r.y/max(length(r.xz),1e-4)*s;vec3 wall=mix(vec3(.30,.115,.065),vec3(.62,.36,.20),vnoise(vec2(y*.11,1.)))*(irradiance(vec3(0,1,0))*.30+uSunE*.16*smoothstep(110.,230.,y)*sat(-dot(rx,normalize(uSunDir.xz))*.8+.35)*uSunK);
      vec3 mir=mix(wall,envSample(r,.06),up);float f=.03+.97*pow(1.-sat(dot(V,n)),5.);vec3 sky=irradiance(vec3(0,1,0))*.55;float deep=smoothstep(150.,40.,length(o))*.6+.4*vnoise(q*.02+3.);vec3 body=mix(vec3(.050,.30,.27),vec3(.006,.085,.12),deep)*sky;oCol=vec4(applyFog(body*(1.-f)+mir*max(f,.10)*1.15,vP),mix(.80,.95,f));}` }));
  m.name = 'pool'; m.renderOrder = 28; m.matrixAutoUpdate = false; g.computeBoundingSphere(); return m;
}
/** tiles with three meshes each. land.bin has what the title needs; full(): the fine meshes of the rest of the lap */
export async function buildLand(meta, buf, tex) {
  const mat = riftMaterial(tex); mat.uniforms.uTop.value = meta.top; const group = new THREE.Group(); group.name = 'land'; const wait = [], unit = new THREE.Sphere(new THREE.Vector3(.5, .5, .5), Math.sqrt(3) / 2), box = new THREE.Box3(new THREE.Vector3(0, 0, 0), new THREE.Vector3(1, 1, 1));
  const geo = d => { const g = new THREE.BufferGeometry(), ib = new THREE.InterleavedBuffer(d.nor, 4); g.setAttribute('position', new THREE.BufferAttribute(d.pos, 4, true)); g.setAttribute('normal', new THREE.InterleavedBufferAttribute(ib, 3, 0, true)); g.setAttribute('aSand', new THREE.InterleavedBufferAttribute(ib, 1, 3, true)); g.setAttribute('color', new THREE.BufferAttribute(d.col, 4, true)); g.setIndex(new THREE.BufferAttribute(d.idx, 1)); g.boundingSphere = unit; g.boundingBox = box; return g; };
  const fit = (o, m) => { o.matrix.makeScale(m.hi[0] - m.lo[0], m.hi[1] - m.lo[1], m.hi[2] - m.lo[2]).setPosition(...m.lo); o.matrixWorldNeedsUpdate = true; };
  const tiles = await Promise.all(meta.tiles.map(async t => {
    const g = await Promise.all(t.m.map(async (m, i) => m.late ? null : geo(await mesh(m, buf)))), o = new THREE.Mesh(g[1], mat), a = t.m[0]; o.name = 'land'; o.matrixAutoUpdate = false; fit(o, t.m[1]); group.add(o); const T = { o, g, m: t.m, l: 1, size: t.size, lo: a.lo, hi: a.hi }; if (!g[0]) wait.push(T); return T; }));
  const put = (T, l) => { if (l === 0 && !T.g[0]) l = 1; if (T.l === l) return; T.l = l; T.o.geometry = T.g[l]; fit(T.o, T.m[l]); };
  const dist = (T, x, y, z) => { const q = (v, i) => Math.max(T.lo[i] - v, 0, v - T.hi[i]); return Math.hypot(q(x, 0), q(y, 1), q(z, 2)); }, K = { near: 300, far: 1050 };
  /** every tile as fine as (x,y,z) needs it. k stretches the distances */
  const pick = (x, y, z, k = 1) => { for (const T of tiles) { const d = dist(T, x, y, z) / k / Math.max(1, T.size / 256), h = [T.l === 0 ? 1.12 : 1, T.l <= 1 ? 1.1 : 1]; put(T, d < K.near * h[0] ? 0 : d < K.far * h[1] ? 1 : 2); } };
  const full = async (buf, seen) => { for (const T of wait) { const g = geo(await mesh(T.m[0], buf)); await seen(g); T.g[0] = g; } wait.length = 0; };
  return { group, mat, tiles, pick, full, K };
}
