//! program depth scene
//! state cull=none color_write=0
//! variant -
//! variant USE_INSTANCING
//! vs
void main(){mat4 M=modelMatrix;
#ifdef USE_INSTANCING
M=M*instanceMatrix;
#endif
gl_Position=projectionMatrix*viewMatrix*M*vec4(position,1);}
//! fs
void main(){oCol=vec4(1);}

//! program velocity pass
//! variant -
//! variant MS
//! fs
uniform sampler2D tC,tD;uniform mat4 uInv,uPrev;uniform vec2 uPx;uniform float uAmt,uMax;
      void main(){float d=texture(tD,vUv).r,a=texture(tC,vUv).a;vec4 p=uInv*vec4(vUv*2.-1.,d*2.-1.,1);vec4 q=uPrev*vec4(p.xyz/p.w,1);vec2 v=q.w<=0.?vec2(0):(vUv-(q.xy/q.w*.5+.5))*uAmt;v*=1.-smoothstep(0.,.6,a);/* the vapour round the craft flies along with it: it must not be smeared as if it lay on the road */
      float l=length(v/uPx);if(l>uMax)v*=uMax/l;o=vec4(v/uPx,min(1./max(p.w,1e-5),6e4),a);}

//! program vel_tile pass
//! fs
uniform sampler2D t;uniform int uK;void main(){ivec2 b=ivec2(gl_FragCoord.xy)*uK,m=textureSize(t,0)-1;vec2 r=vec2(0);float q=0.;int s=uK/8;for(int y=0;y<8;y++)for(int x=0;x<8;x++){vec2 v=texelFetch(t,min(b+ivec2(x,y)*s+s/2,m),0).xy;float l=dot(v,v);if(l>q){q=l;r=v;}}o=vec4(r,0,0);}

//! program vel_near pass
//! fs
uniform sampler2D t;void main(){ivec2 p=ivec2(gl_FragCoord.xy),m=textureSize(t,0)-1;vec2 r=vec2(0);float q=0.;for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 v=texelFetch(t,clamp(p+ivec2(x,y),ivec2(0),m),0).xy;float l=dot(v,v);if(l>q){q=l;r=v;}}o=vec4(r,0,0);}

