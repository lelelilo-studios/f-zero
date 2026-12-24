//! program rock lit
//! world wet
//! define USE_C
//! variant -
//! variant LITE
//! variant USE_INSTANCING
//! variant LITE USE_INSTANCING
//! variant FAR USE_INSTANCING
//! decl
uniform vec4 uFall[3];uniform sampler2D tR,tRN,tR2,tR2N,tG,tGN;
    // planes that barely contribute are skipped, so most of a cliff costs one fetch instead of three
    vec3 tri(sampler2D t,vec3 p,vec3 w){vec3 dx=dFdx(p),dy=dFdy(p),c=vec3(0);if(w.x>0.)c+=textureGrad(t,p.zy,dx.zy,dy.zy).rgb*w.x;if(w.y>0.)c+=textureGrad(t,p.xz,dx.xz,dy.xz).rgb*w.y;if(w.z>0.)c+=textureGrad(t,p.xy,dx.xy,dy.xy).rgb*w.z;return c;}
    vec3 triN(sampler2D t,vec3 p,vec3 w,vec3 N,float k){vec3 dx=dFdx(p),dy=dFdy(p),o=N;if(w.x>0.){vec2 a=textureGrad(t,p.zy,dx.zy,dy.zy).xy*2.-1.;o+=vec3(0,a.y,a.x)*w.x*k;}if(w.y>0.){vec2 b=textureGrad(t,p.xz,dx.xz,dy.xz).xy*2.-1.;o+=vec3(b.x,0,b.y)*w.y*k;}if(w.z>0.){vec2 c=textureGrad(t,p.xy,dx.xy,dy.xy).xy*2.-1.;o+=vec3(c.x,c.y,0)*w.z*k;}return normalize(o);}
    float n3(vec3 p,vec3 w){float c=0.;if(w.x>0.)c+=vnoise(p.zy)*w.x;if(w.y>0.)c+=vnoise(p.xz)*w.y;if(w.z>0.)c+=vnoise(p.xy)*w.z;return c;}
