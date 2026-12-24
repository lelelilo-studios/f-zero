//! program plume scene
//! state cull=none transparent blend=one,one,one,one depth_write=0
//! vs
in vec3 iP,iD,iC;in vec4 iS;out vec3 vN,vW,vCol;out float vT;out vec4 vS;void main(){float t=position.z;vec3 d=iD,x=normalize(cross(d,vec3(.13,1.,.05))),y=cross(x,d);float r=iS.x,th=iS.y,bs=iS.z;float L=r*(1.6+th*4.6+bs*9.)*(1.+.05*sin(uTime*90.+iS.w*9.));
        float prof=mix(.90,.16,pow(t,.62))*(1.+bs*.20*sin(min(t*L/r*1.55,16.)-1.2)*exp(-t*3.));vec2 q=normalize(position.xy)*prof*r;vec3 P=iP+x*q.x+y*q.y+d*t*L;P+=(x*sin(uTime*47.+iS.w+t*9.)+y*cos(uTime*53.+iS.w*2.+t*8.))*r*.05*t;vN=normalize(x*q.x+y*q.y);vW=P;vT=t;vS=iS;vCol=iC;gl_Position=projectionMatrix*viewMatrix*vec4(P,1);}
//! fs
in vec3 vN,vW,vCol;in float vT;in vec4 vS;void main(){vec3 V=normalize(uCam-vW);float T=clamp(vT,0.,1.);float f=clamp(abs(dot(normalize(vN+1e-5),V)),0.,1.);float th=vS.y,bs=vS.z;float core=pow(f,6.),halo=f*f*f;float fall=pow(1.-T,2.6);float dia=.55+(.5+bs*1.6)*pow(clamp(.5+.5*cos(T*(20.+bs*16.)-.6),0.,1.),4.)*exp(-T*2.2);float n=.82+.36*vnoise(vec2(T*14.-uTime*38.,vS.w*7.+f*3.));
          vec3 hot=mix(vCol,vec3(1.,.86,.74),(.62+.2*bs)*exp(-T*2.6));vec3 c=(hot*core*fall*(1.1+5.*th*(1.-.35*bs)+.8*bs)*dia+vCol*halo*fall*(.30+1.3*th+.5*bs))*n*smoothstep(0.,.04,T)*smoothstep(.02,.25,th);oCol=vec4(c,min(1.,dot(c,vec3(.5))));}

//! program ribbon scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec3 aD,aC;in vec4 aS;out vec4 vS;out vec3 vC,vW;void main(){vec3 V=normalize(uCam-position),x=normalize(cross(aD,V)+1e-5);float pxw=PX(length(uCam-position))*1.2,ww=max(aS.y,pxw);vec3 P=position+x*aS.x*ww;vS=aS;vS.z*=mix(.35,1.,aS.y/ww)*smoothstep(4.,18.,length(uCam-position));vC=aC;vW=P;gl_Position=projectionMatrix*viewMatrix*vec4(P,1);}
//! fs
in vec4 vS;in vec3 vC,vW;void main(){float e=max(0.,1.-vS.x*vS.x);float a=vS.z*e;if(a<.002)discard;vec3 lit=irradiance(vec3(0,1,0))*.62+dot(uSunE,vec3(.33))*vec3(.23,.215,.20);vec3 c=vS.w>.5?lit*a:vC*a*e*e*e;oCol=vec4(applyFog(c/max(a,1e-3),vW)*a*(vS.w>.5?1.:1.),vS.w>.5?a:0.);if(vS.w<.5)oCol.rgb=c;}

//! program spark scene
//! state cull=none transparent blend=one,one,one,one depth_write=0
//! vs
#include "fx_streak_vs"
//! fs
#include "fx_streak_fs"
in vec2 vQ;in vec4 vK;in vec3 vC,vW;in float vA;void main(){float hd=clamp(vQ.y*.5+.5,.001,1.),dr=step(vK.w,-.5),tw=mix((.10+.90*pow(hd,.8))*sqrt(max(.02,1.-pow(hd,7.))),1.,dr),e=exp(-vQ.x*vQ.x*3./(tw*tw))*sq(1.-vQ.x*vQ.x)*mix(pow(hd,1.7)*smoothstep(1.,.86,hd)*1.5,max(0.,1.-vQ.y*vQ.y),dr);/* a drop of burning metal: a bright head, a tail that thins out and cools behind it */float k=pow(max(0.,1.-vA),1.5),cl=(1.-dr)*sat(vA*.95+(1.-hd)*.45);vec3 c=vC*e*k*mix(vec3(1.),vec3(.92,.42,.20),cl);oCol=vec4(c,vK.w<-.5?min(1.,e*k*1.5):min(1.,dot(c,vec3(.05))));/* water drops (kind -1) keep the blur of the road behind them off themselves */}

