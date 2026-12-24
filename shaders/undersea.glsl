//! program sea_rock lit
//! world wet
//! define SEA
//! variant -
//! variant USE_INSTANCING
//! decl
uniform sampler2D tR,tRN;
#ifdef USE_INSTANCING
#define RP .04
#else
#define RP .22
#endif
//! surf
vec3 P=vW,N=s.N,w=pow(abs(N),vec3(4.));w/=w.x+w.y+w.z;vec3 q=P*.085;vec3 c=texture(tR,q.zy).rgb*w.x+texture(tR,q.xz).rgb*w.y+texture(tR,q.xy).rgb*w.z;vec2 a=texture(tRN,q.zy).xy*2.-1.,b=texture(tRN,q.xz).xy*2.-1.,e=texture(tRN,q.xy).xy*2.-1.;float d=length(uCam-P);
  float n1=fbm(P.xz*.045+P.y*.03),n2=fbm(P.xz*.21+P.y*.17+5.),slope=smoothstep(.90,.70,N.y+(n2-.5)*.25);vec3 rk=c*vec3(.95,.92,.86)*(.6+.7*n1),sand=vec3(.60,.53,.40)*(.72+.4*n2);
  float rp=sin((P.x*.8+P.z*.55)*2.6+n1*22.+n2*5.),lod=exp(-d*.018);sand*=1.+.16*rp*lod;
  // living crust: ochre, rose and violet patches, and dark weed on the tops
  float n3=fbm(vec2(P.x+P.y*.6,P.z-P.y*.5)*.95+9.),pt=smoothstep(.50,.66,fbm(P.xz*.13+P.y*.11+30.)*.8+n3*.22)*smoothstep(.22,.5,n3),hu=vnoise(P.xz*.035+P.y*.05+60.);vec3 cr=hu<.34?vec3(.46,.17,.11):hu<.6?vec3(.40,.29,.08):vec3(.36,.17,.20);cr=mix(cr,vec3(.10,.17,.05),smoothstep(.4,.7,n2));rk=mix(rk,cr*(.5+.9*dot(c,vec3(.33))*2.),pt*.75);
  #ifdef USE_INSTANCING
  // a rock that stands clear of the bottom keeps no clean sand: turf and short weed on its shoulders, with silt only in the hollows
  float silt=smoothstep(.56,.74,n2+.25*(n3-.5));vec3 turf=mix(vec3(.050,.066,.020),vec3(.155,.120,.045),smoothstep(.30,.68,n3))*(.6+.8*dot(c,vec3(.6)))+vec3(.05,.012,.014)*smoothstep(.55,.7,n1);sand=mix(turf,sand*.42,silt*.7);N=normalize(N+vec3(n3-.5,0.,n2-.5)*1.1*lod*(1.-slope));
  #endif
  s.albedo=mix(sand,rk,slope);s.rough=.9;s.N=normalize(N+(vec3(0,a.y,a.x)*w.x+vec3(b.x,0,b.y)*w.y+vec3(e,0)*w.z)*.9*slope+vec3(.8,0,.55)*cos((P.x*.8+P.z*.55)*2.6+n1*22.+n2*5.)*RP*lod*(1.-slope));s.ao=mix(.55,1.,smoothstep(-70.,-40.,P.y))*mix(1.,.75,slope);

//! program kelp lit
//! world wet
//! state cull=none
//! define SEA
//! vdecl
in vec4 iP;in vec2 iR;out float vH;
//! vmain
float t=position.y,c=cos(iR.x),q=sin(iR.x),k=.8+.5*iR.y;vec3 o=vec3(position.x*c-position.z*q,0.,position.x*q+position.z*c)*k;float y=t*iP.w;vec2 sw=vec2(sin(uTime*.55+iP.x*.045+y*.07),cos(uTime*.43+iP.z*.05+y*.06))*(t*t*3.4)+vec2(1.9,.9)*t*t*t*3.;float al=max(uv.x*2.-1.,0.);if(uv.x>.25){/* a blade hangs from its stalk, ripples, and streams with the current */float ph=y*1.7+iR.x,hang=.55+.9*fract(sin(floor(t*54.7)*12.99+iR.x*7.)*437.6);o.xz*=1.-.30*al*al;o.y+=uv.y*.085+al*(.16-1.15*al*hang)+sin(uTime*1.3+ph)*.14*al+sin(al*8.-uTime*2.1+ph*2.)*.045*al;o.xz+=vec2(1.05,.50)*al*al*(.75+.35*sin(uTime*.7+ph*.35));}w=vec4(iP.xyz+vec3(sw.x,y,sw.y)+o,1.);vN=uv.x>.25?normalize(vec3(normal.x*c-normal.z*q,normal.y+.5*al,normal.x*q+normal.z*c)):vec3(-q,.1,c);vH=t;vUv=uv;
//! decl
in float vH;
//! surf
float b=step(.25,vUv.x),al=vUv.x*2.-1.;vec3 bl=mix(vec3(.050,.052,.014),vec3(.125,.108,.024),vH)*(.80+.35*vnoise(vec2(al*9.,vUv.y*2.+vH*60.)));/* midrib, and the float it hangs by */bl=mix(bl,vec3(.17,.135,.040),max(.7*smoothstep(.22,.05,abs(vUv.y)),smoothstep(.16,.08,al)));s.albedo=mix(vec3(.16,.10,.030),bl,b);s.trans=.6*b;s.rough=.55;s.ao=mix(.35,1.,vH);

