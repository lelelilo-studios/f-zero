//! program craft_depth scene
//! state cull=none color_write=0
//! vs
void main(){gl_Position=projectionMatrix*viewMatrix*modelMatrix*vec4(position,1);}
//! fs
void main(){oCol=vec4(1);}

//! program craft lit
//! state cull=none
//! define LOCAL USE_C
//! variant -
//! variant WRECK
//! vdecl
uniform vec2 uFlap,uHinge;out vec3 vP,vPN;flat out int vMat;
#include "damage_dmg_v"
#ifdef WRECK
#include "damage_wreck_v"
#endif
//! vmain
int part=int(color.g*255.+.5);vMat=int(color.r*255.+.5);vP=pos;vPN=nor;vPart=aPart;if(uHitC>0){dent(pos,nor);w=M*vec4(pos,1);}
      if(part>0){float a=-(part==1?uFlap.x:uFlap.y)*.95;vec2 q=pos.yz-uHinge;float cs=cos(a),sn=sin(a);pos.yz=vec2(q.x*cs-q.y*sn,q.x*sn+q.y*cs)+uHinge;nor.yz=vec2(nor.y*cs-nor.z*sn,nor.y*sn+nor.z*cs);w=M*vec4(pos,1);vN=normalize(mat3(M)*nor);}
#ifdef WRECK
#include "damage_wreck_m"
#endif
//! decl
in vec3 vP,vPN;flat in int vMat;uniform sampler2D tLiv,tDig;uniform vec3 uBase,uA,uB,uNumC,uFlame;uniform vec3 uSeat;uniform float uPM,uThr,uHeat,uSkyV,uWarm,uFlash,uNear;uniform vec2 uDigit;uniform vec4 uNz[4];
#ifdef WRECK
mat3 uRot;vec3 uEye;
#include "damage_wreck_f"
#else
uniform mat3 uRot;uniform vec3 uEye;
#endif
uniform vec4 uNumT,uNumS; // the race number on top and on the flank: middle, size

#include "damage_dmg_f"
      float lm(vec3 c){return dot(c,vec3(.3,.6,.1));}
      float dig(vec2 q,vec2 ga,vec2 gb){ // q in 0..1 box; the mip level is worked out here, because the cell jumps between digits and at the box edge
        float in1=step(0.,q.x)*step(q.x,1.)*step(0.,q.y)*step(q.y,1.),two=step(0.,uDigit.x),k=step(.5,q.x),x=mix((q.x-.25)*2.,q.x*2.-k,two),d=mix(uDigit.y,mix(uDigit.x,uDigit.y,k),two);in1*=step(0.,x)*step(x,1.);
        vec2 a=ga*vec2(238.,241.),b=gb*vec2(238.,241.);float A=dot(a,a),B=dot(b,b),l=.5*log2(max(mix(min(A,B),max(A,B),.35),1e-6));
        return in1*textureLod(tDig,vec2((d+mix(.035,.965,clamp(x,0.,1.)))/10.,mix(.03,.97,clamp(q.y,0.,1.))),max(0.,l-.3)).r;}
      vec3 heat(float t){return mix(mix(mix(vec3(.50,.48,.45),vec3(.52,.38,.20),smoothstep(.0,.35,t)),vec3(.34,.20,.34),smoothstep(.35,.62,t)),vec3(.16,.24,.38),smoothstep(.62,1.,t));}
