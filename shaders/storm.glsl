//! program storm_march raw
//! world dry
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0.,1.);}
//! fs
#include "clouds_h"
layout(location=0) out vec4 o0;layout(location=1) out vec4 o1;layout(location=2) out vec4 o2;layout(location=3) out vec4 o3;

/* the haze before the front is the one for great heights, which gives back no light of its own here: that is what keeps its folds dark */
#undef DRY
#include "common"
uniform sampler3D tN3;uniform mat4 uInv;uniform int uSteps;uniform float uOut,uGrain;uniform vec4 uBolt,uGl[4];uniform vec3 uGlC[4];uniform vec4 uClD;
      const vec3 LO=vec3(-60.0,205.0,-8240.0),HI=vec3(1850.0,960.0,-3180.0);
      const vec3 F1=vec3(1.,.50,1.)/430.,F2=vec3(1.,.66,1.)/170.,F0=vec3(1.,.42,1.)/900.;/* heads are drawn out downwards: a front hangs in folds */
      float hg(float m,float g){return (1.-g*g)/(12.566*pow(1.+g*g-2.*g*m,1.5));}
      /* how deep in the bank p is, metres, before anything billows: steep in front, where it leans over what it is about to swallow, trailing off behind */
      float bank(vec3 p){vec2 q=p.xz-vec2(930.0,-5010.0);q/=vec2(770.,q.y<0.?3100.:1640.);float h=(p.y-236.)/440.;q.x+=.075*sin(clamp(h,0.,1.)*2.6)*smoothstep(.2,-.6,q.x);float e=length(q),side=(1.-e)*770.,e4=e*e*e*e,top=(sqrt(max(0.,1.-e4*.97))*(.84+.13*sin(p.z*.0046+1.)+.10*sin(p.z*.0021+p.x*.003+.6)+.52*smoothstep(-.85,-.15,q.x)-.40*smoothstep(-.1,.9,q.x))*(1.-.50*smoothstep(.38,1.,q.y))-h)*440.;/* and on the side towards the open country it runs down to nothing */float k=clamp(.5+.5*(top-side)/60.,0.,1.);return mix(top,side,k)-60.*k*(1.-k);}
      void main(){vec4 a4=uInv*vec4(vUv*2.-1.,1,1);vec3 d=normalize(a4.xyz/a4.w-uCam),iv=1./(d+vec3(1e-6)),ta=(LO-uCam)*iv,tb=(HI-uCam)*iv,mn=min(ta,tb),mx=max(ta,tb);float t0=max(max(mn.x,mn.y),max(mn.z,0.)),t1=min(mx.x,min(mx.y,mx.z));vec4 A=vec4(0,0,0,1);o0=o1=o2=o3=A;if(t1<=t0)return;
        const float BY[16]=float[16](0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);ivec2 pp=ivec2(gl_FragCoord.xy)&3;float j=uGrain*(BY[pp.y*4+pp.x]+.5)/16.,mu=dot(d,uSunDir),ph=hg(mu,.60)*.55+hg(mu,-.22)*.45,t=t0+j*8.,mt=0.,mw=0.;vec3 al=vec3(.88,.50,.37),sun=uSunE*al,top=irradiance(vec3(0,1,0))*al*.80,low=vec3(.66,.27,.17)*.46;
        for(int i=0;i<uSteps;i++){if(t>t1||A.a<.012)break;vec3 p=uCam+d*t;float b=bank(p),st=clamp(t*.026+3.,4.,30.);if(b<-190.){t+=max(st,(-b-150.)*.7);continue;}float afar=smoothstep(600.,2400.,t);
          // heads roll up the front and over; inside, long curtains blown along the ground
          vec3 w=vec3(uTime*5.5,-uTime*7.*smoothstep(260.,520.,p.y),uTime*2.);vec4 n1=texture(tN3,(p+w)*F1),n2=texture(tN3,(p+w*1.4)*F2+.3);float fine=mix(18.,70.,smoothstep(2000.,600.,t)),nb=afar>0.?texture(tN3,(p+w)*F0).g:.45,f=b+mix((n1.g-.44)*190.+(n2.g-.42)*fine,(nb-.45)*330.+(n1.g-.44)*46.,afar),near=smoothstep(1500.,500.,t);vec4 n3=vec4(.42);if(near>0.&&f<70.){n3=texture(tN3,(p+w*1.8)/62.+.6);f+=(n3.g-.42)*20.*near;}
          if(f>0.){float skin=smoothstep(0.,mix(34.,210.,afar),f),deep=smoothstep(40.,150.,b)*(1.-afar);float cur=smoothstep(.27,.68,texture(tN3,vec3(p.x*.0016+uTime*.030,p.y*.0085,p.z*.0060+uTime*.09)).g);cur=mix(cur,smoothstep(.3,.62,texture(tN3,vec3(p.x*.0060-uTime*.11,p.y*.021,p.z*.0145+uTime*.17)).g),.42);float gust=smoothstep(.22,.80,cur);float hh=sat((p.y-236.)/440.);float den=skin*mix(.036,(.0014+.0150*gust*gust)*(1.+5.*smoothstep(.12,.32,hh)),deep)*mix(1.,.45,smoothstep(.62,1.02,hh));/* thin where it blows off at the top */
            float s1=max(bank(p+uSunDir*55.)+(texture(tN3,(p+uSunDir*55.+w)*F1).g-.44)*190.,0.),s2=max(bank(p+uSunDir*150.),0.),od=s1*.012+s2*.010,L=mix(exp(-od)+.24*exp(-od*.32),.80,.82*afar);/* which way this lump faces: how fast the dust thins out towards the sun */vec3 q=p+uSunDir*26.;float fq=bank(q)+(texture(tN3,(q+w)*F1).g-.44)*190.+(texture(tN3,(q+w*1.4)*F2+.3).g-.42)*70.,fc=b+(n1.g-.44)*190.+(n2.g-.42)*70.;float pit=smoothstep(110.,-60.,b);float rel=sat(.34+(fc-fq)*.013+(n3.g-texture(tN3,(p+w*1.8+uSunDir*12.)/62.+.6).g)*1.3*near);rel*=rel*(3.-2.*rel);if(afar>0.)rel=mix(rel,sat(.52+(nb-texture(tN3,(p+w+uSunDir*150.)*F0).g)*2.6),afar);
            vec3 c=sun*L*(ph*1.0+.036)*mix(.12+.95*rel,.66+.36*rel,afar)*mix(.40+.75*pit,.72+.45*pit,afar)+mix(low*.45,top*vec3(.92,.98,1.08),mix(sat(.05+.75*hh)*pit,.35+.5*hh,afar))*mix(.26+.46*rel,.74+.24*rel,afar)*(.45+.65*pit);c*=mix(mix(.46,.86,afar),1.,smoothstep(.0,.40,hh));c=mix(c,vec3(dot(c,vec3(.3,.6,.1)))*vec3(1.10,.98,.80),.42*afar)*(1.+.85*afar);c=mix(c,mix(vec3(.036,.0115,.0055),vec3(.262,.106,.047),gust)*(.50+.9*cur)*(.50+1.5*hh)*(1.+1.5*pow(sat(mu),3.)),deep*.94);
            if(uBolt.w>0.){vec3 z=uBolt.xyz-p;z.y*=.45;c+=vec3(.75,.80,1.25)*uBolt.w*(1./(dot(z,z)/5200.+.35))*(.5+.8*rel);}
            if(t<360.)for(int k=0;k<4;k++){vec3 z=uGl[k].xyz-p;c+=uGlC[k]*(uGl[k].w*.40/(dot(z,z)+20.));}
            float a=1.-exp(-den*st);A.rgb+=c*(A.a*a);mt+=t*A.a*a;mw+=A.a*a;A.a*=1.-a;}
          else{float g=.0052*pow(smoothstep(-190.,0.,b),1.6)*exp(-max(p.y-236.-6.,0.)/34.)*(.25+1.5*n2.g);/* and round its foot the ground smokes */if(g>.0002){float a=1.-exp(-g*st);A.rgb+=(sun*.085+top*.42)*(A.a*a);mt+=t*A.a*a;mw+=A.a*a;A.a*=1.-a;}else st=max(st,-f*.5);}
          if(t<uClD.y)o0=A;if(t<uClD.z)o1=A;if(t<uClD.w)o2=A;t+=st;}
        if(t<uClD.y)o0=A;if(t<uClD.z)o1=A;if(t<uClD.w)o2=A;o3=A;
        if(mw>.001){float mt1=mt/mw;vec4 fg=fogAt(uCam+d*mt1);fg.w*=1.+3.2*smoothstep(400.,1900.,mt1);/* what stands that far away in dust has more than its share of it in front */vec3 T=exp(-fg.w*vec3(.92,1.,1.12));o0.rgb=o0.rgb*T+fg.rgb*(1.-T)*(1.-o0.a);o1.rgb=o1.rgb*T+fg.rgb*(1.-T)*(1.-o1.a);o2.rgb=o2.rgb*T+fg.rgb*(1.-T)*(1.-o2.a);o3.rgb=o3.rgb*T+fg.rgb*(1.-T)*(1.-o3.a);}}

