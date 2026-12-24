//! program deck lit
//! define ROAD
//! vdecl
in vec3 aT;out vec3 vT;in vec2 aSU;out vec4 vS;
//! vmain
vT=aT;vS=vec4(aSU,0,0);
//! decl
#include "trackmesh_pre"

#include "plates"
//! hook
vec3 gT,gR,gN;float gHW,gK,gS,gIn;vec3 gWall;
    // the barriers and their light lines, reflected analytically in the deck
    vec3 deckRefl(vec3 R,vec3 P,float r,vec3 c){float lat=dot(R,gR),up=max(dot(R,gN),.0005),sd=lat<0.?-1.:1.;
      if(gIn>.01){vec3 R0=R;R=normalize(mix(reflect(normalize(P-uCam),gN),R,.12));lat=dot(R,gR);r=max(r,.24);float rn=max(dot(R,gN),.01),q2=max(rn*rn+lat*lat,1e-4),tt=min(34.*rn/q2,420.),s1=gS+tt*dot(R,gT)-uTube.x-36.,w=.35+r*r*tt*.5+tt*.004,a=abs(mod(s1+48.,96.)-48.),b=abs(mod(s1+12.,24.)-12.);vec3 sea=P.y<-2.?seaGlow(R)*1.5:c;sea+=vec3(.34,.86,1.)*exp(-sq(a/w))*.42/(w+.25);c=mix(c,sea,gIn);R=R0;lat=dot(R,gR);}float t=(sd*gHW-vS.y)/(abs(lat)<1e-3?sd*1e-3:lat);if(t<0.||t>90.)return c;float h=t*up,w=r*r*t*.55+.03;
      float in1=smoothstep(1.15+w,1.15-w,h);vec3 wall=gWall*(.55+.45*smoothstep(0.,.9,h));c=mix(c,wall,in1);float g=exp(-sq((h-.80)/(w+.05)))*.05/(w+.05);return c+stripLight(gS+t*dot(R,gT),sd)*g*7.*exp(-t*.03);}
    #define REFLECT_HOOK(R,P,r,c) deckRefl(R,P,r,c)
