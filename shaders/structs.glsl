//! program structs lit
//! world wet
//! state cull=none
//! define USE_C
//! vdecl
flat out ivec2 vM;
//! vmain
vM=ivec2(int(color.r*255.+.5),int(color.g*255.+.5));
//! decl
flat in ivec2 vM;uniform sampler2D tConc,tConcN,tTitle,tBanner;uniform vec2 uLights;vec3 lampC(int i){return i==0?vec3(1.,.72,.42):i==1?vec3(.10,.72,1.):i==2?vec3(1.,.42,.08):i==3?vec3(1.,.06,.04):i==4?vec3(1.,.95,.88):i==5?vec3(.10,1.,.70):vec3(.15,1.,.3);}
    vec3 triC(sampler2D t,vec3 p,vec3 w){return texture(t,p.zy).rgb*w.x+texture(t,p.xz).rgb*w.y+texture(t,p.xy).rgb*w.z;}
//! surf
vec3 P=vW,N=s.N;int m=vM.x;float d=length(uCam-P);if(uCam.y<-1.&&abs(P.y+1.)<1.5&&d>70.)discard;/* far hulls and piles seen from below: daylight must not show under the surface */float par=vC.a;s.ao=vC.b;vec3 w=pow(abs(N),vec3(4.));w/=w.x+w.y+w.z;float big=fbm(P.xz*.13+P.y*.21),streak=vnoise(vec2((P.x+P.z)*1.7,P.y*.10));
    if(m==0){vec3 c=triC(tConc,P*.11,w);float g=dot(c,vec3(.33));s.albedo=c*vec3(.98,.97,.94)*(.62+.45*big);s.albedo*=mix(1.,.62,smoothstep(.55,.85,streak)*(1.-w.y)*.8);float lift=fract(P.y/3.6);s.albedo*=1.-.25*smoothstep(.012,.004,abs(lift-.5))*(1.-w.y);s.rough=.82;float td=smoothstep(2.5,1.5,P.y+big*.9+streak*.3),alg=smoothstep(1.8,.9,P.y+big*.7);s.albedo*=mix(vec3(1.),vec3(.34,.35,.30),td);s.albedo=mix(s.albedo,vec3(.020,.026,.012)*(.6+big),alg*.85);s.rough=mix(s.rough,.30,td);s.sky=mix(.75,1.,sat(N.y*.5+.5));
    }else if(m==1){s.albedo=vec3(.74,.74,.72)*(.90+.16*big)*mix(1.,.56,uOrb.w);/* the eye is open wide for the dark sky up there: full white would only be a hole in the picture */s.albedo*=1.-.22*smoothstep(.6,.9,streak)*(1.-w.y);s.rough=.34;s.coat=.6;s.coatRough=.12;if(vM.y==1){s.coat=.25;s.rough=.45;float ga=abs(fract(vUv.y*14.)-.5);s.albedo*=1.-.12*smoothstep(.46,.5,ga);}
    }else if(m==2){s.albedo=vec3(.055,.058,.064)*(.8+.5*big);s.rough=.5;s.metal=.3;
    }else if(m==3){ // curtain wall: mullions, spandrels, rooms behind the glass by interior mapping
      bool city=vM.y>=70;vec3 T=normalize(vec3(-N.z,0,N.x)+1e-5);float x=dot(P,T),flh=city?3.9:4.4,bay=city?(2.4+2.*par):1.5;vec2 cell=vec2(bay,flh),q=vec2(x,P.y-6.2)/cell,fw=fwidth(q),c=floor(q),f=fract(q);float lod=smoothstep(.30,.75,max(fw.x,fw.y));
      vec2 af=abs(f-.5);float mul=max(smoothstep(.5-.028-fw.x,.5-.028+fw.x,af.x),smoothstep(.5-.02-fw.y,.5-.02+fw.y,af.y));float sp=smoothstep(.16+fw.y,.16-fw.y,f.y);mul=mix(mul,.14,lod);sp=mix(sp,.18,lod);
      vec3 tint=city?mix(vec3(.10,.13,.15),vec3(.20,.17,.14),fract(par*7.3)):vec3(.04,.06,.066);float h=hash12(c+float(vM.y)*3.1);
      vec3 I=normalize(P-uCam);float iz=max(-dot(I,N),.05);vec3 rd=vec3(dot(I,T),I.y,iz);float room=city?1.:4.;vec2 rs=vec2(bay*room,flh);vec3 ro=vec3(fract(vec2(x,P.y-6.2)/rs)*rs,0.);float dep=7.;vec3 inv=1./(rd+vec3(1e-4));vec3 tt=(vec3(step(0.,rd.xy)*rs,dep)-ro)*inv;float th=min(tt.x,min(tt.y,tt.z));vec3 hp=ro+rd*th;
      vec2 rc=floor(vec2(x,P.y-6.2)/rs);float rh=hash12(rc+3.7);vec3 wl=mix(vec3(1.,.70,.40),vec3(1.,.90,.74),rh);float lit=city?step(.72,h):.10+.75*step(.62,rh);vec3 rm=vec3(.28,.26,.23);if(th==tt.z){rm=vec3(.34,.30,.25)*(.6+.8*hash12(floor(hp.xy/vec2(.9,1.3))+rc*7.));rm*=.35+.65*smoothstep(0.,1.4,hp.y);}else if(th==tt.y)rm=rd.y>0.?vec3(.30)+3.*step(abs(fract(hp.x/2.)-.5),.10)*step(abs(fract(hp.z/2.4)-.5),.32):vec3(.10,.085,.07);float fall=1./(1.+hp.z*.22);
      vec3 inner=rm*wl*lit*fall*.20;inner=mix(inner,vec3(.026,.024,.021),lod);
      s.albedo=mix(tint*.20,mix(tint*.55,vec3(.36,.355,.34),mul),max(mul,sp));if(city)s.albedo=mix(s.albedo,vec3(.34,.335,.32)*(.45+.9*fract(par*3.7)),max(mul,sp));float gl=(1.-mul)*(1.-sp);s.spec=mix(vec3(.05),vec3(.105,.125,.14)*(city?1.8:1.),gl);s.rough=mix(.45,.05,gl);s.N=normalize(N+gl*(1.-lod)*(vec3(hash12(c+1.),0.,hash12(c+3.))-.5)*.012);s.emissive=inner*gl;
    }else if(m==13){ // distant towers: four facade systems, windows filtered to their true average once they drop below a pixel
      int ty=vM.y%4;vec3 T=normalize(vec3(-N.z,0,N.x)+1e-5);float x=dot(P,T),bay=ty==0?1.6:ty==1?3.4:ty==2?6.:2.2,flh=3.8;vec2 q=vec2(x/bay,P.y/flh),fw=max(fwidth(q),1e-4),c=floor(q),f=abs(fract(q)-.5);vec2 hf=ty==0?vec2(.46,.40):ty==1?vec2(.27,.30):ty==2?vec2(.50,.24):vec2(.31,.47);
      vec2 wn=smoothstep(hf+fw*.7,hf-fw*.7,f);wn=mix(wn,hf*2.,smoothstep(.35,.95,fw));float win=wn.x*wn.y,h=hash12(c+float(vM.y));float mech=step(mod(c.y+float(vM.y),19.),.5);win*=1.-mech;
      vec3 wall=ty==0?vec3(.075,.09,.105):ty==1?vec3(.30,.265,.22):ty==2?vec3(.33,.33,.325):vec3(.17,.125,.095);wall*=.62+.55*fract(par*7.3);wall*=.80+.34*fbm(vec2(x*.05,P.y*.012)+par*40.);wall*=1.-.5*mech;
      vec3 gls=mix(vec3(.012,.022,.028),vec3(.030,.026,.020),fract(par*3.1));float lod=smoothstep(.3,.9,max(fw.x,fw.y));s.albedo=mix(wall,gls,win);s.spec=mix(vec3(.035),vec3(.055,.062,.068),win);s.rough=mix(.75,mix(.07,.20,lod),win);
      s.N=normalize(N+win*(T*(hash12(c*1.7+3.)-.5)*.05+vec3(0,(hash12(c*2.3+7.)-.5)*.035,0))*(1.-lod*.7));s.emissive=vec3(1.,.66,.34)*win*mix(step(.985,h)*(.05+.10*fract(h*91.)),.002,lod);
      if(N.y>.6){const vec3 RF[8]=vec3[8](vec3(.40,.39,.37),vec3(.56,.55,.53),vec3(.24,.24,.25),vec3(.30,.26,.21),vec3(.15,.155,.165),vec3(.30,.135,.080),vec3(.36,.185,.115),vec3(.20,.25,.30));vec2 rq=vec2(dot(P,T),dot(P.xz,vec2(1.)));s.albedo=RF[(vM.y/4)%8]*(.75+.4*fract(par*9.7))*(.82+.36*vnoise(P.xz*.33));s.rough=.9;s.emissive=vec3(0);s.spec=vec3(.03);}float up=step(.6,N.y),hi=smoothstep(120.,1100.,uCam.y),dn=sat((uCam.y-P.y)/d);s.ao=mix(mix(.35,1.,sat((P.y-4.)/60.)),1.,up);s.sky=mix(mix(.45,1.,sat(P.y/90.)),1.,up);s.albedo*=mix(.80,1.,up);s.emissive+=fogAt(P).rgb*.17*exp(-max(0.,P.y-10.)/70.)*smoothstep(.40,.08,dn); /* street haze, for who looks along the streets */s.extra=uSunE*vec3(.95,1.,1.22)*hi*(.075*up+.10*sat(dot(N.xz,normalize(uSunDir.xz)))*(1.-up)+.012);
    }else if(m==17){ // the beach below the edge of the land
      s.albedo=mix(vec3(.30,.26,.19),vec3(.56,.49,.37),smoothstep(.4,2.2,P.y))*(.9+.2*vnoise(P.xz*.4));s.rough=.9;s.shadow=1.;
    }else if(m==14){float lf=vnoise(P.xy*.35+P.z)*.6+vnoise(P.xy*1.1)*.4;s.albedo=mix(vec3(.012,.020,.010),vec3(.055,.075,.026),lf*(.35+.65*vUv.y));s.rough=.9;s.ao=.35+.65*vUv.y;s.N=normalize(vec3((lf-.5)*1.2,.6,.8));s.spec=vec3(.01);s.emissive=fogAt(P).rgb*.022*smoothstep(.40,.08,sat((uCam.y-P.y)/d));
    }