//! program bolt scene
//! world dry
//! state cull=none transparent blend=one,one,zero,one depth_write=0
//! vs
in float aS;out float vS;out vec3 vP;void main(){vS=aS;vP=position;gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}
//! fs
in float vS;in vec3 vP;uniform float uK;void main(){float e=1.-abs(vS),L=length(uCam-vP);oCol=vec4(vec3(.80,.86,1.3)*(exp(-vS*vS*120.)*34.+exp(-vS*vS*14.)*2.6*e+e*e*.5)*uK*mix(.22,1.,veilT(L)),0.);}

//! program sand_run scene
//! world dry
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec4 aF;in vec3 aK,aE;out vec4 vF;out vec3 vK,vP,vE;void main(){vec3 p=position;vF=aF;vK=aK;vE=aE;float s=sin(uTime*.6+aK.y+aF.y*.9)*aF.w*aF.w*(aK.x>1.5?1.6:.5)*(.25+.75*aK.z);p.x+=s;p.z-=s*.5;vP=p;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}
//! fs
vec3 lit(vec3 P,float sh,vec3 E){vec3 V=normalize(uCam-P);float ph=.40+1.5*pow(sat(dot(-V,uSunDir)),3.);return vec3(.74,.43,.25)*(E*1.05+uSunE*.20*ph*sh);}in vec4 vF;in vec3 vK,vP,vE;void main(){float a=vF.x,t=vF.y-uTime,x=a*vF.z,f=vF.w;float n1=vnoise(vec2(x*1.3+vK.y,t*1.6)),n2=vnoise(vec2(x*4.3+vK.y*2.,t*3.4)),n3=vnoise(vec2(x*13.,t*7.+vK.y)),st=n1*.42+n2*.34+n3*.24,ed=1.-abs(a)-.22*(n2-.3),al;
      if(vK.x>1.5)al=smoothstep(0.,.8,ed)*smoothstep(.15,.8,vnoise(vec2(x*.5+vK.y,t*.7)))*.30*smoothstep(.10,.6,f);else{float th=mix(.16,.46,f)+vK.x*.12;al=smoothstep(th,th+.34,st)*smoothstep(0.,.34,ed)*mix(.95,.70,f);if(vK.z<.5)al=smoothstep(.0,.9,ed)*smoothstep(.22,.75,st)*mix(.62,.20,f);/* a thread is loose grains, and frays as it falls */}
      al*=smoothstep(.0,.03,f)*smoothstep(1.,.93,f);if(al<.006)discard;float sh=sunShadow(vP,uSunDir)*uSunK;oCol=vec4(applyFog(lit(vP,sh,vE)*(.60+.75*st),vP)*al,al);}

