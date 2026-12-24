//! program works lit
//! world dry
//! state cull=none
//! define USE_C
//! variant -
//! variant USE_INSTANCING
//! vdecl
flat out ivec2 vM;
//! vmain
vM=ivec2(int(color.r*255.+.5),int(color.g*255.+.5));
    if(vM.x==6&&color.a>0.){float ph=dot(w.xz,vec2(.11,.07)),t=uTime;float f=sin(t*1.7+ph*3.+uv.x*3.)*.5+sin(t*3.9+ph*7.+uv.x*9.-uv.y*4.)*.22+sin(t*9.1+uv.x*24.+ph*3.)*.07;w.xyz+=vN*f*color.a*1.5;}
    if(vM.x==8&&color.a>0.&&projectionMatrix[3][3]<.5)w.xyz+=vN*max(0.,PX(length(uCam-w.xyz))*.8-color.a*.25);/* a stay is never drawn thinner than the picture can show */
//! decl
flat in ivec2 vM;uniform sampler2D tCliff,tSmooth,tSign;uniform vec2 uLights;uniform vec3 uWreck;float rep(float x,float p){return (fract(x/p+.5)-.5)*p;}/* a joint w wide, e away from the middle of it: never narrower than the pixels can carry, but fainter instead */float joint(float e,float w,float px){float k=max(w,px*.9);return smoothstep(k,k*.35,e)*min(1.,w/k);}vec3 lampC(int i){return i==0?vec3(1.,.66,.36):i==1?LITE_L:i==2?LITE_R:i==3?vec3(1.,.07,.03):i==4?vec3(1.,.94,.86):vec3(1.,.50,.10);}
    vec3 tri3(sampler2D t,vec3 p,vec3 w){return texture(t,p.zy).rgb*w.x+texture(t,p.xz).rgb*w.y+texture(t,p.xy).rgb*w.z;}
    const vec3 SA[8]=vec3[8](vec3(.93,.36,.07),vec3(.02,.30,.33),vec3(.70,.045,.055),vec3(.86,.80,.68),vec3(.09,.075,.30),vec3(.88,.55,.05),vec3(.80,.20,.24),vec3(.03,.42,.38));
