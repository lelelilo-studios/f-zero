// What the world turns into above the cloud. Inside the white-out the real sea and islands are switched off and a planet takes their place: a sphere at its true
// size seen from an altitude that runs ahead of the road's, from ten kilometres at the cloud tops to three hundred and forty at the top of the Ladder.
// Its cloud deck is real (a MODIS picture, see tools/build_orbit.py); the air, the light in it and the sea underneath are worked out per pixel.
import { THREE, U } from './lib.js';
export const SWAP = 800;                        // the height, in road metres, at which one world gives way to the other
const K = Math.log(340 / 9.5) / 1018, ss = (a, b, x) => { x = Math.min(1, Math.max(0, (x - a) / (b - a))); return x * x * (3 - 2 * x); };
export const OU = { tOrbit: { value: null } };
let base = null;
/** y: height of the eye; dx, dz: from the eye to where the road meets the sea again. Sets altitude (km), how much of space there is, which world is on, and the strength of the sun without air in front of it */
export function setAltitude(y, dx = 0, dz = 0) {
  const f = 1 / Math.max(200, y); U.uGoal.value.set(dx * f, dz * f, 0);
  base ??= U.uSunE.value.clone(); const on = y > SWAP, sp = ss(880, 1420, y); U.uOrb.value.set(on ? 9.5 * Math.exp((y - SWAP) * K) : 0, sp, on ? 1 : 0, 0); U.uSunE.value.copy(base).lerp(WHITE, on ? .25 + .75 * sp : 0); return on;
}
const WHITE = new THREE.Vector3(6.1, 5.85, 5.5);
export const ORBIT_GLSL = /* glsl */`
uniform sampler2D tOrbit;const float RP=6371.;const vec3 BE=vec3(.046,.108,.262),E0=vec3(6.1,5.85,5.5);
float airUp(float y){return 1./(abs(y)+.0282);}
vec3 dawn(float mu){float am=1./(max(mu,0.)+.05);return exp(-BE*am*1.15)*smoothstep(-.10,.05,mu);} /* sunlight after its way through the air, for a place where the sun stands at height mu */
float hg1(float m,float g){return (1.-g*g)/(12.566*pow(max(1.+g*g-2.*g*m,1e-4),1.5));}
/* how much cloud lies at q: wide weather with clear lanes in it, the picture at its own size, and copies of it five and thirty times smaller that take over as one comes down to it */
float deck(vec2 q,float fine,float mid){/* the weather: fronts a thousand kilometres long, drawn out and curled by the wind, with open sea between them */vec2 z=q/1450.,z1=vec2(vnoise(z*1.3+5.),vnoise(z*1.3+17.))-.5;z+=z1*1.5;vec2 z2=vec2(vnoise(z*2.9+2.),vnoise(z*2.9+31.))-.5;float fr=vnoise(vec2(z.x*1.1+z2.x*1.1,z.y*3.1+z2.y*1.3)+8.)*.62+vnoise(vec2(z.x*2.7+z2.y*1.6,z.y*7.4)+3.)*.38;q+=z2*150.;float g=texture(tOrbit,mat2(.6,-.8,.8,.6)*q/4170.+.71,1.).r,w=texture(tOrbit,q/1010.,.6).r,sy=smoothstep(.32,.67,fr);w=w*mix(.24+.26*mid,1.,sy)*(.62+.55*g)+.34*sy*sy*(.35+.65*g);if(mid>.002){float b=texture(tOrbit,mat2(.80,.60,-.60,.80)*q/211.+.37,1.6).r;w=mix(w,w*(.58+.72*b)+(b-.5)*.06,mid);}if(fine>.002){float c=texture(tOrbit,mat2(.28,.96,-.96,.28)*q/37.+.11,2.2).r;float k=.30*c+.70*(vnoise(q*.62+uTime*.02)*.46+vnoise(q*1.45+3.)*.30+vnoise(q*3.3)*.16+vnoise(q*7.4)*.08);w=mix(w,w*(.45+1.05*k)+(k-.48)*.22,fine);}return w;}
vec3 stars(vec3 d){vec3 a=abs(d);float f=a.x>a.y&&a.x>a.z?0.:a.y>a.z?1.:2.;vec2 u=f<.5?d.yz/a.x:f<1.5?d.xz/a.y:d.xy/a.z;f+=(f<.5?d.x:f<1.5?d.y:d.z)>0.?3.:0.;vec3 c=vec3(0);float px=length(fwidth(d));for(int k=0;k<2;k++){float n=k==0?46.:120.;vec2 z=u*n,i=floor(z),q=z-i;float h=hash12(i+f*71.+float(k)*313.);if(h>(k==0?.93:.88)){vec2 s=vec2(.2)+.6*vec2(hash12(i+f*37.+5.),hash12(i+f*53.+9.));float r=length(q-s)/n,b=pow(fract(h*91.7),k==0?14.:8.)*(k==0?6.:1.1)+(k==0?.05:.016),w=max(px*.75,.0004);float t=fract(h*517.3);c+=mix(vec3(1.,.80,.62),vec3(.72,.84,1.),t)*b*exp(-sq(r/w))*min(1.,.0011/w);}}
  // the band of the galaxy, seen edge on, with dust lanes across it
  vec3 g=normalize(vec3(.42,.36,-.83)),e=normalize(cross(g,vec3(.1,1,.2)));float l=dot(d,g),x=atan(dot(d,cross(g,e)),dot(d,e));float n=fbm(vec2(x*3.1,l*7.)+4.),m=fbm(vec2(x*7.3,l*17.)+9.);c+=(vec3(.20,.17,.16)*exp(-sq(l*4.6))*(.35+1.1*n)+vec3(.10,.10,.13)*exp(-sq(l*2.)))*.17*(1.-.8*smoothstep(.45,.75,m)*exp(-sq(l*9.)));return c;}
/** the planet and its air in direction d, from uOrb.x km up. a: how much of what lies behind (stars, moon) still shows */
vec3 orbit(vec3 d,out vec3 a){float Hk=uOrb.x,y=d.y,b=(RP+Hk)*y,cc=Hk*(2.*RP+Hk),disc=b*b-cc,m=dot(d,uSunDir),hor=length(d.xz),top=exp(-Hk/8.);vec3 c=vec3(0),n;float am;a=vec3(1);
  bool hit=y<0.&&disc>0.;if(hit){float t=cc/(-b+sqrt(disc));vec2 q=d.xz*t;n=normalize(vec3(q.x,RP+Hk+y*t,q.y));float mu=dot(n,uSunDir)*.9+.17,px=t*length(fwidth(d));vec3 E=dawn(mu);E=E0*mix(E,vec3(dot(E,vec3(.3,.6,.1)))*vec3(1.02,1.,.97),.72*smoothstep(.04,.26,mu));
    // clouds: one real deck laid over itself at three sizes, lit across its own slopes, throwing its shadow on the sea
    /* all of it is pinned to the place where the road comes down again, so the ground slides by underneath as the craft goes over the top */vec2 g0=q-uGoal.xy*Hk,w=g0+vec2(410.,-260.)+vec2(uTime*.9,0.),sd=normalize(uSunDir.xz);float fine=smoothstep(.085,.018,px),mid=smoothstep(.42,.11,px),D=deck(w,fine,mid),st=mix(mix(2.2,.45,mid),.09,fine);
    float gr=length(g0*vec2(1.,1.25)+(vec2(vnoise(g0*.05+3.),vnoise(g0*.05+9.))-.5)*22.),gw=smoothstep(64.,18.,gr);float D1=deck(w+sd*st,fine,mid),D2=deck(w+sd*st*5.,fine,mid),cl=mix(smoothstep(.07,.78,D),smoothstep(.10,.80,D),mid),rel=clamp(1.+(D-D1)*mix(.75,1.5,mid)+(D-D2)*mix(.40,.9,mid),.30,1.45),low=1.-smoothstep(.05,.6,mu),sh=1.-.5*smoothstep(.25,.8,deck(w+sd*mix(3.,9.,low),0.,mid));
    cl*=mix(1.,.9*smoothstep(.42,.85,cl),gw);
    // sea: near-black, a skin of sun where the glitter lies, and the pale shelves of a few archipelagos
    vec3 V=-d,Hh=normalize(V+uSunDir);float nh=sat(dot(n,Hh)),nv=max(dot(n,V),.03),rgh=.10+.10*vnoise(w*.013);vec3 sea=vec3(.0055,.021,.058)*(max(mu,0.)+.12)*E;float isl=vnoise(w*.0061+31.)*.58+vnoise(w*.021+7.)*.24+vnoise(w*.063)*.09+vnoise(w*.19)*.055+vnoise(w*.55)*.035,shoal=smoothstep(.70,.80,isl),land=smoothstep(.775,.79,isl+(vnoise(w*.31)-.5)*.03);/* the strait one falls back into: a wide lagoon full of steep green islands under a gap in the weather */float gk=0.,gl=0.,gs=1.;if(gw>.001){vec2 z=g0+(vec2(vnoise(g0*.21+1.),vnoise(g0*.21+13.))-.5)*4.6;float o=vnoise(z*.105+40.)*.50+vnoise(z*.27+7.)*.26+vnoise(z*.71+2.)*.13,f=vnoise(z*1.9)*.07+vnoise(z*4.7)*.04,h0=o+f*smoothstep(.9,.2,px),o1=vnoise((z+sd*.5)*.105+40.)*.50+vnoise((z+sd*.5)*.27+7.)*.26+vnoise((z+sd*.5)*.71+2.)*.13+(vnoise((z+sd*.12)*1.9)*.07+vnoise((z+sd*.12)*4.7)*.04)*smoothstep(.9,.2,px);gk=smoothstep(.44,.555,h0-.07*(1.-gw));gl=smoothstep(.565-.0,.578,h0-.08*(1.-gw));gs=clamp(1.+(h0-o1)*9.,.25,1.9);}
    sea=mix(sea,vec3(.012,.115,.125)*(max(mu,0.)*.9+.05)*E,shoal*.85);sea=mix(sea,vec3(.060,.062,.030)*(.7+.6*vnoise(w*.23))*(max(mu,0.)+.06)*E,land);if(gw>.001){float sm=max(mu,0.)*.9+.05;sea=mix(sea,mix(vec3(.010,.085,.125),vec3(.040,.175,.195),gk*gk*gk)*sm*E,gw*(.45+.55*gk));sea=mix(sea,mix(vec3(.33,.29,.20),mix(vec3(.030,.066,.022),vec3(.058,.074,.034),smoothstep(.45,.9,vnoise(g0*2.3))),smoothstep(.0,.8,gl))*gs*sm*E,gl*smoothstep(.02,.2,gw));land=max(land,gl*gw);}
    float Fr=.02+.98*pow(1.-sat(dot(V,Hh)),5.);sea+=E*(1.-land)*(D_GGX(nh,rgh)*.5+D_GGX(nh,.30)*.28)*Fr*sat(mu*4.)/max(nv*4.,.4);sea*=sh;
    vec3 sky=vec3(.10,.17,.30)*smoothstep(-.12,.25,mu)*1.5,lit=E*(.016+.30*pow(max(mu,0.),.8))*rel,cloud=(lit*mix(vec3(1.),vec3(.96,1.,1.05),mid)+sky*(.8+.5*mid))*mix(.42+.60*smoothstep(.15,1.,D),.34+.42*smoothstep(.12,.95,D),mid);
    c=mix(sea+sky*.03,cloud,cl*(mix(.72,.50,mid)+mix(.26,.48,mid)*smoothstep(.3,.9,D)));
    // towns on the dark side
    float nt=smoothstep(.02,-.08,mu);if(nt>0.){float g=vnoise(w*.045)*vnoise(w*.011+3.),r1=pow(1.-abs(2.*vnoise(w*.10)-1.),9.),r2=pow(1.-abs(2.*vnoise(w*.31+8.)-1.),7.);c+=vec3(1.,.62,.26)*nt*(1.-cl*.85)*smoothstep(.28,.55,g)*(r1*.5+r2*.35+.05)*.55;}
    am=(1.-top)*min(1./(max(dot(V,n),0.)+.03),30.)*.92;}
  else{float h=y<0.?Hk-(RP+Hk)*y*y/(1.+hor):Hk;am=y<0.?71.*exp(-h/7.6)-top*airUp(y):top*airUp(y);n=y<0.?normalize(vec3(0.,RP+Hk,0.)+d*-b):vec3(0,1,0);}
  // the air in between. Seen from outside it is blue: thin and deep high up, paler the more of it one looks through, burnt to orange only right where the night begins
  float mu=dot(n,uSunDir)*.9+.17,day=smoothstep(-.10,.16,mu),dusk=smoothstep(.17,.0,mu)*smoothstep(-.17,-.02,mu);vec3 T=exp(-BE*max(am,0.)*.62);
  if(hit||y>=0.){float z=1.-exp(-am*.10),z2=1.-exp(-am*.026);vec3 blue=mix(vec3(.085,.22,.56),vec3(.50,.66,.90),z2*z2),air=(blue*z*.80+vec3(1.,.74,.46)*z2*(hg1(m,.76)*.55+dusk*.30))*day*E0.x*mix(.115,.16,sat(mu*2.));a=hit?vec3(0):T;return c*T+air;}
  float h=Hk-(RP+Hk)*y*y/(1.+hor),w=1.-exp(-top*Hk*.02);vec3 L=vec3(.92,.95,1.)*exp(-h/4.2)*.55+vec3(.20,.50,1.)*exp(-h/10.)*.95+vec3(.035,.15,.62)*exp(-h/24.)*.50;L=mix(L,vec3(1.,.42,.10)*exp(-h/5.5)*1.0+vec3(.95,.80,.62)*exp(-sq((h-13.)/6.))*.30+vec3(.05,.24,.85)*exp(-sq((h-27.)/14.))*.42,dusk*.75);
  vec3 air=L*(day*.92+dusk*.16)*(1.+hg1(m,.80)*1.6)+vec3(.10,.42,.30)*exp(-sq((h-92.)/7.))*.016;air+=vec3(.10,.24,.55)*top*airUp(y)*.08*day;a=T*smoothstep(4.,30.,h);return air;}
/** a small moon, three days old, with the planet's light on its dark side */
vec3 moon(vec3 d,inout vec3 bg){vec3 M=normalize(vec3(.55,.62,.56));float R=.026;vec3 q=d-M*dot(d,M);float r=length(q)/R;if(dot(d,M)<0.||r>1.02)return vec3(0);vec3 x=normalize(cross(vec3(0,1,0),M)),z=cross(M,x);vec2 p=vec2(dot(q,x),dot(q,z))/R;vec3 n=normalize(x*p.x+z*p.y-M*sqrt(max(0.,1.-dot(p,p))));float s=vnoise(p*3.+7.)*.5+vnoise(p*8.)*.3+vnoise(p*21.)*.2,e=smoothstep(1.01,.985,r);bg*=1.-e;
  float cr=0.;for(int i=0;i<3;i++){float f=5.+6.*float(i);vec2 g=p*f+float(i)*9.,k=floor(g);float h=hash12(k);vec2 o=g-k-.5;float l=length(o)*2.2;cr+=(smoothstep(.75,.55,l)*-.4+smoothstep(.2,.0,abs(l-.72))*.5)*step(.6,h)/(1.+float(i));}return e*(vec3(.56,.53,.49)*(.55+.55*s+cr*.25)*(E0*.30*pow(sat(dot(n,uSunDir)),.8)+vec3(.010,.013,.018)));}
`;