//! program sand_puff scene
//! world dry
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec4 iP;in vec2 iD;in vec3 iE;out vec2 vQ;out vec3 vP,vE;out vec3 vA;void main(){float a=fract(uTime*.13+iD.y);vA=vec3(a,iD);vE=iE;vQ=position.xy;vec3 c=iP.xyz+vec3(0,.30,0)*a*iP.w,F=normalize(uCam-c),R=normalize(cross(vec3(0,1,0),F)),Up=cross(F,R);vec3 p=c+(R*position.x+Up*position.y)*iP.w*(.40+.85*a)+F*1.5;vP=p;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}
//! fs
vec3 lit(vec3 P,float sh,vec3 E){vec3 V=normalize(uCam-P);float ph=.40+1.5*pow(sat(dot(-V,uSunDir)),3.);return vec3(.74,.43,.25)*(E*1.05+uSunE*.20*ph*sh);}in vec2 vQ;in vec3 vP,vE,vA;void main(){float r=length(vQ),n=fbm(vQ*1.4+vA.z*37.+vec2(0.,-uTime*.2));float al=smoothstep(1.,.1,r+(n-.5)*.9)*sin(vA.x*3.14159)*vA.y*.62;if(al<.004)discard;oCol=vec4(applyFog(lit(vP,sunShadow(vP,uSunDir)*uSunK,vE)*(.8+.35*n),vP)*al,al);}

