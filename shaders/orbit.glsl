//! program air_tr raw
//! world wet
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}
//! fs
precision highp float;precision highp int;in vec2 vUv;layout(location=0) out vec4 o;

#include "common"

#include "orbit_phys"
void main(){vec2 u=(vUv-vec2(.5/256.,.5/64.))/vec2(255./256.,63./64.);float H=sqrt(RA*RA-RP*RP),p=H*u.y,r=sqrt(p*p+RP*RP),a=RA-r,b=p+H,d=a+u.x*(b-a),mu=d<1e-4?1.:clamp((H*H-p*p-d*d)/(2.*r*d),-1.,1.);vec3 s=vec3(0),q;float k;for(int i=0;i<64;i++){float t=d*(float(i)+.5)/64.,h=sqrt(r*r+t*t+2.*r*mu*t)-RP;s+=ext(h,q,k)*d/64.;}o=vec4(exp(-s),1.);}

//! program air_sky raw
//! world wet
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}
//! fs
precision highp float;precision highp int;in vec2 vUv;layout(location=0) out vec4 o;

#include "common"

#include "orbit_phys"
uniform sampler2D tTr;vec3 trans(float r,float mu){return texture(tTr,trUV(r,mu)*vec2(255./256.,63./64.)+vec2(.5/256.,.5/64.)).rgb;}vec3 sunAt(float r,float mu){float hz=-sqrt(max(0.,1.-RP*RP/(r*r)));return trans(r,max(mu,hz+.001))*smoothstep(hz-.012,hz+.012,mu);}void main(){float ms=vUv.x*2.-1.,r=RP+.02+vUv.y*vUv.y*90.;vec3 L=vec3(sqrt(1.-ms*ms),ms,0.),S2=vec3(0),F=vec3(0);for(int i=0;i<64;i++){float a=6.2831853*(float(i%8)+.5)/8.,z=1.-2.*(float(i/8)+.5)/8.;vec3 d=vec3(cos(a)*sqrt(1.-z*z),z,sin(a)*sqrt(1.-z*z));float b=r*d.y,c=r*r-RP*RP,q=b*b-c;bool hit=d.y<0.&&q>0.;float D=hit?-b-sqrt(q):outer(r,d.y);vec3 T=vec3(1),R;float mi;
      for(int j=0;j<20;j++){float t=D*(float(j)+.5)/20.;vec3 P=vec3(0,r,0)+d*t;float rr=length(P);vec3 e=ext(rr-RP,R,mi),sc=R+mi,st=exp(-e*D/20.),in1=(1.-st)/max(e,vec3(1e-7));S2+=T*in1*sc*sunAt(rr,dot(P,L)/rr)/(4.*PI);F+=T*in1*sc;T*=st;}if(hit){vec3 P=normalize(vec3(0,r,0)+d*D);S2+=T*sunAt(RP+.01,dot(P,L))*max(dot(P,L),0.)*.12/PI;}}o=vec4(S2/64./(1.-min(F/64.,vec3(.98))),1.);}

//! program air_ground raw
//! world wet
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}
//! fs
precision highp float;precision highp int;in vec2 vUv;layout(location=0) out vec4 o;

#include "common"