//! hook
#include "craft_hook"
//! surf
#ifdef WRECK
#include "damage_wreck_0"
#endif
vec3 p=vP,n=normalize(vPN);float ao=vC.b,cv=vC.a,d=length(uCam-vW);if(uNear>0.&&d<6.*uNear){float ig=fract(52.9829189*fract(dot(floor(gl_FragCoord.xy),vec2(.06711056,.00583715))));if(ig>smoothstep(2.2*uNear,5.6*uNear,d)*1.02)discard;}s.ao=ao;s.sky=uSkyV;s.mask=1.;float grime=fbm(p.xz*2.3+p.y*3.),fine=vnoise(p.xz*31.+p.y*17.);if(uRing.x>.002){float rx=abs(fract((uRing.y+dot(vW-uDP,uDT))/24.+.5)-.5)*24.;s.extra=vec3(1.,.80,.56)*uRing.x*.62*(.10+.90*sq(sat(dot(s.N,uDN)*.5+.5)))*(.22+1.2/(1.+rx*rx*.07))*ao;}else s.extra=vec3(0);
#ifdef WRECK
s.extra+=(irradiance(s.N)*.45+vec3(dot(uSunE,vec3(.33)))*.035*(1.-.6*s.N.y))*ao;
#endif

    vec3 fl=uFlame*uThr;s.extra+=fl*2.2*smoothstep(2.3,3.9,p.z)*step(vPN.z,.999)*sat(n.z*.6+.35);
    if(vMat==0){ // paint
      vec3 an=abs(n);bool top=an.y>an.x*.72;float sd=n.x<0.?1.:0.;vec2 uv=top?vec2((p.x+2.7000),p.z+4.9000):vec2(5.4000+sd*1.8+clamp(p.y,.01,1.79),p.z+4.9000);uv*=0.1111;
      vec2 g0=vec2(p.x,p.z),g1=vec2(p.y,p.z);vec2 dx=(top?dFdx(g0):dFdx(g1))*0.1111,dy=(top?dFdy(g0):dFdy(g1))*0.1111;vec4 L=textureGrad(tLiv,uv,dx,dy);
      vec3 c=mix(mix(uBase,uA,L.r),uB,L.g);float dk=sat(1.-L.b*2.),wt=sat(L.b*2.-1.008);float pl=lm(c);const vec3 iD=vec3(.02,.022,.026),iL=vec3(.82,.81,.78);c=mix(c,pl<.115?iL*.86:iD,dk*.95);c=mix(c,pl>.30?iD:iL,wt*.95); // lettering takes whichever ink the paint under it can carry
      vec2 q=top?(p.xz-uNumT.xy)/uNumT.zw+.5:(vec2(n.x<0.?p.z:-p.z,-p.y)-vec2(n.x<0.?uNumS.x:-uNumS.x,-uNumS.y))/uNumS.zw+.5;
      vec2 nm=top?uNumT.zw:uNumS.zw;float sg=n.x<0.?1.:-1.;vec2 ga=(top?dFdx(g0):vec2(sg*dFdx(p.z),-dFdx(p.y)))/nm,gb=(top?dFdy(g0):vec2(sg*dFdy(p.z),-dFdy(p.y)))/nm;
      if(top?n.y>0.:n.y>-.86)c=mix(c,distance(c,uNumC)<.16?uBase:uNumC,dig(q,ga,gb));
      if(n.y<-.55)c=mix(c,vec3(.05),.7);
      s.metal=uPM*(1.-max(dk,wt));s.rough=mix(.42,.34,s.metal);s.coat=1.;s.coatRough=.045+.09*smoothstep(.45,.8,grime);
      if(uPM>.0||true){float fk=hash12(floor(vP.xz*260.+vP.y*180.));c*=1.+(fk-.5)*.18*exp(-d*.12)*(.4+uPM);}
      float seam=L.a*exp(-d*.004);c*=1.-.82*seam;s.coat*=1.-.9*seam;
      // soot aft, dust in the recesses, chipped leading edges
      float soot=smoothstep(2.4,3.7,p.z+grime*.8)*.55;c*=1.-soot*.6;s.coatRough+=soot*.25;c=mix(c,c*vec3(.55,.52,.48),smoothstep(.75,.25,ao)*.55);
      float chip=smoothstep(.52,.60,cv*.50+vnoise(p.xz*74.+p.y*41.)*.26+grime*.12+smoothstep(1.,-4.2,p.z)*.16)*exp(-d*.03);c=mix(c,vec3(.36,.355,.34),chip*.75);s.coat*=1.-chip;s.metal=mix(s.metal,.8,chip*.6);
      s.albedo=c;s.rough=max(s.rough,.05);
    }else if(vMat==1){ // 2x2 twill
      vec3 an=abs(n);vec2 q=(an.y>an.x&&an.y>an.z?p.xz:an.x>an.z?p.yz:p.xy)/.026;vec2 i=floor(q),f=fract(q)-.5;float wv=mod(i.x+i.y,4.)<2.?1.:0.;vec2 fq=fwidth(q);float fade=smoothstep(.55,.12,max(fq.x,fq.y));float ph=wv>.5?f.y:f.x;float sh=mix(.5,.5+.5*cos(ph*3.1),fade);
      s.albedo=mix(vec3(.014,.015,.017),vec3(.052,.055,.062),mix(.42,wv,fade)*sh);s.rough=.36;s.coat=.85;s.coatRough=.09+.12*grime;vec3 b=normalize(cross(n,vec3(.31,.9,.2)));s.N=normalize(s.N+uRot*b*(wv-.5)*.16*fade);
    }else if(vMat==2){s.metal=1.;s.albedo=vec3(.50,.49,.47)*(.75+.35*fine);s.rough=.30+.22*grime;
    }else if(vMat==4){ // heat-worked petals
      float e=0.;float z=p.z;float t=sat((z-2.95)/.95);s.metal=1.;s.albedo=heat(sat(t*1.05+grime*.35-.18))*(.72+.45*fine);s.rough=.34+.15*grime;vec3 inw=fl*(n.z<.2?1.:.35);float inside=gl_FrontFacing?0.:1.;s.emissive=uFlame*uHeat*(.10+.9*smoothstep(.9,.35,ao))*.55;
    }else if(vMat==13){ // the leather roll round the cockpit: stitched into sections, polished where elbows rest
      float a=atan(p.x,-(p.z-uSeat.z)),q=a*26./6.2832,e=abs(fract(q)-.5),f=fwidth(q);vec3 lc=mix(vec3(.23,.085,.030),vec3(.34,.14,.055),grime);float cr=vnoise(p.xz*55.+p.y*40.),gr=smoothstep(.44-f,.49,e);s.albedo=lc*(.72+.45*cr)*(1.-.75*gr);s.rough=.40+.2*cr;s.spec=vec3(.045);s.coat=.25;s.coatRough=.28;s.N=normalize(s.N+uRot*vec3((cr-.5)*.22,0.,(fine-.5)*.22));float st=smoothstep(.030+f,.014,abs(e-.405))*step(.35,fract(p.y*42.+length(p.xz)*3.));s.albedo=mix(s.albedo,vec3(.72,.62,.44),st*.8*smoothstep(.25,.05,f));
    }else if(vMat==5){s.albedo=vec3(.02);float fr=smoothstep(35.,120.,d);s.emissive=uFlame*(.6+uThr*6.)*mix(.85+.3*vnoise(p.xy*24.+uTime*30.),1.,fr);
    }else if(vMat==6){s.albedo=vec3(.012);s.rough=.8;
    }else if(vMat==7){s.albedo=vec3(.1);s.emissive=vec3(.10,.72,1.)*14.;
    }else if(vMat==8){s.albedo=vec3(.1);s.emissive=vec3(1.,.40,.08)*14.;
    }else{s.albedo=vec3(.03);s.emissive=vec3(.18,.80,1.)*(1.6+uThr*3.);}
    // burner glow: hot in the middle, coloured at the lip; from a distance it also swallows the flame-holder struts, which would otherwise shimmer as black specks
    