//! program grit scene
//! world dry
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec4 iR;uniform vec3 uV;uniform float uAmt;out vec2 vQ;out float vA;void main(){const vec3 W=vec3(26.,1.5,-15.);vec3 B=vec3(70.,34.,70.);vec3 c=(fract(iR.xyz+W*uTime/B+vec3(sin(iR.w*40.+uTime*1.3),cos(iR.w*50.+uTime),0.)*.02-uCam/B)-.5)*B;vec3 rel=W-uV;vec3 a=uCam+c,b=a+rel*.011;vec4 p0=projectionMatrix*viewMatrix*vec4(a,1.),p1=projectionMatrix*viewMatrix*vec4(b,1.);vec2 s=normalize((p1.xy/max(p1.w,.1)-p0.xy/max(p0.w,.1))*vec2(projectionMatrix[1][1]/projectionMatrix[0][0],1.)+1e-5),q=vec2(-s.y,s.x)*vec2(projectionMatrix[0][0]/projectionMatrix[1][1],1.);vec4 p=mix(p0,p1,position.x);float L=length(c);p.xy+=q*position.y*(.022+.03*iR.w)*projectionMatrix[1][1];vQ=position.xy;vA=step(iR.w*.999,uAmt)*smoothstep(35.,20.,L)*smoothstep(3.,8.,L);if(p0.w<.5||p1.w<.5||vA<=0.)p=vec4(2,2,2,1);gl_Position=p;}
//! fs
in vec2 vQ;in float vA;uniform vec3 uTint;void main(){float a=max(0.,vA*(1.-vQ.y*vQ.y)*sin(vQ.x*3.1416)*.55);oCol=vec4(uTint*a,a);}

//! program beam scene
//! world dry
//! state cull=none transparent blend=one,one,zero,one depth_write=0
//! vs
in vec3 aQ;out vec3 vP,vQ;void main(){vP=position;vQ=aQ;float L=distance(uCam,position);gl_Position=L>330.?vec4(2,2,2,1):projectionMatrix*viewMatrix*vec4(position,1.);}
//! fs
in vec3 vP,vQ;uniform float uGain;void main(){float L=length(uCam-vP),k=smoothstep(6.,34.,L)*smoothstep(290.,150.,L)*smoothstep(120.,70.,vQ.y);if(k<.004)discard;float sh=sunShadow(vP,uSunDir);if(sh<.01)discard;vec3 d=(vP-uCam)/L;float m=sat(dot(d,uSunDir)*.5+.5),n=vnoise(vec2(vP.x+vP.z,vP.y-uTime*.6)*.11+vQ.z*9.)*.6+vnoise(vec2(vP.x-vP.z+uTime*.7,vP.y)*.37+vQ.z)*.4;oCol=vec4(uSunE*vec3(1.,.82,.62)*sh*k*(.25+1.2*n)*(.010+.030*m*m)*uGain,0.);}

//! program flare scene
//! world dry
//! state cull=none transparent blend=one,one,zero,one depth_write=0
//! vs
in vec4 iB;out vec2 vQ;out vec2 vK;void main(){vQ=position.xy;vec3 c=iB.xyz;float L=distance(uCam,c),f=fract(uTime*.85-iB.w/420.),k=.30+exp(-f*5.5)*1.0;if(iB.w<0.){f=fract(uTime*.42+iB.w*.37);k=-(.04+1.5*smoothstep(0.,.12,f)*smoothstep(.62,.40,f));}vK=vec2(k,L);vec3 r=vec3(viewMatrix[0][0],viewMatrix[1][0],viewMatrix[2][0]),u=vec3(viewMatrix[0][1],viewMatrix[1][1],viewMatrix[2][1]);float w=9.+min(L,300.)*.020;vec3 p=c+(r*position.x+u*position.y)*w+(uCam-c)/max(L,1.)*1.5;gl_Position=L>900.||L<9.?vec4(2,2,2,1):projectionMatrix*viewMatrix*vec4(p,1.);}
//! fs
in vec2 vQ,vK;void main(){float r=length(vQ);if(r>1.)discard;float w=9.+min(vK.y,300.)*.020,d=smoothstep(9.,30.,vK.y),T=veilT(vK.y)*exp(-uDust.w*vK.y*.55);float core=exp(-pow(r*w/(.36+vK.y*.0012),2.))*8.,halo=(exp(-r*r*26.)*.55+pow(1.-r,2.6)*.20)*(1.+uDust.w*300.);oCol=vec4((vK.x<0.?vec3(1.,.07,.03):vec3(1.,.55,.16))*(core+halo)*abs(vK.x)*T*d,0.);}