#include "orbit_phys"
uniform sampler2D tTr;vec3 trans(float r,float mu){return texture(tTr,trUV(r,mu)*vec2(255./256.,63./64.)+vec2(.5/256.,.5/64.)).rgb;}vec3 sunAt(float r,float mu){float hz=-sqrt(max(0.,1.-RP*RP/(r*r)));return trans(r,max(mu,hz+.001))*smoothstep(hz-.012,hz+.012,mu);}uniform sampler2D tMS;uniform vec3 uLs;void main(){float H=max(uOrb.x,.02),r=RP+H,dip=asin(min(1.,sqrt(H*(2.*RP+H))/r)),v=vUv.y,x=v*2.-1.,el=x>0.?x*x*(1.5708+dip)-dip:-x*x*(1.5708-dip)-dip,ph=sq((vUv.x-.5/128.)*128./127.)*PI;vec3 d=vec3(cos(ph)*cos(el),sin(el),sin(ph)*cos(el)),L=uLs,Lt=vec3(cos(asin(uSunDir.y)),uSunDir.y,0.);
      vec3 P0=vec3(0,r,0);float b=r*d.y,c=H*(2.*RP+H),q=b*b-c;bool hit=x<0.&&q>0.;float t1=hit?c/(-b+sqrt(q)):outer(r,d.y),t0=0.;if(H>72.){float RE=RP+72.,q2=b*b-(r*r-RE*RE);if(q2<=0.||b>0.){o=vec4(0,0,0,1);return;}t0=-b-sqrt(q2);t1=min(t1,-b+sqrt(q2));}
      float m=dot(d,Lt),pr=3./(16.*PI)*(1.+m*m),g=.78,pm=3./(8.*PI)*(1.-g*g)*(1.+m*m)/((2.+g*g)*pow(1.+g*g-2.*g*m,1.5));vec3 T=vec3(1),S0=vec3(0),R;float mi,e1=mix(2.2,1.,smoothstep(4.,60.,H)),tp=0.;const int N=36;
      for(int i=0;i<N;i++){float tn=pow((float(i)+1.)/float(N),e1),t=t0+(t1-t0)*(tp+tn)*.5,dt=(t1-t0)*(tn-tp);tp=tn;vec3 P=P0+d*t;float rr=length(P),h=rr-RP,ms=dot(P,L)/rr;vec3 e=ext(h,R,mi),sn=sunAt(rr,ms),M=texture(tMS,vec2(ms*.5+.5,sqrt(sat((h-.02)/90.)))).rgb,st=exp(-e*dt);S0+=T*(1.-st)/max(e,vec3(1e-7))*((R*pr+mi*pm)*sn+(R+mi)*M);T*=st;}
      o=vec4(S0*ES,1.);}

