// Shared uniforms + GLSL lighting library. Every surface in the game goes
// through shade(), so sun, sky, haze and shadows always agree.
import * as THREE from '../../vendor/three.module.js';
import { DRY } from '../circuit.js';
export { THREE };

// lattice for value noise: one filtered fetch instead of four hashes, the same field to the eye
const NOISE = (() => { let a = 1234567; const n = 256, d = new Uint16Array(n * n); for (let i = 0; i < d.length; i++) { a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; d[i] = THREE.DataUtils.toHalfFloat(((t ^ t >>> 14) >>> 0) / 4294967296); } const t = new THREE.DataTexture(d, n, n, THREE.RedFormat, THREE.HalfFloatType); t.wrapS = t.wrapT = THREE.RepeatWrapping; t.minFilter = t.magFilter = THREE.LinearFilter; t.generateMipmaps = false; t.needsUpdate = true; return t; })();
export const U = {
  tNz: { value: NOISE }, uMaxL: { value: 6 },
  uTime: { value: 0 }, uSunDir: { value: new THREE.Vector3(0, 1, 0) }, uSunE: { value: new THREE.Vector3(4, 3.4, 1.7) }, uSH: { value: [] },
  uEnv: { value: null }, uHorizon: { value: null }, uSkyTex: { value: null }, uEnc: { value: new THREE.Vector2(24, 96) },
  uFog: { value: new THREE.Vector4(.000205, 1 / 170, 1, 0) },               // density, height falloff, strength
  uShadowS: { value: null }, uShadowMS: { value: new THREE.Matrix4() }, uShadowTS: { value: new THREE.Vector4() },
  uShadow0: { value: null }, uShadowM0: { value: new THREE.Matrix4() }, uShadowT0: { value: new THREE.Vector4() },
  uShadow1: { value: null }, uShadowM1: { value: new THREE.Matrix4() }, uShadowT1: { value: new THREE.Vector4() },
  uLamp: { value: new THREE.Vector4(0, -1e4, 0, 0) }, uLampC: { value: new THREE.Vector3(1, .5, .2) },          // one point light for the instant something is hit or goes up: where, how strong, what colour
  uSunW: { value: new THREE.Vector3(0, 1, 0) }, uDive: { value: 0 }, uFroth: { value: 0 }, uCav: { value: new THREE.Vector4() }, uPit: { value: 0 },          // sun direction once refracted into the sea; 1 while the camera is in or near the undersea tube
  uHoleP: { value: [new THREE.Vector4(0, 0, 0, 0), new THREE.Vector4(0, 0, 0, 0)] }, uHoleA: { value: [new THREE.Vector3(0, 1, 0), new THREE.Vector3(0, 1, 0)] },     // where the tube pierces the surface: point + radius, axis
  uClT: { value: null }, uClD: { value: new THREE.Vector4() }, uClR: { value: new THREE.Vector3() }, uClE: { value: new THREE.Vector2() }, uClF: { value: 1 },     // the big cloud: see clouds.js
  uOrb: { value: new THREE.Vector4() }, uVy: { value: new THREE.Vector3(1500, 5063, 1e5) }, uHaze: { value: new THREE.Vector3() },      // how high the eye is: km, how much of the air is below it 0..1, how much of the ground is the planet's 0..1, whether heights run ahead of the road's: see orbit.js
  uSink: { value: 0 },                       // 1 while the high road is drawn: what lies far under the eye is seen as far down as it stands for
  uSunK: { value: 1 },                       // what the big cloud lets through to things inside it
  uAmb: { value: Array.from({ length: 4 }, () => new THREE.Vector3(.5, .5, .5)) }, uAmbF: { value: new THREE.Matrix3() },          // Redwake: the light that reaches a craft from above, right, left and below by way of the rock round it, and the road's own directions
  uDust: { value: new THREE.Vector4(.6, .3, .16, 0) },          // Redwake: blown dust near the eye, its colour and how much a metre
  uClipY: { value: -1e4 }, uCam: { value: new THREE.Vector3() }, uRefl: { value: 0 }, uShadowOn: { value: 1 }, uRH: { value: 1080 },
};

