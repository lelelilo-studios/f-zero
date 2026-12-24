//! program crown scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec4 iP,iD;out vec2 vQ;out vec3 vW;out float vA,vS;void main(){float a=uTime-iP.w,jt=iD.y,L=1.55*max(1.,sqrt(iD.w)*1.2);vA=a/L;if(a<0.||a>L){gl_Position=vec4(2.,2.,2.,1.);return;}float th=position.x*6.2831853,h=position.y,k=iD.w,sd=fract(iP.w*7.31+iD.w*3.7);
        vec2 o=vec2(cos(th),sin(th)),fw=iD.xz,sw=vec2(-fw.y,fw.x);float n=vnoise(o*2.2+sd*50.)*.6+vnoise(o*5.5+sd*90.)*.4;
        float v0=(9.+21.*n)*(k>1.2?sqrt(k)*1.35:k)*mix(1.,.62,h*sd)*(1.+.75*jt),H=max(0.,v0*(a+.035)-10.5*a*a),rb=(1.+8.5*(1.-exp(-a*3.1)))*k*mix(1.,.22,jt),lean=(.6+4.2*a)*h*h*mix(max(1.,k*.8),.35,jt);
        vec2 p=o*(rb+lean);p=fw*(p.x*mix(1.75,1.15,step(1.2,k))+a*mix(22.,7.,step(1.2,k))*exp(-a*.9)*min(k,1.2))+sw*p.y;vec3 P=iP.xyz+vec3(p.x,0.,p.y)+vec3(0.,H*h-.25,0.)+iD.xyz*0.;vQ=vec2(position.x,h);vS=sd;vW=P;gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);}
//! fs
#include "splash_lit"
in vec2 vQ;in vec3 vW;in float vA,vS;float tex(float x,float h){return vnoise(vec2(x+vS*40.,h*2.2-vA*3.))*.55+vnoise(vec2(x*2.7,h*5.-vA*6.+vS*9.))*.30+vnoise(vec2(x*6.1,h*13.-vA*9.))*.15;}void main(){float x=vQ.x*30.,h=vQ.y,nr=smoothstep(1.5,5.,length(uCam-vW));float st=mix(tex(x,h),tex(x-30.,h),smoothstep(.8,1.,vQ.x));/* closes on itself without a seam */float tear=mix(.20,.80,smoothstep(0.,.9,vA*.75+h*.45));float al=smoothstep(tear,tear+.16,st+.22*(1.-h)*(1.-vA));al*=smoothstep(.02,.26,h+(st-.5)*.42)*smoothstep(1.,.78,h+.25*(st-.5))*smoothstep(1.,.55,vA)*smoothstep(0.,.04,vA)*nr;if(al<.01)discard;oCol=vec4(applyFog(wet(vW,smoothstep(.30,.95,st+.25*h),smoothstep(.72,.9,st))*(.52+.75*st)*mix(.75,1.,h),vW)*al,al);}

//! program wings scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
uniform mat4 uShip;uniform vec4 uW;out vec2 vQ;out vec3 vW;out float vD;void main(){float l=position.x,w=position.y,e=position.z,k=uW.x,gr=1.-exp(-uW.y*7.);float z=2.1-l*(3.+11.*gr),sp=(.25+l*(1.+3.6*gr))*k;float n=vnoise(vec2(l*7.-uW.z*.10,e*9.+w*1.3));float x=e*(uW.w*(.35+.65*smoothstep(0.,.25,l))+sp*(w*.75+.55*w*w)*(.7+.6*n)),y=-.52+sin(w*2.35)*(.30+2.5*l*(1.-.62*l))*k*(.65+.7*n);vec3 P=(uShip*vec4(x,y,z,1.)).xyz;vQ=vec2(l,w);vD=e;vW=P;gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);}
//! fs
#include "splash_lit"
uniform vec4 uW;in vec2 vQ;in vec3 vW;in float vD;void main(){float l=vQ.x,w=vQ.y,run=uW.z*.16;float st=vnoise(vec2(w*5.+vD*11.,l*7.+run*.7+w*2.))*.46+vnoise(vec2(w*12.+vD*5.,l*17.+run*1.5+w*4.))*.32+vnoise(vec2(w*27.,l*36.+run*2.6))*.22;float tear=mix(.08,.68,sat(l*.60+w*.30+(1.-uW.x)*.55));float al=smoothstep(tear,tear+.20,st)*smoothstep(0.,.10,l)*smoothstep(1.,.45,l+(st-.5)*.7)*smoothstep(1.,.60,w+(st-.5)*.5)*smoothstep(0.,.26,w-.04+(vnoise(vec2(l*13.+run*1.9,vD*9.))-.55)*.55*smoothstep(.05,.3,l))*smoothstep(0.,.35,uW.x)*smoothstep(2.,6.5,length(uCam-vW))*.95;if(al<.01)discard;oCol=vec4(applyFog(wet(vW,smoothstep(.35,.8,st),smoothstep(.70,.9,st)),vW)*al,al);}