//! program smoke scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
#include "fx_streak_vs"
//! fs
#include "fx_streak_fs"
in vec2 vQ;in vec4 vK;in vec3 vC,vW;in float vA;void main(){
#ifdef DRY
const vec3 PALE=vec3(.95,.56,.34);
#else
const vec3 PALE=vec3(.80,.82,.84);
#endif
float r=length(vQ);/* smoke and mist thin out where they meet the road, or it would cut them off in a straight line */vec3 dq=deck(vW);float dz=dq.z,dh=max(dq.x,dq.y),dw=.5*min(vK.x*(1.+vK.w*vA),5.);float n=fbm(vQ*1.7+vK.x*9.+vC.xy*3.+vA*.6);float a=smoothstep(1.,.15,r+(n-.5)*.7)*smoothstep(1.,.82,r)*vC.r*pow(1.-vA,1.4)*smoothstep(0.,.05,vA);if(r>1.)discard;vec3 V=normalize(uCam-vW);float ph=.55+.9*pow(sat(dot(-V,uSunDir)),5.);float dk=smoothstep(.45,.9,vC.g),fo=.5;if(dk>0.){vec2 w=vQ*1.5+vK.x*7.+vC.r*5.;w+=(vec2(n,fbm(w*1.3-vA))-.5)*1.4;fo=fbm(w*1.6+vA*.8);a=mix(a,smoothstep(.0,.55,(1.-r)+(fo-.5)*1.25)*smoothstep(1.,.75,r)*min(1.,vC.r*1.5)*pow(1.-vA,1.2)*smoothstep(0.,.05,vA),dk);}if(a<.004)discard;vec3 c=mix(PALE,mix(vec3(.10),vec3(.035,.032,.030)+.12*smoothstep(.42,.72,fo),dk),max(vC.g,0.))*(irradiance(vec3(0,1,0))*.62+uSunE*.12*vC.b*ph*(.6+.8*n));c+=dk*(vec3(1.,.21,.03)*3.4+vec3(1.,.55,.18)*3.*smoothstep(.40,.25,fo))*sq(max(0.,1.-vA*3.6))*smoothstep(.62,.30,fo)*smoothstep(.95,1.,vC.g);if(vC.g<0.)c=mix(c,vec3(.90,1.,1.07)*dot(c,vec3(.3,.55,.15)),.85);/* spray, not dust */if(vW.y<-2.5)c=mix(c,vec3(.12,.44,.50)*(.5+.7*n),.85);/* under water it is silt and fine bubbles, lit by the sea */float nr=smoothstep(.6,3.5,length(uCam-vW));a*=nr*mix(smoothstep(0.,dw,dh),1.,smoothstep(45.,90.,abs(dz)));oCol=vec4(applyFog(c,vW)*a,a);}

//! program bubble scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
#include "fx_streak_vs"
//! fs
#include "fx_streak_fs"
in vec2 vQ;in vec4 vK;in vec3 vC,vW;in float vA;void main(){float r=dot(vQ,vQ);if(r>1.)discard;float rim=smoothstep(.30,.86,r)*smoothstep(1.,.90,r),sp=exp(-dot(vQ-vec2(-.34,.42),vQ-vec2(-.34,.42))*13.),k=smoothstep(0.,.06,vA)*pow(1.-vA,.8);float a=(rim*.85+.10+sp)*k*vC.r;oCol=vec4((vec3(.30,.78,.84)*(rim+.10)+vec3(.9,1.,1.)*sp*1.3)*k*vC.r*vC.g,a*.55);}

