#ifdef DRY
vec3 gAmb=vec3(-1),gWall0=vec3(0); /* what surf() knows of the light round this very spot, where it was worked out beforehand: on the land itself and along the road */
#endif
#ifndef REFLECT_HOOK
#define REFLECT_HOOK(R,P,r,c) c
#endif
vec3 shade(Surf s,vec3 P){
  vec3 V=normalize(uCam-P-vec3(0,gSk,0)),N=s.N;float nv=max(dot(N,V),1e-3);bool deep=P.y<SEA0;vec3 L=deep?uSunW:uSunDir,wt=sub(P);float r=clamp(s.rough,.045,1.);
  // a normal that turns within one pixel spreads its highlight instead of sparkling
  vec3 nx=dFdx(s.Ng),ny=dFdy(s.Ng);float kn=min(.20,.6*(dot(nx,nx)+dot(ny,ny)));r=sqrt(sqrt(min(1.,r*r*r*r+kn*kn+kn*.12)));
  float sh=s.shadow*uSunK;if(sh>.001&&(dot(s.Ng,L)>-.15||s.trans>0.))sh*=sunShadow(P,s.Ng);
  #ifdef DRY
  float du=sat(uDust.w*820.);sh*=1.-.88*du;/* in the thick of the storm the sun is no more than a glow: nothing throws a shadow there */
  #endif
  if(deep)sh=mix(sh,.36+.34*sh,sat(-P.y*.055-.1));/* the sea scatters the sun: ten metres down no shadow has an edge worth the name */
  /* inside the big cloud light comes from everywhere and has no colour of its own */float ck=deep?0.:sat((1.-uSunK)*1.25);vec3 cg=vec3(dot(irradiance(vec3(0,1,0)),vec3(.3,.5,.2)))*vec3(.94,1.,1.07);vec3 E=mix(uSunE,vec3(dot(uSunE,vec3(.3,.5,.2)))*vec3(.96,1.,1.05),ck)*sh*wt;if(deep)E*=mix(1.,.35+caustic(P)*1.5,sat(-P.y*.25))*.8;float nl=sat(dot(N,L));vec3 H=normalize(V+L);float nh=sat(dot(N,H)),vh=sat(dot(V,H));
  vec3 F0=mix(s.spec,s.albedo,s.metal),dif=s.albedo*(1.-s.metal);vec3 F=F0+(1.-F0)*pow(1.-vh,5.);float a=r*r;
  vec3 c=E*nl*dif/PI*(1.-F),sp=E*nl*F*D_GGX(nh,a)*V_Sm(nv,nl,a);
  #ifdef ROAD
  sp/=1.+dot(sp,vec3(.33))/(dot(uSunE,vec3(.33))*.30+1e-3);/* the glint of a low sun on wet asphalt is held just under white, so the road keeps its grain in it */
  #endif
  c+=sp;
  if(s.trans>0.){float b=sat(dot(-N,L)*.6+.4);float g=pow(sat(dot(-V,L)),4.);
  #ifdef DRY
  c+=E*s.albedo*vec3(1.05,1.,.92)*s.trans*(b*.24+g*.55);}/* cloth, not leaves */
  #else
  c+=E*s.albedo*(s.albedo.g>s.albedo.r?vec3(1.12,1.08,.50):vec3(1.05,1.,.92))*s.trans*(b*.24+g*.55);}
  #endif
  vec3 R=reflect(-V,N);R=normalize(mix(R,N,a*.6));
  #ifdef DRY
  #ifdef LOCAL
  vec3 amb=ambCube(N),wallc=ambCube(R);float seen=skySeen(R,s.sky);
  #else
  vec3 amb=gAmb.x<0.?irradiance(N)*s.sky:gAmb,wallc=gAmb.x<0.?irradiance(R)*.6:gWall0;float seen=s.sky;
  #endif
  amb=mix(amb,uDust.rgb*(.80+.20*N.y),du*.75);
  c+=dif*amb*s.ao;vec3 env=mix(wallc,envSample(R,r),seen);
  #else
  vec3 amb=mix(irradiance(N)*s.sky*wt,cg*(.72+.28*N.y),ck*.9);c+=dif*amb*s.ao;
  vec3 env=mix(envSample(R,r)*s.sky*wt,cg,ck*.85);
  #endif
  env=REFLECT_HOOK(R,P,r,env);
  float so=sat(pow(nv+s.ao,exp2(-16.*r-1.))-1.+s.ao);c+=env*envBRDF(F0,r,nv)*so;
  if(s.coat>0.){float cr=sqrt(sqrt(min(1.,sq(sq(s.coatRough))+kn*kn+kn*.12))),ca=cr*cr;vec3 Nc=s.Ng;float cnv=max(dot(Nc,V),1e-3),Fc=(.04+.96*pow(1.-cnv,5.))*s.coat;vec3 Rc=reflect(-V,Nc);
    #ifdef DRY
    #ifdef LOCAL
    vec3 ce=mix(ambCube(Rc),envSample(Rc,cr),skySeen(Rc,s.sky));
    #else
    vec3 ce=mix(wallc,envSample(Rc,cr),seen);
    #endif
    #else
    vec3 ce=mix(envSample(Rc,cr)*s.sky*wt,cg,ck*.85);
    #endif
    ce=REFLECT_HOOK(Rc,P,cr,ce);
    c=c*(1.-Fc)+ce*Fc*mix(.35,1.,s.ao);float cnh=sat(dot(Nc,H)),cnl=sat(dot(Nc,L));c+=E*cnl*s.coat*(.04+.96*pow(1.-vh,5.))*D_GGX(cnh,max(ca,.004))*V_Sm(cnv,cnl,max(ca,.004));}
  if(uLamp.w>.01){vec3 q=uLamp.xyz-P;float q2=dot(q,q);if(q2<9000.){float iq=inversesqrt(q2);c+=(dif+F0*.35)*uLampC*uLamp.w*(sat(dot(N,q)*iq)*.85+.15)/(q2+30.)*sq(1.-q2/9000.);}}
  c+=dif*s.extra+s.emissive;return c;}
