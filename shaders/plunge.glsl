//! program plunge_rope scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
#include "plunge_law"
out vec4 vQ;out vec3 vW;out float vL;void main(){float a=uTime-uP.w,la=position.z,de=la>1.5?.045:0.,Te=la<.5?.36:la<1.5?.32:.26;a-=de;if(a<0.||a>3.6){gl_Position=vec4(2.,2.,2.,1.);return;}float th=position.x*6.2831853,h=position.y,tau=min(a,Te)*(1.-h),age=a-tau;vec3 P=path(th,la,tau,age,1.-.72*tau/Te);vQ=vec4(position.x,h,tau/Te,age);vL=la;vW=P;gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);}
//! fs
#include "plunge_law"
in vec4 vQ;in vec3 vW;in float vL;
        float web(float x,float t,float g){return vnoise(vec2(x*9.+vL*31.,t*1.3+uD.w))*.34+vnoise(vec2(x*24.+vL*7.,t*1.1-g*.5))*.27+vnoise(vec2(x*61.,t*2.3-g*.8))*.22+vnoise(vec2(x*150.,t*5.-g*1.4))*.17;}
        void main(){float x=vQ.x,h=vQ.y,t=vQ.z*5.,g=vQ.w*3.;float k=smoothstep(.93,1.,x),st=mix(web(x,t,g),web(x-1.,t,g),k);vec2 o=vec2(cos(x*6.2832),sin(x*6.2832));float rg=vnoise(o*3.3+vL*5.+t*.35)*.6+vnoise(o*8.7+vL*3.-t*.5)*.4;vec3 q=vW-uP.xyz;st=mix(st,vnoise(q.xz*.8+q.y*vec2(.6,-.45)-g*.4)*.45+vnoise(q.xy*2.1+q.z*vec2(.8,1.1)+g*.6)*.33+vnoise(q.zy*5.3+q.x*vec2(1.2,-.9))*.22,.42);
          {float fx=x*118.+vL*13.+vnoise(vec2(x*20.,t*.8))*5.,f1=1.-abs(2.*vnoise(vec2(fx,t*.9-g*.7))-1.),f2=1.-abs(2.*vnoise(vec2(fx*2.7+4.,t*2.1-g*1.2))-1.);st=mix(st,st*.52+.34*f1*f1+.20*f2,smoothstep(.12,.75,h+.35*sat(vQ.w/.6)));}
          float D=length(uCam-vW),old=sat(vQ.w/.55),tear=mix(.12,.60,sat(h*.72+old*.60))+.22*smoothstep(.6,3.,vQ.w);float al=smoothstep(tear,tear+.13,st);float th=smoothstep(tear+.02,tear+.40,st)*mix(1.,.72,h);
          al*=smoothstep(1.,.86,h+.30*(st-.5))*smoothstep(3.6,2.,vQ.w)*smoothstep(-.4,1.5,vW.y+3.4*(st-.42))*smoothstep(.6,3.,D)*hole(vW);if(al<.012)discard;
          vec3 V=(uCam-vW)/D,px=dFdx(vW),py=dFdy(vW),N=normalize(cross(px,py)+1e-9);al*=mix(smoothstep(.0,.42,abs(dot(N,V))),1.,vL>1.5?0.:.12*(1.-h));/* a sheet seen edge on is spray, not a cut-out */vec3 r1=cross(py,N),r2=cross(N,px);float dt=dot(px,r1);vec3 gr=sign(dt)*(dFdx(st)*r1+dFdy(st)*r2);N=normalize(abs(dt)*N-gr*4.5+1e-9);
          oCol=vec4(applyFog(lit(vW,N,V,th)*mix(.34,1.30,smoothstep(.30,.64,st*.62+.38*rg)),vW)*al,al*mix(.72,1.,th));}