//! surf
vec3 T=normalize(vT),N=s.N,Rt=normalize(cross(T,N));float S=vS.x,u=vS.y;vec4 tr=textureLod(tTrack,vec2(S/uLen,.5),0.);float hw=tr.a,k=tr.g*.01,ln=tr.r;s.sky=tr.b;
    float d=length(uCam-vW),px=max(fwidth(u),1e-4);
    // aggregate, at two unrelated scales so it never visibly repeats
    vec2 q=vec2(u,S)*.31,q2=mat2(.8,.6,-.6,.8)*vec2(u,S)*.083;vec3 a1=texture(tAsph,q).rgb,a2=texture(tAsph,q2).rgb;vec3 ag=mix(a1,a2,.35);float gr=dot(ag,vec3(.33));
    vec3 nm=texture(tAsphN,q).xyz*2.-1.;float rg=texture(tAsphR,q).r;
    float mac=fbm(vec2(u*.23,S*.035)),mac2=fbm(vec2(u*.9,S*.11)+20.);
    vec3 alb=ag*vec3(1.02,1.02,1.05)*(.60+.62*mac);float rough=mix(.44,.66,rg)+(.5-mac2)*.12;
    float groove=mix(.5+.5*sin(S*41.),.5,smoothstep(.08,.35,fwidth(S)*6.5));alb*=.93+.12*groove;float fS=fwidth(S)+uPace*.35*smoothstep(60.,6.,d),jt=rep(S,16.),seam=smoothstep(.06+fS*.5,.05-min(fS*.5,.045),abs(jt))*min(1.,.12/max(fS,.12)),lane=abs(abs(u)-hw*.42);
    // slab-to-slab tone shift
    float slab=hash12(vec2(floor(S/16.+.5),floor((u+hw*.42)/(hw*.84)+10.)));float nr=smoothstep(260.,40.,d);alb*=1.33+.22*(slab*2.-1.)*mix(.35,1.,nr);rough+=(slab-.5)*.10*nr;
    // the deck is laid in 16 m pours, light and dark by turns, with a dressed strip at each joint: this is what the eye counts at speed
    {float w=max(fS*.5,.04),par=smoothstep(-w,w,abs(rep(S+8.,32.))-8.);float cp=floor((S+8.)/16.),wt=hash12(vec2(cp,3.7));alb*=mix(1.,mix(.80,1.20,mix(par,wt,.45)),mix(.30,1.,nr));rough+=(par-.5)*-.05*nr;float dr=smoothstep(.34+fS*.5,.30-min(fS*.5,.29),abs(jt))*min(1.,.64/max(fS,.64));alb=mix(alb,vec3(.25,.25,.245)*(.8+.4*mac),dr*.85*(1.-smoothstep(3.,8.,fS))*mix(1.,.10,smoothstep(.15,.75,uPace)*smoothstep(90.,30.,d)));}
    // relaid patches with tar-sealed edges, sealed cracks wandering across the slabs
    {vec2 pc0=vec2(S/9.,(u+40.)/3.6),pi=floor(pc0),pf=fract(pc0);float ph=hash12(pi+3.1);if(ph>.91){vec2 b=vec2(.5)-abs(pf-.5);float ed=min(b.x*9.,b.y*3.6)-.12-.16*vnoise(vec2(S,u)*1.7)-.05*vnoise(vec2(S,u)*7.);float in0=smoothstep(0.,.05+px,ed);alb*=mix(1.,.80+.34*hash12(pi+9.),in0);rough+=in0*(hash12(pi+5.)-.4)*.22;alb*=1.-.34*smoothstep(.07+px,.02,abs(ed))*min(1.,.09/px);}
    float sl0=floor(S/48.),wob=vnoise(vec2(u*.16,sl0*7.))*3.4+vnoise(vec2(u*.9,sl0))*.55,ck=abs(mod(S,48.)-19.5-wob),reach=smoothstep(1.2,-1.2,(hash12(vec2(sl0,8.))<.5?u:-u)+hw*(.9*hash12(vec2(sl0,6.))-.35));/* it starts at an edge and dies out */float pS=fwidth(S);float cr=smoothstep(.075+pS*.8,.03,ck)*min(1.,.11/max(pS,.001))*step(.58,hash12(vec2(sl0,4.)))*reach;alb*=1.-.46*cr;}
    // rubbered-in racing line: darker, smoother
    float rl=exp(-sq((u-ln)/3.1))*(.55+.45*mac),rl2=exp(-sq((u-ln-1.25)/.55))+exp(-sq((u-ln+1.25)/.55));alb*=1.-.44*rl-.20*rl2*smoothstep(.30,.6,mac2);rough-=.15*rl;
    // skid-plate marks: thin dark streaks that follow the lane, denser where craft are thrown about
    {float dn=smoothstep(.0008,.005,abs(k));for(int i=0;i<3;i++){float fi=float(i),c0=ln+(hash12(vec2(floor(S/130.+fi*.37),fi+1.))-.5)*hw*1.5+(vnoise(vec2(S*.011+fi*17.,fi))-.5)*7.;float w0=.10+.10*hash12(vec2(fi,floor(S/130.)));float on=smoothstep(.45,.62,vnoise(vec2(S*.021+fi*31.,2.)))*(.35+.65*dn);float m2=smoothstep(w0+px,w0*.4,abs(u-c0))+smoothstep(w0+px,w0*.4,abs(u-c0-2.5));alb*=1.-.50*on*sat(m2)*(.6+.4*mac2);rough-=.10*on*sat(m2);}}
    float scuff=smoothstep(.66,.80,fbm(vec2(u*1.7,S*.021)+9.))*smoothstep(.1,.6,abs(k)*160.);alb*=1.-.35*scuff;
    // salt spray
    float low=smoothstep(34.,18.,vW.y);float wet=smoothstep(.52,.86,fbm(vec2(u*.16,S*.013)+3.)*.72+.28*fbm(vec2(u*.9,S*.10)+7.)+.10*low)*(.16+.66*low)*(1.-.6*rl);wet=max(wet,(.50+.16*fbm(vec2(u*.05,S*.010)+11.))*smoothstep(-1.,-9.,vW.y));
    {float w0=vnoise(vec2(u*.45,S*.05))*.5+vnoise(vec2(u*1.3,S*.22)+5.)*.5,k=max(smoothstep(34.,2.,uSea.x-S+6.*w0)*smoothstep(uSea.x+45.,uSea.x+5.,S),smoothstep(210.,10.,S-uSea.y)*step(uSea.y-90.,S));wet=max(wet,k*(.55+.5*smoothstep(.25,.6,w0)));}/* the sea has just been over it, or is about to be */
    s.metal=0.;float paint=0.;vec3 pc=vec3(.80);
    // paint: edge line, corner kerb blocks, centre ticks
    float e=hw-abs(u);paint=max(paint,bar(e,1.35,.11));
    float cor=smoothstep(.0014,.0024,abs(k));float kb=step(e,1.0)*cor;float bw=fwidth(S/7.)+uPace*.07,bt=abs(fract(S/7.+.25)-.5)*2.;float blk=mix(smoothstep(.5-bw,.5+bw,bt),.5,smoothstep(.30,.75,bw)*.8);/* exposure-long blur along the lane: hard blocks would strobe at this speed */if(kb>0.){paint=max(paint,kb);pc=mix(vec3(.80,.79,.76),vec3(.78,.13,.035),blk);}
    float cent=bar(u,0.,.07)*step(fract(S/16.),.42)*(1.-cor);paint=max(paint,cent*.9);
    // start line and grid
    float gs=mod(uStart-S+uLen,uLen);float sl=S-uStart;if(abs(sl)<1.8&&abs(u)<hw-1.2){vec2 c=floor(vec2(sl+1.8,u+40.)/1.2);paint=1.;pc=mod(c.x+c.y,2.)<.5?vec3(.82):vec3(.02);}
    float gx=gs-10.;float gi=floor(gx/11.);float gq=mod(gi,4.),gy=gq<.5?-7.5:gq<1.5?2.5:gq<2.5?-2.5:7.5;if(gi>=0.&&gi<12.){vec2 b=vec2(gx-gi*11.,u-gy);float box=bar(b.x,2.9,.09)*step(abs(b.y),2.1)+bar(abs(b.y),2.05,.09)*step(2.9,b.x)*step(b.x,5.2);paint=max(paint,sat(box));}
    float wear=smoothstep(.20,.52,gr*.9+mac2*.55-.22*rl);paint*=mix(.45,1.,wear)*(.80+.2*mac);alb=mix(alb,pc*(.82+.18*gr*2.),paint);rough=mix(rough,.42,paint);
    // induction rails: recessed brushed strips either side of centre
    float rail=smoothstep(.21+px*.5,.21-px*.5,lane),lip=smoothstep(.29+px,.24,lane)*(1.-rail);if(rail+lip>0.){float br=vnoise(vec2(u*160.,S*1.2));vec3 mc=vec3(.52,.51,.49)*(.75+.35*br*exp(-d*.03));float jn=bar(rep(S,8.),0.,.03);alb=mix(alb*(1.-.75*lip),mc*(1.-.8*jn),rail);s.metal=rail*mix(.25,mix(.95,.40,uOrb.w),smoothstep(.05,.6,s.sky));rough=mix(rough,.30+.12*mac2,rail);/* under rock there is nothing bright to mirror, so the brushed face has to carry its own tone */wet*=1.-rail*.6;}
    alb*=1.-.75*seam;float comb=smoothstep(.26+fS*.6,.26-min(fS*.6,.2),abs(rep(S,96.)))*min(1.,.5/max(fS,.5));if(comb>0.){vec3 a0=alb;float r0=rough;float tf=abs(fract(u*3.2+step(0.,rep(S,96.))*.5)-.5)*2.,tw=min(px*6.4,1.),tooth=mix(smoothstep(.5-tw,.5+tw,tf),.5,smoothstep(.25,.7,tw));
    #ifdef DRY
    tooth=.5;/* packed with sand */
    #endif
    alb=mix(vec3(.085),vec3(.03),tooth*.7);alb=mix(a0,alb,comb);s.metal=.12*comb;rough=mix(r0,.66,comb);}
    // boost pads and charge strips
    vec3 em=vec3(0);{Plate p=plates(S,u,vW,px,d);if(p.on>0.){alb=mix(alb,p.alb,p.on);rough=mix(rough,p.rough,p.on);s.metal=mix(s.metal,p.metal,p.on);paint*=1.-p.on;wet*=1.-p.on;}em=p.em;}
    #ifdef DRY
    // no water here, but sand. It lies in banks against the rails, each with a crisp front, thin ripples on its back and a slope that the light can catch; the rest of the road the craft keep swept, but for a little dust in the grain
    {vec4 am=amb(S,3.);gAmb=amb(S,0.).rgb;gWall0=(amb(S,1.).rgb+amb(S,2.).rgb)*.5;wet=0.;alb*=mix(vec3(.80,.97,1.17),vec3(1),paint);
      float sd0=step(0.,u)*31.,n1=vnoise(vec2(S*.019+sd0,3.)),n2=vnoise(vec2(S*.083+sd0,9.)),n4=vnoise(vec2(S*.41+sd0,1.)),dw=am.b*(.35+8.5*n1*n1*smoothstep(.25,.75,n1+.3*(n2-.5))+1.7*n2)+.18*n4-.20,ed=dw-e+.14*(vnoise(vec2(S*1.7,u*1.1))-.5),bank=smoothstep(-.08-px,.10+px,ed),th=sat(ed/max(dw,.6));
      /* in the storm the sand runs low over the road in snakes, as snow does */float snake=0.;if(uDust.w>1e-5){vec2 g=vW.xz+vec2(46.,-9.)*uTime;float b0=g.y+3.*vnoise(g*vec2(.031,.05));vec2 gq=vec2(g.x*.022,b0*.40);float fw=fwidth(b0)*.40;snake=smoothstep(.50,.86,mix(.45,vnoise(gq)*.62+vnoise(gq*vec2(2.3,2.7)+5.)*.38,smoothstep(.9,.25,fw)))*sat(uDust.w*900.)*.62;}
      float fine=mix(.5,vnoise(vec2(u*2.1+1.7*vnoise(vec2(S*.27,u*.4)),S*.31-u*.23)),smoothstep(.45,.12,px*2.1)),line=1.-.85*exp(-sq((u-ln)/4.6)),uw=u+2.6*vnoise(vec2(S*.045,7.))+1.1*vnoise(vec2(S*.21,u*.35)),veil1=smoothstep(.42,.80,vnoise(vec2(uw*.42,S*.052+u*.06))*.6+mix(.5,vnoise(vec2(uw*1.5+S*.05,S*.21-u*.17+3.)),smoothstep(.55,.15,px*1.5))*.4),film=am.b*(.035+.34*veil1*line)*(.45+.75*mac)*(.55+.9*gr)+snake,q=sat(max(film,bank*(.90+.10*fine)));
      vec3 sd=mix(vec3(.50,.265,.145),vec3(.60,.37,.23),vnoise(vec2(S*.013,u*.05)))*(.82+.36*gr*2.);
      float rq=(u*.55+S*1.0+2.6*vnoise(vec2(u*.35,S*.22))+.9*vnoise(vec2(u*1.1+7.,S*.71)))*(7.3+1.6*vnoise(vec2(u*.08,S*.05))),rp=sin(rq)*smoothstep(.22,.62,vnoise(vec2(u*.62+3.,S*.37)));float rf=smoothstep(.34,.10,fwidth(rq)*.159)*bank*smoothstep(.08,.4,th);sd*=1.+.08*rp*rf;alb*=1.-.38*am.b*smoothstep(-.55,-.02,ed)*(1.-bank);alb=mix(alb,sd,q*(1.-.35*rail));rough=mix(rough,.92,q);s.metal*=1.-q;paint*=1.-q;nm.xy*=1.-.6*q;nm.x-=sign(u)*bank*(.62*exp(-th*3.2)-.10);nm.y+=.13*cos(rq)*smoothstep(.22,.62,vnoise(vec2(u*.62+3.,S*.37)))*rf;em*=1.-.75*bank*q;
      float sn=snakes(vW.xz)*sat(am.b*1.5)*smoothstep(260.,60.,d)*step(.02,am.g);alb=mix(alb,vec3(.66,.40,.245),sn*.72);rough=mix(rough,.95,sn);em*=1.-.5*sn;}
    #else
    alb*=mix(vec3(.86,1.,1.20),vec3(1),paint);/* where the low sun stands square on the road its gold would turn the asphalt to sand: there the stone is darker and bluer, so that it still looks like the same road */float sq0=smoothstep(.12,.72,dot(N,uSunDir)),sqF=(1.-sq0)*smoothstep(uSea2.x-2600.,uSea2.x-1500.,S)*smoothstep(uSea2.x+60.,uSea2.x+20.,S);alb*=mix(vec3(1),mix(vec3(.60,.72,1.04),vec3(.78,.88,1.10),paint),sqF);s.spec*=mix(vec3(1),vec3(.30,.38,.55),sqF);wet*=1.-.7*sqF;alb*=mix(vec3(1),mix(vec3(.28,.345,.54),vec3(.52,.62,.88),paint),sq0);s.spec*=mix(vec3(1),vec3(.23,.31,.55),sq0);wet*=1.-paint*.25;alb*=1.-.45*wet;rough=mix(rough,mix(.13,.27,mac2),wet);/* the drowned road is lit by what comes down through the waves, never by a clean reflection of the sun */{float dr=smoothstep(.6,-.8,vW.y)*step(uSea2.x-20.,S)*step(S,uSea2.y+20.);rough=mix(rough,.46,dr);s.spec*=mix(vec3(1),vec3(.30,.62,.68),dr);alb*=mix(vec3(1),vec3(.62,1.05,1.30),dr);}
    #endif
    vec3 Nn=normalize(N+(Rt*nm.x+T*nm.y)*.55*(1.-wet*.92)*(1.-rail)*(1.-.5*paint)*exp(-d*.02));s.N=Nn;
    // contact occlusion under each craft; thruster light on the deck
    float occ=1.;vec3 gl=vec3(0);for(int i=0;i<8;i++){vec3 b=vW-uBlob[i].xyz;float r2=dot(b,b);if(r2<400.){float ax=dot(b,T),ay=dot(b,Rt);occ*=1.-.86*uBlob[i].w*exp(-sq(sq(ax/3.15))-sq(sq(ay/1.85)));float bx=ax+3.4;gl+=mix(uGlow[i].rgb,vec3(dot(uGlow[i].rgb,vec3(.33))),.25)*uGlow[i].a*.62/(1.+bx*bx*(bx>0.?1.5:.22)+ay*ay*1.9);}}
    {float fo=washed(S,vW);if(fo>0.){alb=mix(alb,vec3(.74,.80,.80),fo);rough=mix(rough,.75,fo);s.metal*=1.-fo;/* from below the churned water glows with the daylight behind it */em+=vec3(.42,.78,.74)*fo*uDive*smoothstep(1.,-.5,vW.y)*(.25+1.1*smoothstep(.3,.7,vnoise(vec2(u*.55,uTime*.8))))*mix(1.,.55,smoothstep(60.,220.,d));}}
    alb*=mix(.45,1.,occ);float wallAO=1.-.45*exp(-max(e,0.)*1.1);s.ao=occ*wallAO;s.extra=gl;
    // light spilled by the barrier lines and tunnel rings
    s.extra+=mix(LITE_R*step(0.,u)+LITE_L*step(u,0.),vec3(.8,.78,.82),halo(S))*.30/(1.+e*e*1.6);
    if(S>uTunnel.x-60.&&S<uTunnel.y+60.){float in1=smoothstep(uTunnel.x-10.,uTunnel.x+40.,S)*smoothstep(uTunnel.y+10.,uTunnel.y-40.,S);float x=rep(S-uTunnel.x,24.);s.extra+=vec3(1.,.80,.56)*in1*(.36+.24/(1.+x*x*.05));/* rings overlap: at speed deep pools would strobe the whole road */}
    {float in2=smoothstep(.6,1.,smoothstep(uTube.x,uTube.y,S)*smoothstep(uTube.w,uTube.z,S));if(in2>0.){float x=rep(S-uTube.x-36.,96.);s.extra+=vec3(.62,.90,1.)*in2*(.10+.24/(1.+x*x*.006));}
    // under the sea the daylight comes down through the waves: a web of bright threads that wanders over the asphalt and never holds still
    float wt=smoothstep(-1.,-5.,vW.y);if(wt>0.){vec2 q=vec2(S,u)*.17;q+=(vec2(vnoise(q*.8+uTime*.35),vnoise(q*.8+17.-uTime*.31))-.5)*1.7;float px2=max(fwidth(q.x),fwidth(q.y)),a=abs(2.*vnoise(q*1.5+uTime*.45)-1.),b=abs(2.*vnoise(mat2(.80,.60,-.60,.80)*q*2.1-uTime*.38)-1.),w=.055+px2*1.3,l1=w/(a+w),l2=w/(b+w);float web=(l1*l1+l2*l2*.8+2.6*l1*l2)*.62;web=mix(web,.34,smoothstep(.16,.55,px2));s.extra+=vec3(.50,1.,.98)*wt*web*(.70+.8*vnoise(q*.23-uTime*.1))*1.15*exp(vW.y*.010);s.rough=min(s.rough,.42);}
    // floodlights on the hub of the Halo shine straight down onto the road all the way round. The shoulders are inlaid with black saltglass, broken and mended with light:
    // it lies nearly dark until a craft comes by, then the cracks fire under it, shard by shard, and cool behind it
    float lp=smoothstep(uLoop.x+60.,uLoop.x+150.,S)*smoothstep(uLoop.y-60.,uLoop.y-150.,S);s.extra+=vec3(1.,.90,.74)*lp*(.36+.14*cos(u/hw*3.));float ho=halo(S);if(ho>0.){float bw=5.4,on=smoothstep(bw+.06,bw-.06,e)*ho;if(on>0.){vec2 q=vec2(S/3.3,(u<0.?e:-e)/1.75+(u<0.?0.:40.));vec2 c=shards(q);/* every shard lies a little crooked, so each catches a different piece of the sky */vec2 tl=vec2(hash12(vec2(c.y*913.,3.)),hash12(vec2(c.y*571.,8.)))-.5;s.N=normalize(mix(s.N,normalize(N+(Rt*tl.x+T*tl.y)*.34),on*smoothstep(3.,.8,max(fS*.55,fwidth(u)))));float m=c.x*2.2,px=max(fS*.55,fwidth(u)),w=max(.030,px*.8),cr=smoothstep(w,w*.25,m)*min(1.,.045/w),gw=woken(S,vW),rim=smoothstep(.10+px,.04,abs(e-bw+.22))*min(1.,.08/max(px,.08)),frame=smoothstep(.17+px,.12,abs(e-bw))*min(1.,.15/max(px,.15)),far=smoothstep(.5,3.,px);
        cr=mix(cr,.06,far);vec3 pc=nacre(S*.021+c.y*.35+u*.05-uTime*.08);float run=.35+.65*pow(.5+.5*sin(S*.09-uTime*3.1+c.y*2.),4.);
        alb=mix(alb,vec3(.006,.007,.010)+.012*c.y,on);rough=mix(rough,.07+.05*c.y,on);em=mix(em,vec3(0.),on*.8);/* light wells up inside the glass, more in some shards than others, and seeps out of the cracks */em+=pc*on*(cr*(.34*run+1.5*gw)+rim*(.20+.25*gw)+exp(-m*3.6)*(.05*run+gw*.10)+(.03+gw*.60)*sq(smoothstep(.30,1.,c.y))*(.45+.55*vnoise(q*3.1+c.y*20.)))*(1.-frame);/* set in the asphalt behind a steel edge */alb=mix(alb,vec3(.50,.50,.49)*(1.-.7*bar(rep(S,6.),0.,.03)),frame);rough=mix(rough,.34,frame);s.metal=max(s.metal,.8*frame);}}}
    #ifdef DRY
    // where the road breaks off its edge is painted, and lit
    {float lp=1e9;for(int i=0;i<3;i++){float a=uGaps[i].x-S,b=S-uGaps[i].y;if(a>-1.)lp=min(lp,abs(a));if(b>-1.)lp=min(lp,abs(b)*1.6);}if(lp<60.){float f=max(fwidth(S),fwidth(u))+.02,st=smoothstep(-f,f,abs(rep((S*.8+(u<0.?-u:u))*.5,2.4))-.6),in1=smoothstep(9.+f,9.-f,lp);alb=mix(alb,mix(vec3(.030),vec3(.78,.42,.05),st),in1*.88*(1.-rail));em+=vec3(1.,.42,.06)*(smoothstep(.55+f,.35,lp)*5.+in1*st*.22)*min(1.,.5/f);}}
    // bars of daylight in the canyon land on the road
    if(S>uPoolS.x&&S<uPoolS.y){float pl=0.;for(int i=0;i<20;i++){vec3 q=vW-uPool[i].xyz;float r=dot(q,q)/sq(uPool[i].w);pl+=r<9.?smoothstep(1.25,.55,r)+.07*smoothstep(9.,1.,r):0.;}s.extra+=uSunE*vec3(1.,.88,.72)*min(pl,1.2)*.62;}
    // the cave drips: its floor is dark and wet, with a bloom of pale mineral where it has dried, and the crystals stand on their heads in it
    {float cv=smoothstep(uCaveS.x,uCaveS.x+80.,S)*smoothstep(uCaveS.y,uCaveS.y-80.,S);if(cv>0.){float bl=smoothstep(.42,.66,fbm(vec2(u*.13+3.,S*.030)))*(1.-paint);alb=mix(alb,vec3(.20,.185,.215)*(.8+.4*mac),cv*(.25+.55*bl)*(1.-rail));rough=mix(rough,mix(.16,.55,bl),cv*(1.-paint*.5));vec3 V=normalize(uCam-vW),Nr=normalize(N+(Rt*nm.x+T*nm.y)*mix(.05,.20,bl)+(vec3(vnoise(vec2(S*.4,u*.5)),vnoise(vec2(S*.4+9.,u*.5)),vnoise(vec2(S*.4,u*.5+5.)))-.5)*.035);
      em+=beams(vW,reflect(-V,Nr),mix(.045,.20,bl))*(.05+.95*pow(1.-sat(dot(Nr,V)),4.))*cv*mix(1.7,.6,bl)*occ;}}
    #endif
    /* up there the only soft light comes from the Earth itself, and it finds its way under everything */s.extra+=vec3(.30,.38,.50)*uOrb.y*.55;s.albedo=alb;s.rough=clamp(rough,.06,1.);s.emissive=em*mix(.3,1.,occ);gS=S;gIn=smoothstep(.55,1.,smoothstep(uTube.x,uTube.y,S)*smoothstep(uTube.w,uTube.z,S));gT=T;gR=Rt;gN=N;gHW=hw;gK=k;
    #ifdef DRY
    gWall=vec3(.42,.43,.45)*(amb(S,u>0.?2.:1.).rgb+.01)+vec3(.015);
    #else
    gWall=vec3(.42,.43,.45)*(irradiance(-Rt*sign(u))*s.sky*.8+.02)+vec3(.02);
    #endif

