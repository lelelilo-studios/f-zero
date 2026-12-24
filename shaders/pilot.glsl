//! program pilot_depth scene
//! state cull=none color_write=0
//! vs
void main(){gl_Position=projectionMatrix*viewMatrix*modelMatrix*vec4(position,1);}
//! fs
void main(){oCol=vec4(1);}

//! program feather scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec4 iP,iV;uniform float uT;out vec2 q;out vec3 vN,vW;out float vA;void main(){float a=uT-iP.w,s=iV.w;q=vec2(position.x,position.y);if(a<0.||a>4.5){gl_Position=vec4(0,0,9,1);vA=0.;return;}float r=fract(s*17.31),k=1.6+1.4*r,L=.10+.12*fract(s*7.7);vec3 c=iP.xyz+iV.xyz*(1.-exp(-k*a))/k+vec3(sin(a*2.1+s*40.)*.5,-1.1*a*(1.-exp(-a)),cos(a*1.7+s*60.)*.5)*min(1.,a);
        float t1=a*(3.+5.*r)*exp(-a*.4)+s*90.,t2=sin(a*2.6+s*50.)*1.1+s*20.;vec3 X=normalize(vec3(cos(t1),sin(t2)*.6,sin(t1))),Z=normalize(cross(X,vec3(sin(t2),1.,cos(t2)))),Y=cross(Z,X);float bend=q.y*q.y*.35;vec3 p=X*(q.x*L*.30)+Y*(q.y*L*(1.-bend*.3))+Z*(bend*L+abs(q.x)*L*.07);vN=normalize(Z-Y*q.y*.6);vW=c+p;vA=smoothstep(4.5,3.2,a)*smoothstep(0.,.04,a);gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}
//! fs
in vec2 q;in vec3 vN,vW;in float vA;uniform float uSkyV;void main(){float y=q.y,w=smoothstep(.0,.30,y)*sqrt(max(0.,1.-y))*1.25,x=abs(q.x),fr=.10*vnoise(vec2(y*26.+x*9.,3.))+.35*(1.-smoothstep(.08,.35,y))*vnoise(vec2(y*60.,x*9.));float a=smoothstep(w,w-.18,x+fr)*vA;a=max(a,smoothstep(.09,.04,x)*step(y,.96)*vA);if(a<.01)discard;vec3 N=normalize(vN);float bar=.86+.14*sin((y*2.-x*1.1)*46.);vec3 c=vec3(.93,.90,.84)*bar*(irradiance(N)*.6+irradiance(-N)*.4)*uSkyV+vec3(.93,.88,.78)*uSunE*uSunK*(.10+.12*abs(dot(N,uSunDir)));oCol=vec4(applyFog(c,vW)*a,a);}

//! program pilot lit
//! state cull=none
//! define LOCAL USE_C
//! variant -
//! variant CLEAR
//! vdecl
uniform vec4 uSway,uPose,uAirP,uFace;uniform vec3 uEyes;out vec3 vP,vPN;flat out int vMat;
      // uSway: how far the top leans (x, z), squash, bounce; uPose: head turn, body turn, nod, tilt; uAirP: wind 0..1, clock, seed, hands off; uFace: which mouth, eyes shut 0..1, squint, look