//! surf
vec3 P=vW,N=s.N;int m=vM.x;float d=length(uCam-P),par=vC.a;s.ao=vC.b;vec3 w=pow(abs(N),vec3(4.));w/=w.x+w.y+w.z;float big=fbm(vec2(P.x+P.z,P.y)*.13+P.zx*.05),streak=vnoise(vec2((P.x+P.z)*1.7,P.y*.10)),fine=vnoise(vec2((P.x-P.z)*3.1,P.y*2.7));float dusty=1.;
    if(m==0){vec3 c=tri3(tSmooth,P*.13,w);s.albedo=mix(vec3(.52,.40,.32),vec3(.62,.52,.44),big)*(.55+.9*c.b);float lift=abs(fract(P.y/4.2)-.5);s.albedo*=1.-.30*smoothstep(.012,.003,lift)*(1.-w.y);s.albedo*=mix(vec3(1),vec3(.62,.46,.40),smoothstep(.50,.80,streak)*(1.-w.y)*.85);s.N=normalize(N+(tri3(tSmooth,P*.13,w)-.5)*.25*smoothstep(160.,20.,d));s.rough=.86;}
    else if(m==1){ // riveted plate: what is left of the paint, rust where it has gone, and dark runs down from the seams
      vec3 t1=tri3(tCliff,P*.47,w),t2=tri3(tSmooth,P*1.3,w);float pn=floor(vUv.x/5.2),id=hash12(vec2(pn,3.)),e=abs(rep(vUv.x-2.6,5.2)),seam=joint(e,.055,fwidth(vUv.x)),near1=smoothstep(75.,24.,d);float wear=smoothstep(.34,.66,big*.55+t1.b*.45+(id-.5)*.10+.12*smoothstep(.9,.0,e)+.16*(streak-.5));
      vec3 rust=mix(vec3(.085,.036,.022),vec3(.25,.100,.045),t1.b*.7+t2.b*.4-.05),paint=mix(vec3(.21,.235,.215),vec3(.27,.255,.215),id)*(.72+.5*t2.b);s.albedo=mix(paint,rust,wear);s.albedo*=mix(1.,.62,smoothstep(.55,.8,streak)*(1.-w.y)*wear);s.albedo*=1.-.55*seam;
      vec2 rv=vec2(rep(vUv.x,.42),min(abs(vUv.y-.10),abs(vUv.y-.90))*2.2);float rr=length(rv);if(near1>0.){float k=smoothstep(.085,.05,rr)*near1;s.albedo*=1.+.35*k-.45*smoothstep(.13,.08,rr)*(1.-k)*near1;s.N=normalize(N+(t1-.5)*.55*wear*near1+(t2-.5)*.25*near1);}s.rough=mix(.52,.86,wear);s.metal=.22;}
    else if(m==2){ // a cover of painted plate: seams, a grille, hatches, a band of warning colour, grime under every edge
      vec3 t2=tri3(tSmooth,P*.55,w);s.albedo=vec3(.64,.61,.56)*(.62+.62*t2.b)*(.90+.16*big);float near1=smoothstep(130.,30.,d);if(vM.y==1){vec2 q=vUv;vec2 e2=vec2(abs(rep(q.x-.75,1.5)),abs(rep(q.y,1.)));float id=hash12(floor(vec2(q.x/1.5,q.y))+2.),sm1=smoothstep(.035,.012,min(e2.x,e2.y));float gr=step(.55,id)*step(abs(rep(q.x,1.5)),.52)*step(abs(rep(q.y-.5,1.)),.32),sl=smoothstep(.2,.5,abs(fract(q.y*9.)-.5));s.albedo*=mix(1.,.80+.35*id,.8);s.albedo*=mix(1.,.16+.5*sl,gr);s.albedo*=1.-.75*sm1;float band=step(id,.16);s.albedo=mix(s.albedo,vec3(.62,.30,.035)*(.5+.7*t2.b),band*.85);vec2 bo=vec2(rep(q.x,.5),abs(rep(q.y-.5,1.))-.42);s.albedo*=1.-.5*smoothstep(.05,.025,length(bo));}
      float ch=smoothstep(.60,.70,vnoise(P.xy*2.3+P.z*2.1)*.45+big*.45+t2.b*.25);s.albedo=mix(s.albedo,vec3(.20,.085,.045)*(.6+.8*t2.b),ch*.85);s.albedo*=mix(1.,.60,smoothstep(.45,.8,streak)*(1.-w.y));s.rough=mix(.40,.85,ch);s.coat=.3*(1.-ch);s.coatRough=.25;}
    else if(m==3){float ring=vUv.x/9.,id=hash12(vec2(floor(ring),floor(vUv.y*4.))),lap=smoothstep(.36,.30,abs(rep(vUv.x-4.5,9.)));float wear=smoothstep(.38,.62,big*.6+fine*.3+(id-.5)*.25+.2*lap+.15*smoothstep(.5,.8,streak));s.albedo=mix(mix(vec3(.40,.44,.40),vec3(.46,.47,.42),id)*(.8+.3*big),mix(vec3(.17,.062,.028),vec3(.34,.145,.058),fine),wear);s.albedo*=1.-.35*smoothstep(.06,.0,abs(abs(rep(vUv.x-4.5,9.))-.33));s.rough=mix(.45,.82,wear);s.metal=.2*wear;}
    else if(m==4){ // bone that has turned to stone, and here and there to opal
      vec3 t1=tri3(tCliff,P*.21,w),t2=tri3(tSmooth,P*.09,w);float iron=smoothstep(.40,.72,big+.25*(t2.b-.5)),gr=vnoise(vec2(dot(P,vec3(.9,.2,.5))*4.,dot(P,vec3(.1,1.,.2))*.35));s.albedo=mix(mix(vec3(.60,.49,.37),vec3(.74,.66,.54),fine),mix(vec3(.40,.215,.125),vec3(.27,.145,.10),gr),iron*.72)*(.40+1.15*t1.b)*(.75+.5*t2.b);s.N=normalize(N+(t1.r-.5)*vec3(.5,.1,.5)+(t1.g-.5)*vec3(.1,.55,.1)+(t2-.5)*.4);s.rough=.74;
      float op=smoothstep(.70,.78,vnoise(P.xz*.21+P.y*.17)*.55+vnoise(vec2(P.y*.45,P.x*.31+P.z*.3))*.55);if(op>.01){vec3 V=normalize(uCam-P);vec2 q=vec2(P.x+P.y*.4,P.z-P.y*.8)*1.9;vec2 ci=floor(q+vnoise(q*1.7));float h=hash12(ci),a=dot(normalize(N+(vec3(h,hash12(ci+7.),hash12(ci+3.))-.5)*1.3),V);vec3 fire=pow(.5+.5*cos(6.2832*(a*1.7+h*.6)+vec3(0.,2.1,4.2)),vec3(2.2));op*=smoothstep(150.,40.,d);s.albedo=mix(s.albedo,vec3(.50,.47,.43)*.8+fire*.05,op*.55);s.rough=mix(s.rough,.25,op);s.coat=op*.8;s.coatRough=.10;s.emissive=fire*op*.006;}
      s.sky=mix(.55,1.,vC.b);}
    else if(m==5){s.albedo=vec3(.2);s.emissive=lampC(vM.y)*(1.+15.*par)*mix(1.,.10,smoothstep(40.,420.,d));{float vt=veilT(d);s.emissive*=vt*sqrt(vt);}dusty=0.;}
    else if(m==6){ // sailcloth: sun comes through it, and the seams and battens show as shadows in it
      vec3 a=SA[vM.y%8],b=vM.y>=16?SA[(vM.y/16)%8]:vec3(.88,.83,.74);float k=vUv.y*5.,st=smoothstep(.47,.49,abs(fract(k*.5)-.5)*1.02);vec2 uvv=vUv;float band=step(.62,uvv.y)*step(uvv.y,.80)+step(.86,uvv.y);s.albedo=mix(a,b,band);float seam=min(abs(fract(uvv.y*9.)-.5),abs(fract(uvv.x*3.)-.5)*1.4);float px=max(fwidth(uvv.y)*9.,1e-3),sm1=smoothstep(.03+px,.0,seam)*min(1.,.05/px);s.albedo*=1.-.45*sm1;s.albedo*=.90+.18*vnoise(uvv*vec2(9.,60.));s.albedo=mix(s.albedo,vec3(.52,.30,.18),smoothstep(.30,.0,uvv.y)*.35);s.rough=.8;s.trans=1.75*(1.-.6*sm1);s.spec=vec3(.02);dusty=0.;}
    else if(m==7){ // lettered boards: light set into dark plate
      float i=float(vM.y);vec2 q=vec2(vUv.x,1.-vUv.y);float t=texture(tSign,vec2(clamp(q.x,.004,.996),(i+clamp(q.y,.03,.97))/8.)).r;float dx=d/900.;s.albedo=vec3(.035,.028,.026);s.rough=.4;s.emissive=mix(vec3(.004),mix(vec3(1.,.60,.26),vec3(1.,.93,.84),.35)*4.6,t)+LITE_L*3.*step(q.y,.035)+LITE_R*3.*step(.965,q.y);float vt=veilT(d);s.emissive*=vt;}
    else if(m==8){s.albedo=vec3(.050,.044,.042)*(.8+.5*big);s.rough=.6;s.metal=.2;}
    else if(m==9){ // a ship's side: what was above the water, the red below it, and rust through both. uv in metres, y from the keel
      float y=vUv.y,x=vUv.x;vec2 pl=vec2(x/7.5+.5*mod(floor(y/2.4),2.),y/2.4),pf=abs(fract(pl)-.5);float id=hash12(floor(pl)),fx=fwidth(x),fy=fwidth(y),seam=max(joint((.5-pf.x)*7.5,.07,fx),joint((.5-pf.y)*2.4,.05,fy));float wl=11.+.12*sin(x*.05);vec3 top=mix(vec3(.055,.075,.085),vec3(.10,.12,.125),id),low=mix(vec3(.24,.055,.035),vec3(.30,.085,.05),id);vec3 pt=mix(low,top,smoothstep(wl-.1,wl+.1,y));pt=mix(pt,vec3(.62,.58,.50),smoothstep(.55,.45,abs(y-wl-.8)));
      float run=fbm(vec2(x*1.3,y*.09)),wear=smoothstep(.36,.60,run*.45+big*.45+(id-.5)*.09+.12*vnoise(vec2(x*.4,y*.5)));s.albedo=mix(pt,mix(vec3(.15,.052,.024),vec3(.36,.155,.06),fine*.6+run*.5),wear);s.albedo*=1.-.45*seam;s.rough=mix(.55,.88,wear);float hole=smoothstep(.80,.83,vnoise(vec2(x*.16,y*.22)+31.)+.12*fine);s.albedo*=1.-.93*hole;s.ao*=1.-.8*hole;if(vM.y==1){s.albedo=mix(vec3(.55,.51,.44),s.albedo*1.3,smoothstep(.35,.6,run*.5+big*.5));vec2 wq=vec2(fract(x/2.6)-.5,fract(y/3.)-.55);float win=step(abs(wq.x),.26)*step(abs(wq.y),.20);s.albedo*=1.-.93*win;s.rough=mix(s.rough,.3,win);}}
    else if(m==10){vec2 q=vUv;float x=vM.y==0?q.x:-q.x,cq=(x-abs(q.y-.5)*1.15)*1.25-uTime*1.5,cw=fwidth(cq)+.02,on=smoothstep(.42+cw,.42-cw,abs(fract(cq)-.5)*1.0);on=mix(on,.42,smoothstep(.4,.9,cw));vec3 lc=vM.y==0?LITE_L:LITE_R;s.albedo=vec3(.03);s.rough=.4;s.emissive=lc*(.02+3.8*on)*step(abs(q.y-.5),.42)*veilT(d);}
    else if(m==11){s.albedo=vec3(.8);s.emissive=vec3(1.,.86,.66)*(9.+26.*par)*veilT(d);dusty=0.;}
    else if(m==12){ // the intake: water stood round it once, and left a ring for every century it sank
      float y=vUv.y,x=vUv.x;vec2 pl=vec2(x/4.2+.5*mod(floor(y/3.),2.),y/3.),pf=abs(fract(pl)-.5);float id=hash12(floor(pl)),fx=fwidth(x),fy=fwidth(y),seam=max(joint((.5-pf.x)*4.2,.05,fx),joint((.5-pf.y)*3.,.06,fy));/* rust starts at the joints and at whatever is bolted on, and the rain draws it down from there */float yr=fract(y/9.),run=fbm(vec2(x*.9,y*.05))*.6+vnoise(vec2(x*2.6,y*.11))*.4*smoothstep(.8,.2,fx*2.6)+.4*.5*smoothstep(.2,.8,fx*2.6),wear=smoothstep(.36,.66,big*.42+run*.42+(id-.5)*.06+.20*yr*yr);s.albedo=mix(vec3(.33,.37,.34)*(.8+.3*id),mix(vec3(.16,.058,.026),vec3(.36,.15,.06),fine),wear);float sc=smoothstep(.72,.95,vnoise(vec2(y*.16,3.))+.35*mix(.5,vnoise(vec2(y*.9,x*.1)),smoothstep(.8,.25,fy*.9)));s.albedo=mix(s.albedo,vec3(.66,.60,.52),sc*.75*(.5+.5*fine));s.albedo*=1.-.5*seam;s.rough=mix(.5,.9,max(wear,sc));s.metal=.2*wear*(1.-sc);}
    else if(m==13){vec2 q=(vUv-.5)*vec2(2.,1.);float r=length(q),on=float(vM.y)<uLights.x?1.:0.;vec3 lc=uLights.y>.5?vec3(.05,1.,.35):vec3(1.,.05,.02),dots=vec3(smoothstep(.5,.1,length(fract(vUv*vec2(22.,11.))-.5)));s.albedo=vec3(.02);s.rough=.3;s.emissive=lc*(on*14.+.05)*smoothstep(.47,.42,r)*mix(vec3(1.),dots,smoothstep(40.,12.,d));dusty=0.;}
    if(m!=5&&m!=11&&m!=13)s.sky*=mix(.45,1.,s.ao);
    // sand settles on whatever faces up, and climbs whatever stands in it
    if(dusty>0.){float ds=smoothstep(.45,.95,N.y+(fine-.5)*.35)*(m==4?.55:.8);s.albedo=mix(s.albedo,vec3(.56,.31,.18)*(.8+.4*big),ds);s.rough=mix(s.rough,.92,ds);s.metal*=1.-ds;s.coat*=1.-ds;s.emissive*=1.-ds;}
    /* what lies in the storm has no paint left, and stands dark against the dust */{vec3 q=vW-uWreck;if(m!=5&&m!=11&&dot(q,q)<19600.){float k=smoothstep(19600.,14400.,dot(q,q));s.albedo*=mix(1.,.16,k);s.metal*=1.-k;s.sky*=1.-.5*k;}}