#include "lagoon_local_surf"
else if(m==4){ // LED surface: contents quantised to real pixels up close
      float pitch=.085;vec2 px=vUv/pitch,fw=fwidth(px);float near=smoothstep(.55,.18,max(fw.x,fw.y));vec2 qv=mix(vUv,(floor(px)+.5)*pitch,near);vec3 e=vec3(0);int mode=int(par*255.+.5);
      if(mode<2){float x=mode==0?-qv.x:qv.x;x=mode==0?5.24+x:x;float y=abs(qv.y-1.02);float cq=(x-1.02+y)/1.31-uTime*1.7,cw=fwidth(cq)+.03,ch=abs(fract(cq)-.5)*2.;float on=mix(smoothstep(.46-cw,.46+cw,ch),.5,smoothstep(.35,.8,cw))*smoothstep(.90,.86,y);e=mix(vec3(.012,.004,.0),vec3(1.,.36,.03)*1.9,on);s.mask=.30;}
      else if(mode==3){vec2 q=vec2(qv.x/27.,1.-qv.y/4.2);e=pow(texture(tTitle,clamp(q,.002,.998)).rgb,vec3(2.2))*3.4+vec3(.004,.010,.014);float sw=exp(-sq((q.x-fract(uTime*.13)*1.6+.3)*14.));e*=1.+.9*sw;e+=vec3(.05,.55,.8)*step(q.y,.03)*2.+vec3(1.,.4,.08)*step(.97,q.y)*2.;}
      else{ // sponsor strip, 32:1, repeated on each artwork's own period so no name is ever cut; light artwork runs reversed, a wall of white LEDs would only be glare
        const float PR[8]=float[8](0.20874,0.19312,0.19702,0.25342,0.16650,0.23535,0.23389,0.17236);float H=mode==4?4.2:2.5,W=H*32.,pr=PR[vM.y];float u=mod(qv.x/W+uTime*.011,pr)+.006,v=clamp(1.-qv.y/H,.03,.97);
        vec3 b=textureGrad(tBanner,vec2(u,(float(vM.y)+v)/8.),dFdx(vec2(vUv.x/W,vUv.y/H/8.)),dFdy(vec2(vUv.x/W,vUv.y/H/8.))).rgb,bg=textureLod(tBanner,vec2(.004,(float(vM.y)+.08)/8.),0.).rgb;const vec3 lw=vec3(.3,.6,.1);
        if(dot(bg,lw)>.35)b=bg*mix(.005,.95,smoothstep(.12,.62,(dot(bg,lw)-dot(b,lw))/dot(bg,lw)));e=b*1.9;}
      vec2 dq=abs(fract(px)-.5);e*=mix(1.,1.55*smoothstep(.5,.30,max(dq.x,dq.y)),near);s.albedo=vec3(.015);s.rough=.35;s.emissive=e;
    }else if(m==5){vec3 c=lampC(vM.y);s.albedo=vec3(.2);s.emissive=c*(1.+15.*par)*mix(1.,.45,uOrb.w)*mix(1.,.07,smoothstep(35.,300.,length(uCam-P)));{float vt=veilT(length(uCam-P));s.emissive*=vt*sqrt(vt);}
    }else if(m==16){ // solar cells
      vec2 q=vUv/vec2(.94,.94),fw=fwidth(q),f=abs(fract(q)-.5);float ln=1.-smoothstep(.04,.04+max(fw.x,fw.y)*1.2,.5-max(f.x,f.y)),bus=1.-smoothstep(.02,.02+fw.y,abs(f.y-.2)),lod=smoothstep(.3,.9,max(fw.x,fw.y));ln=mix(ln,.16,lod);bus=mix(bus,.1,lod);s.albedo=mix(vec3(.008,.014,.042)*(.7+.6*hash12(floor(q))),vM.y==1?vec3(.34,.36,.38):vec3(.62,.40,.14),ln*(vM.y==1?.55:.8));/* silver on the ground, gold in space */s.albedo=mix(s.albedo,vec3(.35),bus*.25);s.spec=vec3(.06);s.rough=.16;s.coat=.8;s.coatRough=.05;
    }else if(m==6){vec3 b=vM.y==0?vec3(.84,.775,.72):vM.y==1?vec3(.46,.12,.045):vec3(.56,.34,.12);b*=.86+.2*big;if(vM.y>0){float bt=abs(fract(vUv.y)-.5);b*=1.-.25*smoothstep(.40,.5,bt);b*=.85+.3*vnoise(P.xy*2.1+P.z);}s.albedo=b;s.rough=.8;s.trans=vM.y==0?.55:.8;
      s.extra=b*0.;vec3 V=normalize(uCam-P);float th=sat(dot(-N,uSunDir));s.emissive=b*(uSunE*vec3(.92,1.,1.5)*th*(vM.y==0?.055:.10)*sunShadow(P-N*.4,-N)+irradiance(-N)*(vM.y==0?.38:.2));
    }else if(m==7){s.albedo=vec3(.022,.105,.150);s.rough=.45;s.sky=.8;
    }else if(m==8){s.albedo=vec3(.72,.19,.04)*(.85+.25*big);s.rough=.4;s.coat=.4;
    }else if(m==9){float on=step(float(vM.y)+.5,uLights.x);vec3 c=uLights.y>.5?vec3(.05,1.,.35):vec3(1.,.04,.02);s.albedo=vec3(.02);s.coat=1.;s.emissive=c*max(on,uLights.y)*22.;
    }else if(m==10){s.albedo=vec3(.55);s.metal=1.;s.rough=.35;
    }else if(m==12){float gr=vnoise(vec2(P.y*9.,(P.x+P.z)*.7));s.albedo=mix(vec3(.10,.050,.026),vec3(.22,.125,.068),gr);s.rough=.6;s.coat=.2;
    }else{vec3 b=texture(tBanner,vec2(vUv.x,(float(vM.y)+clamp(1.-vUv.y,.03,.97))/8.)).rgb;s.albedo=b*.8;s.rough=.5;}
    if(m!=5&&m!=4&&m!=9){if(d<900.&&P.y<40.){}}