//! program planet scene
//! world wet
//! state transparent blend=src_alpha,one_minus_src_alpha,zero,zero depth_write=0
//! vs
#include "orbit_ray_vs"
//! fs
#include "orbit_orbit_glsl"
in vec3 vD;uniform sampler2D tGA,tGB;uniform vec4 uAirF;uniform float uUp;uniform vec3 uSunB;uniform mat4 uVPs;
vec3 envSea(vec3 d,float l){vec2 u=octUV(d);return lateSun(envLevel(u,l),d);}
void main(){vec3 d=normalize(vD);float H=uOrb.x,b=(RP+H)*d.y,cc=H*(2.*RP+H),disc=b*b-cc,fw=length(fwidth(d));
  if(d.y>=0.||disc<=0.)discard;
  float t=cc/(-b+sqrt(disc)),sl=length(d.xz)*t/RP;vec2 q=uCam.xz*.001+d.xz*t*(1.+sl*sl*(.16667+.075*sl*sl));vec3 n=normalize(vec3(d.x*t,RP+H+d.y*t,d.z*t)),V=-d;float px=t*fw/max(dot(V,n),.05)*.55,pxn=t*fw*.7;
  // near by the real sea and the real islands are still there, and are only taken over far out, or once the eye is high
  float f=max(uAirF.x,smoothstep(uAirF.y,uAirF.z,t))*smoothstep(.36,.62,H);if(f<.002)discard;
  {vec4 z=uVPs*vec4(uCam+d*min(H/max(-d.y,1e-4),38.)*970.,1);gl_FragDepth=uAirF.x>0.?0.:clamp(z.z/z.w*.5+.5,0.,1.);}
  float mu=dot(n,uSunDir)*.90+uUp,nv=max(dot(V,n),.02);vec3 E=ES*trans(RP+.05,max(mu,0.))*smoothstep(-.05,.03,mu),sk=vec3(.115,.170,.255)*(.10+smoothstep(-.12,.30,mu))*1.6;
  vec2 gq=q*1000.;float rw=max(abs(gq.x-0.0),abs(gq.y-400.0))/13200.0,rn=max(abs(gq.x-0.0),abs(gq.y-330.0))/2100.0;
  // open water; shelves and islands beyond the reach of the picture
  vec3 body=vec3(.0026,.0225,.0375)*(sk*3.1*.32+E*max(mu,.0)*.8+.02);float water=1.;vec3 g=body;float isl=0.;
  if(rw>.8){float o=vnoise(q*.017+31.)*.55+vnoise(q*.047+7.)*.27+vnoise(q*.13+3.)*.12+vnoise(q*.41)*.06;vec2 wq=q+(vec2(vnoise(q*.33+3.),vnoise(q*.33+19.))-.5)*2.6;float fr=smoothstep(3.,.4,px)*((vnoise(wq*.86)-.5)*.030+(vnoise(wq*2.3)-.5)*.013),h=o+fr+.009,far=smoothstep(17.,30.,length(q));isl=h;float sh=smoothstep(.690,.742,h+(vnoise(wq*.5+8.)-.5)*.05)*far,ld=smoothstep(.742,.747,h)*far;
    vec3 lagoon=mix(vec3(.008,.070,.090),vec3(.050,.165,.150),smoothstep(.715,.744,h))*(E*max(mu,.03)*.55+sk*.35);/* what grows where: forest on the high ground, fields and dry grass lower down, a few grey towns on the coast; and hills, seen by their shade */vec2 s2=normalize(uSunDir.xz);float z1=vnoise(wq*.19+11.),z2=vnoise(wq*.55+2.),z3=vnoise(wq*1.7+6.),up=smoothstep(.752,.83,h),r0=1.-abs(2.*vnoise(wq*.40+5.)-1.),r1=1.-abs(2.*vnoise((wq+s2*.55)*.40+5.)-1.),r2=vnoise(wq*1.15),r3=vnoise((wq+s2*.30)*1.15),rel=clamp(1.+((r0-r1)*1.9+(r2-r3)*1.5)*(.35+.65*up),.30,1.7);vec3 al=mix(vec3(.066,.082,.034),vec3(.021,.040,.017),smoothstep(.34,.62,z1*.55+z2*.35+up*.30));al=mix(al,vec3(.120,.108,.064),smoothstep(.56,.74,z2*.5+z3*.5)*(1.-up)*.75);al=mix(al,vec3(.135,.133,.130),smoothstep(.70,.80,vnoise(wq*.27+71.))*smoothstep(.80,.757,h)*(.35+.9*z3));al*=.82+.36*z3;vec3 sand=vec3(.19,.182,.140)*(E*max(mu,.03)*.6+sk*.3),wood=al*(E*(.04+max(mu,.0))*rel+sk*.35);
    g=mix(g,lagoon,sh*.85);g=mix(g,mix(sand,wood,smoothstep(.7440,.7500,h+(z3-.5)*.006)),ld);water*=1.-ld;}
  if(rw<1.){vec2 u=(gq-vec2(0.0,400.0))/26400.0+.5;vec4 w=textureGrad(tGB,u,dFdx(u),dFdy(u));float k=smoothstep(1.,.86,rw);w.rgb*=1./.6;if(rn<1.){vec2 u2=(gq-vec2(0.0,330.0))/4200.0+.5;vec4 z=textureGrad(tGA,u2,dFdx(u2),dFdy(u2));z.rgb*=1./.6;w=mix(w,z,smoothstep(1.,.92,rn));}w.rgb*=uSunE/uSunB;/* its open water takes on the colour of the sea round it, so that the picture has no edge */{vec3 rf=textureLod(tGB,vec2(.04),5.).rgb/.6*uSunE/uSunB;float s=dot(w.rgb,vec3(.2,.5,.3))/max(dot(rf,vec3(.2,.5,.3)),1e-4);w.rgb*=mix(vec3(1),body/max(rf,vec3(1e-4)),w.a*smoothstep(4.5,1.4,s));}g=mix(g,w.rgb,k);water=mix(water,w.a,k);}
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
  oCol=vec4(min(veil(c,1e6),vec3(200.)),f);}

//! program blit_flip raw
//! world wet
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}
//! fs
precision highp float;in vec2 vUv;out vec4 o;uniform sampler2D t;void main(){vec4 c=texture(t,vec2(1.-vUv.x,vUv.y));o=vec4(clamp(c.rgb*.6,0.,1.),c.a);}