//! program lamp_post lit
//! world dry
//! define USE_C
//! variant USE_INSTANCING
//! surf
float d=length(uCam-vW);if(vC.r>.0){vec2 q=vUv*vec2(5.,3.),f=abs(fract(q)-.5),px=fwidth(q);float ln=max(smoothstep(.5-.02-px.x,.5-.01,f.x),smoothstep(.5-.02-px.y,.5-.01,f.y))*min(1.,.05/max(max(px.x,px.y),.05));float du=vnoise(vW.xz*.7+vUv*3.)*.5+.35*(1.-vUv.y);s.albedo=mix(vec3(.92,.94,.96),vec3(.45,.28,.18),.10+.22*du);s.metal=1.-.35*du;s.rough=mix(.03,.4,du*.6);s.albedo*=1.-.8*ln;}else{s.albedo=vec3(.34,.31,.28);s.rough=.6;s.metal=.2;}

//! program hot_cone scene
//! world dry
//! state cull=none transparent blend=one,one,zero,one depth_write=0
//! vs
out vec3 vP,vN;void main(){vec4 w=modelMatrix*vec4(position,1);vP=w.xyz;vN=normalize(vec3(position.x,position.y*0.+40.,position.z));gl_Position=projectionMatrix*viewMatrix*w;}
//! fs
in vec3 vP,vN;uniform vec3 uHot;void main(){vec3 q=vP-uHot;float r=length(q);vec3 V=normalize(uCam-vP);float a=pow(sat(abs(dot(normalize(q.xzy*vec3(1,1,0)+1e-4),normalize(V.xzy*vec3(1,1,0)+1e-4)))),1.6);float I=exp(-r/46.)*1.0+exp(-r/14.)*1.5+.035*smoothstep(300.,60.,r);I*=.75+.5*vnoise(vec2(atan(q.z,q.x)*14.,r*.004));oCol=vec4(vec3(1.,.84,.62)*I*a*.38*veilT(length(uCam-vP))*exp(-length(uCam-vP)*uFog.x*.6),0.);}