//! program mote scene
//! state cull=none transparent blend=one,one,one,one depth_write=0
//! vs
in vec4 iR;uniform vec3 uCV;uniform float uShut,uMote;out vec2 vQ;out float vA;void main(){vec3 B=vec3(46.,22.,46.);vec3 P=uCam+(fract(iR.xyz+(vec3(uTime*1.3,uTime*.35+sin(uTime+iR.w*9.)*.02,uTime*.8)-uCam)/B)-.5)*B;vec3 V=uCam-P;float D=length(V);V/=D;vec3 rv=-uCV*uShut*.45;float L=length(rv);vec3 d=L>.01?rv/L:vec3(0,1,0),x=normalize(cross(d,V)+1e-5);float w=max(.006+.010*iR.w,PX(D)*1.1);vec3 q=P+d*position.y*(L*.5+w)+x*position.x*w;vQ=position.xy;vA=smoothstep(22.,12.,D)*smoothstep(1.2,4.,D)*mix(smoothstep(70.,22.,length(uCV)),1.,smoothstep(-1.,-6.,uCam.y))*uMote*w/(w+L*.012)*pow(iR.w,2.);vA*=mix(.05+1.3*pow(sat(dot(-V,uSunDir)),6.),uCam.y<-1.5?.62:0.,smoothstep(-1.,-6.,uCam.y));/* under water: flecks of living things in the light, everywhere */gl_Position=projectionMatrix*viewMatrix*vec4(q,1);}
//! fs
in vec2 vQ;in float vA;void main(){float e=exp(-vQ.x*vQ.x*3.)*max(0.,1.-vQ.y*vQ.y)*max(0.,vA);oCol=vec4(mix(uSunE*.20,vec3(.42,.86,.90),smoothstep(-1.,-6.,uCam.y))*e,0.);}

//! program blob scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec4 iP,iV,iN,iC;out vec2 vQ;out vec4 vC;out float vA,vF,vR;out vec3 vW;void main(){float t=uTime-iP.w,l=iV.w;vA=t/l;if(t<0.||t>l){gl_Position=vec4(2.,2.,2.,1.);return;}vec3 P=iP.xyz+iV.xyz*t,V=normalize(uCam-P);float R=iN.w,k=iC.w;vec3 x,y;
        if(k<.5){R*=1.-pow(1.-vA,2.6);x=normalize(cross(iN.xyz,vec3(.31,.9,.17)));y=cross(iN.xyz,x);}else{x=normalize(cross(V,vec3(0,1,0)+1e-4));y=cross(x,V);float a=fract(iP.w*7.13)*6.28,c=cos(a),s=sin(a);vec3 q=x*c+y*s;y=y*c-x*s;x=q;R*=k<1.5?.55+.45*vA:.35+.65*sqrt(vA);}
        vec3 q=P+(x*position.x+y*position.y)*R;vQ=position.xy;vC=iC;vW=q;vR=R;vF=k<.5?smoothstep(2.,9.,length(uCam-q)):k<1.5?smoothstep(.4,3.5,length(uCam-q)):smoothstep(6.5,14.,length(uCam-q));gl_Position=projectionMatrix*viewMatrix*vec4(q,1);}