//! program shell lit
//! state cull=none
//! vdecl
in vec3 aT;out vec3 vT;in vec4 aSU;out vec4 vS;
//! vmain
vT=aT;vS=aSU;
//! decl
#include "trackmesh_pre"
//! surf
float S=vS.x,v=vS.y,sd=vS.z;vec4 tr=textureLod(tTrack,vec2(S/uLen,.5),0.);float k=tr.g*.01;s.sky=tr.b;float inner=step(v,1.05)*step(.28,v)*step(.5,abs(sd)),d=length(uCam-vW);
    float mac=fbm(vec2(S*.07,v*.8+sd*9.)),grime=fbm(vec2(S*1.3,v*.35+sd*5.));
    // hull: porcelain lacquer over composite, panelled every 6 m
    vec3 alb=mix(vec3(.70,.70,.68),vec3(.60,.61,.61),mac)*mix(1.,.62,uOrb.w);float pan=hash12(vec2(floor(S/6.),floor(sd*3.+v/1.4)));alb*=.93+.10*pan;s.rough=.30+.15*mac;s.coat=.7;s.coatRough=.10+.08*grime;
    float jx=bar(rep(S,6.),0.,.014),jy=bar(v,2.35,.012)+bar(v,4.6,.012);float J=sat(jx+jy*step(.5,abs(sd)));alb*=1.-.82*J;s.coat*=1.-J;
    if(abs(sd)<.985){/* the soffit: cast ribs every twelve metres with stringers between them, a tray of cables down the middle, a small lamp at every other rib */float w=fwidth(S),rb=abs(rep(S,12.)),rib=smoothstep(.42+w*.6,.34-min(w*.6,.3),rb)*min(1.,.76/max(w*2.,.76)),lip=smoothstep(1.7+w,.42,rb)*(1.-rib)*smoothstep(9.,2.,w),q=abs(v-12.75),str=max(bar(abs(sd),.36,.012),bar(abs(sd),.70,.012));str=max(str,step(abs(sd),.004)*max(bar(v,11.52,.05),bar(v,13.98,.05)));
      float cell=hash12(vec2(floor(S/12.),floor(abs(sd)*2.9+.01)+step(0.,sd)*7.+floor(v*.8)));alb=vec3(.40,.405,.41)*(.80+.3*mac)*(.88+.22*cell);alb*=mix(1.,.62+.5*vnoise(vec2(S*1.7,v*.6+sd*4.)),.5*smoothstep(4.5,.4,rb));alb=mix(alb,vec3(.52,.52,.51)*(.85+.2*mac),rib);alb*=1.-.55*lip;alb*=1.-.55*str;
      if(abs(sd)<.004){float tr0=smoothstep(.62,.58,q)*(1.-rib*.4);alb=mix(alb,vec3(.085,.09,.10)*(1.+.8*smoothstep(.3,.5,abs(fract(q*6.)-.5))),tr0*.9);alb=mix(alb,vec3(.36),tr0*bar(rep(S,3.),0.,.06));float lm=smoothstep(.55+w,.45,abs(rep(S+6.,24.)))*smoothstep(.17,.12,abs(q-.80))*min(1.,1./max(w*2.,1.));s.emissive+=vec3(1.,.86,.62)*lm*2.6;}
      s.coat=0.;s.rough=.62;s.ao*=1.-.35*lip;J*=0.;}
    if(v<.30&&abs(sd)>.5){alb=vec3(.055);s.coat=0.;s.rough=.55;}
    if(inner>.5){float y=(v-.28)/.77;float bay=S/48.;vec2 uvb=vec2(sd>0.?1.-fract(bay):fract(bay),.83-y);/* the names stand clear below the light line */float idx=mod(floor(bay)*5.+(sd>0.?3.:0.),8.);
      // printed panels
      vec4 b=textureGrad(tBanner,vec2(uvb.x,(idx+clamp(uvb.y,.02,.98))/8.),dFdx(vec2(S/48.,(v/.77)/8.))*vec2(1,1),dFdy(vec2(S/48.,(v/.77)/8.)));alb=b.rgb*.86;
      float cor=smoothstep(.0021,.0030,abs(k));float outside=step(0.,k*sd);if(cor*outside>.5){float cq=S*.36-abs(y-.42)*1.1,cw=fwidth(cq)+uPace*.13*smoothstep(90.,20.,d),ct=abs(fract(cq)-.5)*2.;float cc=mix(smoothstep(.5-cw,.5+cw,ct),.5,smoothstep(.30,.8,cw));alb=mix(vec3(.030,.032,.038),vec3(.93,.70,.07),cc);}
      float led=bar(v,.80,.030);vec3 lc=stripLight(S,sd);led*=1.-smoothstep(.80,.97,smoothstep(uTube.x,uTube.y,S)*smoothstep(uTube.w,uTube.z,S));float seg=1.-bar(rep(S,3.),0.,.03);s.emissive+=lc*led*seg*11.;alb*=1.-.8*smoothstep(.075,.05,abs(v-.80))*(1.-led);
      // scrape marks along the face, heavier outside corners
      float sc=smoothstep(.62,.72,fbm(vec2(S*.32,v*16.+sd*3.)))*(.25+.75*cor);alb=mix(alb,vec3(.12),sc*.7);s.coat*=1.-sc;s.coat*=.8;s.ao=mix(.55,1.,smoothstep(.2,.8,v));}
    // weather: rain-streaks down the outer hull, salt bloom low down
    float ou=step(1.5,v)*step(.5,abs(sd));float st=smoothstep(.55,.85,vnoise(vec2(S*3.1,v*.18+sd)))*grime;alb*=1.-ou*st*.55*smoothstep(1.5,3.5,v);s.rough+=ou*st*.25;s.ao*=mix(1.,.55,smoothstep(4.2,6.5,v)*ou);
    if(S>uTunnel.x-60.&&S<uTunnel.y+60.){float in1=smoothstep(uTunnel.x-10.,uTunnel.x+40.,S)*smoothstep(uTunnel.y+10.,uTunnel.y-40.,S);float x=rep(S-uTunnel.x,24.);s.extra+=vec3(1.,.80,.56)*in1*(.32+.22/(1.+x*x*.05));}
    #ifdef DRY
    {vec4 am=amb(S,3.);bool out1=v>1.05||abs(sd)<.5;vec3 A=amb(S,(sd>0.)==out1?1.:2.).rgb;gAmb=mix(A,amb(S,0.).rgb,sat(s.N.y)*(out1?.7:1.));if(abs(sd)<.985)gAmb=mix(gWall0,(amb(S,1.).rgb+amb(S,2.).rgb)*.42,1.);gWall0=A;
      // ground glass-dull by blown sand, stained by it, and drifts of it along the foot of the rail
      float dst=smoothstep(.35,.8,grime*.5+mac*.6)*(.35+.65*am.b);alb=mix(alb,vec3(.44,.235,.135)*(.8+.4*mac),dst*.62*(inner>.5?.55:1.));s.coat*=1.-.8*dst;s.coatRough=mix(s.coatRough,.35,dst);float ft=smoothstep(.55*am.b*(.5+vnoise(vec2(S*.09,sd))),.0,v-.28)*inner;alb=mix(alb,vec3(.52,.27,.145),ft*am.b);s.emissive*=1.-ft*am.b;}
    #endif
    float fo=washed(S,vW);if(fo>0.){alb=mix(alb,vec3(.74,.80,.80),fo);s.coat*=1.-fo;s.rough=mix(s.rough,.75,fo);s.emissive*=1.-.7*fo;s.emissive+=vec3(.42,.78,.74)*fo*uDive*smoothstep(1.,-.5,vW.y);}
    s.albedo=alb;