//! program gulls scene
//! world wet
//! state cull=none
//! vs
in vec4 iP,iQ;out vec3 vW,vN;out float vS;void main(){float a=iQ.z+uTime*iQ.y;vec3 c=iP.xyz+vec3(cos(a),0.,sin(a))*iQ.x+vec3(0,sin(uTime*.21+iP.w*20.)*6.,0);vec3 f=vec3(-sin(a),0.,cos(a))*sign(iQ.y),r=vec3(-f.z,0,f.x);float x=abs(position.x),fp=smoothstep(.35,.6,sin(uTime*.5+iP.w*40.)*.5+.5);float w=sin(uTime*(8.+3.*iP.w)+iP.w*30.)*fp*.55+.14;float y=position.y+(x<.7?x*w:.62*w+(x-.62)*(w*1.5-.12));float bk=.35*sign(iQ.y);vec3 u=normalize(vec3(0,1,0)+r*bk);r=cross(f,u);vec3 p=c+(r*position.x+u*y-f*position.z)*iQ.w*smoothstep(26.,62.,length(uCam-c));vW=p;vN=u;vS=x;gl_Position=projectionMatrix*viewMatrix*vec4(p,1);}
//! fs
in vec3 vW,vN;in float vS;void main(){vec3 N=normalize(vN);if(!gl_FrontFacing)N=-N;vec3 a=mix(vec3(.72),vec3(.30,.32,.35),step(0.,N.y)*.7);a=mix(a,vec3(.03),smoothstep(1.02,1.12,vS));vec3 c=a*(irradiance(N)+uSunE*(sat(dot(N,uSunDir))*.32+sat(-dot(N,uSunDir))*.12));oCol=vec4(applyFog(c,vW),0.);}