#ifndef WRECK
if(p.z>2.5){float fz=smoothstep(8.,20.,d);for(int i=0;i<4;i++){float rr=length(p.xy-uNz[i].xy)/uNz[i].w;if(rr<1.&&p.z>uNz[i].z-1.5&&(vMat==5||!gl_FrontFacing||rr<.80)){float g=exp(-rr*rr*5.5);vec3 hot=mix(uFlame*1.1,vec3(1.,.90,.76),g*.9)*(.25+uThr*(.9+7.5*g));if(vMat==5)s.emissive=mix(s.emissive*g,hot,max(.7,fz));else if(rr<.80){s.emissive=mix(s.emissive,hot,fz);s.albedo*=1.-fz;s.coat*=1.-fz;}}}}
#endif
    if(n.y<-.5&&vMat<2){/* the belly: plates of ceramic and heat-stained titanium, their fasteners, louvres, a keel, soot dragged aft */
      float bw=smoothstep(-.5,-.62,n.y),row=floor(p.z/1.02),ox=mod(row,2.)*.41;vec2 bc=vec2((p.x+ox)/.82,p.z/1.02),bi=floor(bc),bf=bc-bi,bd=min(bf,1.-bf)*vec2(.82,1.02);float ed=min(bd.x,bd.y),px=max(fwidth(p.x),fwidth(p.z)),r1=hash12(bi+3.),r2=hash12(bi+41.),keel=smoothstep(.15,.135,abs(p.x)),kl=smoothstep(.004+px,.0,abs(abs(p.x)-.142)),ln=smoothstep(.005+px,.001,ed)*(1.-keel);
      vec2 fs=abs(fract(vec2(p.x,p.z)/.058)-.5)*.058;float rv=smoothstep(.0085+px,.004,length(fs))*step(abs(ed-.030),.016)*(1.-keel)*smoothstep(.02,.006,px),ti=step(.70,r1),lv=step(.86,r2)*step(.10,bf.x)*step(bf.x,.90)*step(.12,bf.y)*step(bf.y,.88)*(1.-keel);
      vec3 bcA=mix(vec3(.050,.052,.056)*(.85+.4*r2),heat(sat(.20+.35*r2+.5*(fbm(p.xz*3.1)-.4)))*.40,ti);bcA=mix(bcA,heat(sat(.35+.32*sin(p.z*2.1)+.4*(grime-.5)))*.6,keel);float so2=smoothstep(.40,.95,fbm(vec2(p.x*7.,p.z*.8))+smoothstep(-2.,3.2,p.z)*.38);bcA*=1.-.72*so2;
      float lz=fract(p.z/.052);bcA=mix(bcA,mix(vec3(.004),vec3(.16),smoothstep(.45,.95,lz)),lv);bcA*=1.-.70*max(ln,kl)*min(1.,.010/(.004+px)+.35);bcA=mix(bcA,vec3(.30,.29,.27),rv*.8);
      s.albedo=mix(s.albedo,bcA,bw);s.metal=mix(s.metal,max(ti,keel)*.9,bw);s.rough=mix(s.rough,mix(.55,.36,max(ti,keel))+.2*so2,bw);s.coat*=1.-bw;s.ao*=1.-.5*bw*lv*(1.-lz);}
