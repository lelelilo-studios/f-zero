//! program blast_ball scene
//! state cull=none transparent blend=one,one_minus_src_alpha,one,one_minus_src_alpha depth_write=0
//! variant SLABS=4 STEPS=7
//! variant SLABS=6 STEPS=10
//! vs
uniform vec4 uA[3],uB[3],uC[3];flat out int vB;flat out vec3 vF;flat out vec2 vZ;out vec3 vW;void main(){int b=gl_InstanceID/SLABS,s=SLABS-1-gl_InstanceID%SLABS;vec4 A=uA[b],C=uC[b];vB=b;gl_Position=vec4(2.,2.,2.,1.);if(A.w<0.)return;float R=C.y*C.z;vec3 d=A.xyz-uCam;float L=length(d);bool in_=L<R*1.25;vec3 f=in_?-vec3(viewMatrix[0][2],viewMatrix[1][2],viewMatrix[2][2]):d/L;float zc=dot(d,f),z0=zc-R+2.*R*float(s)/float(SLABS),z1=z0+2.*R/float(SLABS);if(z1<.8)return;z0=max(z0,.8);
        vec3 x=normalize(cross(f,abs(f.y)>.95?vec3(1,0,0):vec3(0,1,0))),y=cross(x,f);float h=in_?z0*4.:z0*R/sqrt(L*L-R*R);vF=f;vZ=vec2(z0,z1);vW=uCam+f*z0+(x*position.x+y*position.y)*h*1.02;gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}
