//! program cumulus_march raw
//! world wet
//! state depth_test=0 depth_write=0
//! vs
precision highp float;in vec3 position;
#include "orbit_ray_vs"
//! fs
precision highp float;precision highp int;precision highp sampler2D;precision highp sampler3D;in vec3 vD;layout(location=0) out vec4 o;

#include "common"

#include "orbit_orbit_glsl"

      uniform int uN;uniform float uGrow,uAmt;const float HB=1.02,HH=1.45;
      void main(){vec3 d=normalize(vD);float H=uOrb.x,k=dot(d.xz,d.xz)/12742.,b=d.y,t0=0.,t1=0.,HT=HB+HH;o=vec4(0,0,0,1);if(b<-dipAt(H)&&H<HB)return;
        if(H>HT){float q=b*b-4.*k*(H-HT);if(b>=0.||q<=0.)return;float r=sqrt(q);t0=2.*(H-HT)/(r-b);float q2=b*b-4.*k*(H-HB);t1=q2>0.?2.*(H-HB)/(sqrt(q2)-b):(r-b)/(2.*k);}
        else if(H>HB){float q2=b*b-4.*k*(H-HB);t1=b<0.&&q2>0.?2.*(H-HB)/(sqrt(q2)-b):2.*(HT-H)/(b+sqrt(b*b+4.*k*(HT-H)));}
        else{t0=2.*(HB-H)/(b+sqrt(b*b+4.*k*(HB-H)));t1=2.*(HT-H)/(b+sqrt(b*b+4.*k*(HT-H)));}
        t0=max(t0,1.2);t1=min(t1,46.);if(t1<=t0)return;
        const float BY[16]=float[16](0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);ivec2 pp=ivec2(gl_FragCoord.xy)&3;float j=(BY[pp.y*4+pp.x]+.5)/16.;
        float mu=dot(d,uSunDir),t=t0,mt=0.,mw=0.;vec2 sd=normalize(uSunDir.xz),c0=uCam.xz*.001;vec3 cool=vec3(.90,1.,1.16),top=irradiance(vec3(0,1,0))*.52*cool,low=mix(irradiance(vec3(0,-1,0)),vec3(.55),.5)*.42*cool,sun=mix(uSunE,vec3(dot(uSunE,vec3(.3,.6,.1)))*vec3(1.09,.99,.87),.60);
        float ph=.20+.40*pow(sat(mu),6.)+.9*pow(sat(mu),40.),cap=max((t1-t0)/(float(uN)*.72),.03),st=clamp(t*uGrow,.03,cap);t+=j*st;vec3 C=vec3(0);float A=1.;
        for(int i=0;i<uN;i++){if(t>t1||A<.02)break;st=clamp(t*uGrow,.03,cap);float y=H+b*t+k*t*t-HB;vec2 q=c0+d.xz*t;float h=cuH(q)*HH*smoothstep(46.,34.,t),g=h-y;
          if(g>-.10){vec3 p3=vec3(q.x,y+uTime*.004,q.y);float near=smoothstep(26.,8.,t);vec4 n1=texture(tN3,p3/2.1),n2=texture(tN3,p3/.74+.3);g+=((n1.g-.44)*.50+(n2.g-.44)*.22*near+(n2.b-.42)*.07*near)*(.30+smoothstep(0.,.5,h))-.03;float den=smoothstep(0.,.13+.004*t,g)*smoothstep(0.,.07,y+(n1.r-.5)*.08);
            if(den>.004){float oc=0.;for(int s=0;s<3;s++){float u=s==0?.16:s==1?.46:1.1;oc+=smoothstep(-.04,.30,cuH(q+sd*u)*HH-y-u*.30)*(s==0?.75:.9);}
              float L=exp(-oc*.95),yy=sat(y/max(h,.3)),rel=sat(.5+(n1.g-texture(tN3,(p3+vec3(sd.x*.16,.07,sd.y*.16))/2.1).g)*2.4+(n2.g-texture(tN3,(p3+vec3(sd.x*.06,.03,sd.y*.06))/.74+.3).g)*1.3*near),al=1.-exp(-den*st*15.);
              vec3 c=sun*(ph*(.22+.78*rel))*L*(.50+.50*yy)+mix(low,top,sat(.18+.9*yy))*(.42+.44*rel);C+=c*A*al;mt+=t*A*al;mw+=A*al;A*=1.-al;}
            t+=st*mix(1.,.62,step(.004,den));continue;}
          t+=min(st*1.0,max(st*.6,-g*1.4));}
        if(mw<.002)return;t=mt/mw;float h1=max(H+b*t+k*t*t,.01),dh=max(abs(H-h1),.02),od=t*(.0135*8.*abs(exp(-h1/8.)-exp(-H/8.))+.022*1.4*abs(exp(-h1/1.4)-exp(-H/1.4)))/dh;vec3 T=exp(-od*vec3(.62,.95,1.65)),hz;
        {float disc=(6371.+H)*(6371.+H)*b*b-H*(12742.+H);vec3 al=airLight(d);if(b<0.&&disc>0.){float tg=H*(12742.+H)/(-(6371.+H)*b+sqrt(disc)),og=tg*(.0135*8.*(1.-exp(-H/8.))+.022*1.4*(1.-exp(-H/1.4)))/max(H,.02);hz=al*(1.-T)/max(1.-exp(-og*vec3(.62,.95,1.65)),vec3(.02));}else hz=al*(1.-T);}
        o=vec4((C/max(1.-A,1e-3)*T+hz)*(1.-A)*uAmt,1.-(1.-A)*uAmt);}

//! program cumulus_soft pass
//! world wet
//! fs
uniform sampler2D t;void main(){vec2 p=1./vec2(textureSize(t,0));o=(textureLod(t,vUv+p*vec2(-.5),0.)+textureLod(t,vUv+p*vec2(1.5,-.5),0.)+textureLod(t,vUv+p*vec2(-.5,1.5),0.)+textureLod(t,vUv+p*1.5,0.))*.25;}

//! program cumulus scene
//! world wet
//! state transparent blend=one,src_alpha,zero,zero depth_test=0 depth_write=0
//! vs
void main(){gl_Position=vec4(position.xy,.5,1);}
//! fs
uniform sampler2D tCu;uniform vec2 uCuP;void main(){vec2 u=gl_FragCoord.xy*uCuP;vec4 s=textureLod(tCu,u,0.);float a=1.-s.a;if(a<.003)discard;vec3 c=veil(s.rgb/a,1e6)*a;oCol=vec4(c,s.a);}
