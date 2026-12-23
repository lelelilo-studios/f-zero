// From the sea to the edge of space and back in one unbroken view.
// The road climbs five kilometres. The eye climbs with it metre for metre for the first fifteen hundred, and from there on the height it stands for runs ahead of the
// road's, a little at first, to a hundred and five kilometres at the top. Nothing is swapped on the way. The islands and the sea stay where they are and are looked at from
// that height; once a cliff is only a few pixels tall a picture of the very same ground, taken from straight above when the game starts, takes over on a globe of the true size.
// The air is worked out every frame for the height the eye is at: how blue, how dark overhead, how thick along the ground, how thin at the rim.
import { THREE, U, GLSL_COMMON, material } from './lib.js';
import { draw } from './fullscreen.js';
export const AIR = 350;                        // from this height (metres of road) on the globe is drawn under and beyond the near sea
const S = value => ({ value }), ss = (a, b, x) => { x = Math.min(1, Math.max(0, (x - a) / (b - a))); return x * x * (3 - 2 * x); }, A = 4.5, N0 = Math.exp(A) - 1 - A;
const NEAR = [0, 330, 2100], WIDE = [0, 400, 13200];       // the two pictures of the ground: centre and half the side, in metres
/** a triangle over the whole picture; vD: the direction each pixel looks in */
export const RAY_VS = 'uniform mat4 uRay;out vec3 vD;void main(){gl_Position=vec4(position.xy,.9999999,1);vec4 a=uRay*vec4(position.xy,1,1);vD=a.xyz/a.w;}';
export const OU = { uRay: S(new THREE.Matrix4()), tOrbit: S(null), tTr: S(null), tSV: S(null), tGA: S(null), tGB: S(null), uAirF: S(new THREE.Vector4()), uSunB: S(new THREE.Vector3(1, 1, 1)), tN3: S(null), uCu: S(0), uUp: S(.17) };
/** the altitude in metres that a height on the road stands for */
export function altitude(y) { const v = U.uVy.value, t = Math.min(1, Math.max(0, (y - v.x) / (v.y - v.x))); return y + v.z * (Math.exp(A * t) - 1 - A * t) / N0; }
let base = null; const SPACE = new THREE.Vector3(3.8, 3.65, 3.45);
/** y: height of the eye. Sets how high that is (km), how much of the way to space, how much haze to reckon with, and the strength of the sun at that height */
export function setAltitude(y) {
  if (!base) { base = U.uSunE.value.clone(); OU.uSunB.value = base; } U.uHaze.value.set(.32, .45, .63); const H = altitude(y) / 1000, lift = ss(4, 40, H); OU.uUp.value = .17 + .24 * lift; /* the light on the world below: later in the day at sea level than from space, or every cloud would be brown */ const sp = 1 - Math.exp(-Math.max(0, H - 1.6) / 11); U.uOrb.value.set(H, sp, y > AIR ? 1 : 0, ss(.35, 1.1, H)); U.uSunE.value.copy(base).lerp(SPACE, 1 - Math.exp(-Math.max(0, H - .8) / 6)); return H;
}
const PHYS = /* glsl */`
const float RP=6371.,RA=6481.;const vec3 BR=vec3(.005802,.013558,.0331),BO=vec3(.00065,.001881,.000085);const float BM=.0105,BME=.0118;const vec3 ES=vec3(6.1,5.85,5.5);
vec3 ext(float h,out vec3 r,out float m){h=max(h,0.);r=BR*exp(-h/8.);m=BM*exp(-h/1.15);return r+BME*exp(-h/1.15)+BO*max(0.,1.-abs(h-25.)/15.);}
float outer(float r,float mu){return max(0.,-r*mu+sqrt(max(0.,r*r*(mu*mu-1.)+RA*RA)));}
vec2 trUV(float r,float mu){float H=sqrt(RA*RA-RP*RP),p=sqrt(max(0.,(r-RP)*(r+RP))),d=outer(r,mu),a=RA-r,b=p+H;return vec2((d-a)/(b-a),p/H);}
`;
const SKYLOOK = /* glsl */`uniform sampler2D tTr,tSV;
vec3 trans(float r,float mu){return texture(tTr,trUV(r,mu)*vec2(255./256.,63./64.)+vec2(.5/256.,.5/64.)).rgb;}
/* how far below level the horizon lies */
float dipAt(float H){return asin(min(1.,sqrt(H*(2.*RP+H))/(RP+H)));}
vec3 airLight(vec3 d){float H=max(uOrb.x,.02),dip=dipAt(H),el=asin(clamp(d.y,-1.,1.)),x=el+dip,v=x>0.?.5+.5*max(sqrt(x/(1.5708+dip)),1./128.):.5-.5*max(sqrt(-x/(1.5708-dip)),1./128.);vec2 h=d.xz/max(length(d.xz),1e-5),s=normalize(uSunDir.xz);float c=clamp(dot(h,s),-1.,1.),u=sqrt(acos(c)/PI);vec3 a=texture(tSV,vec2(u*(127./128.)+.5/128.,v)).rgb;/* away from the sun the low air is white, not straw: what the many turns of the light in it add, that the table leaves out */float w=smoothstep(.55,1.05,a.r/max(a.b,1e-5))*smoothstep(1.5,8.,H)*(1.-.8*pow(sat(c),5.));return mix(a,dot(a,vec3(.25,.6,.15))*vec3(.90,1.,1.12),w);}
`;
export const ORBIT_GLSL = PHYS + SKYLOOK + /* glsl */`
uniform sampler2D tOrbit;uniform highp sampler3D tN3;uniform float uCu;
/* how high the heaps of fair-weather cloud stand at a place on the map (km), 0..1: clusters some miles across, made of cells, with wide clear lanes. None over the circuit */
float cuH(vec2 q){float r=length(q-vec2(.3,-.7));if(r<3.)return 0.;q+=vec2(uTime*.003,0.);vec2 w=vec2(vnoise(q*.31+2.),vnoise(q*.31+23.))-.5;q+=w*1.6;float cv=vnoise(mat2(.8,.6,-.6,.8)*q*.052+11.)*.55+vnoise(mat2(.5,-.87,.87,.5)*q*.17+5.)*.45,a=textureLod(tN3,vec3(mat2(.83,.56,-.56,.83)*q/11.7,.37),0.).g,b=textureLod(tN3,vec3(mat2(.36,-.93,.93,.36)*q/4.1+.4,.71),0.).g,c=textureLod(tN3,vec3(mat2(.57,.82,-.82,.57)*q/1.9+.2,.13),0.).b,s=sat((a*.62+b*.30+c*.08+(cv-.5)*.95-.50)*2.3);return s*(1.7-.7*s)*smoothstep(3.,4.6,r-4.2*sqrt(vnoise(q*.27+41.))+(a-.5)*2.);}
float deck(vec2 q,float fine,float mid){/* the weather: fronts a thousand kilometres long, drawn out and curled by the wind, with open sea between them */vec2 z=q/1450.,z1=vec2(vnoise(z*1.3+5.),vnoise(z*1.3+17.))-.5;z+=z1*1.5;vec2 z2=vec2(vnoise(z*2.9+2.),vnoise(z*2.9+31.))-.5;float fr=vnoise(vec2(z.x*1.1+z2.x*1.1,z.y*3.1+z2.y*1.3)+8.)*.62+vnoise(vec2(z.x*2.7+z2.y*1.6,z.y*7.4)+3.)*.38;q+=z2*150.;float g=texture(tOrbit,mat2(.6,-.8,.8,.6)*q/4170.+.71,1.).r,w=texture(tOrbit,q/1010.,.6).r,sy=smoothstep(.32,.67,fr);w=w*mix(.24+.26*mid,1.,sy)*(.62+.55*g)+.34*sy*sy*(.35+.65*g);if(mid>.002){float b=texture(tOrbit,mat2(.80,.60,-.60,.80)*q/211.+.37,1.6).r;w=mix(w,w*(.58+.72*b)+(b-.5)*.06,mid);}if(fine>.002){float c=texture(tOrbit,mat2(.28,.96,-.96,.28)*q/37.+.11,2.2).r;float k=.30*c+.70*(vnoise(q*.62+uTime*.02)*.46+vnoise(q*1.45+3.)*.30+vnoise(q*3.3)*.16+vnoise(q*7.4)*.08);w=mix(w,w*(.45+1.05*k)+(k-.48)*.22,fine);}return w;}
vec3 stars(vec3 d){vec3 a=abs(d);float f=a.x>a.y&&a.x>a.z?0.:a.y>a.z?1.:2.;vec2 u=f<.5?d.yz/a.x:f<1.5?d.xz/a.y:d.xy/a.z;f+=(f<.5?d.x:f<1.5?d.y:d.z)>0.?3.:0.;vec3 c=vec3(0);float px=length(fwidth(d));for(int k=0;k<2;k++){float n=k==0?46.:120.;vec2 z=u*n,i=floor(z),q=z-i;float h=hash12(i+f*71.+float(k)*313.);if(h>(k==0?.962:.93)){vec2 s=vec2(.2)+.6*vec2(hash12(i+f*37.+5.),hash12(i+f*53.+9.));float r=length(q-s)/n,m0=fract(h*91.7),b=pow(m0,k==0?26.:16.)*(k==0?5.:.7)+(k==0?.014:.005)*(.3+m0),w=max(px*.85,.0004)*(1.+(k==0?.35:.1)*pow(m0,18.));/* a few bright ones, a great many faint */float t=fract(h*517.3);c+=mix(vec3(1.,.80,.62),vec3(.72,.84,1.),t)*b*exp(-sq(r/w))*min(1.,.0011/max(px*.85,.0004))*.8;}}
  /* and behind them dust so fine that it only shows as clusters */{vec2 z=u*330.;vec2 i=floor(z),q=z-i-.5;float h=hash12(i+f*19.+77.),cl=smoothstep(.45,.85,fbm(u*5.+f*3.));if(h>.93-.22*cl)c+=vec3(.75,.84,1.)*exp(-dot(q,q)/max(sq(px*330.*.8),.02))*(.006+.030*cl*fract(h*61.))*min(1.,.0011/px);}
  // the band of the galaxy, seen edge on, with dust lanes across it
  vec3 g=normalize(vec3(.42,.36,-.83)),e=normalize(cross(g,vec3(.1,1,.2)));float l=dot(d,g),x=atan(dot(d,cross(g,e)),dot(d,e));float n=fbm(vec2(x*3.1,l*7.)+4.),m=fbm(vec2(x*7.3,l*17.)+9.);c+=(vec3(.20,.17,.16)*exp(-sq(l*4.6))*(.35+1.1*n)+vec3(.10,.10,.13)*exp(-sq(l*2.)))*vec3(.9,.98,1.12)*.10*(1.-.8*smoothstep(.45,.80,m)*exp(-sq(l*9.)));return c;}
/** a small moon, three days old, with the planet's light on its dark side */
vec3 moon(vec3 d,inout vec3 bg){vec3 M=normalize(vec3(.55,.62,.56));float R=.026;vec3 q=d-M*dot(d,M);float r=length(q)/R;if(dot(d,M)<0.||r>1.02)return vec3(0);vec3 x=normalize(cross(vec3(0,1,0),M)),z=cross(M,x);vec2 p=vec2(dot(q,x),dot(q,z))/R;vec3 n=normalize(x*p.x+z*p.y-M*sqrt(max(0.,1.-dot(p,p))));float s=vnoise(p*3.+7.)*.5+vnoise(p*8.)*.3+vnoise(p*21.)*.2,e=smoothstep(1.01,.985,r);bg*=1.-e;
  float cr=0.;for(int i=0;i<3;i++){float f=5.+6.*float(i);vec2 g=p*f+float(i)*9.,k=floor(g);float h=hash12(k);vec2 o=g-k-.5;float l=length(o)*2.2;cr+=(smoothstep(.75,.55,l)*-.4+smoothstep(.2,.0,abs(l-.72))*.5)*step(.6,h)/(1.+float(i));}return e*(vec3(.56,.53,.49)*(.55+.55*s+cr*.25)*(vec3(6.1,5.85,5.5)*.30*pow(sat(dot(n,uSunDir)),.8)+vec3(.010,.013,.018)));}
/** the sky in direction d as the eye finds it at this height; th: how much of what lies behind the air still shows */
vec3 airSky(vec3 d,out vec3 th){float H=max(uOrb.x,.02);th=trans(min(RP+H,RA-.5),max(d.y,-dipAt(H)+.0005));return airLight(d);}
`;
// ---- the picture of the ground, on the globe, under its clouds and its air
const GROUND = /* glsl */`in vec3 vD;uniform sampler2D tGA,tGB;uniform vec4 uAirF;uniform float uUp;uniform vec3 uSunB;uniform mat4 uVPs;
vec3 envSea(vec3 d,float l){vec2 u=octUV(d);return lateSun(envLevel(u,l),d);}
void main(){vec3 d=normalize(vD);float H=uOrb.x,b=(RP+H)*d.y,cc=H*(2.*RP+H),disc=b*b-cc,fw=length(fwidth(d));
  if(d.y>=0.||disc<=0.)discard;
  float t=cc/(-b+sqrt(disc)),sl=length(d.xz)*t/RP;vec2 q=uCam.xz*.001+d.xz*t*(1.+sl*sl*(.16667+.075*sl*sl));vec3 n=normalize(vec3(d.x*t,RP+H+d.y*t,d.z*t)),V=-d;float px=t*fw/max(dot(V,n),.05)*.55,pxn=t*fw*.7;
  // near by the real sea and the real islands are still there, and are only taken over far out, or once the eye is high
  float f=max(uAirF.x,smoothstep(uAirF.y,uAirF.z,t))*smoothstep(.36,.62,H);if(f<.002)discard;
  {vec4 z=uVPs*vec4(uCam+d*min(H/max(-d.y,1e-4),38.)*970.,1);gl_FragDepth=uAirF.x>0.?0.:clamp(z.z/z.w*.5+.5,0.,1.);}
  float mu=dot(n,uSunDir)*.90+uUp,nv=max(dot(V,n),.02);vec3 E=ES*trans(RP+.05,max(mu,0.))*smoothstep(-.05,.03,mu),sk=vec3(.115,.170,.255)*(.10+smoothstep(-.12,.30,mu))*1.6;
  vec2 gq=q*1000.;float rw=max(abs(gq.x-${WIDE[0].toFixed(1)}),abs(gq.y-${WIDE[1].toFixed(1)}))/${WIDE[2].toFixed(1)},rn=max(abs(gq.x-${NEAR[0].toFixed(1)}),abs(gq.y-${NEAR[1].toFixed(1)}))/${NEAR[2].toFixed(1)};
  // open water; shelves and islands beyond the reach of the picture
  vec3 body=vec3(.0026,.0225,.0375)*(sk*3.1*.32+E*max(mu,.0)*.8+.02);float water=1.;vec3 g=body;float isl=0.;
  if(rw>.8){float o=vnoise(q*.017+31.)*.55+vnoise(q*.047+7.)*.27+vnoise(q*.13+3.)*.12+vnoise(q*.41)*.06;float fr=smoothstep(3.,.4,px)*(vnoise(q*1.3)*.05+vnoise(q*3.7)*.028),h=o+fr-.03,far=smoothstep(17.,30.,length(q));isl=h;float sh=smoothstep(.665,.735,h)*far,ld=smoothstep(.742,.750,h)*far;
    vec3 lagoon=mix(vec3(.010,.100,.135),vec3(.060,.250,.250),smoothstep(.70,.742,h))*(E*max(mu,.03)*.55+sk*.35);vec3 sand=vec3(.27,.255,.20)*(E*max(mu,.03)*.6+sk*.3),wood=mix(vec3(.030,.052,.020),vec3(.058,.066,.034),vnoise(q*2.1+4.))*(E*(.04+max(mu,.0))*(.7+.9*(vnoise((q+uSunDir.xz*.25)*1.7)-vnoise(q*1.7)+.4))+sk*.35);
    g=mix(g,lagoon,sh*.85);g=mix(g,mix(sand,wood,smoothstep(.752,.768,h)),ld);water*=1.-ld;}
  if(rw<1.){vec2 u=(gq-vec2(${WIDE[0].toFixed(1)},${WIDE[1].toFixed(1)}))/${(2 * WIDE[2]).toFixed(1)}+.5;vec4 w=textureGrad(tGB,u,dFdx(u),dFdy(u));float k=smoothstep(1.,.86,rw);w.rgb*=1./${'@GK@'};if(rn<1.){vec2 u2=(gq-vec2(${NEAR[0].toFixed(1)},${NEAR[1].toFixed(1)}))/${(2 * NEAR[2]).toFixed(1)}+.5;vec4 z=textureGrad(tGA,u2,dFdx(u2),dFdy(u2));z.rgb*=1./${'@GK@'};w=mix(w,z,smoothstep(1.,.92,rn));}w.rgb*=uSunE/uSunB;/* its open water takes on the colour of the sea round it, so that the picture has no edge */{vec3 rf=textureLod(tGB,vec2(.04),5.).rgb/${'@GK@'}*uSunE/uSunB;float s=dot(w.rgb,vec3(.2,.5,.3))/max(dot(rf,vec3(.2,.5,.3)),1e-4);w.rgb*=mix(vec3(1),body/max(rf,vec3(1e-4)),w.a*smoothstep(4.5,1.4,s));}g=mix(g,w.rgb,k);water=mix(water,w.a,k);}
  // the skin of the sea: the sky in it, more of it the flatter one looks, and the long glitter under the sun
  {vec3 R=reflect(d,n);R.y=max(R.y,.03)+.10;float Fr=.02+.98*pow(1.-nv,5.)*.42;vec3 sr=envSea(normalize(R),3.);sr=mix(sr,vec3(dot(sr,vec3(.3,.5,.2)))*vec3(.62,.92,1.42),.35*uOrb.y);g=mix(g,sr*smoothstep(-.10,.12,mu),Fr*water);
    vec3 hv=normalize(V+uSunDir);float nh=max(dot(n,hv),.02),c2=nh*nh,gust=.65+.7*vnoise(q*.23+2.)*(.5+vnoise(q*1.9)),v2=.028*gust,D=exp(-(1.-c2)/(c2*v2))/(PI*v2*c2*c2),Fs=.02+.98*pow(1.-sat(dot(V,hv)),5.);g+=E*water*min(Fs*D/(4.*max(nv,.06)),2.6)*smoothstep(-.02,.05,mu);}
  // weather: the great fields, and near by the same heaps of cloud that clouds.js builds in the round
  {vec2 w=q+vec2(410.,-260.)+vec2(uTime*.02,0.),sd=normalize(uSunDir.xz);float r0=length(q-vec2(.2,-.3)),clr=smoothstep(3.4,30.,r0+(vnoise(q*.06+3.)-.5)*16.),fine=smoothstep(.085,.018,pxn),mid=smoothstep(.42,.11,pxn),st=mix(mix(2.2,.45,mid),.12,fine);float D0=deck(w,fine,mid),D1=deck(w+sd*st,fine,mid),D2=deck(w+sd*st*5.,0.,mid);
    float cl=mix(smoothstep(.10,.78,D0),smoothstep(.16,.80,D0),mid)*mix(.0,1.,clr),cn=smoothstep(.62,.24,pxn)*smoothstep(64.,40.,r0);cl*=1.-cn;float rel=clamp(1.+(D0-D1)*mix(1.1,2.2,mid)+(D0-D2)*mix(.6,1.3,mid),.25,1.55),sh=1.-.55*clr*smoothstep(.25,.8,deck(w+sd*7.,0.,mid));g*=mix(1.,sh,.8);
    vec3 Ec=mix(E,vec3(dot(E,vec3(.3,.55,.15)))*vec3(.98,1.,1.04),.62),lit=Ec*(.05+.30*pow(max(mu,0.),.75))*rel+sk*(.42+.25*smoothstep(.2,.9,D0));cl*=mix(.70,1.,smoothstep(.3,.85,D0));g=mix(g,lit,cl);
    // the near field, painted: the same heaps that cumulus.js builds in the round, with the shadows they throw on the sea
    if(cn>.003){float far=mix(1.,smoothstep(30.,46.,t),uCu),h0=cuH(q),h1=cuH(q+sd*.22),h2=cuH(q+sd*.75),s2=max(cuH(q+sd*3.2),cuH(q+sd*4.6));g*=1.-.55*smoothstep(.12,.6,s2)*cn;float a=smoothstep(.015,.40,h0)*cn*far,re=clamp(.74+(h0-h1)*1.7+(h0-h2)*.9,.20,1.45);g=mix(g,Ec*(.06+.30*pow(max(mu,0.),.75))*re+sk*(.40+.45*h0),a*.96);}}
  vec3 T=trans(RP+.01,max(dot(n,V),.0))/max(trans(min(RP+H,RA-.5),max(V.y,0.)),vec3(1e-4));vec3 c=g*clamp(T,0.,1.)+airLight(d);{/* the air one looks down through is blue in its own right: from ten kilometres up nothing below is black any more */float k=smoothstep(2.,26.,H)*(1.-.35*uOrb.y)*mix(1.,.45,smoothstep(.02,.35,nv));c=mix(c,uSunE*vec3(.017,.032,.056)+sk*vec3(.05,.09,.15),.34*k);}
  oCol=vec4(min(veil(c,1e6),vec3(200.)),f);}`;
