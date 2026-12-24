//! program wavewall lit
//! world wet
//! state cull=none
//! vdecl
in vec4 iP,iA,iD;uniform vec4 uWake[6],uBird;uniform vec4 uEyeP;uniform vec3 uEyeF;uniform float uGust;out vec4 vK;out float vB;
    float seg(vec2 p,vec2 a,vec2 b,float ra,float rb){vec2 q=p-a,d=b-a;float h=clamp(dot(q,d)/dot(d,d),0.,1.);return length(q-d*h)-mix(ra,rb,h);}
    /* a gannet from the side and a little above: spear of a head, long cigar body, wedge tail, two crooked wings on one beat */
    float bird(vec2 p,float t,out float tip){float w=sin(t),b=seg(p,vec2(-4.2,.0),vec2(3.6,.25),.55,1.05);b=min(b,seg(p,vec2(3.6,.25),vec2(6.2,.10),.95,.62));b=min(b,seg(p,vec2(6.2,.10),vec2(8.6,-.25),.55,.06));b=min(b,seg(p,vec2(-4.2,0.),vec2(-7.6,.15),.62,.12));
      float bd=b;vec2 e=vec2(-.6,4.2*w+1.2),h=vec2(-5.6,4.2*w+1.2+5.6*sin(t-.75));b=min(b,seg(p,vec2(1.2,.6),e+vec2(1.6,0.),1.5,1.15));b=min(b,seg(p,e+vec2(1.6,0.),h,1.15,.16));vec2 e2=vec2(3.0,3.0*w+1.6),h2=vec2(1.6,3.0*w+1.6+5.2*sin(t-.75));b=min(b,seg(p,vec2(2.,.4),e2+vec2(1.4,0.),1.1,.85));/* the outer third of each wing is dark bronze */tip=max(smoothstep(3.0,2.4,length(p-h)),smoothstep(2.7,2.1,length(p-h2)))*step(.25,bd);return min(b,seg(p,e2+vec2(1.4,0.),h2,.85,.12));}
//! vmain
float s=iA.w,b=iD.w,r=iP.w,t=uTime;vec3 A=iA.xyz,Dn=iD.xyz,Nn=normalize(cross(Dn,A));
      // wind: long swells that travel along the wall, cat's-paws on top of them, and a flutter of each plate's own
      float sw=vnoise(vec2(s*.030-t*.55,b*.10+t*.13)),cp=vnoise(vec2(s*.12-t*2.1,b*.24)),th=.10+uGust*(1.15*smoothstep(.30,.85,sw)+.55*cp*cp)+.10*sin(t*(5.+3.*r)+r*40.)*(.25+sw);
      for(int i=0;i<6;i++){float d=s-uWake[i].x,k=uWake[i].y;if(k<.02)continue;float a=-d;th+=k*(1.15*exp(-sq((a-2.)/9.))+step(0.,a)*exp(-a/42.)*(.42+.40*sin(a*.42-t*3.+r)));}
      th=min(th,1.35);
      // the gannet. For whoever is racing past it is drawn the way it looks from the seat, so it keeps its shape at any angle; otherwise it wanders along the wall
      vec2 bp;if(uEyeP.w>0.){vec3 rl=iP.xyz+Dn*.4-uEyeP.xyz;float az=max(dot(rl,uEyeF),1.);bp=vec2((.64-dot(rl,vec3(-uEyeF.z,0.,uEyeF.x))/az)/(.0345*uEyeP.w),(rl.y/az-.172)/(.0280*uEyeP.w));if(az<=1.)bp=vec2(99.);}else bp=vec2((s-uBird.x)*uBird.w,b-uBird.y)/(1.3*max(-uEyeP.w,.01));
      float tip,q=smoothstep(.30,-.30,bird(bp,uBird.z,tip)+(r-.5)*.18);
      vec3 dr=Dn*cos(th*(1.-q))+Nn*sin(th*(1.-q));const float HH=0.858;vec3 md=iP.xyz+dr*HH*.5,nr=cross(A,dr)*-1.;float fl=q*3.14159;vec3 d2=dr*cos(fl)+nr*sin(fl);/* a plate that turns spins about its own middle, so the gilded side lies where the pearl was */
      vB=b/33.69;w=vec4(md+A*position.x*0.827+d2*(position.y-.5)*HH,1.);vN=normalize(cross(A,d2)*-1.);vK=vec4(r,q+4.*step(.5,tip),dot(Nn,vN),s+b*1.7);
//! decl
in vec4 vK;in float vB;
//! surf
float back=gl_FrontFacing?0.:1.;vec3 V=normalize(uCam-vW);float nv=sat(abs(dot(s.N,V))),r=vK.x;vec2 e=abs(vUv-.5);float ed=smoothstep(.47,.50,max(e.x,e.y));
      // thin layers of shell: the colour slides with the angle it is seen from
      vec3 pearl=mix(vec3(.62,.66,.70),.50+.42*cos(6.2832*(nv*1.15+r*.10+vUv.y*.06+vK.w*.021-uTime*.05+vec3(0.,.33,.62))),.55);
      // the plates are dyed as the sea is: deep at the foot, green where light comes through the wall, white along the breaking lip, with long streaks of foam drawn up the face
      float fo;{float fm=vnoise(vec2(vK.w*.35,vB*3.))*.6+vnoise(vec2(vK.w*1.3+3.,vB*7.))*.4,ft=smoothstep(.46,.66,fm+vB*.30-.12)*.55;fo=clamp(smoothstep(.62,.94,vB+.14*(fm-.5))+ft*smoothstep(.05,.4,vB),0.,1.);pearl=mix(pearl*mix(vec3(.05,.17,.27),vec3(.12,.62,.66),smoothstep(.02,.52,vB)),mix(pearl,vec3(.90,.93,.93),.62),fo);}vec3 gold=vec3(.96,.60,.22)*(.85+.25*r);
      s.N=normalize(s.N+(vec3(hash12(vec2(r,1.)),hash12(vec2(r,2.)),hash12(vec2(r,3.)))-.5)*.07+cross(s.N,vec3(0,1,0))*(vUv.x-.5)*.10);
      bool gilt=back>.5;s.albedo=gilt?gold:pearl;s.metal=gilt?.95:.72-.45*fo;s.rough=gilt?.24:.17;s.albedo*=1.-.42*ed*(1.-smoothstep(.10,.45,max(fwidth(vUv.x),fwidth(vUv.y))));s.ao=.80+.2*sat(vK.z);if(gilt){bool dark=vK.y>3.5;float sh=.45+.75*fract(r*7.3);gold=mix(vec3(.98,.52,.13),vec3(1.,.74,.36),fract(r*3.7))*sh;s.albedo=dark?vec3(.16,.055,.025):gold;s.emissive=dark?vec3(.10,.028,.010):gold*.30;s.rough=.30;s.mask=.0;}