export const GLSL_COMMON = /* glsl */`
#define PI 3.14159265
uniform float uTime; uniform vec3 uSunDir, uSunE, uSH[9]; uniform sampler2D uEnv, uHorizon, tNz; uniform vec2 uEnc; uniform vec4 uFog; uniform vec3 uCam,uSunW,uLampC;uniform vec4 uLamp,uOrb;uniform vec3 uVy,uHaze;uniform float uDive,uSunK,uSink,uFroth,uPit;uniform vec4 uCav; uniform float uRefl, uClipY, uShadowOn, uMaxL, uRH;
#ifdef DRY
#define SEA0 -1e6
uniform vec3 uAmb[4];uniform mat3 uAmbF;uniform vec4 uDust;
/* light from the rock and the sky round the craft, by the way a surface faces */
vec3 ambCube(vec3 n){vec3 q=n*uAmbF,w=q*q;return uAmb[1]*(q.x>0.?w.x:0.)+uAmb[2]*(q.x>0.?0.:w.x)+(uAmb[1]+uAmb[2])*.5*w.z+uAmb[q.y>0.?0:3]*w.y;}
/* from the bottom of a slot only the strip overhead is sky */
float skySeen(vec3 d,float vis){float a=asin(clamp(vis,.02,1.)),p=abs(atan(dot(d,uAmbF[0]),max(dot(d,uAmbF[1]),-.2)+1e-4));return smoothstep(a+.30,a-.16,p);}
#else
#define SEA0 0.
#endif
#define PX(D) ((D)*2./(projectionMatrix[1][1]*uRH)) /* vertex shaders only: how wide one drawn pixel is at distance D. Threads thinner than that break into dots, so they are drawn wider and fainter */
/* the altitude a place on the road stands for. True to the metre up to uVy.x; from there on it runs ahead of the road, and by the top it is at the edge of space */
float vy(float y){float t=clamp((y-uVy.x)/(uVy.y-uVy.x),0.,1.);return y+uVy.z*(exp(4.5*t)-1.-4.5*t)/84.517;}
/* and so whatever is more than a few hundred metres under the eye is seen as far down as it stands for: the road one has climbed falls away to a thread that ends on the real map */
vec3 sink(vec3 P){float d=uCam.y-P.y;if(uSink<.5||uCam.y<uVy.x||d<450.)return P;P.y=uCam.y-mix(d,vy(uCam.y)-vy(P.y),max(smoothstep(450.,2200.,d),smoothstep(1000.,450.,P.y)));return P;}
#ifdef DRY
#define LITE_L vec3(.05,.86,.90)
#define LITE_R vec3(.62,.24,1.)
#else
#define LITE_L vec3(.10,.72,1.)
#define LITE_R vec3(1.,.42,.08)
#endif
float gSk=0.; /* by how much this very point has been let down. Its own place on the map stays as it was, for texture and shadow */
float sat(float x){return clamp(x,0.,1.);} vec3 sat(vec3 x){return clamp(x,0.,1.);} float sq(float x){return x*x;}
float hash12(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec2 hash22(vec2 p){vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));q+=dot(q,q.yzx+33.33);return fract((q.xx+q.yz)*q.zy);}
float vnoise(vec2 p){vec2 i=floor(p),f=p-i;return textureLod(tNz,(i+f*f*(3.-2.*f)+.5)/256.,0.).r;}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<4;i++){s+=a*vnoise(p);p=mat2(1.6,1.2,-1.2,1.6)*p+7.3;a*=.5;}return s;}
vec3 decodeHDR(vec3 c){return (exp2(c*log2(1.+uEnc.x*uEnc.y))-1.)/uEnc.x;}
// The sky photo was taken mid-afternoon. This turns it into the last hour of sun: gold on cloud faces and along the horizon, a little rose in their shade, a quieter blue.
#ifdef DRY
vec3 lateSun(vec3 c,vec3 d){return c;}
#else
vec3 lateSun(vec3 c,vec3 d){float cl=smoothstep(.58,.98,c.r/max(c.b,1e-4)),l=dot(c,vec3(.2126,.7152,.0722));vec2 h=normalize(d.xz+vec2(1e-5,0)),su=normalize(uSunDir.xz);float t=.5+.5*dot(h,su),hz=exp(-abs(d.y)*5.);
  vec3 gold=mix(vec3(1.10,.965,.84),vec3(1.20,.945,.73),t),rose=vec3(1.07,.945,.985);c*=mix(vec3(.90,.955,.93),mix(rose,gold,smoothstep(.25,.95,l)),cl);return c*mix(vec3(1),gold,hz*.62*(1.-.5*cl));}
#endif
vec2 octUV(vec3 d){d/=abs(d.x)+abs(d.y)+abs(d.z);vec2 p=d.y>=0.?d.xz:(1.-abs(d.zx))*vec2(d.x>=0.?1.:-1.,d.z>=0.?1.:-1.);return p*.5+.5;}
vec3 envLevel(vec2 u,float l){u=(clamp(u*128.,.5,127.5))/128.;return texture(uEnv,vec2(u.x,(l+u.y)/7.)).rgb;}
/* in space there is only the planet below and its thin bright edge; all the rest is black */
vec3 orbEnv(vec3 d,float r){float dip=-sqrt(uOrb.x*(12742.+uOrb.x))/(6371.+uOrb.x),w=.03+r*.7,b=smoothstep(dip+w,dip-w,d.y),s=dot(normalize(d.xz+1e-4),normalize(uSunDir.xz))*.5+.5;return mix(vec3(.0015),mix(vec3(.10,.16,.26),vec3(.62,.62,.58),s*s),b)+vec3(.35,.62,1.)*exp(-sq((d.y-dip)/(.02+r*.5)))*.35*(.3+s)/(1.+r*14.);}
vec3 envSample(vec3 d,float r){if(uOrb.y>.995)return orbEnv(d,r);
  float l=r<.12?r/.12:r<.25?1.+(r-.12)/.13:r<.4?2.+(r-.25)/.15:r<.55?3.+(r-.4)/.15:r<.75?4.+(r-.55)/.2:5.+(r-.75)/.25;
  l=clamp(l,0.,6.);vec2 u=octUV(d);float a=floor(l);vec3 c=lateSun(mix(envLevel(u,a),envLevel(u,min(a+1.,6.)),l-a),d);return uOrb.y>0.?mix(c,orbEnv(d,r),uOrb.y):c;}
vec3 irradiance(vec3 n){vec3 e=max(vec3(0),uSH[0]*.282095+uSH[1]*.488603*n.y+uSH[2]*.488603*n.z+uSH[3]*.488603*n.x+uSH[4]*1.092548*n.x*n.y+uSH[5]*1.092548*n.y*n.z+uSH[6]*.315392*(3.*n.y*n.y-1.)+uSH[7]*1.092548*n.x*n.z+uSH[8]*.546274*(n.x*n.x-n.z*n.z));return uOrb.y>0.?mix(e,vec3(.42,.52,.66)*(.10+.62*(.5-.5*n.y))*3.3+.06,uOrb.y):e;}
vec3 horizonColor(vec3 d){float a=atan(d.z,d.x)/(2.*PI)+.5;return lateSun(decodeHDR(textureLod(uHorizon,vec2(a,.5),0.).rgb),vec3(d.x,0.,d.z));}
// ---- under the sea. What light is left at a depth, the net of bright lines the waves focus, and the blue the water itself gives back along a ray
vec3 sub(vec3 P){return P.y<SEA0?exp(P.y*vec3(.034,.0135,.0048))*mix(vec3(1.),vec3(.86,.94,1.16),sat(-P.y*.05)):vec3(1);}
float caustic(vec3 P){vec2 q=(P.xz-uSunW.xz/max(uSunW.y,.2)*P.y)*.115;q+=(vec2(vnoise(q*.7+uTime*.11),vnoise(q*.7+31.-uTime*.09))-.5)*1.5;float a=1.-abs(2.*vnoise(q*1.9+uTime*.22)-1.),b=1.-abs(2.*vnoise(mat2(.76,.65,-.65,.76)*q*2.3-uTime*.19)-1.),c=min(a,b);return c*c*c*c*3.2;}
vec3 seaGlow(vec3 d){float dep=max(-uCam.y,0.),up=sat(d.y*.5+.5);vec3 c=mix(vec3(.0006,.0042,.0150),vec3(.006,.074,.142),pow(up,2.6));c+=vec3(.022,.165,.205)*pow(sat(d.y*1.05),1.25);c+=vec3(.004,.050,.050)*exp(-dep*.09)*(.45+.55*up);/* near the surface the sea is green rather than blue */float m=sat(dot(d,uSunW));c+=vec3(.05,.17,.205)*(.40*pow(m,4.)+.9*pow(m,18.));return c*exp(-dep*vec3(.016,.0042,.0026));}
/** water full of air, just after something went through the surface: one sees a few metres, then further and further as the bubbles rise and thin out. uFroth: per metre */
/* uCav: a craft at speed runs in a pocket it tears open itself, and trails it as far as the eye: along that line one looks through little foam, and past the craft at the pocket's dark inside */
vec3 milk(vec3 c,vec3 d,float D){if(uFroth<.0004)return c;vec2 q=octUV(d)*21.;float n=vnoise(q+uTime*vec2(1.7,-2.3))*.62+vnoise(q*2.9-uTime*vec2(3.1,1.9))*.38,pk=0.,L=length(uCav.xyz-uCam);if(uCav.w>.01){vec3 s=uCav.xyz-uCam;float r=length(d*dot(s,d)-s);pk=smoothstep(6.4,1.5,r+(n-.5)*2.6)*uCav.w*step(0.,dot(s,d));}float De=mix(D,D*.10+max(D-L-5.,0.)*.55,pk),F=1.-exp(-De*De/(De+9.)*uFroth*(.25+1.6*n*n+.35*n)),up=sat(d.y*.5+.62),m=sat(dot(d,uSunW));
  vec3 w=mix(vec3(.020,.125,.160),vec3(.40,.70,.74),up*up);w=mix(w,vec3(dot(w,vec3(.2,.5,.3)))*vec3(1.02,1.06,1.10)*1.25,smoothstep(.02,.34,uFroth)*.50);w*=1.-.45*pk;c+=vec3(.010,.050,.062)*pk*smoothstep(1.,5.,D-L);/* the first moment is all air, and air is white; the green of the sea comes through as it thins */return mix(c,(w+vec3(.55,.60,.52)*pow(m,3.))*(.76+.48*n)*exp(uCam.y*.014),F);}
vec3 waterFog(vec3 col,vec3 P,float L){vec3 T=exp(-L*vec3(.0330,.0112,.0074)),d=P-uCam;float D=max(length(d),.01);d/=D;return milk(col*T+seaGlow(d)*(1.-T),d,D);}
/** metres of the way from the eye to P that lie in the water; the eye sits in the dry inside the tube */
float wetPath(vec3 P){vec3 d=P-uCam;float L=length(d),f=uCam.y>0.?sat(-P.y/max(uCam.y-P.y,1e-3)):1.;return max(0.,L*f-14.);}
// Aerial perspective: exponential-height haze that converges on the real horizon colour of the sky photo.
#ifdef DRY
/* fine dust, thickest over the floor of the rift, paler towards the sun; near the storm more of it, and browner */
vec4 fogAt(vec3 P){vec3 d=P-uCam;float L=length(d);d/=max(L,1e-3);float m=sat(dot(d,uSunDir)),b=uFog.y,k=clamp(d.y*L*b,-40.,40.),f=abs(k)<1e-3?1.:(1.-exp(-k))/k,od=uFog.x*exp(-max(uCam.y,0.)*b)*f*L*uFog.z,du=uDust.w*L;vec3 c=horizonColor(d)*mix(vec3(.80,.74,.74),vec3(1.),smoothstep(-.2,.9,m))+uSunE*(.030*pow(m,5.)+.070*pow(m,40.));return vec4(mix(c,uDust.rgb*(1.+1.4*pow(m,6.))*(uDust.w>1e-5?.58+.84*vnoise(vec2(d.x*2.1+d.y*3.+uTime*.55,d.z*2.1+d.y*4.-uTime*.35)):1.),du/max(du+od,1e-5)),od+du);}
#else
vec4 fogAt(vec3 P){vec3 d=P-uCam;float L=length(d);d/=max(L,1e-3);float hi=0.;if(uOrb.w>0.){/* high up: haze by the kilometre, by how much air lies on the way */float h0=uOrb.x,h1=max(h0+d.y*L*.001,0.),dh=max(abs(h0-h1),.02);hi=L*.001*(.0135*8.*abs(exp(-h1/8.)-exp(-h0/8.))+.022*1.4*abs(exp(-h1/1.4)-exp(-h0/1.4)))/dh*uFog.z;}float m=sat(dot(d,uSunDir));vec3 hc=uHaze*(1.+1.6*pow(m,5.));if(uOrb.w>.999)return vec4(hc,hi);float b=uFog.y,y0=max(uCam.y,0.),k=clamp(d.y*L*b,-40.,40.);float f=abs(k)<1e-3?1.:(1.-exp(-k))/k;float od=uFog.x*exp(-y0*b)*f*L;if(uRefl>.5)od=uFog.x*exp(-max(P.y,0.)*b*.5)*L*sat(P.y/max(P.y-uCam.y,.01));
  vec3 c=horizonColor(d)*vec3(.84,.945,1.10);c+=uSunE*(.023*pow(m,6.)+.065*pow(m,64.));od*=uFog.z;if(uOrb.w>0.){od*=1.-uOrb.w;hi*=uOrb.w;c=mix(c,hc,hi/max(od+hi,1e-6));od+=hi;}return vec4(c,od);}
#endif
`;
export const GLSL_SHADOW = /* glsl */`
// what the big cloud puts between the eye and something L metres away: four stored distances, and Beer's law in between
uniform sampler2D uClT;uniform vec4 uClD;uniform vec3 uClR;uniform vec2 uClE;uniform float uClF;
vec4 clQ(vec2 u,float i){return textureLod(uClT,(clamp(u,uClE,1.-uClE)+vec2(mod(i,2.),floor(i*.5)))*.5,0.);}
vec3 veil(vec3 c,float L){if(uClR.z<.5||L<=uClD.x)return c;vec2 u=gl_FragCoord.xy*uClR.xy;vec4 a=vec4(0,0,0,1),b;float f;if(L<uClD.y){b=clQ(u,0.);f=(L-uClD.x)/(uClD.y-uClD.x);}else if(L<uClD.z){a=clQ(u,0.);b=clQ(u,1.);f=(L-uClD.y)/(uClD.z-uClD.y);}else if(L<uClD.w){a=clQ(u,1.);b=clQ(u,2.);f=(L-uClD.z)/(uClD.w-uClD.z);}else{a=clQ(u,2.);b=clQ(u,3.);f=sat((L-uClD.w)/(uClF-uClD.w));}
  float T=exp(mix(log(max(a.a,1e-4)),log(max(b.a,1e-4)),f)),w=a.a-b.a>1e-4?(a.a-T)/(a.a-b.a):0.;return c*T+mix(a.rgb,b.rgb,w);}
/* how much of a lamp's own light gets here: the thicker the cloud, the more of it is spread out instead of arriving */
float veilT(float L){if(uClR.z<.5||L<=uClD.x)return 1.;vec2 u=gl_FragCoord.xy*uClR.xy;float a=clQ(u,0.).a,b=clQ(u,1.).a,c=clQ(u,2.).a;return L<uClD.y?mix(1.,a,(L-uClD.x)/(uClD.y-uClD.x)):L<uClD.z?mix(a,b,(L-uClD.y)/(uClD.z-uClD.y)):mix(b,c,sat((L-uClD.z)/(uClD.w-uClD.z)));}
vec3 applyFog(vec3 col,vec3 P){if(uPit>.5&&uCam.y>0.&&P.y<SEA0&&uRefl<.5){/* the open road, seen through the surface it runs down under */float W=length(P-uCam)*sat(-P.y/max(uCam.y-P.y,1e-3));return waterFog(col,P,W*1.9);}if(P.y<SEA0-2.5&&uRefl<.5)return waterFog(col,P,max(0.,length(P-uCam)-110.)*.8);/* road, craft and sparks down here stand in the same dry air as the eye, until the tube bends away */float L=length(P-uCam);/* how far it is from the height the eye stands for: that is what the cloud's distances were taken from */P.y+=gSk;vec4 f=fogAt(P);
#ifdef DRY
vec3 T=exp(-f.w*vec3(.92,1.,1.12));
#else
vec3 T=exp(-f.w*vec3(.86,1.,1.22));
#endif
return veil(col*T+f.rgb*(1.-T),L);}
uniform highp sampler2DShadow uShadowS,uShadow0,uShadow1;uniform mat4 uShadowMS,uShadowM0,uShadowM1;uniform vec4 uShadowTS,uShadowT0,uShadowT1; // T: 1/w,1/h, texel metres, bias
float pcf(highp sampler2DShadow t,vec3 p,vec2 px){ // 9-tap bilinear tent (Castano)
  vec2 uv=p.xy/px-.5,b=floor(uv),f=uv-b;vec2 w0=3.-2.*f,w1=1.+2.*f;vec2 o0=(2.-f)/w0-1.,o1=f/w1+1.;b=(b+.5)*px;o0*=px;o1*=px;
  return (w0.x*w0.y*texture(t,vec3(b+o0,p.z))+w1.x*w0.y*texture(t,vec3(b+vec2(o1.x,o0.y),p.z))+w0.x*w1.y*texture(t,vec3(b+vec2(o0.x,o1.y),p.z))+w1.x*w1.y*texture(t,vec3(b+o1,p.z)))/16.;}
#ifdef ROAD
/* what throws a shadow on the road from far off throws a soft one: five texels wide, so a low sun does not draw the map's own steps */
float pcf5(highp sampler2DShadow t,vec3 p,vec2 px){vec2 uv=p.xy/px-.5,b=floor(uv),f=uv-b,w[3]=vec2[3](4.-3.*f,vec2(7.),1.+3.*f),o[3];o[0]=(3.-2.*f)/w[0]-2.;o[1]=(3.+f)/7.;o[2]=f/w[2]+2.;b=(b+.5)*px;float s=0.;for(int i=0;i<3;i++)for(int j=0;j<3;j++)s+=w[i].x*w[j].y*texture(t,vec3(b+vec2(o[i].x,o[j].y)*px,p.z));return s/144.;}
#define PCFS pcf5
#endif
#ifndef PCFS
#define PCFS pcf
#endif
float inside(vec3 p){vec2 e=step(vec2(.002),p.xy)*step(p.xy,vec2(.998));return e.x*e.y*step(p.z,.9999);}
float sunShadow(vec3 P,vec3 N){if(uShadowOn<.5)return 1.;float nl=dot(N,uSunDir),s=1.;float o=sqrt(sat(1.-nl*nl));if(P.y<SEA0-2.5&&uRefl<.5){vec3 q=(uShadowM0*vec4(P+N*uShadowT0.z*(.6+1.8*o)+uSunDir*uShadowT0.w,1)).xyz;return inside(q)>.5?pcf(uShadow0,q,uShadowT0.xy):1.;}
  vec3 p=(uShadowMS*vec4(P+N*uShadowTS.z*(.6+1.6*o)+uSunDir*uShadowTS.w,1)).xyz;if(inside(p)>.5)s=PCFS(uShadowS,p,uShadowTS.xy);
  if(uRefl<.5){
  p=(uShadowM0*vec4(P+N*uShadowT0.z*(.6+1.8*o)+uSunDir*uShadowT0.w,1)).xyz;if(inside(p)>.5){s=min(s,pcf(uShadow0,p,uShadowT0.xy));}
  else{p=(uShadowM1*vec4(P+N*uShadowT1.z*(.6+1.6*o)+uSunDir*uShadowT1.w,1)).xyz;if(inside(p)>.5)s=min(s,pcf(uShadow1,p,uShadowT1.xy));}}
  return s;}
`;
export const GLSL_BRDF = /* glsl */`
struct Surf{vec3 albedo;vec3 N;float rough;float metal;float ao;vec3 emissive;float coat;float coatRough;vec3 Ng;float sky;float trans;vec3 spec;float mask;vec3 extra;float shadow;};
Surf newSurf(vec3 N){return Surf(vec3(.5),N,.6,0.,1.,vec3(0),0.,.06,N,1.,0.,vec3(.04),0.,vec3(0),1.);}
float D_GGX(float nh,float a){float a2=a*a,d=(nh*a2-nh)*nh+1.;return a2/(PI*d*d+1e-7);}
float V_Sm(float nv,float nl,float a){float a2=a*a;return .5/(nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(nl*nl*(1.-a2)+a2)+1e-5);}
vec3 envBRDF(vec3 F0,float r,float nv){vec4 q=r*vec4(-1.,-.0275,-.572,.022)+vec4(1.,.0425,1.04,-.04);float a=min(q.x*q.x,exp2(-9.28*nv))*q.x+q.y;vec2 AB=vec2(-1.04,1.04)*a+q.zw;return F0*AB.x+AB.y*sat(50.*F0.g);}
float specAA(vec3 N,float r){vec3 dx=dFdx(N),dy=dFdy(N);float v=.25*(dot(dx,dx)+dot(dy,dy));return sqrt(sat(r*r+min(2.*v,.18)));}
`;
export const GLSL_SHADE = /* glsl */`
#ifdef DRY
vec3 gAmb=vec3(-1),gWall0=vec3(0); /* what surf() knows of the light round this very spot, where it was worked out beforehand: on the land itself and along the road */
#endif
#ifndef REFLECT_HOOK
#define REFLECT_HOOK(R,P,r,c) c
#endif
vec3 shade(Surf s,vec3 P){
  vec3 V=normalize(uCam-P-vec3(0,gSk,0)),N=s.N;float nv=max(dot(N,V),1e-3);bool deep=P.y<SEA0;vec3 L=deep?uSunW:uSunDir,wt=sub(P);float r=clamp(s.rough,.045,1.);
  // a normal that turns within one pixel spreads its highlight instead of sparkling
  vec3 nx=dFdx(s.Ng),ny=dFdy(s.Ng);float kn=min(.20,.6*(dot(nx,nx)+dot(ny,ny)));r=sqrt(sqrt(min(1.,r*r*r*r+kn*kn+kn*.12)));
  float sh=s.shadow*uSunK;if(sh>.001&&(dot(s.Ng,L)>-.15||s.trans>0.))sh*=sunShadow(P,s.Ng);
  if(deep)sh=mix(sh,.36+.34*sh,sat(-P.y*.055-.1));/* the sea scatters the sun: ten metres down no shadow has an edge worth the name */
  /* inside the big cloud light comes from everywhere and has no colour of its own */float ck=deep?0.:sat((1.-uSunK)*1.25);vec3 cg=vec3(dot(irradiance(vec3(0,1,0)),vec3(.3,.5,.2)))*vec3(.94,1.,1.07);vec3 E=mix(uSunE,vec3(dot(uSunE,vec3(.3,.5,.2)))*vec3(.96,1.,1.05),ck)*sh*wt;if(deep)E*=mix(1.,.35+caustic(P)*1.5,sat(-P.y*.25))*.8;float nl=sat(dot(N,L));vec3 H=normalize(V+L);float nh=sat(dot(N,H)),vh=sat(dot(V,H));
  vec3 F0=mix(s.spec,s.albedo,s.metal),dif=s.albedo*(1.-s.metal);vec3 F=F0+(1.-F0)*pow(1.-vh,5.);float a=r*r;
  vec3 c=E*nl*dif/PI*(1.-F),sp=E*nl*F*D_GGX(nh,a)*V_Sm(nv,nl,a);
  #ifdef ROAD
  sp/=1.+dot(sp,vec3(.33))/(dot(uSunE,vec3(.33))*.30+1e-3);/* the glint of a low sun on wet asphalt is held just under white, so the road keeps its grain in it */
  #endif
  c+=sp;
  if(s.trans>0.){float b=sat(dot(-N,L)*.6+.4);float g=pow(sat(dot(-V,L)),4.);
  #ifdef DRY
  c+=E*s.albedo*vec3(1.05,1.,.92)*s.trans*(b*.24+g*.55);}/* cloth, not leaves */
  #else
  c+=E*s.albedo*(s.albedo.g>s.albedo.r?vec3(1.12,1.08,.50):vec3(1.05,1.,.92))*s.trans*(b*.24+g*.55);}
  #endif
  vec3 R=reflect(-V,N);R=normalize(mix(R,N,a*.6));
  #ifdef DRY
  #ifdef LOCAL
  vec3 amb=ambCube(N),wallc=ambCube(R);float seen=skySeen(R,s.sky);
  #else
  vec3 amb=gAmb.x<0.?irradiance(N)*s.sky:gAmb,wallc=gAmb.x<0.?irradiance(R)*.6:gWall0;float seen=s.sky;
  #endif
  c+=dif*amb*s.ao;vec3 env=mix(wallc,envSample(R,r),seen);
  #else
  vec3 amb=mix(irradiance(N)*s.sky*wt,cg*(.72+.28*N.y),ck*.9);c+=dif*amb*s.ao;
  vec3 env=mix(envSample(R,r)*s.sky*wt,cg,ck*.85);
  #endif
  env=REFLECT_HOOK(R,P,r,env);
  float so=sat(pow(nv+s.ao,exp2(-16.*r-1.))-1.+s.ao);c+=env*envBRDF(F0,r,nv)*so;
  if(s.coat>0.){float cr=sqrt(sqrt(min(1.,sq(sq(s.coatRough))+kn*kn+kn*.12))),ca=cr*cr;vec3 Nc=s.Ng;float cnv=max(dot(Nc,V),1e-3),Fc=(.04+.96*pow(1.-cnv,5.))*s.coat;vec3 Rc=reflect(-V,Nc);
    #ifdef DRY
    #ifdef LOCAL
    vec3 ce=mix(ambCube(Rc),envSample(Rc,cr),skySeen(Rc,s.sky));
    #else
    vec3 ce=mix(wallc,envSample(Rc,cr),seen);
    #endif
    #else
    vec3 ce=mix(envSample(Rc,cr)*s.sky*wt,cg,ck*.85);
    #endif
    ce=REFLECT_HOOK(Rc,P,cr,ce);
    c=c*(1.-Fc)+ce*Fc*mix(.35,1.,s.ao);float cnh=sat(dot(Nc,H)),cnl=sat(dot(Nc,L));c+=E*cnl*s.coat*(.04+.96*pow(1.-vh,5.))*D_GGX(cnh,max(ca,.004))*V_Sm(cnv,cnl,max(ca,.004));}
  if(uLamp.w>.01){vec3 q=uLamp.xyz-P;float q2=dot(q,q);if(q2<9000.){float iq=inversesqrt(q2);c+=(dif+F0*.35)*uLampC*uLamp.w*(sat(dot(N,q)*iq)*.85+.15)/(q2+30.)*sq(1.-q2/9000.);}}
  c+=dif*s.extra+s.emissive;return c;}
`;
const HEAD_V = (DRY ? '#define DRY\n' : '') + /* glsl */`precision highp float;precision highp int;precision highp sampler2DShadow;`;
export function material({ vs, fs, uniforms = {}, defines = {}, vlib = '', ...rest }) {
  return new THREE.ShaderMaterial({
    glslVersion: THREE.GLSL3, uniforms: { ...U, ...uniforms }, defines,
    vertexShader: HEAD_V + GLSL_COMMON + vlib + vs,
    fragmentShader: HEAD_V + GLSL_COMMON + GLSL_SHADOW + GLSL_BRDF + (rest.pre || '') + (rest.hook || '') + GLSL_SHADE + 'layout(location=0) out vec4 oCol;\n' + fs, ...(delete rest.hook, delete rest.pre, rest),
  });
}
/** Standard opaque surface: supply a surf() body. varyings: vW world pos, vN normal, vUv, vC colour */
export function litMaterial({ surf, decl = '', vdecl = '', vmain = '', uniforms, defines = {}, hook, ...rest }) {
  return material({
    uniforms, defines, hook, ...rest,
    vs: /* glsl */`out vec4 vWS;centroid out vec3 vN;out vec2 vUv;
#ifdef USE_C
in vec4 color;out vec4 vC;
#endif
${vdecl}
void main(){mat4 M=modelMatrix;
#ifdef USE_INSTANCING
M=M*instanceMatrix;
#endif
vec3 pos=position,nor=normal;vUv=uv;
#ifdef USE_C
vC=color;
#endif
vec4 w=M*vec4(pos,1);vN=normalize(mat3(M)*nor);
${vmain}
#ifndef STAY
float y0=w.y;w.xyz=sink(w.xyz);vWS=vec4(w.x,y0,w.z,w.y-y0);
#else
vWS=vec4(w.xyz,0.);
#endif
gl_Position=projectionMatrix*viewMatrix*w;}`,
    pre: /* glsl */`in vec4 vWS;
#define vW vWS.xyz
centroid in vec3 vN;in vec2 vUv;
#ifdef USE_C
in vec4 vC;
#endif
${decl}
`,
    fs: /* glsl */`void surf(inout Surf s){${surf}
}
void main(){if(vW.y<uClipY)discard;gSk=vWS.w;vec3 N=normalize(vN);if(!gl_FrontFacing)N=-N;Surf s=newSurf(N);surf(s);s.rough=specAA(s.N,s.rough);
vec3 em=s.emissive;s.emissive=vec3(0);vec3 c=min(shade(s,vW),vec3(uMaxL))+em;
#ifdef SEA
c=waterFog(c,vW,wetPath(vW));
#else
c=applyFog(c,vW);
#endif
if(!(dot(c,c)<1e9))c=vec3(0);oCol=vec4(min(c,vec3(60.)),uRefl>.5?1.:s.mask);}`,
  });
}
/** decode a log-encoded LDR image into a half-float texture so filtering happens in linear light */
export function decodeToHalf(img, A, M, opts = {}) {
  const c = document.createElement('canvas'); c.width = img.width; c.height = img.height; const g = c.getContext('2d', { willReadFrequently: true, colorSpace: 'srgb' }); g.drawImage(img, 0, 0);
  const px = g.getImageData(0, 0, c.width, c.height).data, out = new Uint16Array(px.length), k = Math.log2(1 + A * M), lut = new Uint16Array(256); for (let i = 0; i < 256; i++) lut[i] = THREE.DataUtils.toHalfFloat((Math.pow(2, i / 255 * k) - 1) / A);
  for (let i = 0; i < px.length; i += 4) { out[i] = lut[px[i]]; out[i + 1] = lut[px[i + 1]]; out[i + 2] = lut[px[i + 2]]; out[i + 3] = 15360; }
  const t = new THREE.DataTexture(out, c.width, c.height, THREE.RGBAFormat, THREE.HalfFloatType); t.minFilter = t.magFilter = THREE.LinearFilter; Object.assign(t, opts); t.needsUpdate = true; return t;
}
