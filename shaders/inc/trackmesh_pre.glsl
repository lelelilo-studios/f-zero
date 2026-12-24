in vec3 vT;in vec4 vS;uniform sampler2D tTrack,tAsph,tAsphN,tAsphR,tBanner;uniform float uLen,uStart,uPace;uniform vec4 uBlob[8],uGlow[8],uTube;uniform vec2 uGap,uTunnel,uLoop,uCork,uSea,uSea2;uniform vec4 uOn;
#ifdef DRY
uniform sampler2D tAmb;/* along the road: what rock and sky send down on it, from its right, from its left; and how much sun, sky and sand there is */
vec4 amb(float S,float row){return textureLod(tAmb,vec2(S/uLen,(row+.5)/4.),0.);}
/* sand on the move: thin ribbons that snake along the ground with the wind, bunch up, and break */
float snakes(vec2 p){vec2 w=vec2(.866,-.5);float a=dot(p,w),b=dot(p,vec2(.5,.866));b+=2.2*vnoise(vec2(a*.05-uTime*.9,b*.10))+.7*vnoise(vec2(a*.21-uTime*4.2,b*.4));float n=vnoise(vec2(b*.85,a*.030-uTime*.80))*.62+vnoise(vec2(b*2.3+9.,a*.075-uTime*1.95))*.38,g=smoothstep(.35,.75,vnoise(vec2(a*.012-uTime*.31,b*.02+4.)));return smoothstep(.60,.86,n)*g*(.35+.65*smoothstep(.3,.7,vnoise(vec2(a*.11-uTime*2.9,b*.6+3.))));}
uniform vec4 uBeamA[13],uBeamB[13],uPool[20];uniform vec2 uPoolS,uGaps[3];uniform vec2 uCaveS;
vec3 hueB(float q){vec3 a=vec3(.05,.56,.92),b=vec3(.12,.30,1.),c=vec3(.50,.16,1.),d=vec3(1.,.24,.46);float x=clamp(q,0.,.999)*3.;return x<1.?mix(a,b,x):x<2.?mix(b,c,x-1.):mix(c,d,x-2.);}
/* the great crystals that span the cave, seen in the polished road: how near the mirrored ray passes to each of them */
vec3 beams(vec3 P,vec3 R,float soft){vec3 o=vec3(0);for(int i=0;i<13;i++){vec3 A=uBeamA[i].xyz,b=uBeamB[i].xyz-A,r=P-A;if(dot(r,r)>90000.)continue;float e=dot(b,b),f=dot(b,r),c=dot(R,r),k=dot(R,b),t=max(0.,(k*f-c*e)/max(e-k*k,1e-3)),u=sat((k*t+f)/e);t=max(0.,k*u-c);float w=uBeamA[i].w,g=w+soft*t,q=length(P+R*t-A-b*u);o+=mix(hueB(uBeamB[i].w),vec3(.8,.85,1.),.35)*exp(-sq(q/g))*w/g;}return o;}
#endif
float bar(float x,float c,float w){float f=fwidth(x)*.75+1e-4;return smoothstep(w+f,w-f,abs(x-c))*min(1.,w*2./max(f*2.,1e-4)+.0);}
float rep(float x,float p){return (fract(x/p+.5)-.5)*p;}
/* where the open road goes through the surface the sea runs up it and falls back: a torn line of foam that never lies still, and milky water below it */
#ifdef DRY
float washed(float S,vec3 P){return 0.;}
#else
float washed(float S,vec3 P){if(S<uSea2.x-16.||S>uSea2.y+16.||abs(P.y)>6.)return 0.;vec2 q=P.xz;float y=P.y-(vnoise(q*.15+uTime*.23)-.5)*1.9-(vnoise(q*.52-uTime*.5)-.5)*.9-.22*sin(uTime*1.3+q.x*.2),n=smoothstep(.34,.64,vnoise(q*1.2+vec2(0.,uTime*.7))*.6+vnoise(q*3.1-uTime*.4)*.4);return sat(exp(-sq(y/.40))*(.55+.6*n)+(y<0.?smoothstep(-4.6,-.2,y)*(.22+.80*n):smoothstep(1.3,0.,y)*n*.45));}
#endif
// the Halo has its own light: both sides alike, the colour of the inside of a shell
float halo(float S){return max(smoothstep(uLoop.x-80.,uLoop.x+10.,S)*smoothstep(uLoop.y+80.,uLoop.y-10.,S),smoothstep(uCork.x-80.,uCork.x+10.,S)*smoothstep(uCork.y+80.,uCork.y-10.,S));}
vec3 nacre(float x){return mix(vec3(1.,.93,.86),.62+.38*cos(6.2832*(x+vec3(0.,.33,.62))),.62);}
/* how brightly the glass at S is lit by whoever is on it: it wakes just ahead of a nose and dies away slowly behind */
float woken(float S,vec3 P){float d=S-uOn.x,w=(d>0.?exp(-d/13.):exp(d/70.))*step(.5,uOn.z+1.);for(int i=0;i<8;i++){vec3 q=P-uBlob[i].xyz;w=max(w,exp(-dot(q,q)/170.)*uBlob[i].w*1.3);}return min(w,1.);}
vec3 stripLight(float s,float side){vec3 c=side<0.?LITE_L:LITE_R;float h=halo(s);return h>0.?mix(c,nacre(s*.013-uTime*.12)*(.42+.58*pow(.5+.5*sin(s*.20-uTime*6.),3.)),h):c;}
/* cracks between shards: x distance to the nearest crack, y which shard */
vec2 shards(vec2 p){vec2 i=floor(p),f=p-i,mr=vec2(0),mg=vec2(0);float m=9.;for(int a=-1;a<2;a++)for(int b=-1;b<2;b++){vec2 g=vec2(a,b),o=vec2(hash12(i+g+3.1),hash12(i+g+47.7))*.86+.07,r=g+o-f;float d=dot(r,r);if(d<m){m=d;mr=r;mg=g;}}float k=hash12(i+mg+11.3);m=9.;for(int a=-2;a<3;a++)for(int b=-2;b<3;b++){vec2 g=mg+vec2(a,b),o=vec2(hash12(i+g+3.1),hash12(i+g+47.7))*.86+.07,r=g+o-f;if(dot(mr-r,mr-r)>1e-5)m=min(m,dot(.5*(mr+r),normalize(r-mr)));}return vec2(m,k);}