//! vmain
vMat=int(color.r*255.+.5);vP=pos;vPN=nor;float t=uAirP.y,wd=uAirP.x,sd=uAirP.z;bool cloth=vMat==0;
      if((vMat==18)&&uFace.x>.5||(vMat==19||vMat==20)&&abs(uFace.x-1.)>.5||(vMat==21)&&abs(uFace.x-2.)>.5||(vMat==22)&&uFace.z<.5||(vMat==4||vMat==5||vMat==23)&&uFace.z>.5)pos=vec3(0.);
      if(vMat==4||vMat==5){pos.y=mix(pos.y,uEyes.y-.012,uFace.y*.93);if(vMat==5){pos.x+=uFace.w*.012;}}
      // loose ends: streaming in the wind, hanging when there is none
      float ld=cloth?0.:color.g;if(ld>.001){float q=ld*ld;pos.y-=q*.62*(1.-wd);pos.z-=ld*(1.-wd)*.42*step(.12,pos.z);float ph=pos.z*7.-t*(9.+15.*wd)+sd;pos+=vec3(sin(ph+pos.y*3.)*.085,sin(ph*1.31+1.)*.060,0.)*ld*(.25+.75*wd);}
      // the corners of the cushion flap
      float ear=smoothstep(.34,.60,abs(pos.x))*smoothstep(.30,.58,pos.y);if(ear>0.&&vMat!=7){pos.z+=ear*(.10*wd+(.030*sin(t*31.+sd+pos.x*4.)+.018*sin(t*47.+pos.x*9.))*wd);pos.y-=ear*.05*wd;pos.x-=ear*sign(pos.x)*(.03*wd+.012*wd*sin(t*37.+sd));}
      float yoke=color.a*step(.5,color.a),h=clamp((pos.y+.60)/1.2,0.,1.15),keep=1.-yoke*(1.-uAirP.w);if(uAirP.w>.5&&yoke>.5)pos=vec3(0.);
      {float a=(uPose.x*smoothstep(-.30,.10,pos.y)+uPose.y)*keep,c=cos(a),s=sin(a);pos.xz=mat2(c,-s,s,c)*pos.xz;nor.xz=mat2(c,-s,s,c)*nor.xz;}
      {float a=uPose.z*h*keep,c=cos(a),s=sin(a);vec2 q=vec2(pos.y+.45,pos.z);pos.yz=vec2(q.x*c-q.y*s-.45,q.x*s+q.y*c);nor.yz=vec2(nor.y*c-nor.z*s,nor.y*s+nor.z*c);a=uPose.w*h*keep;c=cos(a);s=sin(a);q=vec2(pos.x,pos.y+.45);pos.xy=vec2(q.x*c-q.y*s,q.x*s+q.y*c-.45);nor.xy=vec2(nor.x*c-nor.y*s,nor.x*s+nor.y*c);}
      pos.xz+=uSway.xy*h*h*keep;pos.y-=dot(uSway.xy,uSway.xy)*h*.35;pos.y=(pos.y+.60)*(1.-uSway.z*keep)-.60;pos.xz*=1.+uSway.z*.55*keep*(1.-abs(h-.45));pos.y+=uSway.w*keep;
      w=M*vec4(pos,1);vN=normalize(mat3(M)*nor);
//! decl
in vec3 vP,vPN;flat in int vMat;uniform mediump sampler2DArray tCloth;uniform vec4 uMC[26];uniform int uPat;uniform vec3 uP1,uP2;uniform float uGlow,uSkyV,uWarm,uWet,uClear;uniform mat3 uRotP;uniform vec2 uRing;uniform vec3 uDP,uDN,uDT,uFlame;uniform float uThr;
      const float CL[60]=float[60](4.40,0.22,0.95,0.60,0.36,1.50,0.66,0.95,0.45,1.00,2.60,0.36,0.95,0.55,0.60,1.70,0.62,0.95,0.25,1.00,1.60,0.34,0.80,1.50,0.50,1.35,0.60,0.90,0.80,1.00,1.70,0.30,0.62,0.10,0.70,3.20,0.34,0.40,0.00,0.70,1.05,0.40,0.34,0.05,1.00,5.00,0.50,0.70,0.00,0.70,2.10,0.62,0.95,0.45,1.00,2.40,0.55,1.00,0.70,1.00);
      float bnd(float x,float per,float w,float o){float q=abs(fract(x/per+o)-.5),f=fwidth(x/per);return smoothstep(w+f,w-f,q);}
//! surf

