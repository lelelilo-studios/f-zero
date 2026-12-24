//! program noise_base raw
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}
//! fs
#include "clouds_h"
layout(location=0) out vec4 o;uniform float uZ;vec3 h3(vec3 p){uvec3 q=uvec3(ivec3(p))*uvec3(1597334673u,3812015801u,2798796415u);uint n=(q.x^q.y^q.z);uvec3 r=n*uvec3(1597334673u,3812015801u,2798796415u);r=r^(r>>15);r*=2246822519u;r^=r>>13;return vec3(r)*(1./4294967295.);}
      float cell(vec3 p,float f){p*=f;vec3 i=floor(p),q=p-i;float d=1.;for(int x=-1;x<2;x++)for(int y=-1;y<2;y++)for(int z=-1;z<2;z++){vec3 o=vec3(x,y,z),r=o+h3(mod(i+o,f)+f*7.)-q;d=min(d,dot(r,r));}return 1.-min(sqrt(d),1.);}
      float val(vec3 p,float f){p*=f;vec3 i=floor(p),q=p-i;q=q*q*q*(q*(q*6.-15.)+10.);float s=0.;for(int k=0;k<8;k++){vec3 o=vec3(k&1,(k>>1)&1,k>>2),w=mix(1.-q,q,o);s+=h3(mod(i+o,f)+f*13.).x*w.x*w.y*w.z;}return s;}
      void main(){vec3 p=vec3(vUv,uZ);float a=cell(p,4.),b=cell(p,8.),c=cell(p,15.);o=vec4(val(p,4.)*.5+val(p,8.)*.27+val(p,16.)*.15+val(p,31.)*.08,a*.60+b*.28+c*.12,b*.66+c*.34,c);}

//! program noise3 raw
//! world wet
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}
//! fs
#include "clouds_h"
layout(location=0) out vec4 o;uniform float uZ;uniform sampler3D tN;uniform vec4 SP[96];void main(){vec3 P=vec3((vUv.x-.5)*1520.,262.+vUv.y*752.,(uZ-.5)*1520.);vec4 w=texture(tN,P/900.);vec3 Q=P+(w.rgr-.5)*vec3(120.,50.,120.);float e=0.;for(int i=0;i<96;i++){vec3 d=Q-SP[i].xyz;d.y*=d.y>0.?1.:.8;e+=exp(-(length(d)-SP[i].w)/20.);}float d=-20.*log(max(e,1e-9));
      d=max(d,286.+(w.r-.5)*46.+(texture(tN,P/vec3(520.,900.,520.)+.7).r-.5)*70.*smoothstep(150.,420.,length(P.xz))-P.y);vec3 c=(P-vec3(0,512,0))/vec3(330.,34.+30.*w.r,560.);d=max(d,(1.-length(c+vec3(0.,(w.g-.5)*.8,0.)))*42.);
      float b1=texture(tN,P/430.+.3).g,b2=texture(tN,P/165.).g,b3=texture(tN,P/80.+.6).b;d-=(b1-.42)*95.+(b2-.42)*46.+(b3-.42)*18.;
      vec3 bx=vec3(760.-abs(P.x),1014.-P.y,760.-abs(P.z));d=max(d,30.-min(min(bx.x,bx.z),bx.y)*.8);/* the strays are thin: the sun comes through them */d=max(d,-mix(300.,9.,smoothstep(540.,640.,length(P.xz))));o=vec4(clamp((64.-d)/160.,0.,1.),0,0,1);}

//! program noise_mip raw
//! world wet
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}
//! fs
#include "clouds_h"
layout(location=0) out vec4 o;uniform float uZ;uniform sampler3D tV;uniform vec3 uL;vec3 B=vec3(1520.,752.,1520.);float dn(vec3 u){return smoothstep(0.,34.,texture(tV,u).r*160.-64.);}
      float run(vec3 u,vec3 d,float s0,float g,int n){float t=s0*.6,o=0.,s=s0;for(int i=0;i<n;i++){vec3 q=u+d*t/B;if(q.y>1.||q.y<0.)break;o+=dn(q)*s;s*=g;t+=s;}return o;}
      void main(){vec3 u=vec3(vUv,uZ);float sun=exp(-run(u,uL,13.,1.13,18)*.0105),am=0.;vec3 D[5]=vec3[](vec3(0,1,0),vec3(.8,.6,0),vec3(-.8,.6,0),vec3(0,.6,.8),vec3(0,.6,-.8));for(int i=0;i<5;i++)am+=exp(-run(u,D[i],16.,1.4,6)*.017);o=vec4(texture(tV,u).r,sun,am*.2,1.);}