//! program hot_flash scene
//! world dry
//! state transparent blend=one,one,zero,one depth_write=0
//! vs
uniform vec3 uHot;out vec2 vQ;void main(){vQ=position.xy;vec3 F=normalize(uCam-uHot),R=normalize(cross(vec3(0,1,0),F)),Up=cross(F,R);float D=length(uCam-uHot);vec3 p=uHot+F*16.+(R*position.x+Up*position.y)*(26.+D*.105);gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}
//! fs
in vec2 vQ;uniform vec3 uHot;uniform float uSee;void main(){float r=length(vQ),D=length(uCam-uHot);float g=exp(-r*r*46.)*1.6+exp(-r*8.5)*.55;g+=exp(-abs(vQ.y)*70.)*exp(-abs(vQ.x)*3.6)*.20;g*=smoothstep(1.,.5,r);oCol=vec4(vec3(1.,.86,.64)*g*uSee*1.6*exp(-D*uFog.x*.5)*veilT(D),0.);}

//! program stone lit
//! world dry
//! vdecl
in vec4 iA,iB,iE;in vec3 iN;out vec3 vL;out vec4 vE;
//! vmain
float a=iB.y*6.2832,c0=cos(a),s0=sin(a);mat3 Y=mat3(c0,0,-s0,0,1,0,s0,0,c0);vec3 up=normalize(vec3(iN.x,sqrt(max(.05,1.-iN.x*iN.x-iN.z*iN.z)),iN.z)),rt=normalize(cross(up,vec3(.31,0,.95)));mat3 T=mat3(rt,up,cross(rt,up))*Y;vL=pos*iA.w+iB.y*17.;w=vec4(iA.xyz+T*(pos*iA.w),1.);vN=normalize(T*nor);vE=iE;
//! decl
in vec3 vL;in vec4 vE;
#include "rift_stone"
//! surf
vec3 N=s.N,P=vW,w=pow(abs(N),vec3(4.));w/=w.x+w.y+w.z;float d=length(uCam-P);vec3 E=vE.rgb*vE.rgb*uTop;float h=P.y+dip(P.xz)+vE.a*60.-30.;vec4 b=bed(h*.6+P.y*0.+vL.y*.4+120.*vE.a,.4);vec3 g1,g2;vec3 t1=lean(tCliff,vL*.19,w,g1),t2=lean(tSmooth,vL*.33,w,g2);float ly=vL.y+vL.x*.2+1.5*vnoise(vL.xz*.19+vE.a*7.)+.5*vnoise(vec2(vL.x+vL.z,vL.y*2.)*.55),lk=smoothstep(.30,.62,vnoise(vec2(vL.x-vL.z,vL.y)*.21+vE.a*31.));/* a block has broken along some of its beds and across others */float lf=leaves(ly,vE.a*9.,.8)*.6+leaves(ly,vE.a*5.,2.1)*.45*(.3+.7*lk)+leaves(ly,3.,6.3)*.35*lk;vec3 alb=mix(b.rgb,vec3(.46,.235,.145),.35)*exp(lf*.7)*(.35+1.3*t1.b)*(.6+.8*t2.b);
    float ds=smoothstep(.55,.95,N.y+(t1.b-.5)*.5);alb=mix(alb,vec3(.60,.345,.205)*(.8+.3*t2.b),ds*.62);s.N=normalize(N+g1*1.1+g2*.8*smoothstep(90.,15.,d));s.albedo=clamp(alb,.012,.8);s.rough=.86;s.spec=vec3(.032);gAmb=E*(.62+.38*N.y)*mix(.7,1.,sat(t1.b+.3));gWall0=E;s.sky=.2;

