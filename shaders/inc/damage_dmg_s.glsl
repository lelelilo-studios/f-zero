if(uGone!=0){float sd=vPart.x==vPart.y?-1.:ripAt(p,vPart.z,uCuts[int(vPart.w+.5)]);int me=int((sd<0.?vPart.x:vPart.y)+.5),ot=int((sd<0.?vPart.y:vPart.x)+.5);if((uGone>>me&1)==1)discard;
      if(me!=ot&&(uGone>>ot&1)==1){float e=abs(sd),b=smoothstep(.34,.05,e+(n3(p*9.)-.5)*.16);s.albedo=mix(s.albedo,vec3(.03,.028,.026),b);s.coat*=1.-b;s.rough=mix(s.rough,.7,b);float l=smoothstep(.035,.012,e);s.albedo=mix(s.albedo,vec3(.62,.60,.57),l);s.metal=mix(s.metal,1.,l);s.rough=mix(s.rough,.35,l);}
      if(!gl_FrontFacing&&vMat==0){float h;s.albedo=ribs(p,h);s.metal=.7;s.rough=.5;s.coat=0.;}}
    if(uHitC>0){float W=0.,heat=0.,along=0.,near=0.;vec3 Nh=vec3(0);for(int i=0;i<uHitC;i++){vec3 q=p-uHit[i].xyz;float st=uHitS[i].z;vec3 r=q;r.z/=1.+st;float d=length(r)/uHit[i].w,k=uHitS[i].x*smoothstep(1.15,.10,d);if(k>W){along=st>.2?1.:0.;}W=max(W,k);near=max(near,uHitS[i].x*smoothstep(3.0,.7,d));heat=max(heat,uHitS[i].y*smoothstep(.85,.1,d));}
      if(near>.004&&vMat!=3&&vMat!=5){float cr;vec3 id=crush(p*vec3(5.2,5.2,3.6),cr);float n1=n3(p*vec3(5.,5.,3.)),sc=vnoise(vec2(p.y*46.+p.x*31.,p.z*1.9)),sc2=vnoise(vec2(p.y*120.+p.x*70.,p.z*4.5)),fine=n3(p*23.);
        float dent=smoothstep(.10,.50,W);vec3 t=id*.95*dent+vec3(0.,(sc-.5)*.25,0.)*along*W;s.N=normalize(s.N+uRot*(t-n*dot(t,n)));float fold=smoothstep(.10,.0,cr)*dent;
        if(vMat==0||vMat==1){
          // thinly at first, in lines; then down to primer; then to the metal under it
          float drag=vnoise(vec2(p.y*9.+p.x*6.,p.z*.7)),v=W*1.22+(n1-.5)*.24+(drag-.5)*(.18+.40*along)+(fine-.5)*.16+fold*.22,line=smoothstep(.60,.74,sc*.62+sc2*.38+W*.34*(.4+along)-(1.-smoothstep(.02,.25,W))),prim=smoothstep(.42,.50,v),bare=max(smoothstep(.47,.60,v),line*.85);
          float ds=near*1.2+(n1-.5)*.7+(vnoise(vec2(p.z*1.3,p.y*5.+p.x*4.))-.5)*.5,soot=smoothstep(.42,1.05,ds);
          s.albedo=mix(s.albedo,vMat==0?vec3(.27,.255,.235):vec3(.10),prim*(1.-bare));s.coat*=(1.-prim)*(1.-.8*soot);
          vec3 al=vMat==0?vec3(.46,.45,.435)*(.26+.52*sc2+.34*sc)*(.62+.6*fine):vec3(.035)+.05*sc2;s.albedo=mix(s.albedo,al,bare);s.metal=mix(s.metal,vMat==0?.62:0.,bare);s.rough=mix(s.rough,vMat==0?.46+.26*fine:.8,max(bare,prim));
          s.albedo*=1.-.88*soot*(1.-.40*bare);s.rough=mix(s.rough,.85,soot*.6);
          float hv=W*1.12+(n1-.5)*.34+(fine-.5)*.12,hole=smoothstep(.70,.735,hv);if(hole>0.){/* torn right through: the skin ends in a bright bent lip, and behind it is a black hollow with the frames across it */float h,dp=smoothstep(.72,.98,hv);vec3 rb=mix(vec3(.012),ribs(p*1.35,h)*.62,h)*(1.-.60*dp);float lip=smoothstep(.69,.72,hv)*smoothstep(.79,.735,hv);s.albedo=mix(mix(s.albedo,rb,hole),vec3(.60,.585,.56)*(.5+.7*fine),lip);s.metal=mix(mix(s.metal,.6,hole),.8,lip);s.rough=mix(mix(s.rough,.66,hole),.44,lip);s.coat*=1.-hole;s.sky*=1.-.80*hole*(1.-lip);s.ao*=1.-.82*hole*(1.-lip);s.emissive+=vec3(1.,.20,.03)*(lip*1.6+.5*hole*fine)*sq(heat)*(.4+1.2*fine);}
          s.ao*=1.-.35*fold;float g=heat*(smoothstep(.45,1.05,v+.25)*(.35+.9*fold)+line*.35);s.emissive+=vec3(1.,.23,.035)*g*g*9.+vec3(1.,.55,.2)*g*g*g*g*7.;
        }else{s.albedo*=1.-.6*W;s.rough=mix(s.rough,.7,W);}
      }}