//! surf
if(uCam.y<-1.&&vW.y<.4)discard;/* from under water the foot of a rock belongs to the sea floor's own mesh */vec3 N=s.N,w=pow(abs(N),vec3(5.));w=max(w/(w.x+w.y+w.z)-.03,0.);w/=w.x+w.y+w.z;vec3 P=vW;float d=length(uCam-P);float ao=vC.r,veg=vC.g,rust=vC.b,over=vC.a;
    // vertical stretch follows the way limestone weathers
    vec3 q=P*vec3(.058,.052,.058);vec3 r1=tri(tR,q,w);
    #ifdef FAR
    vec3 r2=r1;vec3 Nn=triN(tRN,q,w,N,.8);
    #else
    vec3 q2=P*vec3(.023,.021,.023)+.37;vec3 r2=tri(tR2,q2,w);vec3 Nn=triN(tRN,q,w,N,mix(.95,.65,sat(d/900.)));Nn=triN(tR2N,q2*1.0,w,Nn,.62);
    #ifndef LITE
    if(d<140.){vec3 q3=P*.21;Nn=triN(tR2N,q3,w,Nn,.24*smoothstep(140.,30.,d));r1*=mix(vec3(1),tri(tR2,q3,w)*1.75,.34*smoothstep(140.,30.,d));}
    #endif
    #endif
    float g=dot(r1,vec3(.33)),big=n3(P*vec3(.017,.011,.017),w),mid=n3(P*vec3(.09,.05,.09)+7.,w);
    float bigA=n3(P*vec3(.031,.019,.031)+11.,w),g2=dot(r2,vec3(.33));
    // exposed limestone skins over dark grey; only fresh breaks and undercuts stay pale or iron-stained
    vec3 alb=mix(vec3(g),r1,.45)*vec3(1.,.985,.955);alb=mix(alb,mix(vec3(g2),r2,.35)*vec3(.80,.80,.81),.45);
    float skin=smoothstep(.34,.66,bigA*.62+big*.26+(mid-.5)*.42+(g2-.3)*.5+.10-over*.25);alb*=mix(vec3(1.22,1.17,1.08),vec3(.58,.60,.62),skin);
    // runs of algae start under ledges and die out: a patch mask keeps them from combing the whole face
    float cs=n3(P*vec3(.42,.026,.42),w)*.55+n3(P*vec3(1.25,.07,1.25)+3.,w)*.45,run=smoothstep(.46,.70,n3(P*vec3(.045,.030,.045)+31.,w));float st=smoothstep(.52,.74,cs+(big-.5)*.4)*(1.-.75*w.y)*run;alb*=mix(vec3(1),vec3(.40,.405,.42),st*mix(.55,.85,smoothstep(220.,60.,d)));
    float tufa=smoothstep(.62,.80,n3(P*vec3(.33,.030,.33)+19.,w)+(mid-.5)*.3)*(1.-w.y)*(1.-run);alb=mix(alb,vec3(.54,.51,.45)*(.55+g*1.1),tufa*.30*(1.-skin*.6));
    float ru=smoothstep(.42,.80,rust*.85+(mid-.5)*.75+(cs-.5)*.12-.05);alb=mix(alb,alb*vec3(1.50,.98,.64)+vec3(.030,.011,0),ru*.62);
    #ifndef LITE
    if(d<260.){vec3 fq=P*vec3(.13,.26,.13)+(mid-.5)*.8+(g2-.3)*1.1;float f1=abs(n3(fq+43.,w)-.5),pk=smoothstep(.52,.74,n3(P*.06+23.,w)),ck=smoothstep(.10,.0,f1+(g-.3)*.10)*pk*smoothstep(260.,90.,d);alb*=1.-.15*ck;ao*=1.-.14*ck;}
    #endif
    // crevices hold dirt
    alb*=mix(.42,1.,smoothstep(.15,.75,ao));
    // living cover
    vec3 gq=P*vec3(.0625);vec3 gc=tri(tG,gq,w);float gv=dot(gc,vec3(.33));float fine=n3(P*vec3(.55),w),lump=n3(P*vec3(.21),w);
    #ifdef FAR
    float v=smoothstep(.30,.60,veg*1.35+(lump-.5)*.45+(mid-.5)*.5+(gv-.088)*1.4);
    #else
    float v=smoothstep(.50,.66,veg*1.12+(gv-.088)*2.4+(mid-.5)*.45+(lump-.5)*.35);
    #endif
    
    // the canopy is crowns stacked by height: its dark gaps let rock through, a finer copy of itself supplies leaves close up
    float tuft=1.;vec3 dark=vec3(1.);/* seen close, leaves are darker and less yellow than a whole hillside */
    #ifndef LITE
    if(d<170.){float kd=smoothstep(170.,40.,d);vec3 g3=tri(tG,P*.23+.4,w);tuft=mix(1.,max(.06,-.35+14.5*dot(g3,vec3(.33))),kd*.8);dark=mix(vec3(1.),vec3(.60,.72,.74),kd);}
    #endif
    vec3 green=mix(gc,vec3(gv)*vec3(1.02,1.10,.80),.52)*mix(vec3(.34,.44,.32),vec3(.62,.66,.42),n3(P*.11+4.,w))*(.78+.45*smoothstep(.2,.8,lump)+.25*fine)*tuft*dark;alb=mix(alb,green,v);
    #ifndef FAR
    Nn=normalize(mix(Nn,triN(tGN,gq,w,N,1.5),v*.92));
    #ifndef LITE
    if(d<170.)Nn=normalize(mix(Nn,triN(tGN,P*.23+.4,w,Nn,1.2),v*.5*smoothstep(170.,40.,d)));
    #endif
    #endif
    { // crowns of the scrub canopy: gradient of the lump field bends the normal
      #ifdef FAR
      const float e=2.4,K=.075,A=7.5;float l0=n3(P*K,w); // whole tree crowns: the smallest thing still a pixel or two wide out there
      #else
      const float e=.9,K=.21,A=2.2;float l0=lump;
      #endif
      vec3 gN=vec3(n3((P+vec3(e,0,0))*K,w)-l0,n3((P+vec3(0,e,0))*K,w)-l0,n3((P+vec3(0,0,e))*K,w)-l0)/e;
      #ifdef FAR
      Nn=normalize(Nn-(gN-N*dot(gN,N))*A*v);float cr=smoothstep(.22,.62,l0);ao*=mix(1.,.38+.80*cr,v);alb*=mix(1.,.55+.75*cr,v);
      #else
      Nn=normalize(Nn-(gN-N*dot(gN,N))*A*v*exp(-d*.0006));ao*=mix(1.,.50+.62*smoothstep(.15,.6,lump),v);
      #endif
      }
    // tide line: dark, wet, barnacled
    float tide=smoothstep(5.4,3.0,P.y+(mid-.5)*2.6);alb*=mix(vec3(1),vec3(.20,.21,.18),tide);float oys=smoothstep(2.2,3.4,P.y)*smoothstep(5.6,4.2,P.y)*smoothstep(.45,.75,n3(P*1.4,w));alb=mix(alb,vec3(.36,.34,.29),oys*.4);
    alb*=mix(.92,1.,v);s.albedo=max(alb,vec3(.004));s.rough=mix(mix(.86,.93,v),.38,tide*.85);s.rough=mix(s.rough,.55,st*.35*(1.-v));s.ao=mix(.34,1.,ao)*mix(1.,.85,v);s.N=Nn;s.trans=0.;s.sky=1.12;s.shadow=smoothstep(.03,.30,dot(N,uSunDir));
    #ifndef FAR
    for(int i=0;i<3;i++){vec4 F=uFall[i];vec2 e=P.xz-F.xy,a=vec2(cos(F.z),sin(F.z));if(F.w<1.||dot(e,e)>22000.||dot(e,a)<0.||P.y>F.w+3.)continue;float f=1.-P.y/F.w,l=abs(dot(e,vec2(-a.y,a.x)))+(mid-.5)*5.,wt=smoothstep(8.+7.*f,3.+3.*f,l);s.albedo*=mix(vec3(1),mix(vec3(.36,.37,.36),vec3(.62,.74,.55),v),wt);s.rough=mix(s.rough,.30,wt*.8);}/* spray keeps the rock beside a fall dark and wet */
    #else
    s.shadow*=mix(1.,smoothstep(.02,.45,dot(N,uSunDir)),smoothstep(700.,1500.,d)); // beyond the shadow maps, ridges that only graze the sun would otherwise draw bright worms down a dark face
    #endif
    s.extra=uSunE*vec3(.84,1.,1.24)*(.013+.036*sat(-N.y*.6+.4)*(1.-sat(P.y/80.)))*mix(.5,1.,ao);/* light bounced off sea and neighbouring sunlit rock */