export class Air {
  constructor(gl, track) {
    this.gl = gl; U.uVy.value.set(1500, Math.max(...Array.from({ length: 60 }, (_, i) => track.frame(track.sky.top - 60 + i * 2).p[1])) + 3, 1e5); U.uVy.value.z = 105000 - U.uVy.value.y;
    const O = { type: THREE.HalfFloatType, format: THREE.RGBAFormat, depthBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false }, rt = (w, h) => new THREE.WebGLRenderTarget(w, h, O), raw = (fs, u) => new THREE.RawShaderMaterial({ glslVersion: THREE.GLSL3, uniforms: { ...U, ...u }, depthTest: false, depthWrite: false, vertexShader: 'precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}', fragmentShader: 'precision highp float;precision highp int;in vec2 vUv;layout(location=0) out vec4 o;\n' + GLSL_COMMON + PHYS + fs });
    const T = rt(256, 64), M = rt(32, 32); this.sv = rt(128, 256);
    // how much sunlight is left after coming in at angle mu to a point at radius r
    let m = raw(`void main(){vec2 u=(vUv-vec2(.5/256.,.5/64.))/vec2(255./256.,63./64.);float H=sqrt(RA*RA-RP*RP),p=H*u.y,r=sqrt(p*p+RP*RP),a=RA-r,b=p+H,d=a+u.x*(b-a),mu=d<1e-4?1.:clamp((H*H-p*p-d*d)/(2.*r*d),-1.,1.);vec3 s=vec3(0),q;float k;for(int i=0;i<64;i++){float t=d*(float(i)+.5)/64.,h=sqrt(r*r+t*t+2.*r*mu*t)-RP;s+=ext(h,q,k)*d/64.;}o=vec4(exp(-s),1.);}`, {}); draw(gl, m, T); m.dispose(); OU.tTr.value = T.texture;
    // light that has been scattered more than once: a small table by height and sun angle
    const SUNT = 'uniform sampler2D tTr;vec3 trans(float r,float mu){return texture(tTr,trUV(r,mu)*vec2(255./256.,63./64.)+vec2(.5/256.,.5/64.)).rgb;}vec3 sunAt(float r,float mu){float hz=-sqrt(max(0.,1.-RP*RP/(r*r)));return trans(r,max(mu,hz+.001))*smoothstep(hz-.012,hz+.012,mu);}';
    m = raw(SUNT + `void main(){float ms=vUv.x*2.-1.,r=RP+.02+vUv.y*vUv.y*90.;vec3 L=vec3(sqrt(1.-ms*ms),ms,0.),S2=vec3(0),F=vec3(0);for(int i=0;i<64;i++){float a=6.2831853*(float(i%8)+.5)/8.,z=1.-2.*(float(i/8)+.5)/8.;vec3 d=vec3(cos(a)*sqrt(1.-z*z),z,sin(a)*sqrt(1.-z*z));float b=r*d.y,c=r*r-RP*RP,q=b*b-c;bool hit=d.y<0.&&q>0.;float D=hit?-b-sqrt(q):outer(r,d.y);vec3 T=vec3(1),R;float mi;
      for(int j=0;j<20;j++){float t=D*(float(j)+.5)/20.;vec3 P=vec3(0,r,0)+d*t;float rr=length(P);vec3 e=ext(rr-RP,R,mi),sc=R+mi,st=exp(-e*D/20.),in1=(1.-st)/max(e,vec3(1e-7));S2+=T*in1*sc*sunAt(rr,dot(P,L)/rr)/(4.*PI);F+=T*in1*sc;T*=st;}if(hit){vec3 P=normalize(vec3(0,r,0)+d*D);S2+=T*sunAt(RP+.01,dot(P,L))*max(dot(P,L),0.)*.12/PI;}}o=vec4(S2/64./(1.-min(F/64.,vec3(.98))),1.);}`, { tTr: OU.tTr }); draw(gl, m, M); m.dispose();
    // what the air sends to the eye from every direction, at the height the eye is at now
    this.mSV = raw(SUNT + `uniform sampler2D tMS;uniform vec3 uLs;void main(){float H=max(uOrb.x,.02),r=RP+H,dip=asin(min(1.,sqrt(H*(2.*RP+H))/r)),v=vUv.y,x=v*2.-1.,el=x>0.?x*x*(1.5708+dip)-dip:-x*x*(1.5708-dip)-dip,ph=sq((vUv.x-.5/128.)*128./127.)*PI;vec3 d=vec3(cos(ph)*cos(el),sin(el),sin(ph)*cos(el)),L=uLs,Lt=vec3(cos(asin(uSunDir.y)),uSunDir.y,0.);
      vec3 P0=vec3(0,r,0);float b=r*d.y,c=H*(2.*RP+H),q=b*b-c;bool hit=x<0.&&q>0.;float t1=hit?c/(-b+sqrt(q)):outer(r,d.y),t0=0.;if(H>72.){float RE=RP+72.,q2=b*b-(r*r-RE*RE);if(q2<=0.||b>0.){o=vec4(0,0,0,1);return;}t0=-b-sqrt(q2);t1=min(t1,-b+sqrt(q2));}
      float m=dot(d,Lt),pr=3./(16.*PI)*(1.+m*m),g=.78,pm=3./(8.*PI)*(1.-g*g)*(1.+m*m)/((2.+g*g)*pow(1.+g*g-2.*g*m,1.5));vec3 T=vec3(1),S0=vec3(0),R;float mi,e1=mix(2.2,1.,smoothstep(4.,60.,H)),tp=0.;const int N=36;
      for(int i=0;i<N;i++){float tn=pow((float(i)+1.)/float(N),e1),t=t0+(t1-t0)*(tp+tn)*.5,dt=(t1-t0)*(tn-tp);tp=tn;vec3 P=P0+d*t;float rr=length(P),h=rr-RP,ms=dot(P,L)/rr;vec3 e=ext(h,R,mi),sn=sunAt(rr,ms),M=texture(tMS,vec2(ms*.5+.5,sqrt(sat((h-.02)/90.)))).rgb,st=exp(-e*dt);S0+=T*(1.-st)/max(e,vec3(1e-7))*((R*pr+mi*pm)*sn+(R+mi)*M);T*=st;}
      o=vec4(S0*ES,1.);}`, { tTr: OU.tTr, tMS: S(M.texture), uLs: S(new THREE.Vector3()) });  OU.tSV.value = this.sv.texture;
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3)); this.uVP = S(new THREE.Matrix4());
    this.mesh = new THREE.Mesh(g, material({ uniforms: { ...OU, uVPs: this.uVP }, transparent: true, depthWrite: false, blending: THREE.CustomBlending, blendSrc: THREE.SrcAlphaFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.ZeroFactor, vs: RAY_VS, fs: ORBIT_GLSL + GROUND.replaceAll('@GK@', '.6') })); this.mesh.frustumCulled = false; this.mesh.renderOrder = 100; this.mesh.name = 'globe'; this.mesh.visible = false; this.H0 = -1;
  }
  /** H: km. full: nothing of the real ground is left to see */
  update(H) { const F = OU.uAirF.value; OU.uCu.value = ss(.38, .8, H) * (1 - ss(9, 16, H)); F.set(ss(2.7, 4.4, H), 15 - 7 * ss(.4, 1.6, H), 30 - 14 * ss(.4, 1.6, H), 0); this.full = F.x >= 1; if (Math.abs(H - this.H0) > H * 1e-4) { this.H0 = H; const e = Math.asin(U.uSunDir.value.y) + OU.uUp.value - .01; this.mSV.uniforms.uLs.value.set(Math.cos(e), Math.sin(e), 0); draw(this.gl, this.mSV, this.sv); } }
  /** photograph the ground from straight above, once: islands, sand, road and sea as they are drawn, without haze */
  capture(pipe, size = 2048) {
    const seen = pipe.low.map(o => o.visible); for (const o of pipe.low) o.visible = true; pipe.cumulus.mesh.visible = false;
    const { gl, scene } = pipe, cam = new THREE.OrthographicCamera(), uc = U.uCam.value.clone(), fog = U.uFog.value.z, orb = U.uOrb.value.clone(), dive = U.uDive.value, R = U.uClR.value.z, on = pipe.ocean.uni.uReflOn.value, om = pipe.ocean.mesh.material, sk = pipe.sky.visible, E = U.uSunE.value.clone(); this.shots = [];
    U.uFog.value.z = 0; U.uOrb.value.set(0, 0, 0, 0); U.uDive.value = 0; U.uClR.value.z = 0; pipe.ocean.uni.uReflOn.value = 0; pipe.sky.visible = this.mesh.visible = false; om.blendSrcAlpha = THREE.OneFactor; if (base) U.uSunE.value.copy(base);
    const bounds = pipe.bounds, dirtyWide = w => { pipe.bounds = [w[0] - w[2], w[0] + w[2], w[1] - w[2], w[1] + w[2], 0, 235]; pipe.staticDirty = true; pipe.renderShadows(new THREE.Vector3(w[0], 0, w[1])); gl.setClearColor(0, 1); };
    for (const [[x, z, h], key] of [[NEAR, 'tGA'], [WIDE, 'tGB']]) {
      const m = new THREE.WebGLRenderTarget(size, size, { type: THREE.HalfFloatType, format: THREE.RGBAFormat, samples: 4, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false });
      cam.left = -h; cam.right = h; cam.top = h; cam.bottom = -h; cam.near = 10; cam.far = 41000; cam.up.set(0, 0, 1); cam.position.set(x, 40000, z); cam.lookAt(x, 0, z); cam.updateProjectionMatrix(); cam.updateMatrixWorld(true); cam.layers.set(5); U.uCam.value.copy(cam.position); dirtyWide([x, z, h]); pipe.ocean.uni.uCentre.value.set(x, z); const rh = U.uRH.value; U.uRH.value = size;
      gl.setRenderTarget(m); gl.setClearColor(0, 1); gl.clear(true, true, false); gl.render(scene, cam); U.uRH.value = rh;
      const c = this.mCopy ||= new THREE.RawShaderMaterial({ glslVersion: THREE.GLSL3, uniforms: { t: S(null) }, depthTest: false, depthWrite: false, vertexShader: 'precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}', fragmentShader: 'precision highp float;in vec2 vUv;out vec4 o;uniform sampler2D t;void main(){vec4 c=texture(t,vec2(1.-vUv.x,vUv.y));o=vec4(clamp(c.rgb*.6,0.,1.),c.a);}' });
      const f = new THREE.WebGLRenderTarget(size, size, { type: THREE.UnsignedByteType, format: THREE.RGBAFormat, colorSpace: THREE.SRGBColorSpace, depthBuffer: false, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: true, anisotropy: 8 }); c.uniforms.t.value = m.texture; draw(gl, c, f); m.dispose(); OU[key].value = f.texture; this.shots.push(f);
    }
    pipe.bounds = bounds; pipe.staticDirty = true; U.uFog.value.z = fog; U.uOrb.value.copy(orb); U.uDive.value = dive; U.uClR.value.z = R; pipe.ocean.uni.uReflOn.value = on; pipe.sky.visible = sk; om.blendSrcAlpha = THREE.ZeroFactor; U.uCam.value.copy(uc); U.uSunE.value.copy(E); pipe.low.forEach((o, i) => o.visible = seen[i]); this.ready = true;
  }
}