//! program plate_depth scene
//! state cull=none color_write=0 offset=1,4
//! vs
in vec2 aSU;out vec2 vS;void main(){vS=aSU;gl_Position=projectionMatrix*viewMatrix*vec4(position,1);}
//! fs
in vec2 vS;uniform vec4 uPads[32],uCharge[8],uTube;uniform int uPadN,uChargeN;
void main(){float S=vS.x,u=vS.y,on=0.;
  for(int i=0;i<uPadN;i++){vec4 q=uPads[i];if(q.x>uTube.x&&q.x<uTube.w)on+=step(abs(S-q.x),7.)*step(abs(u-q.y),4.4);}
  for(int i=0;i<uChargeN;i++){vec4 c=uCharge[i];if(c.x>uTube.x&&c.y<uTube.w)on+=step(c.x,S)*step(S,c.y)*step(c.z,u)*step(u,c.w);}
  if(on<.5)discard;oCol=vec4(0);}

//! program glass_tube scene
//! world wet
//! state cull=none transparent blend=one,one_minus_src_alpha,zero,one depth_write=0
//! vs
in vec3 aT;in vec2 aSU;out vec3 vW,vN,vT;out vec4 vS;void main(){vW=position;vN=normal;vT=aT;vS=vec4(aSU,0,0);gl_Position=projectionMatrix*viewMatrix*vec4(position,1);}
//! pre
in vec3 vW,vN;
#include "trackmesh_pre"