//! program plunge_mist scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
#include "plunge_law"
in vec4 iR;out vec2 vQ;out vec3 vW;out vec3 vA;void main(){float a=uTime-uP.w-.02-iR.y*.10,la=iR.x<.55?0.:iR.x<.8?1.:2.;if(a<0.||a>3.6){gl_Position=vec4(2.,2.,2.,1.);return;}float th=iR.z*6.2831853;vec3 P=path(th,la,.02+.10*iR.y,a,.05+.88*iR.w*iR.w);P.y+=3.3*a*a;vec3 V=normalize(uCam-P),r=normalize(cross(V,vec3(0,1,0)+1e-4)),u=cross(r,V);float s=(1.2+5.8*(1.-exp(-a*5.))+2.4*a)*(.45+.9*iR.y*iR.y)*sqrt(uD.z),c=cos(iR.x*40.),n=sin(iR.x*40.);vQ=position.xy;vec3 q=P+(r*c+u*n)*position.x*s+(u*c-r*n)*position.y*s;vW=q;vA=vec3(a,iR.x*17.,s);gl_Position=projectionMatrix*viewMatrix*vec4(q,1.);}
//! fs
#include "plunge_law"
in vec2 vQ;in vec3 vW,vA;void main(){float r=length(vQ),n=fbm(vQ*1.5+vA.y+vA.x*.5),n2=fbm(vQ*3.7-vA.y+vA.x);float al=smoothstep(1.,.05,r+(n-.5)*1.1)*smoothstep(.22,.75,n*.65+n2*.35+.30*(1.-r))*smoothstep(0.,.05,vA.x)*exp(-vA.x*1.1)*smoothstep(3.6,2.,vA.x)*.56*smoothstep(-.4,1.4,vW.y)*smoothstep(1.,6.,length(uCam-vW))*hole(vW);if(al<.006)discard;vec3 V=normalize(uCam-vW),N=normalize(V*.7+vec3(0,.5,0)+(n2-.5)*1.6);oCol=vec4(applyFog(lit(vW,N,V,.55+.45*n),vW)*al,al);}

//! program plunge_drop scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
#include "plunge_law"
uniform vec3 uCV;in vec4 iR;out vec2 vQ;out vec3 vW,vX,vY;out float vA;void main(){float a=uTime-uP.w-iR.y*iR.y*.16,la=iR.x<.5?0.:iR.x<.74?1.:2.;if(a<0.||a>2.6){gl_Position=vec4(2.,2.,2.,1.);return;}float th=(floor(iR.z*64.)+.5+(iR.w-.5)*.55*(1.+a*2.))/64.*6.2831853,sl=.55+.62*fract(iR.w*37.3),e=.006;vec3 P=path(th,la,iR.y*.1,a,sl),P2=path(th,la,iR.y*.1,a+e,sl);vec3 j=vec3(h1(iR.x*91.)-.5,h1(iR.y*57.)-.5,h1(iR.z*73.)-.5)*(.4+9.*a);P+=j;P2+=j;
      float sz=(.010+.085*pow(fract(iR.x*53.7),9.))*sqrt(uD.z),D=length(uCam-P),w=max(sz,PX(D)*.8);vec3 V=(uCam-P)/D,d=(P2-P)/e*(.0006+.0046*exp(-a*3.4)*sq(fract(iR.w*71.3)))-uCV*.0006;/* first threads, then beads */float L=length(d);vec3 y=L>1e-3?d/L:vec3(0,1,0),x=normalize(cross(y,V)+1e-5);y=cross(V,x);vQ=position.xy;vX=x;vY=y;vec3 q=P+x*position.x*w+y*position.y*(w+min(L,1.4));vW=q;vA=min(1.,sz*sz/(w*w)+.25)*smoothstep(2.6,1.2,a)*smoothstep(-.3,.4,P.y)*smoothstep(.5,2.,D)/(1.+.10*min(L,1.4)/w);gl_Position=projectionMatrix*viewMatrix*vec4(q,1.);}
//! fs
#include "plunge_law"
in vec2 vQ;in vec3 vW,vX,vY;in float vA;void main(){float r=dot(vQ,vQ);if(r>1.)discard;vec3 V=normalize(uCam-vW),N=normalize(vX*vQ.x+vY*vQ.y+V*sqrt(1.-r));float bk=pow(sat(dot(-V,uSunDir)),4.);vec3 T=refract(-V,N,.75);T.y=-T.y;vec3 c=envSample(normalize(T+1e-4),.35)*.45+irradiance(vec3(0,1,0))*.35+envSample(reflect(-V,N),.1)*(.04+.7*r*r)+vec3(dot(uSunE,vec3(.33)))*vec3(1.05,1.,.92)*(.7*bk+.10)*(1.-.6*r)+uSunE*4.*pow(sat(dot(reflect(-V,N),uSunDir)),40.);float al=vA*smoothstep(1.,.72,r);oCol=vec4(applyFog(c,vW)*al,al);}