//! program fish lit
//! world wet
//! state cull=none
//! define SEA
//! vdecl
uniform vec4 uFlee;in vec4 iP,iQ;out float vB;vec3 path(float a){return vec3(cos(a)*iP.w*1.7,iQ.y*(.7+.3*sin(a*2.+iQ.x))+sin(a*1.3+iP.x)*2.,sin(a)*iP.w);}
//! vmain
float a=iQ.x*.55+uTime*(.30+.05*iQ.z)+iP.x;vec3 c=path(a),f=normalize(path(a+.05)-c),rt=normalize(cross(f,vec3(0,1,0))),up=cross(rt,f);float wg=sin(uTime*11.+iQ.x*9.+position.z*4.5)*(.03+.16*max(0.,position.z+.2));vec3 p=(rt*(position.x+wg)+up*position.y-f*position.z)*iQ.w*1.5;vec3 aw=iP.xyz+c-uFlee.xyz;float ad=length(aw);c+=aw/max(ad,.1)*uFlee.w*exp(-sq(ad/26.))*(.6+.8*iQ.z);w=vec4(iP.xyz+c+p,1.);vN=normalize(rt*normal.x+up*normal.y-f*normal.z);vB=position.y;
//! decl
in float vB;
//! surf
s.albedo=mix(vec3(.55,.58,.60),vec3(.035,.075,.095),smoothstep(-.02,.10,vB));s.rough=.24;s.spec=vec3(.35);

//! program ray lit
//! world wet
//! state cull=none
//! define SEA
//! variant -
//! variant WHALE
//! vdecl
in vec4 iP,iD;out vec3 vO;
//! vmain
vec3 f=normalize(vec3(iD.x,0.,iD.y)),rt=vec3(-f.z,0.,f.x),p=position;vO=p;float T=uTime+iD.z*3.,n0=0.;
        #ifdef WHALE
        float q=sin(T*.9-p.z*.16)*(.10+.016*sq(max(0.,p.z+3.)));p.y+=q;
        #else
        float ax=abs(p.x);p.y+=sin(T*1.5-ax*.55)*ax*ax*.115+.05*ax;n0=cos(T*1.5-ax*.55)*ax*.12*sign(p.x);
        #endif
        float go=mod(T*iD.w+iD.z*20.,150.)-75.;vec3 c=iP.xyz+f*go+vec3(0.,sin(T*.23)*2.,0.);w=vec4(c+(rt*p.x+vec3(0,1,0)*p.y-f*p.z)*iP.w,1.);vN=normalize(rt*(normal.x-n0)+vec3(0,1,0)*normal.y-f*normal.z);
//! decl
in vec3 vO;
//! surf
float up=smoothstep(-.15,.25,s.N.y);
        #ifdef WHALE
        float gr=smoothstep(.25,.0,abs(fract(vO.x*3.4)-.5)-.12)*step(vO.z,-.6)*step(vO.y,-.35);vec3 c=mix(vec3(.30,.33,.34),vec3(.040,.055,.066),smoothstep(-.75,-.05,vO.y+.25*vnoise(vO.zy*1.3)));c*=.8+.4*vnoise(vO.xz*2.7);s.albedo=c*(1.-.5*gr);s.rough=.42;
        #else
        float sh=smoothstep(.10,.0,abs(length(vec2(vO.x*.55,vO.z+.35))-.62)-.10)*up;s.albedo=mix(vec3(.46,.48,.48),mix(vec3(.020,.028,.034),vec3(.30,.33,.34),sh*.7),up);s.rough=.38;
        #endif