//! fs
uniform mat4 uDk[2];uniform vec3 uDb[2];/* x: height over the road, y: how far along it the point is from where the road was measured. Two places are known, at the player and at the last wreck */vec3 deck(vec3 w){vec3 a=w-uDk[0][3].xyz,b=w-uDk[1][3].xyz;float za=dot(a,uDk[0][2].xyz),zb=dot(b,uDk[1][2].xyz);bool n=dot(b,b)<dot(a,a);float z=n?zb:za;vec3 q=n?b:a,B=n?uDb[1]:uDb[0];float h=n?dot(q,uDk[1][1].xyz):dot(q,uDk[0][1].xyz),x=n?dot(q,uDk[1][0].xyz):dot(q,uDk[0][0].xyz);return vec3(h-B.x*z*z,abs(x-B.y*z*z)-B.z,abs(z));}uniform highp sampler3D tN3;uniform vec4 uA[3],uB[3],uC[3],uW[3];flat in int vB;flat in vec3 vF;flat in vec2 vZ;in vec3 vW;
        void main(){vec4 A=uA[vB],B=uB[vB],C=uC[vB],W=uW[vB];float R=C.y,Rs=R*C.z,a=C.x,age=A.w;vec3 rd=normalize(vW-uCam),d=A.xyz-uCam;float c=max(dot(rd,vF),.05),t0=vZ.x/c,t1=vZ.y/c,b=dot(rd,d),h=b*b-dot(d,d)+Rs*Rs;if(h<=0.)discard;h=sqrt(h);t0=max(t0,b-h);t1=min(t1,b+h);if(t1<=t0)discard;
          float st=(t1-t0)/float(STEPS),j=fract(sin(dot(gl_FragCoord.xy,vec2(12.9898,78.233))+fract(uTime*3.7)*61.)*43758.5453)*.15+.425;/* grain, not a weave */vec2 d0=deck(uCam+rd*t0).xy,d1=deck(uCam+rd*t1).xy;vec4 o=vec4(0,0,0,1);
          vec3 sky=irradiance(vec3(0,1,0))*.55+irradiance(vec3(0,-1,0))*.12;float T=2.1*exp(-a*30.)+.92-3.0*a,open=1.-smoothstep(.45,1.,a);
          for(int i=0;i<STEPS;i++){float f=(float(i)+j)/float(STEPS),t=mix(t0,t1,f);vec3 q=(uCam+rd*t-A.xyz)/R;float rim=smoothstep(1.,.80,length(q)/C.z),w=dot(q,B.xyz);/* rim: nothing is cut off where the ball ends */q-=B.xyz*w*(1.-1./C.z);/* the leading side is pressed flat by the air, the trailing side streams out */q*=1.+.22*sat(w);float r=length(q);if(r>1.25)continue;
            vec3 rise=W.xyz*age*.16;vec4 n=textureLod(tN3,q*.36+B.w-rise,0.),m=textureLod(tN3,q*.92+B.w*1.7+(n.rgb-.45)*.22-rise*1.9,0.),k=textureLod(tN3,q*2.3+B.w*2.3+(m.rgb-.45)*.16-rise*3.,0.);
            float den=1.-r+(n.g-.47)*1.30+(m.g-.46)*.62+(k.g-.45)*.24-.16-.55*smoothstep(.35,1.,a);if(den<=0.)continue;
            vec2 dq=mix(d0,d1,f);float al=rim*smoothstep(0.,.26,den)*smoothstep(-.1,W.w>.5&&W.w<1.5?2.6:1.1,max(dq.x,dq.y));if(al<.003)continue;
            // hot where it is young and deep in the folds, black where a billow has turned outward and cooled
            float ht=T+(.47-m.g)*3.4+(.46-k.g)*1.9+(.45-n.g)*.8+(den-.35)*.35-r*.20;vec3 e=vec3(1.,.20,.028)*smoothstep(.12,.70,ht)*1.15+vec3(1.,.44,.10)*sq(smoothstep(.55,1.25,ht))*2.7+vec3(1.,.76,.46)*sq(smoothstep(1.20,2.1,ht))*9.;
            vec4 ns=textureLod(tN3,(q+uSunDir*.16)*.92+B.w*1.7+(n.rgb-.45)*.22-rise*1.9,0.);float sh=exp(-max(0.,den*1.5+(ns.g-m.g)*2.6));vec3 al2=mix(vec3(.040,.035,.032),vec3(.150,.142,.137),smoothstep(.12,.70,a)),sm=al2*(sky*(.45+.75*k.g)+uSunE*.42*sh)+vec3(1.,.30,.07)*.13*smoothstep(-.25,.6,ht)*max(0.,1.-a*1.5);
            if(W.w>.5&&W.w<1.5){/* a cave blown into the water: foam lit from inside for an instant, then by the sea */float fo=smoothstep(.30,.72,k.g*.55+m.g*.62);sm=mix(vec3(.012,.085,.105),vec3(.17,.32,.34),fo)*(.35+.75*sh)+vec3(.30,.75,.85)*exp(-age*9.)*.8*fo*fo;e=vec3(1.,.58,.26)*exp(-age*13.)*smoothstep(.9,.2,r)*(.25+fo)*7.;}
            else if(W.w>1.5){sm*=.25*(1.-a);e*=1.3;}
            float s=1.-exp(-al*st*mix(3.8,.95,smoothstep(.15,.85,a))*open*(1.+1.4*smoothstep(.2,.9,ht)));o.rgb+=(sm+e*(1.-smoothstep(.40,.72,a)))*s*o.a;o.a*=1.-s;}
          float al=1.-o.a;if(al<.004)discard;float nf=smoothstep(1.5,15.,t0);/* flying through it, one is not left blind */nf=mix(.06,1.,nf);oCol=vec4(applyFog(o.rgb/al,vW)*al*nf,al*nf);}