#ifdef CLEAR
if(vMat!=8)discard;
#else
if(uClear>.5&&vMat==8)discard;
#endif
vec3 p=vP,n=normalize(vPN),an=abs(n);float ao=vC.b;s.sky=uSkyV;s.mask=1.;s.ao=ao;vec4 mc=uMC[vMat];vec3 col=mc.rgb;int cl=int(floor(mc.w+.5));float big=vnoise(p.xy*3.1+p.z*2.7)*.6+vnoise(p.xy*7.3-p.z*5.)*.4;vec3 V=normalize(uCam-vW);
      if(uRing.x>.002){float rx=abs(fract((uRing.y+dot(vW-uDP,uDT))/24.+.5)-.5)*24.;s.extra=vec3(1.,.80,.56)*uRing.x*.62*(.10+.90*sq(sat(dot(s.N,uDN)*.5+.5)))*(.22+1.2/(1.+rx*rx*.07))*ao;}else s.extra=vec3(0);
      if(cl>=0){
        bool side=an.x>an.z*1.05,top=an.y>.78&&vMat!=0;vec2 q=top?p.xz:side?vec2(p.z,p.y):p.xy;float k=CL[cl*5],dep=CL[cl*5+1],ns=CL[cl*5+4];if(vMat!=0&&vMat!=1&&vMat!=23)k*=1.25;vec3 gx=dFdx(p),gy=dFdy(p);vec2 dx=(top?gx.xz:side?gx.zy:gx.xy)*k,dy=(top?gy.xz:side?gy.zy:gy.xy)*k;vec4 tx=textureGrad(tCloth,vec3(q*vec2(k,-k),float(cl)),dx*vec2(1,-1),dy*vec2(1,-1));
        vec2 nm=(tx.xy*2.-1.)*ns;vec3 tl=top?vec3(nm.x,0.,-nm.y):side?vec3(0.,-nm.y,nm.x):vec3(nm.x,-nm.y,0.);tl-=n*dot(n,tl);s.N=normalize(s.N+uRotP*tl);
        if(vMat==0||vMat==23){
          if(uPat==1){float g=(bnd(p.x,.36,.20,.5)+bnd(p.y,.36,.20,.5))*.36;col=mix(col,uP2,g);col=mix(col,uP1,max(bnd(p.x,.36,.020,0.),bnd(p.y,.36,.020,0.))*.8);col=mix(col,vec3(1.,.9,.72),max(bnd(p.x,.36,.012,.5),bnd(p.y,.36,.012,.5))*.75);}
          else if(uPat==2){float dg=-p.x*.42+p.y,lo=p.y+p.x*.25,zz=(abs(fract(p.x*15.)-.5)-.25)*.05,f=fwidth(p.y)+fwidth(p.x);col=mix(col,uP1,smoothstep(.43-f,.43+f,dg));col=mix(col,uP2,smoothstep(-.33+f,-.33-f,lo));col=mix(col,vec3(.93,.85,.64),max(smoothstep(.007+f,.007,abs(dg-.43+zz)),smoothstep(.007+f,.007,abs(lo+.33+zz)))*min(1.,.012/(f+.004)));}
          if(vMat==0)col=mix(col,vec3(.86,.15,.19),vC.g*.62);}
        float lum=(1.-dep+tx.z*dep*1.35)*(cl==4?.82+.36*big:.90+.20*big);col*=lum;col=max(vec3(0),mix(vec3(dot(col,vec3(.3,.6,.1))),col,1.16))*1.06;/* dyed cloth never gives back more than about two thirds of the light: that is what keeps weave and folds visible in full sun */{float pk=max(col.r,max(col.g,col.b));col*=pk>.34?(.34+.27*(1.-exp(-(pk-.34)/.27)))/pk:1.;}/* square to the low sun it would still look lit by a flash */col*=1.-.24*smoothstep(.45,.95,dot(normalize(vN),uSunDir));s.albedo=col;s.rough=CL[cl*5+2];s.spec=vec3(cl==7||cl==8?.05:.028);if(cl==8)s.coat=.25,s.coatRough=.3;
        // the pile stands up from the cloth and catches what light comes from behind it
        float sh=CL[cl*5+3],nv=sat(dot(s.N,V)),fz=pow(1.-nv,cl==4?2.2:3.2)*sh;s.emissive+=(col*.55+.10)*irradiance(s.N)*fz*uSkyV*ao*.55;s.trans=.22*min(1.,sh);s.ao=ao*(1.-dep*.55*(1.-tx.z));
        s.albedo*=1.-.45*uWet;s.rough=mix(s.rough,.42,uWet*.7);
        if(uGlow>.5&&vMat==0){/* a lantern: plain to see in cloud, tunnel and space, lost in daylight */s.emissive+=vec3(1.,.33,.045)*(.16+.14*big)*lum*(.6+.4*ao)*mix(1.,.22,uSkyV*uSunK);}if(uGlow>.5&&vMat==2)s.emissive+=vec3(1.,.62,.20)*.5*mix(1.,.2,uSkyV*uSunK);
      }else if(vMat==4){s.albedo=vec3(.004);s.rough=.05;s.spec=vec3(.05);s.coat=1.;s.coatRough=.02;s.ao=1.;
      }else if(vMat==5){s.albedo=vec3(.92);s.rough=.3;s.emissive=vec3(.9)*(.10+.35*dot(irradiance(vec3(0,1,0)),vec3(.33))*uSkyV);s.ao=1.;
      }else if(vMat==3){s.albedo=col*(.75+.5*vnoise(p.xy*160.+p.z*90.));s.rough=.7;s.albedo*=1.-.4*uWet;
      }else if(vMat==7){s.metal=1.;s.albedo=min(max(col,vec3(.12))*1.25,vec3(.95));s.rough=.30+.14*big;
      }else if(vMat==8){s.albedo=uClear>.5?col*.8:col*.30;s.rough=.06;s.spec=vec3(.06);s.coat=1.;s.coatRough=.02;if(uClear>.5){s.trans=.6;s.mask=mix(.30,.85,pow(1.-abs(dot(s.N,V)),2.));}
      }else if(vMat==15){s.albedo=vec3(.1);s.emissive=col*(vMat==15?5.:1.);
      }else{s.albedo=col;s.rough=.30;s.coat=.7;s.coatRough=.08;}
      // the cowl round the cushion keeps the sky off its lower half
      s.ao*=mix(.45,1.,smoothstep(-.58,-.36,p.y));s.sky*=mix(.6,1.,smoothstep(-.56,-.34,p.y));