//! program stone_depth scene
//! world dry
//! state cull=none
//! vs
in vec4 iA,iB;in vec3 iN;void main(){float a=iB.y*6.2832,c0=cos(a),s0=sin(a);mat3 Y=mat3(c0,0,-s0,0,1,0,s0,0,c0);vec3 up=normalize(vec3(iN.x,sqrt(max(.05,1.-iN.x*iN.x-iN.z*iN.z)),iN.z)),rt=normalize(cross(up,vec3(.31,0,.95)));mat3 T=mat3(rt,up,cross(rt,up))*Y;gl_Position=projectionMatrix*viewMatrix*vec4(iA.xyz+T*(position*iA.w),1.);}
//! fs
void main(){oCol=vec4(1);}

//! program crystal lit
//! world dry
//! define USE_C
//! variant USE_INSTANCING
//! vdecl
in vec4 iC;out vec4 vI;out vec3 vL;
//! vmain
vI=iC;vL=pos*iC.y;
//! decl
in vec4 vI;in vec3 vL;vec3 hueC(float q){vec3 a=vec3(.05,.56,.92),b=vec3(.12,.30,1.),c=vec3(.50,.16,1.),d=vec3(1.,.24,.46);float x=clamp(q,0.,.999)*3.;return x<1.?mix(a,b,x):x<2.?mix(b,c,x-1.):mix(c,d,x-2.);}
      /* the cave as a crystal sees it: other crystals, dark rock between them */
      vec3 cave(vec3 d,vec3 hc,float s){float a=vnoise(d.xy*2.6+d.z*1.9+s),b=vnoise(d.zy*6.1+d.x*4.+s*2.);float g=pow(a,3.)*2.4+pow(b,6.)*5.;return mix(hc,vec3(.75,.85,1.),.18+.4*pow(b,4.))*(.05+g);}