//! program blast_arc scene
//! state cull=none transparent blend=one,one_minus_src_alpha,one,one_minus_src_alpha depth_write=0
//! vs
in vec4 iU,iV;flat out float vWt;uniform vec4 uA[3],uB[3],uC[3],uW[3];out vec4 vQ;out vec3 vP;flat out float vS;
        vec3 at(float s,vec3 up,vec3 lag,float now){float k=1.6,e=(1.-exp(-k*s))/k,o=now-s;return iU.xyz*e-up*5.5*s*s+up*o*.55-lag*o*o*9.;}
        void main(){gl_Position=vec4(2.,2.,2.,1.);if(iV.x<0.)return;int b=int(iV.x+.5);float now=uA[b].w;if(now<0.||now>iV.y)return;vWt=uW[b].w;vec3 up=uW[b].xyz,lag=uB[b].xyz;float len=min(now,.95),s=now-len*(1.-position.y),s2=min(s+.02,now),o=now-s;vec3 P=uA[b].xyz+at(s,up,lag,now),d=at(s2,up,lag,now)-at(max(0.,s2-.04),up,lag,now),V=normalize(uCam-P);
          float w=iV.z*(.42+5.4*pow(o,.75))*smoothstep(4.,14.,length(uCam-P));vec3 x=normalize(cross(d+1e-5,V)+1e-6);P+=x*position.x*max(w,PX(length(uCam-P)));vQ=vec4(position.x,o,1.-now/iV.y,s);vS=iU.w;vP=P;gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);}
//! fs
in vec4 vQ;in vec3 vP;flat in float vS,vWt;uniform sampler3D tN3;void main(){float o=vQ.y,e=1.-vQ.x*vQ.x,n=textureLod(tN3,vec3(vQ.x*.10+vS,vQ.w*1.25+vS*3.,vS*7.),0.).g*.65+textureLod(tN3,vec3(vQ.x*.26+vS,vQ.w*3.2,vS*5.),0.).g*.35;float al=smoothstep(.10,.95,e*1.05+(n-.50)*2.6)*exp(-o*2.1)*smoothstep(0.,.25,vQ.z)*smoothstep(0.,.05,vQ.w)*.82;if(al<.004)discard;
          float hot=exp(-o*48.)*smoothstep(.12,.5,vQ.z),em=exp(-o*9.)*smoothstep(.52,.32,n)*smoothstep(.2,.6,vQ.z);vec3 c=mix(vec3(.018,.015,.013),vec3(.12,.112,.106),sat(o*1.3))*(irradiance(vec3(0,1,0))*.6+uSunE*.30*(.5+n));c+=vec3(1.,.46,.13)*hot*7.*e*(.3+1.3*n)+vec3(1.,.20,.03)*em*1.7;al*=smoothstep(7.,20.,length(uCam-vP));if(vWt>.5&&vWt<1.5)c=mix(vec3(.03,.13,.15),vec3(.22,.36,.38),smoothstep(.40,.68,n))*(.55+.5*e)+vec3(1.,.7,.4)*hot*2.;else if(vWt>1.5)al*=exp(-o*5.);oCol=vec4(applyFog(c,vP)*al,al);}

//! program blast_bolt scene
//! state cull=none transparent blend=one,one,one,one depth_write=0
//! vs
in vec4 iP,iQ;uniform float uTick;out vec2 vQ;out float vI;vec3 h3(float n){return fract(sin(vec3(n,n+17.3,n+41.7))*vec3(43758.5,22578.1,19642.3))-.5;}
        vec3 pt(float i){float t=i/13.,L=length(iQ.xyz-iP.xyz);vec3 a=mix(iP.xyz,iQ.xyz,t);float s=iQ.w*91.+uTick*7.;a+=(h3(s+i)*.22+mix(h3(s+50.+floor(i/4.)),h3(s+51.+floor(i/4.)),fract(i/4.))*.55)*L*sin(3.1416*t);return a;}
        void main(){float i=position.y*13.;vec3 P=pt(i),d=pt(min(i+1.,13.))-pt(max(i-1.,0.)),V=normalize(uCam-P);float w=max(.055,PX(length(uCam-P))*3.);P+=normalize(cross(d,V)+1e-6)*position.x*w;vQ=vec2(position.x,position.y);vI=iP.w;gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);}
//! fs
in vec2 vQ;in float vI;uniform vec3 uLc;void main(){float x=abs(vQ.x),c=exp(-x*x*70.),g=exp(-x*3.6)-.027;vec3 o=(vec3(1.)*c*9.+uLc*max(g,0.)*2.4)*vI;oCol=vec4(o,min(.9,(c+g)*vI));}