//! program motion_blur pass
//! fs
uniform sampler2D tC,tV,tN;uniform vec2 uPx;uniform int uN,uFill,uK;
      float ign(vec2 p){return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
      vec3 sq(vec3 c){c=min(c,vec3(40.));return c/(1.+max(c.r,max(c.g,c.b)));} // averaged compressed, so one bright tap cannot leave a dot pattern
      float cov(float T,float l){return 1.-smoothstep(.85,1.15,T/(l*.5+.4));}
      void main(){vec4 c=texture(tC,vUv);if(c.a>.6){o=c;return;}ivec2 p=ivec2(gl_FragCoord.xy);vec4 V=texelFetch(tV,p,0);float j=ign(gl_FragCoord.xy)-.5,j2=ign(gl_FragCoord.yx+17.)-.5;
      vec2 vn=texelFetch(tN,clamp(ivec2((gl_FragCoord.xy+vec2(j,j2)*float(uK)*.7)/float(uK)),ivec2(0),textureSize(tN,0)-1),0).xy;float ln=length(vn),lc=length(V.xy);if(ln<.7){o=c;return;}
      int n=uFill>0?6:uN;float sp=uFill>0?2.2/float(uN):1.;if(uFill>0)j*=.5;vec3 s=vec3(0),c0=sq(c.rgb);vec2 vo=lc>.7?V.xy:vn;
      for(int i=0;i<n;i++){float t=((float(i)+.5+j)/float(n)-.5)*sp;vec2 d=((i&1)==0?vn:vo)*t,u=vUv+d*uPx;float T=length(d)/(uFill>0?sp:1.);vec4 Q=textureLod(tV,u,0.);vec3 q=sq(textureLod(tC,u,0.).rgb);
        float r=(V.z-Q.z)/min(V.z,Q.z),fr=smoothstep(.02,.12,r),bk=smoothstep(.02,.12,-r),ct=cov(T,length(Q.xy)),cc=cov(T,lc);float k=(fr*ct+bk*cc+(1.-fr-bk)*(uFill>0?1.:max(ct,cc)))*(1.-smoothstep(0.,.14,Q.a));s+=mix(c0,q,k);}
      s/=float(n);o=vec4(s/max(1.-max(s.r,max(s.g,s.b)),.02),c.a);}

//! program bloom_down pass
//! fs
uniform sampler2D t;uniform vec2 uPx;uniform float uFirst;vec3 S(float x,float y){vec3 c=textureLod(t,vUv+vec2(x,y)*uPx,0.).rgb;return dot(c,c)<1e9?min(max(c,0.),vec3(200.)):vec3(0);}float K(vec3 c){return 1./(1.+dot(c,vec3(.25,.5,.25))*.55);}
      void main(){vec3 a=S(-2.,2.),b=S(0.,2.),c=S(2.,2.),d=S(-2.,0.),e=S(0.,0.),f=S(2.,0.),g=S(-2.,-2.),h=S(0.,-2.),i=S(2.,-2.),j=S(-1.,1.),k=S(1.,1.),l=S(-1.,-1.),m=S(1.,-1.);
      if(uFirst>.5){vec3 A=(j+k+l+m)*.25,B=(a+b+d+e)*.25,C=(b+c+e+f)*.25,D=(d+e+g+h)*.25,E=(e+f+h+i)*.25;float wa=K(A)*.5,wb=K(B)*.125,wc=K(C)*.125,wd=K(D)*.125,we=K(E)*.125;o=vec4((A*wa+B*wb+C*wc+D*wd+E*we)/(wa+wb+wc+wd+we),1);}
      else o=vec4(e*.125+(a+c+g+i)*.03125+(b+d+f+h)*.0625+(j+k+l+m)*.125,1);}

//! program bloom_up pass
//! fs
uniform sampler2D t,u;uniform vec2 uPx;uniform float uW;vec3 S(float x,float y){return textureLod(t,vUv+vec2(x,y)*uPx,0.).rgb;}
      void main(){vec3 c=S(0.,0.)*4.+(S(-1.,0.)+S(1.,0.)+S(0.,1.)+S(0.,-1.))*2.+S(-1.,-1.)+S(1.,-1.)+S(-1.,1.)+S(1.,1.);o=vec4(textureLod(u,vUv,0.).rgb+c/16.*uW,1);}

//! program exposure pass
//! fs
uniform sampler2D t,p;uniform float uDt,uFirst;uniform vec3 uKey;void main(){float s=0.,w=0.;for(int y=0;y<9;y++)for(int x=0;x<16;x++){vec2 q=(vec2(x,y)+.5)/vec2(16,9);vec3 c=textureLod(t,q,0.).rgb;float l=log2(clamp(dot(c,vec3(.2126,.7152,.0722)),.004,2.2));vec2 z=q-vec2(.5,.45);float k=exp(-dot(z,z)*5.);s+=l*k;w+=k;}
      float L=exp2(s/w),e=clamp(uKey.x/pow(L,uKey.y),.40,uKey.z);float q=texelFetch(p,ivec2(0),0).r;o=vec4(uFirst>.5?e:mix(q,e,1.-exp(-uDt*(e<q?2.6:1.5))),0,0,1);}

//! program composite pass
//! fs
uniform sampler2D tC,tB,tE,tS;uniform vec2 uPx;uniform float uT,uBias,uFade,uCA,uGrain,uVig,uSpeed;uniform vec3 uSun;uniform vec3 uFlash,uTint,uGr;uniform vec4 uScr;uniform vec3 uWet,uKeep;uniform vec4 uBoom,uGlare;
      float h(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
      float vn(vec2 p){vec2 i=floor(p),f=p-i;f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+1.),f.x),f.y);}
      float sat(float x){return clamp(x,0.,1.);}vec3 sat(vec3 x){return clamp(x,0.,1.);}
      vec3 agx(vec3 v){const mat3 M=mat3(.842479062253094,.0423282422610123,.0423756549057051,.0784335999999992,.878468636469772,.0784336,.0792237451477643,.0791661274605434,.879142973793104);v=M*v;v=clamp((log2(max(v,1e-10))+12.47393)/16.5,0.,1.);vec3 x=v*v,y=x*x;return 15.5*y*x-40.14*y*v+31.96*y-6.868*x*v+.4298*x+.1191*v-.00232;}
      // Uchimura curve: linear mid-section, firm toe, long shoulder; mixed with a luminance-preserving pass so skies keep their hue
      vec3 gt(vec3 x){const float P=1.,a=1.06,m=.20,l=.38,c=1.70;const float l0=((P-m)*l)/a,S0=m+l0,S1=m+a*l0,C2=(a*P)/(P-S1);vec3 w0=1.-smoothstep(0.,m,x),w2=step(m+l0,x),w1=1.-w0-w2;return m*pow(x/m,vec3(c))*w0+(m+a*(x-m))*w1+(P-(P-S1)*exp(-(C2/P)*(x-S0)))*w2;}
      vec3 film(vec3 c){c=max(c*uTint,0.);float l=dot(c,vec3(.2126,.7152,.0722));vec3 a=gt(c);float L=gt(vec3(l)).x;vec3 b=c*(L/max(l,1e-4));float o=max(b.r,max(b.g,b.b));b=mix(b,vec3(L),sat((o-1.)/max(o-L,1e-3)));vec3 r=mix(a,b,.35);float q=dot(r,vec3(.2126,.7152,.0722));r=max(q+(r-q)*uGr.y,0.);return pow(sat(r),vec3(uGr.x/2.2));}
      vec3 look(vec3 c){float l=dot(c,vec3(.2126,.7152,.0722));c=pow(max(c*uTint,0.),vec3(uGr.x));l=dot(c,vec3(.2126,.7152,.0722));return l+(c-l)*uGr.y;}
      vec3 eotf(vec3 v){const mat3 M=mat3(1.19687900512017,-.0528968517574562,-.0529716355144438,-.0980208811401368,1.15190312990417,-.0980434501171241,-.0990297440797205,-.0989611768448433,1.15107367264116);return M*v;}
      void main(){vec2 q=vUv-.5;float r2=dot(q,q);vec2 ca=q*r2*uCA*.0030,U=vUv;float mist=0.;
      // looking through moving water: the picture swims a little, more towards the edges
      if(uWet.z>.01){float w=uWet.z*(.35+3.*r2);U+=vec2(sin(vUv.y*21.+uT*2.3)+.7*sin(vUv.y*43.-uT*3.7+vUv.x*9.),cos(vUv.x*17.+uT*1.9)+.7*cos(vUv.x*35.+vUv.y*13.-uT*3.1))*.00125*w;ca*=1.+1.6*uWet.z;}
      // water on the lens: for an instant a running sheet, then a few beads that shrink away; nothing streams at the eye
      if(uWet.x>.002){float k=uWet.x,t=uWet.y;vec2 as=vec2(uPx.y/uPx.x,1.),p=q*as;float sh=exp(-t*17.),l=length(p);vec2 w=vec2(p.x*4.5,p.y*2.2+t*5.);float n1=vn(w+vec2(vn(w*1.7)*.9,0.)),n2=vn(w*vec2(2.1,1.6)+vec2(7.,t*3.));U+=vec2(n1-.5,(n2-.5)*.6)*.085*sh*mix(.10,1.,smoothstep(1.1,3.0,length((vUv-uKeep.xy)*as/max(uKeep.z,1e-3))));/* the sheet runs round the craft, not across it */mist=exp(-t*24.)*k*.07*smoothstep(.40,.85,n1*.6+n2*.4);
        for(int L=0;L<2;L++){float g=L==0?7.:13.;vec2 z=(p+vec2(0.,t*.035))*g+float(L)*31.,id=floor(z),f=z-id;float r1=h(id+3.7),r2=h(id+17.1),r3=h(id+41.9);vec2 cn=vec2(.28+.44*r1,.28+.44*r2),d=(f-cn)*vec2(1.,.82);float rr=(.05+.20*r3*r3*r3)*smoothstep(0.,.5,k*1.2-r1*.75)*smoothstep(.10,.34,l)*step(.35,r2);if(rr>.01){float m=smoothstep(rr,rr*.55,length(d));U-=d/g/as*m*1.5;mist+=m*(smoothstep(-.2*rr,rr,d.y)*.05);}}}
      // a blast: the wave it sends through the air bends what is seen through it, and the light streaks across the glass
      float wv=0.,bl=0.;vec2 bd=vec2(9.);if(uBoom.w>.001||uGlare.w>.001){vec2 as=vec2(uPx.y/uPx.x,1.);bd=(vUv-uBoom.xy)*as;bl=length(bd);float x=(bl-uBoom.z)/(.016+uBoom.z*.10);wv=exp(-x*x)*uBoom.w;U-=bd/max(bl,1e-3)/as*wv*.030;}
      vec3 c;c.r=textureLod(tC,U+ca,0.).r;c.g=textureLod(tC,U,0.).g;c.b=textureLod(tC,U-ca,0.).b;vec3 b=textureLod(tB,vUv,0.).rgb;
      c=max(mix(c,b,uGr.z),0.);
      if(wv>0.)c*=1.+.45*wv;if(uGlare.w>.001)c+=uGlare.rgb*uGlare.w*(smoothstep(.62,.10,abs(bd.x))*(exp(-abs(bd.y)*(70.+160.*abs(bd.x)))*exp(-abs(bd.x)*4.6)*1.5+exp(-abs(bd.y)*(260.+500.*abs(bd.x)))*exp(-abs(bd.x)*3.4)*2.)+exp(-bl*6.)*.8);
      // veiling glare and faint ghosts when the sun is in shot
      if(uSun.z>0.){vec2 d=(vUv-uSun.xy)*vec2(uPx.y/uPx.x,1.);float R=length(d);float vis=uSun.z;c+=vec3(1.,.78,.46)*vis*(.055*exp(-R*2.2));vec2 g=.5-(uSun.xy-.5);for(int i=0;i<4;i++){float k=float(i)*.36-.35;vec2 p=mix(vec2(.5),g,k*1.6);float z=length((vUv-p)*vec2(uPx.y/uPx.x,1.));float rr=.035+.03*float(i);c+=vec3(.55+.1*float(i),.75,.9-.15*float(i))*vis*.012*smoothstep(rr,rr*.72,z)*(.4+.6*smoothstep(rr*.5,rr,z));}}
      float e=texelFetch(tE,ivec2(0),0).r*uBias*mix(1.,.86,uSun.z);c*=e;c=mix(c,vec3(.42,.66,.72),sat(mist));c*=1.-uVig*smoothstep(.12,.62,r2)*.46;c+=uFlash;
      // menu backing: the picture is stopped down like a graduated filter, so a bright sky deepens instead of going grey
      if(uScr.x+uScr.z>0.){float a=1.-smoothstep(0.,uScr.y,vUv.x),b2=1.-smoothstep(0.,uScr.w,vUv.y);c*=exp2(-uScr.x*a-uScr.z*b2);}
      c=film(c);c=clamp((c-.034)/.966,0.,1.);float l=dot(c,vec3(.3,.6,.1));
      float n=h(gl_FragCoord.xy+fract(uT)*vec2(311.7,173.3))+h(gl_FragCoord.xy*1.31+fract(uT*1.7)*vec2(97.1,211.3))-1.;c+=n*uGrain*.017*(1.-.6*l)+(n)*.0022;c=mix(c,vec3(0),uFade);o=vec4(c,l);}