//! surf
vec3 V=normalize(uCam-vW),N=s.N;float d=length(uCam-vW),nv=sat(dot(N,V)),nr=smoothstep(260.,60.,d);vec3 hc=hueC(vI.x+(vC.g-.5)*.16);float y=vUv.y,sz=vI.y;
    vec3 Ng=normalize(N+(vec3(vnoise(vL.xy*.9+vL.z),vnoise(vL.yz*.9+7.),vnoise(vL.zx*.9+3.))-.5)*.10*nr),I=refract(-V,Ng,.65),Rr=reflect(-V,Ng);
    float v1=vnoise((vL+I*sz*.22).xy*1.3+vL.z),v2=vnoise((vL+I*sz*.5).zy*3.1+vL.x*2.),cr=smoothstep(.035,.0,abs(v1-.52))*.8+smoothstep(.03,.0,abs(v2-.47))*.5,mist=smoothstep(.40,.85,v1*.55+v2*.45);
    float edge=min(vUv.x,1.-vUv.x),ew=max(fwidth(vUv.x),1e-3),rim=smoothstep(.035+ew,.0,edge)*min(1.,.05/ew),fr=.04+.96*pow(1.-nv,5.),root=exp(-max(y,0.)*3.1);
    vec3 body=hc*(.045+.62*root*(.6+.6*vC.r))+cave(I,hc,vI.z*17.)*.55*mix(.35,1.,vC.r)+mix(hc,vec3(.8,.9,1.),.35)*(mist*.10+cr*.42*nr);
    /* clear at the heart, brighter towards the edges where one looks through more of it; sheets of old fractures cross it at a slant and catch the light one by one */
    float sheet=vL.y*.34+dot(vL.xz,vec2(.9,.5))*.55+v1*.8,id=floor(sheet),fs=fract(sheet),fw=fwidth(sheet),fk=smoothstep(.55,.15,fw)*nr,fl=smoothstep(.10+fw,.0,fs)*step(.45,hash12(vec2(id,vI.z*91.)))*(.35+.9*pow(sat(dot(Rr,normalize(vec3(hash12(vec2(id,2.))-.5,.6,hash12(vec2(id,5.))-.5)))),3.));body*=mix(1.30,.52,nv*nv);body+=mix(hc,vec3(.9,.95,1.),.5)*fl*fk*.55;
    s.albedo=hc*.04+.012;s.emissive=(body*(1.-fr)+cave(Rr,mix(hc,vec3(.8),.4),vI.z*5.+3.)*fr*1.5+mix(hc,vec3(1.),.45)*rim*.45)*mix(1.,.42,smoothstep(60.,380.,d))*.82;s.rough=.05;s.spec=vec3(.05);s.sky=.25;