#include "plates"
//! fs
void main(){if(vW.y<uClipY)discard;float S=vS.x,u=vS.y;vec3 T=normalize(vT),N=normalize(vN),V=uCam-vW;float d=length(V);V/=d;bool outer=dot(N,V)<0.;vec3 Nf=outer?-N:N,Rt=normalize(cross(T,N));float px=max(fwidth(u),1e-4),fS=fwidth(S)+uPace*.5*smoothstep(80.,8.,d),pv=textureLod(tTrack,vec2(S/uLen,.5),0.).a,e=abs(u)-pv,nv=sat(dot(Nf,V));vec3 wt=sub(vW);
      bool deep=vW.y<0.;vec3 R=reflect(-V,Nf);float F=.045+.955*pow(1.-nv,5.);
      // sheen: outside it mirrors the sky; inside, the lit road and the far wall, dimly
      vec3 env=deep?seaGlow(R)*.8:envSample(R,.06);float up=dot(R,Rt)*-sign(u);env+=(vec3(.10,.72,1.)*exp(-sq((up-.55)*5.))*step(u,0.)+vec3(1.,.42,.08)*exp(-sq((up-.55)*5.))*step(0.,u))*.05;
      vec3 c=env*F;float a=F*.85+.035+.10*pow(1.-nv,2.);c+=(deep?vec3(.004,.022,.024):vec3(.02,.03,.03))*irradiance(Nf)*wt*(1.-nv);
      // film of salt and handling marks catches the light at a slant
      float grime=fbm(vec2(u*.35,S*.05))*.6+fbm(vec2(u*1.7,S*.31)+4.)*.4,film=smoothstep(.42,.85,grime)*(.05+.10*(1.-nv));c+=film*irradiance(N)*wt*.35;a+=film*.6;
      // structure in the glass: panel joints with dark gaskets every 8 m and every sixth of the way round
      float jS=smoothstep(.10+fS*.6,.06,abs(rep(S,8.)))*min(1.,.16/max(fS,.16)),jU=smoothstep(.09+px,.05,abs(rep(abs(u)-pv,6.4)))*min(1.,.14/max(px,.14));float J=max(jS*.75,jU)*step(.4,e);
      // ceramic frit: dots that thin out away from the asphalt
      float fr=smoothstep(2.2,0.,e),dt=length(fract(vec2(S,u)*3.2)-.5),lod=smoothstep(.2,.6,max(fwidth(S),px)*3.2);float frit=mix(step(dt,.62*fr),fr*fr*.9,lod)*step(0.,e);
      float solid=max(J,frit);vec3 alb=vec3(.030,.034,.038),em=vec3(0);float rough=.45,metal=0.;
      // guide lines: long dashes of light laid in the glass, brighter towards the driver's side of the tube, and running arrows on the crown
      float shut=smoothstep(uTube.x,uTube.y,S)*smoothstep(uTube.w,uTube.z,S),lw=.10+.4*px,ld=smoothstep(.5+fS/24.,.5-fS/24.,abs(fract(S/24.)-.5)*2.)*.75+.25;float ln=smoothstep(lw+px,lw,abs(abs(u)-26.7))*min(1.,.16/max(px,.12));ln*=ld*smoothstep(.45,1.,shut);em+=vec3(.30,.75,1.)*ln*.62;solid=max(solid,ln*.55);
      em+=vec3(1)*(u<0.?vec3(.10,.72,1.):vec3(1.,.42,.08))*bar(e,.32,.07)*(3.2+1.4*sin(S*.05-uTime*9.));
      {float wl=vW.y+.35*(vnoise(vec2(S*.35,uTime*.9))-.5)+.18*(vnoise(vec2(S*1.7+u*1.1,uTime*1.7))-.5),fo=exp(-sq(wl/.38))*(.55+.9*vnoise(vec2(S,u)*2.6+uTime*.5))+exp(-max(-wl,0.)*.9)*step(wl,0.)*.45*smoothstep(.45,.8,vnoise(vec2(S,u)*1.4-uTime*.35));fo=sat(fo)*step(.4,e);alb=mix(alb,vec3(.80,.84,.85),fo);solid=max(solid,fo*.9);em+=vec3(.10,.42,.46)*exp(-max(-wl,0.)*.35)*step(wl,0.)*.35*step(.4,e);}
      Plate p=plates(S,u,vW,px,d);if(p.on>0.){alb=mix(alb,p.alb,p.on);rough=mix(rough,p.rough,p.on);metal=p.metal;solid=max(solid,p.on);em*=1.-p.on;}
      // each craft still throws its glow on the glass, and dulls what is under it
      float occ=1.;vec3 gl=vec3(0);for(int i=0;i<8;i++){vec3 b=vW-uBlob[i].xyz;float r2=dot(b,b);if(r2<400.){float ax=dot(b,T),ay=dot(b,Rt);occ*=1.-mix(.45,.86,p.on)*uBlob[i].w*exp(-sq(sq(ax/3.15))-sq(sq(ay/1.85)));float bx=ax+3.4;gl+=mix(uGlow[i].rgb,vec3(dot(uGlow[i].rgb,vec3(.33))),.25)*uGlow[i].a/(1.+bx*bx*(bx>0.?1.5:.22)+ay*ay*1.9);}}em+=gl*.035*(1.-p.on)+p.em*mix(.3,1.,occ);alb*=mix(1.,mix(.45,1.,occ),p.on); // a plate on the glass is lit by the same rules as one on the road, or the joint shows
      Surf s=newSurf(Nf);s.albedo=alb;s.rough=rough;s.metal=metal;s.shadow=deep?1.:.6;s.extra=gl*.62*p.on+vec3(.62,.90,1.)*p.on*.2*smoothstep(.6,1.,shut);s.ao=mix(1.,occ,p.on);vec3 lit=shade(s,vW);a=max(a,1.-occ);c=mix(c,lit,sat(solid))+em;a=mix(a,1.,sat(solid));if(outer)c*=.8;
      float aw=sat(a);c=applyFog(c/max(aw,.02),vW)*max(aw,.02);oCol=vec4(min(c,vec3(60.)),aw);}