//! program fxaa pass
//! fs
uniform sampler2D t;uniform vec2 uPx;uniform float uSharp,uStar;float L(vec2 o){return dot(textureLod(t,vUv+o*uPx,0.).rgb,vec3(.299,.587,.114));}
      void main(){vec3 m=textureLod(t,vUv,0.).rgb;float M=dot(m,vec3(.299,.587,.114)),nw=L(vec2(-1,1)),ne=L(vec2(1,1)),sw=L(vec2(-1,-1)),se=L(vec2(1,-1));float lo=min(M,min(min(nw,ne),min(sw,se))),hi=max(M,max(max(nw,ne),max(sw,se)));
      vec3 blur=(textureLod(t,vUv+vec2(1,0)*uPx,0.).rgb+textureLod(t,vUv-vec2(1,0)*uPx,0.).rgb+textureLod(t,vUv+vec2(0,1)*uPx,0.).rgb+textureLod(t,vUv-vec2(0,1)*uPx,0.).rgb)*.25;
      if(uStar>.5&&lo<.020){o=vec4(m,1);return;}/* stars are single points: smoothing would turn each into a little cross */if(hi-lo<max(.06,hi*.14)){o=vec4(clamp(m+(m-blur)*uSharp,0.,1.),1);return;}
      vec2 d=vec2(-((nw+ne)-(sw+se)),((nw+sw)-(ne+se)));float red=max((nw+ne+sw+se)*.03125,.0078125),rc=1./(min(abs(d.x),abs(d.y))+red);d=clamp(d*rc,-6.,6.)*uPx;
      vec3 A=.5*(textureLod(t,vUv+d*(1./3.-.5),0.).rgb+textureLod(t,vUv+d*(2./3.-.5),0.).rgb),B=A*.5+.25*(textureLod(t,vUv-d*.5,0.).rgb+textureLod(t,vUv+d*.5,0.).rgb);float lb=dot(B,vec3(.299,.587,.114));o=vec4(lb<lo||lb>hi?A:B,1);}