#include "damage_dmg_s"
#ifdef WRECK
#include "damage_wreck_s"
#endif
    
    s.emissive+=uFlash*vec3(1.);

//! program aura scene
//! state transparent blend=one,one,zero,one depth_write=0
//! vs
uniform vec4 uE;out vec3 vL,vN,vW,vNl;void main(){vec3 p=position+normal*(.05+.05*uE.y);vL=p;vNl=normal;vN=mat3(modelMatrix)*normal;vec4 w=modelMatrix*vec4(p,1.);vW=w.xyz;gl_Position=projectionMatrix*viewMatrix*w;}
//! fs
uniform vec4 uE,uF;uniform float uFR;in vec3 vL,vN,vW,vNl;void main(){vec3 N=normalize(vN),V=normalize(uCam-vW);float f=pow(1.-abs(dot(N,V)),2.6),t=uTime;vec3 c=vec3(0);
    if(uE.x>.01){float k=floor(t*12.),a=0.;for(int i=0;i<3;i++){float fi=float(i),n=vnoise(vec2(vL.z*1.1+fi*17.,vL.x*1.3+vL.y*1.5+k*3.7+fi*9.))-.5+.4*(vnoise(vec2(vL.z*4.5+k,vL.x*3.5+vL.y*4.+fi*5.))-.5);a+=exp(-abs(n)*46.);}float q=(vL.z+4.2)/8.4,b=exp(-sq((q-fract(t*1.35)*1.5+.25)/.055));c+=(vec3(.03,1.,.46)*(f*.80+b*(.20+f*1.4))+vec3(.45,1.,.78)*(a*(.012+.75*f)+b*.10))*uE.x;}
    // under full power the air itself lights up where it is squeezed: along every leading edge, then in threads that run back over the skin
    if(uF.w>.01){vec3 L=vec3(vL.x,vL.y,vL.z);float nose=pow(max(0.,-normalize(vNl).z),2.2),z=(vL.z+4.4)/8.4,q=vL.x*5.5+vL.y*4.,l1=vnoise(vec2(q*2.1,vL.z*.55-uFR*.55)),l2=vnoise(vec2(q*4.7+9.,vL.z*.95-uFR*.85)),th=smoothstep(.62,.90,l1*.62+l2*.50)*(1.-.75*z),w=exp(-sq((fract(uFR*.045)*1.5-.2-z)/.09));
      /* the paint still has to show through */c+=mix(uF.rgb,vec3(1.),.35*nose)*uF.w*.58*(nose*(.55+1.3*(1.-z))+th*(.16+.55*f)+f*(.20+.75*w)*(1.-.5*z));}
    if(uE.y>.01){float z=1.-(vL.z+4.)/8.,sw=exp(-sq((z-(1.-uE.y)*1.9+.2)/.16));c+=vec3(1.,.05,.40)*(f*1.5*uE.y+sw*.34)+vec3(1.,.6,.8)*sw*(f*1.6+.10);}
    if(abs(uE.z)>.01){float k=abs(uE.z),x=vL.x*sign(uE.z),w=1.-k,near=smoothstep(-.6,1.9,x);vec2 r=vec2(1.,1.732),h=r*.5,p=vec2(vL.z,vL.x*.8+vL.y*1.3)*2.1,a=mod(p,r)-h,b=mod(p-h,r)-h,g=abs(dot(a,a)<dot(b,b)?a:b);float cell=smoothstep(.10,.02,.5-max(dot(g,h),g.x)),wave=exp(-sq((1.9-x-w*5.)/.55));c+=mix(vec3(1.,.20,.06),vec3(1.,.86,.70),k*k)*(near*(f*2.6+.55*k*k*k)+wave*(cell*1.5+.10)+f*.5)*k;}
    if(abs(uE.w)>.01)c+=vec3(1.,.045,.02)*smoothstep(-.4,1.6,vL.x*sign(uE.w))*(.9+f*3.2)*abs(uE.w);
    c*=mix(1.,.30,smoothstep(-2.,-14.,vW.y));oCol=vec4(c*smoothstep(1.,3.,length(uCam-vW)),0.);}

//! program ghost bare
//! state transparent blend=one,one,zero,one depth_write=0
//! vs
out vec3 vN,vP;void main(){vec4 p=modelMatrix*vec4(position,1.);vP=p.xyz-cameraPosition;vN=mat3(modelMatrix)*normal;gl_Position=projectionMatrix*viewMatrix*p;}
//! fs
in vec3 vN,vP;out vec4 o;uniform float uFade,uT;void main(){vec3 V=normalize(-vP);float f=1.-abs(dot(normalize(vN),V));float l=.72+.28*sin(gl_FragCoord.y*.9-uT*9.);o=vec4(vec3(.16,.62,.95)*(f*f*f*2.1+.055)*l*uFade,0.);}