//! program pipe lit
//! world dry
//! state cull=none
//! vdecl
in vec3 aT;out vec3 vT;in vec2 aSU;out vec4 vS;
//! vmain
vT=aT;vS=vec4(aSU,0,0);
//! decl
#include "trackmesh_pre"

#include "plates"
//! surf
float S=vS.x,u=vS.y,au=abs(u);vec3 T=normalize(vT),N=s.N,Rt=normalize(cross(T,N));vec4 tr=textureLod(tTrack,vec2(S/uLen,.5),0.);float pv=tr.a,e=au-pv,d=length(uCam-vW),px=max(fwidth(u),1e-4),fS=fwidth(S);s.sky=.9;
      // rings of plate, four to a turn, laid like brickwork: lapped, welded, and riveted along every lap
      float ring=S/9.,ri=floor(ring),rs=rep(S-4.5,9.),cu=u/12.566+.5*mod(ri,2.),ci=floor(cu),cs=(fract(cu+.5)-.5)*12.566;float id=hash12(vec2(ri,ci+3.)),id2=hash12(vec2(ri+9.,ci));float lapS=smoothstep(.34+fS,.30,abs(rs))*min(1.,.6/max(fS,.6)),lapC=smoothstep(.30+px,.26,abs(cs))*min(1.,.5/max(px,.5));
      float mac=fbm(vec2(S*.09,u*.13)),fine=fbm(vec2(S*1.1,u*1.7)),runs=fbm(vec2(S*1.9,u*.12)+7.);
      vec3 rust=mix(vec3(.205,.078,.034),vec3(.36,.155,.062),fine),paintC=mix(vec3(.40,.44,.40),vec3(.46,.47,.42),id)*(.86+.2*mac);float dn=sat(-N.y);
      // what is left of the paint: most on the flanks, least on the back where sand has scoured it and along the laps where the water sat
      float wear=smoothstep(.40,.60,mac*.55+fine*.35+(id-.5)*.22+.10*N.y+.20*max(lapS,lapC)+.18*smoothstep(.5,.8,runs)*(1.-abs(N.y)));vec3 alb=mix(paintC,rust,wear);float rough=mix(.42,.80,wear);s.metal=mix(.0,.25,wear);
      float bare=smoothstep(.60,.80,fbm(vec2(S*.16,u*.5)+21.))*smoothstep(-.2,.6,N.y);alb=mix(alb,vec3(.42,.40,.37),bare*.6);s.metal=mix(s.metal,.85,bare*.6);rough=mix(rough,.36,bare);
      // rivets: two rows each side of a lap
      vec2 rv=vec2(abs(abs(rs)-.62),rep(u,.42)),rw=vec2(rep(S,.42),abs(abs(cs)-.58));float r0=min(length(rv),length(rw)),lod=smoothstep(.05,.16,max(fS,px));float riv=smoothstep(.095,.070,r0)*(1.-lod);vec2 rg=length(rv)<length(rw)?rv*vec2(sign(abs(rs)-.62)*sign(rs),1.):rw*vec2(1.,sign(abs(cs)-.58)*sign(cs));
      alb*=1.-.35*smoothstep(.15,.10,r0)*(1.-riv)*(1.-lod);alb*=1.-.30*smoothstep(.05+fS,.0,abs(abs(rs)-.32))-.30*smoothstep(.05+px,.0,abs(abs(cs)-.28));
      s.N=normalize(N+(T*rg.x+Rt*rg.y)*riv*7.+(T*(id-.5)+Rt*(id2-.5))*.05+T*(fine-.5)*.05);
      // a stencilled number every four rings, and a hazard band where the plates give way to asphalt
      float hz=smoothstep(.0,.05+px,e)*smoothstep(1.15+px,1.1,e),hq=(S+u)*.42,hw1=fwidth(hq)+uPace*.12*smoothstep(80.,15.,d);vec3 hc=mix(vec3(.78,.56,.09),vec3(.035),mix(smoothstep(.5-hw1,.5+hw1,abs(fract(hq)-.5)*2.),.5,smoothstep(.3,.8,hw1)));alb=mix(alb,hc*(.7+.4*mac),hz*(1.-.55*wear));rough=mix(rough,.55,hz);
      // sand lies along the back
      vec4 am=amb(S,3.);float sn=smoothstep(.62,.95,N.y+(mac-.5)*.5)*am.b*.75;alb=mix(alb,vec3(.50,.26,.14),sn);rough=mix(rough,.92,sn);s.metal*=1.-sn;
      // two lines of light keep whoever leaves the asphalt from getting lost
      float shut=smoothstep(uTube.x,uTube.y,S)*smoothstep(uTube.w,uTube.z,S),lw=.12+.4*px,g1=smoothstep(lw+px,lw,abs(au-30.))*min(1.,.2/max(px,.14)),dash=smoothstep(.5+fS/24.,.5-fS/24.,abs(fract(S/24.)-.5)*2.)*.75+.25;s.emissive=(u<0.?LITE_L:LITE_R)*(g1*dash*3.*smoothstep(.5,1.,shut)+bar(e,.32,.07)*5.);
      Plate p=plates(S,u,vW,px,d);if(p.on>0.){alb=mix(alb,p.alb,p.on);rough=mix(rough,p.rough,p.on);s.metal=p.metal;}s.emissive+=p.em;
      float occ=1.;vec3 gl=vec3(0);for(int i=0;i<8;i++){vec3 b=vW-uBlob[i].xyz;float r2=dot(b,b);if(r2<400.){float ax=dot(b,T),ay=dot(b,Rt);occ*=1.-.86*uBlob[i].w*exp(-sq(sq(ax/3.15))-sq(sq(ay/1.85)));float bx=ax+3.4;gl+=mix(uGlow[i].rgb,vec3(dot(uGlow[i].rgb,vec3(.33))),.25)*uGlow[i].a*.62/(1.+bx*bx*(bx>0.?1.5:.22)+ay*ay*1.9);}}
      alb*=mix(.45,1.,occ);s.ao=occ*mix(1.,.8,dn);s.extra=gl;gAmb=mix(amb(S,0.).rgb,mix(amb(S,1.).rgb,amb(S,2.).rgb,step(u,0.)),1.-abs(N.y))*(N.y<0.?mix(1.,.7,dn):1.);gWall0=gAmb;s.albedo=alb;s.rough=clamp(rough,.08,1.);