//! program enlarge pass
//! fs
uniform sampler2D t;void main(){vec2 R=vec2(textureSize(t,0)),p=vUv*R,c=floor(p-.5)+.5,f=p-c;vec2 w0=f*(-.5+f*(1.-.5*f)),w1=1.+f*f*(-2.5+1.5*f),w2=f*(.5+f*(2.-1.5*f)),w3=f*f*(-.5+.5*f),w12=w1+w2;vec2 a=(c-1.)/R,b=(c+w2/w12)/R,d=(c+2.)/R;
      vec4 s=vec4(textureLod(t,vec2(b.x,a.y),0.).rgb,1.)*(w12.x*w0.y)+vec4(textureLod(t,vec2(a.x,b.y),0.).rgb,1.)*(w0.x*w12.y)+vec4(textureLod(t,b,0.).rgb,1.)*(w12.x*w12.y)+vec4(textureLod(t,vec2(d.x,b.y),0.).rgb,1.)*(w3.x*w12.y)+vec4(textureLod(t,vec2(b.x,d.y),0.).rgb,1.)*(w12.x*w3.y);vec3 q=s.rgb/s.a;
      ivec2 i=ivec2(c-.5),m=ivec2(R)-1;vec3 k0=texelFetch(t,clamp(i,ivec2(0),m),0).rgb,k1=texelFetch(t,clamp(i+ivec2(1,0),ivec2(0),m),0).rgb,k2=texelFetch(t,clamp(i+ivec2(0,1),ivec2(0),m),0).rgb,k3=texelFetch(t,clamp(i+1,ivec2(0),m),0).rgb;o=vec4(clamp(q,min(min(k0,k1),min(k2,k3)),max(max(k0,k1),max(k2,k3))),1.);}