//! program cloud_march raw
//! world wet
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}
//! fs
#include "clouds_h"
layout(location=0) out vec4 o0;layout(location=1) out vec4 o1;layout(location=2) out vec4 o2;layout(location=3) out vec4 o3;
#include "common"

      uniform sampler3D tN3,tVol;uniform sampler2D tLeg,tOpen;uniform vec3 uC,uGlC[4];uniform vec4 uGl[4];uniform mat4 uInv;uniform int uSteps;uniform vec2 uPx;uniform float uThin,uFar,uIn,uOut,uGrain;uniform vec4 uClD;
      const vec3 B=vec3(1520.,752.,1520.);
      float hg(float m,float g){return (1.-g*g)/(12.566*pow(1.+g*g-2.*g*m,1.5));}
      /* the craft have pushed the cloud away from the road: look up what was there before, and how clear it is now */
      vec3 part(vec3 p,vec3 n,out float clear,out float wall,out float lum){clear=1.;wall=0.;lum=0.;float y=(p.y-262.)/752.;vec4 L=texture(tLeg,vec2(y,.5)),O=texture(tOpen,vec2(y,.5));vec2 d0=p.xz-uC.xz-L.xy,d1=p.xz-uC.xz-L.zw,d;float l0=dot(d0,d0),l1=dot(d1,d1),R,w;if(l0<l1){d=d0;R=O.x;w=O.y;}else{d=d1;R=O.z;w=O.w;l0=l1;}
        if(R<1.||l0>R*R*9.)return p;float r=sqrt(l0);vec2 e0=d/max(r,1e-3);vec3 q=p/27.-vec3(0.,uTime*.10,0.),lt=vec3(-e0.x*.5,.45,-e0.y*.5)+uSunDir*.6;vec4 m=texture(tN3,q);
        // the wall is cauliflower, and rolled into rings by the blast that made it
        float roll=sin(p.y*.17+n.g*7.+m.r*2.)*w,rr=R*(.66+.30*n.g+.36*m.g)+R*.09*roll;clear=smoothstep(rr*.97,rr*1.03+1.2,r);wall=exp(-max(0.,r-rr)/(3.+rr*.16));lum=(m.g-texture(tN3,q+lt*.13).g)*3.2+roll*.25;float a=w*exp(-r/R)*(n.b-.35)*5.;vec2 e=mat2(cos(a),sin(a),-sin(a),cos(a))*d;p.xz+=e/max(r,1e-3)*sqrt(max(r*r-rr*rr,0.))-d;return p;}
      void main(){vec4 a4=uInv*vec4(vUv*2.-1.,1,1);vec3 d=normalize(a4.xyz/a4.w-uCam),iv=1./(d+vec3(1e-6)),lo=uC-B*.5,ta=(lo-uCam)*iv,tb=(lo+B-uCam)*iv,mn=min(ta,tb),mx=max(ta,tb);float t0=max(max(mn.x,mn.y),max(mn.z,0.)),t1=min(mx.x,min(mx.y,mx.z));
        const float BY[16]=float[16](0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);ivec2 pp=ivec2(gl_FragCoord.xy)&3;float j=uGrain*(BY[pp.y*4+pp.x]+.5)/16.;
        vec4 A=vec4(0,0,0,1);o0=o1=o2=o3=A;if(t1<=t0)return;
        float mu=dot(d,uSunDir),ph=hg(mu,.62)*.62+hg(mu,-.18)*.38,t=t0+j*(t0>1.?16.:3.),mt=0.,mw=0.;vec3 cool=vec3(.92,1.,1.12),top=irradiance(vec3(0,1,0))*.46*cool,bot=mix(irradiance(vec3(0,-1,0)),vec3(.60),.65)*.46*cool,sunC=mix(uSunE,dot(uSunE,vec3(.3,.6,.1))*vec3(1.07,.995,.91),.72);{float hi=smoothstep(.9,3.,uOrb.x);/* from above, one sees the side that the whole sky shines on */top*=1.+1.5*hi;bot*=1.+1.1*hi;top=mix(top,vec3(dot(top,vec3(.3,.5,.2)))*vec3(1.05,1.,.93),.8*hi);bot=mix(bot,vec3(dot(bot,vec3(.3,.5,.2)))*vec3(1.03,1.,.95),.8*hi);}
        for(int i=0;i<uSteps;i++){if(t>t1||A.a<.012)break;vec3 p=uCam+d*t,u=(p-lo)/B;vec3 nn=t<700.?texture(tN3,(p-vec3(0.,uTime*2.2,0.))/74.).gba:vec3(.42);float cl=1.,wl=0.,lm=0.;vec3 q=t<900.?part(p,nn,cl,wl,lm):p;vec3 uq=(q-lo)/B;vec4 v=texture(tVol,uq);float hz=uIn*(.062+.15*sat((nn.x-.28)*1.5)),hs=sat(1.-cl/max(hz,1e-3));cl=max(cl,hz);/* the cut is never quite clean: a thin haze hangs in it, so that the road goes off into white and not into a black hole */float f=v.r*160.-64.,st=clamp(t*.030+2.2,2.6,uFar);
          if(f<-18.-16.*uOut){st=max(st,-f*.62);t+=st;continue;}
          vec3 dt=texture(tN3,(q-vec3(0.,uTime*1.6,0.))/61.).gba;f+=(dt.x-.42)*34.+(dt.y-.42)*13.;if(uOut>.5){if(t<1300.&&f<44.){vec4 e1=texture(tN3,q/33.+.2),e2=texture(tN3,q/12.7);f+=((e1.g-.42)*21.+(e2.g-.42)*10.*smoothstep(900.,300.,t))*smoothstep(1300.,800.,t);}if(t>850.&&f<60.){/* far off, heads of a size that can still be told apart */vec4 e3=texture(tN3,q/118.+.35);f+=((e3.g-.44)*52.+(e3.b-.42)*24.)*smoothstep(850.,1500.,t);}}else if(t<260.)f+=(texture(tN3,q/15.5+vec3(0.,-uTime*.09,0.)).g-.42)*7.5*smoothstep(260.,60.,t);
          float den=smoothstep(0.,mix(16.,8.,uOut),f)*cl*(1.+2.6*wl)*uThin;if(den>.003){float s=den*.042*st,al=1.-exp(-s);
            // the sun as it comes through the cloud, a finer shading from the shape of the billow itself, and bounced light from sky and sea
            float g=texture(tVol,uq+uSunDir*17./B).r*160.-64.+(texture(tN3,(q+uSunDir*9.-vec3(0.,uTime*1.6,0.))/61.).g-.42)*34.,rel=mix(sat(.62-(g-f)*.021),sat(.52+lm*1.15),wl*.85),pw=1.-.55*exp(-max(f,0.)*.07)*(1.-sat(mu));
            float side=mix(1.,smoothstep(.55,1.,mu)*.85+.15,uOut);vec3 c=sunC*(v.g*mix(.150,.075,uOut)+pow(v.g,3.)*ph*1.25*side+uOut*(pow(v.g,.42)*hg(mu,.36)*.62+pow(v.g,.18)*.034))*(mix(.34,.10,uOut)+mix(.86,.92,uOut)*rel)*pw;c+=mix(bot,top,sat(.30+.75*v.b+u.y*.2))*mix(vec3(1.),vec3(1.04,1.20,1.46)*1.18,uOut)*(.42+.74*v.b)*mix(.66+.52*rel,.40+1.05*rel,wl*(1.-uOut)); /* the sides of the cut are lit by the sky alone, but they still have a shape */
            c+=sunC*uOut*v.g*v.g*hg(mu,.80)*.34*(1.-.8*sat(f*.05));/* thin edges in front of the sun catch fire */c*=mix(1.,.38+1.25*rel,wl*.9)*(1.+.75*u.y*u.y*uIn)*(1.+.22*uIn);/* light that has already been round the houses: warm where the sun stands, and stronger where only haze is in the way */c+=uIn*(sunC*vec3(.95,1.,1.06)*(.004+.17*hg(mu,.45))*(.35+.65*u.y)*(.30+1.1*rel)+hs*(.55*top+.45*bot)*vec3(.96,1.,1.05)*.30);if(t<420.)for(int k=0;k<4;k++){vec3 z=uGl[k].xyz-p;c+=uGlC[k]*(uGl[k].w*.62/(dot(z,z)+22.))*(.5+rel);}
            A.rgb+=c*(A.a*al);mt+=t*A.a*al;mw+=A.a*al;A.a*=1.-al;}
          if(t<uClD.y)o0=A;if(t<uClD.z)o1=A;if(t<uClD.w)o2=A;t+=st;}
        if(t<uClD.y)o0=A;if(t<uClD.z)o1=A;if(t<uClD.w)o2=A;o3=A;
        // the same air lies between the cloud and the eye as between the eye and anything else
        if(mw>.001){vec4 fg=fogAt(uCam+d*(mt/mw));vec3 T=exp(-fg.w*vec3(.86,1.,1.22));o0.rgb=o0.rgb*T+fg.rgb*(1.-T)*(1.-o0.a);o1.rgb=o1.rgb*T+fg.rgb*(1.-T)*(1.-o1.a);o2.rgb=o2.rgb*T+fg.rgb*(1.-T)*(1.-o2.a);o3.rgb=o3.rgb*T+fg.rgb*(1.-T)*(1.-o3.a);}}

//! program cloud_soft raw
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}
//! fs
#include "clouds_h"
layout(location=0) out vec4 o;uniform sampler2D a,b,c,d;uniform float uSoft;void main(){vec2 q=vUv*2.,h=floor(q),u=q-h;vec2 px=1./vec2(textureSize(a,0));u=clamp(u,px,1.-px);vec4 s=vec4(0);for(int k=0;k<4;k++){vec2 v=u+(vec2(k&1,k>>1)*2.-.5)*px*uSoft;s+=h.y<.5?(h.x<.5?textureLod(a,v,0.):textureLod(b,v,0.)):(h.x<.5?textureLod(c,v,0.):textureLod(d,v,0.));}o=s*.25;}