//! program glass scene
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in float aB;uniform float uShut;out vec3 vN,vW;out float vB,vA;void main(){vec3 p=position;vB=aB;vA=1.;if(aB>.5){vA=atan(p.y-uv.x,-(p.z-uv.y))/PI;}vec4 w=modelMatrix*vec4(p,1.);vN=mat3(modelMatrix)*normal;vW=w.xyz;gl_Position=projectionMatrix*viewMatrix*w;}
//! fs
uniform float uShut,uSkyV;in vec3 vN,vW;in float vB,vA;void main(){if(vB>.5&&vA>uShut)discard;vec3 V=normalize(uCam-vW),N=normalize(vN);if(dot(N,V)<0.)N=-N;float nv=max(dot(N,V),.001),f=.04+.96*pow(1.-nv,5.);vec3 R=reflect(-V,N);bool deep=vW.y<0.;vec3 L=deep?uSunW:uSunDir,c=envSample(R,.03)*uSkyV*sub(vW)*f;c+=uSunE*uSunK*pow(sat(dot(R,L)),900.)*(.5+4.*f)*sub(vW);float lip=vB>.5?smoothstep(.022,.0,uShut-vA)*step(uShut,.985):0.;c+=vec3(.9,.72,.42)*lip*.5*uSkyV;float a=f*.55+.030+lip*.5;c+=vec3(.5,.8,.85)*.02*(1.-nv)*uSkyV;oCol=vec4(applyFog(c/max(a,.001),vW)*a,a);}

//! program chute lit
//! state cull=none
//! vdecl
uniform float uK;
//! vmain
float k=uK;pos.xz*=.10+.90*k;pos.y=pos.y*(.6+.4*k)+sin(uTime*9.+uv.x*25.)*.03*uv.y+.02*sin(uTime*5.+uv.x*12.)*uv.y;w=M*vec4(pos,1);
//! decl
uniform vec3 uA,uB;uniform mediump sampler2DArray tCloth;
//! surf
float g=vUv.x*8.,e=abs(fract(g)-.5),pn=mod(floor(g),2.),f=fwidth(g);vec4 tx=texture(tCloth,vec3(vUv.x*14.,vUv.y*3.,6.));vec3 c=mix(uA,uB,pn);float hem=smoothstep(.93,.94,vUv.y);c=mix(c,c*.6,smoothstep(.47-f,.49,e)*.8);c=mix(c,vec3(.95,.9,.78),hem*step(.5,fract(vUv.x*96.))*.8);s.albedo=c*(.75+.35*tx.z);s.rough=.75;s.trans=.9;s.ao=gl_FrontFacing?1.:.7;s.mask=.9;

//! program cord scene
//! state cull=none
//! vs
uniform vec2 uRes;in vec3 aQ;in vec2 aE;out vec3 vW;void main(){mat4 PV=projectionMatrix*viewMatrix;vec4 a=modelMatrix*vec4(position,1.),b=modelMatrix*vec4(aQ,1.),c=PV*a,d=PV*b;vec2 n=(d.xy/d.w-c.xy/c.w)*uRes;n=normalize(n+1e-5);n=vec2(-n.y,n.x);vec4 q=aE.x<.5?c:d;vW=mix(a,b,aE.x).xyz;float px=max(1.3,.016*projectionMatrix[1][1]*uRes.y*.5/q.w);gl_Position=q+vec4(n*aE.y*px/uRes*q.w,0,0);}
//! fs
in vec3 vW;void main(){oCol=vec4(applyFog(vec3(.80,.76,.66)*irradiance(vec3(0,1,0))*.8,vW),1.);}