//! fs
uniform mat4 uDk[2];uniform vec3 uDb[2];/* x: height over the road, y: how far along it the point is from where the road was measured. Two places are known, at the player and at the last wreck */vec3 deck(vec3 w){vec3 a=w-uDk[0][3].xyz,b=w-uDk[1][3].xyz;float za=dot(a,uDk[0][2].xyz),zb=dot(b,uDk[1][2].xyz);bool n=dot(b,b)<dot(a,a);float z=n?zb:za;vec3 q=n?b:a,B=n?uDb[1]:uDb[0];float h=n?dot(q,uDk[1][1].xyz):dot(q,uDk[0][1].xyz),x=n?dot(q,uDk[1][0].xyz):dot(q,uDk[0][0].xyz);return vec3(h-B.x*z*z,abs(x-B.y*z*z)-B.z,abs(z));}in vec2 vQ;in vec4 vC;in float vA,vF,vR;in vec3 vW;void main(){float r=length(vQ);if(r>1.)discard;/* light and flame thin out just above the road, which would otherwise cut them off along a ruled line */float dk=1.;if(vC.w>.5){vec3 dq=deck(vW);float dz=dq.z,dh=max(dq.x,dq.y);dk=mix(smoothstep(0.,vC.w<1.5?.9:min(.8,vR*.4),dh),1.,smoothstep(45.,90.,abs(dz)));}float a=atan(vQ.y,vQ.x),z=1.-vA;vec3 c;
          float al=0.;if(vC.w<.5){float sh=step(.2,vC.w);vec2 dn=vQ/max(r,.01);float e=1.-r-sh*(.02+.20*sq(fbm(dn*2.6+vC.x*7.+uTime*.6))),w=.035+.05*z,edge=exp(-sq((e-.06)/w)*2.5),in_=exp(-e*7.)*.12,n=.65+.7*vnoise(vec2(a*5.,r*3.-uTime*6.));if(sh>.5){float m=fbm(dn*4.2+vec2(r*5.-uTime*2.,vC.x*3.));n=.22+smoothstep(.36,.64,m)*1.1;edge*=.8;in_=exp(-e*5.)*.12;}/* a ring, not a plate */c=(vC.rgb*(edge*1.6+in_)+vec3(1.)*pow(edge,4.)*max(vC.r,max(vC.g,vC.b))*.35*(1.-sh))*n*z*z;}
          else if(vC.w<1.5){float g=exp(-r*r*7.)*1.6+exp(-r*22.)*5.,ry=pow(vnoise(vec2(a*3.2+vC.x*9.,1.)),4.)*exp(-r*3.2)*2.;c=mix(vC.rgb,vec3(max(vC.r,max(vC.g,vC.b))),exp(-r*9.)*.7)*(g+ry)*(1.-r)*z*z;}
          else{ // fire that rolls: bright where it is dense and young, folding into its own soot as it cools
            vec2 p=vQ*1.7+vC.x*19.;p+=(vec2(fbm(p*1.3+vec2(0.,-uTime*.7)),fbm(p*1.3+7.+vec2(uTime*.5,0.)))-.5)*1.5;float n=fbm(p*1.4+vec2(0.,-uTime*.8)),h=sat(1.30-r-(.62+.60*vA)*(1.-n)*1.35),fold=smoothstep(.34,.60,n),T=h*(1.5-2.5*vA)*(.55+.75*fold);
            c=(vec3(1.,.22,.035)*smoothstep(.10,.55,T)*2.6+vec3(1.,.58,.20)*sq(smoothstep(.42,1.,T))*8.)*vC.g*2.;al=smoothstep(.02,.30,h)*smoothstep(1.,.72,r)*smoothstep(1.,.45,vA)*.93;c*=smoothstep(1.,.72,r)*(1.-vA*vA);
            vec3 sm=mix(vec3(.010,.009,.009),vec3(.055,.050,.047),fold)*(irradiance(vec3(vQ*.5,.6))*.8+uSunE*.22*(.35+.65*sat(dot(normalize(vec3(vQ,.6)),vec3(.3,.8,.3)))));c+=sm*al;}
          oCol=vec4(c*vF*dk,al*vF*dk);}

//! program debris scene
//! state cull=none
//! vs
in vec4 iP,iV,iA,iC;in vec2 aF;out vec3 vN,vW,vC,vL;out float vA;out vec2 vF;void main(){float t=uTime-iP.w,l=iV.w;vA=t/l;if(t<0.||t>l){gl_Position=vec4(2.,2.,2.,1.);return;}float a=iA.w*t,c=cos(a),s=sin(a);vec3 k=iA.xyz,p=position,n=normalize(normal);float h=fract(iA.w*3.71),g=fract(iA.w*9.17);p.xz*=1.+aF.x*.95*(fract(vec2(h,g)*7.+floor(position.xz*9.)*vec2(.37,.61))-.5);p.z*=.45+.9*g;p.y+=p.x*p.z*(h-.5)*1.6;vL=p*iC.w;
        float K=(1.-exp(-.6*t))/.6;vec3 P=iP.xyz+iV.xyz*K;P.y-=9.*t*t;p*=iC.w*smoothstep(1.,.8,vA)*smoothstep(5.,11.,length(P-uCam));p=p*c+cross(k,p)*s+k*dot(k,p)*(1.-c);n=n*c+cross(k,n)*s+k*dot(k,n)*(1.-c);vN=n;vW=P+p;vC=iC.rgb;vF=aF;gl_Position=projectionMatrix*viewMatrix*vec4(vW,1);}