//! program shaft scene
//! world dry
//! state cull=none transparent blend=one,one,zero,one depth_write=0
//! vs
in vec4 iA,iF;out vec2 vQ;out vec3 vP;out float vS;void main(){vQ=position.xy;vec3 a=iA.xyz,b=iF.xyz,x=normalize(b-a),c=mix(a,b,position.y),s=normalize(cross(x,uCam-c));vS=iF.w;vP=c+s*position.x*iA.w*(1.+.35*position.y);gl_Position=projectionMatrix*viewMatrix*vec4(vP,1.);}
//! fs
in vec2 vQ;in vec3 vP;in float vS;void main(){float L=length(uCam-vP),e=max(0.,1.-vQ.x*vQ.x)/* at the rim of the sheet the value is carried a little past one */,k=e*e*exp(-2.2*vQ.x*vQ.x)*smoothstep(0.,.16,vQ.y)*smoothstep(1.,.96,vQ.y)*mix(.70,1.25,vQ.y*vQ.y)*smoothstep(4.,45.,L)*smoothstep(900.,350.,L);if(k<.003)discard;float n=vnoise(vec2(vQ.x*2.3+vS*31.,vQ.y*3.-uTime*.05))*.55+vnoise(vec2(vP.x+vP.z,vP.y*1.2+uTime*1.1)*.10)*.45;oCol=vec4(uSunE*vec3(1.,.86,.70)*k*(.30+1.5*n*n)*vS*.050,0.);}

//! program dust_far scene
//! world dry
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec4 iD;in float iE;out vec2 vQ;out vec3 vP;out float vE;void main(){float t=uTime*.05+iE*9.;vec3 o=iD.xyz+vec3(sin(t)*60.,0.,cos(t*.7)*60.);vec3 c=o+vec3(0,iD.w*position.y,0),s=normalize(cross(vec3(0,1,0),uCam-o));float y=position.y;c+=s*(sin(y*3.1+uTime*.55+iE*5.)*.06*y+sin(y*7.+uTime*.9)*.018*y)*iD.w+vec3(.866,0,-.5)*y*y*iD.w*.16;vQ=position.xy;vE=iE;vP=c+s*position.x*iD.w*.20;gl_Position=projectionMatrix*viewMatrix*vec4(vP,1.);}
//! fs
in vec2 vQ;in vec3 vP;in float vE;void main(){float y=vQ.y,w=mix(.16,.62,pow(y,.8))+.5*exp(-y*16.),x=vQ.x/w;if(abs(x)>1.)discard;float a=asin(clamp(x,-1.,1.)),n=fbm(vec2(a*1.3-uTime*2.6+y*7.+vE*7.,y*5.-uTime*.55))*.62+vnoise(vec2(a*3.4-uTime*4.4+y*15.,y*13.-uTime))*.38;float e=1.-x*x,k=pow(e,.75)*smoothstep(.22,.72,n+.22*exp(-y*7.))*smoothstep(1.,.45,y)*smoothstep(0.,.015,y)*.80;if(k<.004)discard;vec3 sd=normalize(cross(vec3(0,1,0),uCam-vP)),nn=normalize(sd*x+normalize(uCam-vP)*sqrt(e));float l=sat(dot(nn,uSunDir)*.6+.4);vec3 c=(uSunE*l*.34+irradiance(vec3(0,1,0))*.55)*vec3(.86,.51,.34);oCol=vec4(applyFog(c,vP)*k,k);}