//! program station lit
//! world wet
//! state cull=none
//! define SEA
//! surf
float id=floor(vUv.x),a=fract(vUv.x),y=vUv.y;float gr=fbm(vW.xz*.3+vW.y*.4);s.albedo=vec3(.42,.44,.43)*(.55+.6*gr);s.rough=.5;s.albedo=mix(s.albedo,vec3(.05,.075,.05),smoothstep(.5,.72,fbm(vW.xz*.16+vW.y*.21+9.)));
      if(id==1.){vec2 q=vec2(a*20.,(y-4.2)/3.1),f=abs(fract(q)-.5),c=floor(q);float w=smoothstep(.40,.34,f.x)*smoothstep(.36,.28,f.y)*step(0.,c.y)*step(c.y,1.5);float on=step(.25,hash12(c+3.));s.albedo=mix(s.albedo,vec3(.01),w);s.emissive=vec3(1.,.66,.30)*w*(on*7.*(.7+.5*hash12(c))+.15);if(s.N.y>.35){float rb=smoothstep(.06,.03,abs(fract(a*10.)-.5));s.albedo=mix(vec3(.02,.05,.055),s.albedo,rb);s.emissive=vec3(1.,.74,.42)*(1.-rb)*1.5*s.N.y;s.rough=.08;}}
      else if(id==3.)s.emissive=vec3(.10,1.,.75)*3.5*step(.5,fract(a*40.));else if(id==7.)s.emissive=vec3(1.,.08,.04)*step(5.,y)*30.*step(.5,fract(uTime*.6));else if(id==9.)s.emissive=vec3(1.,.7,.36)*3.*smoothstep(.06,.03,abs(a-.25))*step(.3,fract(y*.25));

//! program sea_shaft scene
//! world wet
//! state cull=none transparent blend=one,one,zero,one depth_write=0
//! vs
in vec4 iP;out vec3 vW;out vec2 vQ;out float vS;void main(){float l=88.;vec3 d=-uSunW,c=iP.xyz+vec3(sin(uTime*.05+iP.w*40.)*4.,0.,0.),p=c+d*position.y*l,V=normalize(uCam-p),x=normalize(cross(d,V));p+=x*position.x*(7.+11.*fract(iP.w*7.3))*(1.+position.y*.7);vW=p;vQ=position.xy;vS=iP.w;gl_Position=projectionMatrix*viewMatrix*vec4(p,1);}
//! fs
in vec3 vW;in vec2 vQ;in float vS;void main(){float e=1.-vQ.x*vQ.x,st=vnoise(vec2(vQ.x*2.6+vS*50.,uTime*.16+vS*9.))*.65+vnoise(vec2(vQ.x*7.+vS*80.,uTime*.27))*.35,L=wetPath(vW);st=smoothstep(.34,.95,st);float a=e*e*st*(1.-vQ.y)*(1.-vQ.y)*smoothstep(0.,.30,vQ.y)*smoothstep(10.,60.,L)*(.65+.35*sin(uTime*.25+vS*60.));oCol=vec4(vec3(.16,.52,.50)*a*1.05*exp(-L*vec3(.026,.009,.0075)),0.);}

//! program sea_snow scene
//! world wet
//! state cull=none transparent blend=one,one,zero,one depth_write=0
//! vs
in vec4 iR;out vec2 vQ;out float vA;void main(){vec3 B=vec3(130.,60.,130.),P=uCam+(fract(iR.xyz+(vec3(uTime*.5,-uTime*.25,uTime*.35)-uCam)/B)-.5)*B,V=uCam-P;float D=length(V);V/=D;vec3 x=normalize(cross(V,vec3(0,1,0))),y=cross(x,V);float w=max(.05+.09*iR.w,D*.0011);vQ=position.xy;vA=smoothstep(19.,30.,D)*smoothstep(64.,40.,D)*step(P.y,-.5)*(.04+.10*iR.w)*.05/w;gl_Position=projectionMatrix*viewMatrix*vec4(P+(x*position.x+y*position.y)*w,1);}
//! fs
in vec2 vQ;in float vA;void main(){float e=max(0.,1.-dot(vQ,vQ));oCol=vec4(vec3(.30,.75,.72)*e*vA,0.);}
