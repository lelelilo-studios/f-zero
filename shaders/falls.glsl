//! program fall_water scene
//! world wet
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec4 aF;in vec3 aK;out vec4 vF;out vec3 vK,vW;void main(){vec3 p=position;vF=aF;vK=aK;float s=sin(uTime*.7+aK.y+aF.y*1.1)*aF.w*aF.w*(aK.x>1.5?2.2:.7);p.x+=s;p.z-=s*.5;vW=p;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}
//! fs
#include "falls_lit"
in vec4 vF;in vec3 vK,vW;void main(){float a=vF.x,t=vF.y-uTime,x=a*vF.z,f=vF.w;float wob=vnoise(vec2(vK.y,t*1.3))-.5;
      float n1=vnoise(vec2(x*.75+vK.y,t*2.1+wob)),n2=vnoise(vec2(x*2.1+vK.y*2.,t*4.7)),n3=vnoise(vec2(x*5.3,t*10.+vK.y)),st=n1*.5+n2*.32+mix(.5,n3,smoothstep(.03,.22,f))*.18,al,ed=1.-abs(a)-.20*(n2-.3);
      if(vK.x>1.5){al=smoothstep(0.,.8,ed)*smoothstep(.15,.8,vnoise(vec2(x*.35+vK.y,t*.9)))*.34*smoothstep(.12,.6,f);}
      else{float th=mix(.12,.50,f)+vK.x*.14-(vK.z>.5?.10:0.);al=smoothstep(th,th+.30,st)*smoothstep(0.,.30,ed)*mix(.96,.80,f);}
      al*=smoothstep(.0,.05,f-.045*n2-.02*a*a)*smoothstep(-.6,3.,vW.y);if(al<.006)discard;float sh=sunShadow(vW,uSunDir);oCol=vec4(applyFog(lit(vW,sh,sat(st*1.5-.05))*(.55+.75*st),vW)*al,al);}

//! program fall_mist scene
//! world wet
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec4 iP,iD;out vec2 vQ;out vec3 vW;out float vA,vS,vD;void main(){float a=fract(uTime*.16+iD.w);vA=a;vS=iD.w;vQ=position.xy;vec3 c=iP.xyz+vec3(iD.y,.35,iD.z)*a*iP.w*.9,F=normalize(uCam-c),R=normalize(cross(vec3(0,1,0),F)),Up=cross(F,R);vec3 p=c+(R*position.x+Up*position.y)*iP.w*(.45+.75*a)+F*2.;p.y=max(p.y,.15);vW=p;vD=iD.x;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}
//! fs
#include "falls_lit"
in vec2 vQ;in vec3 vW;in float vA,vS,vD;void main(){float r=length(vQ),n=fbm(vQ*1.5+vS*37.+vec2(0.,-uTime*.25));float al=smoothstep(1.,.1,r+(n-.5)*.8)*sin(vA*3.14159)*vD*.42*smoothstep(.1,2.5,vW.y);if(al<.004)discard;oCol=vec4(applyFog(lit(vW,sunShadow(vW,uSunDir),.8)*(.85+.3*n),vW)*al,al);}