//! fs
in vec3 vN,vW,vC,vL;in float vA;in vec2 vF;void main(){vec3 N=normalize(vN),V=normalize(uCam-vW);if(dot(N,V)<0.)N=-N;float n=fbm(vL.xz*9.),burn=smoothstep(.25,.95,vF.x+n*.5-.2);vec3 al=vF.y>.5?mix(vC*(.8+.3*n),vec3(.025),burn):vec3(.018)*(1.+.35*step(.5,fract((vL.x+vL.z)*26.)));vec3 c=al*(irradiance(N)*.9+uSunE*.32*max(0.,dot(N,uSunDir)))+uSunE*.05*pow(max(0.,dot(N,normalize(V+uSunDir))),24.)*(1.-burn);float ht=smoothstep(.46,.66,fbm(vL.xz*3.1+vL.y*5.+vC.xy*9.));/* here and there the torn lip still glows; most of it is only charred */c+=vec3(1.,.24,.035)*(4.5*smoothstep(.80,1.02,vF.x+(n-.5)*.7)*ht+.5*burn*ht)*exp(-vA*3.6);oCol=vec4(applyFog(c,vW),.6);}

//! program sheath scene
//! state transparent blend=one,one,zero,one depth_write=0
//! vs
in vec4 iP,iX,iU,iE,iG;out vec3 vL,vN,vW;out vec4 vE,vG;void main(){vec3 X=iX.xyz,Y=iU.xyz,Z=cross(X,Y),R=vec3(iX.w,iU.w,iP.w);vL=position;vec3 q=position*R;vW=iP.xyz+X*q.x+Y*q.y+Z*q.z;vec3 n=normalize(position/R);vN=X*n.x+Y*n.y+Z*n.z;vE=iE;vG=iG;gl_Position=projectionMatrix*viewMatrix*vec4(vW,1);}
//! fs
in vec3 vL,vN,vW;in vec4 vE,vG;void main(){vec3 V=uCam-vW;float D=length(V);V/=D;float nv=abs(dot(normalize(vN),V)),f=pow(1.-nv,2.4),soft=smoothstep(0.,.25,nv);vec3 L=normalize(vL),c=vec3(0);float t=uTime;
          if(abs(vE.y)>.01){float d=sign(vE.y),k=abs(vE.y),m=smoothstep(.22,.95,L.x*d);vec2 r=vec2(1.,1.732),h=r*.5,p=vec2(L.z*3.15,L.y*1.5)*2.5,a=mod(p,r)-h,b=mod(p-h,r)-h,g=abs(dot(a,a)<dot(b,b)?a:b);float cell=smoothstep(.11,.03,.5-max(dot(g,h),g.x)),id=vnoise(floor(p*1.1)+floor(t*18.)),w=exp(-sq((length(L.zy)-fract(t*3.1)*1.3)/.16));c+=mix(vec3(1.,.42,.06),vec3(1.,.10,.05),vG.w)*m*(cell*(.55+1.5*id+2.2*w)+f*m*2.6+.05)*k*soft;}
          if(vE.z>.0){float p=vE.z,a=atan(L.z,L.x)/6.2832,w=smoothstep(.62,.95,length(L.xz)),tr=0.;for(int i=0;i<3;i++){float q=fract(a*vG.z+p*2.4+float(i)/3.),h=smoothstep(0.,.05,q);tr+=pow(1.-q,3.2)*h*exp(-sq((L.y+.25*sin(a*6.28+float(i)*2.))/(.07+.42*pow(1.-q,2.)))*2.)*(.75+.5*vnoise(vec2(q*22.,float(i)*7.+L.y*5.)));}c+=mix(mix(vec3(.10,.70,1.),vec3(.85,.96,1.),tr*.5),vec3(1.,.16,.08),vG.w)*tr*3.4*w*smoothstep(0.,.08,p)*smoothstep(1.,.78,p)*soft;}
          oCol=vec4(c*smoothstep(1.2,4.,D),0.);}
