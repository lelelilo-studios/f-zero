#define PI 3.14159265
uniform float uTime; uniform vec3 uSunDir, uSunE, uSH[9]; uniform sampler2D uEnv, uHorizon, tNz; uniform vec2 uEnc; uniform vec4 uFog; uniform vec3 uCam,uSunW,uLampC;uniform vec4 uLamp,uOrb;uniform vec3 uVy,uHaze;uniform float uDive,uSunK,uSink,uFroth,uPit;uniform vec4 uCav; uniform float uRefl, uClipY, uShadowOn, uMaxL, uRH;
#ifdef DRY
#define SEA0 -1e6
uniform vec3 uAmb[4];uniform mat3 uAmbF;uniform vec4 uDust;
/* light from the rock and the sky round the craft, by the way a surface faces */
vec3 ambCube(vec3 n){vec3 q=n*uAmbF,w=q*q;return uAmb[1]*(q.x>0.?w.x:0.)+uAmb[2]*(q.x>0.?0.:w.x)+(uAmb[1]+uAmb[2])*.5*w.z+uAmb[q.y>0.?0:3]*w.y;}
/* from the bottom of a slot only the strip overhead is sky */
float skySeen(vec3 d,float vis){float a=asin(clamp(vis,.02,1.)),p=abs(atan(dot(d,uAmbF[0]),max(dot(d,uAmbF[1]),-.2)+1e-4));return smoothstep(a+.30,a-.16,p);}
#else
#define SEA0 0.
#endif
#define PX(D) ((D)*2./(projectionMatrix[1][1]*uRH)) /* vertex shaders only: how wide one drawn pixel is at distance D. Threads thinner than that break into dots, so they are drawn wider and fainter */
/* the altitude a place on the road stands for. True to the metre up to uVy.x; from there on it runs ahead of the road, and by the top it is at the edge of space */
float vy(float y){float t=clamp((y-uVy.x)/(uVy.y-uVy.x),0.,1.);return y+uVy.z*(exp(4.5*t)-1.-4.5*t)/84.517;}
/* and so whatever is more than a few hundred metres under the eye is seen as far down as it stands for: the road one has climbed falls away to a thread that ends on the real map */
vec3 sink(vec3 P){float d=uCam.y-P.y;if(uSink<.5||uCam.y<uVy.x||d<450.)return P;P.y=uCam.y-mix(d,vy(uCam.y)-vy(P.y),max(smoothstep(450.,2200.,d),smoothstep(1000.,450.,P.y)));return P;}
#ifdef DRY
#define LITE_L vec3(.05,.86,.90)
#define LITE_R vec3(.62,.24,1.)
#else
#define LITE_L vec3(.10,.72,1.)
#define LITE_R vec3(1.,.42,.08)
#endif
float gSk=0.; /* by how much this very point has been let down. Its own place on the map stays as it was, for texture and shadow */
float sat(float x){return clamp(x,0.,1.);} vec3 sat(vec3 x){return clamp(x,0.,1.);} float sq(float x){return x*x;}
float hash12(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec2 hash22(vec2 p){vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));q+=dot(q,q.yzx+33.33);return fract((q.xx+q.yz)*q.zy);}
float vnoise(vec2 p){vec2 i=floor(p),f=p-i;return textureLod(tNz,(i+f*f*(3.-2.*f)+.5)/256.,0.).r;}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<4;i++){s+=a*vnoise(p);p=mat2(1.6,1.2,-1.2,1.6)*p+7.3;a*=.5;}return s;}
vec3 decodeHDR(vec3 c){return (exp2(c*log2(1.+uEnc.x*uEnc.y))-1.)/uEnc.x;}
// The sky photo was taken mid-afternoon. This turns it into the last hour of sun: gold on cloud faces and along the horizon, a little rose in their shade, a quieter blue.
#ifdef DRY
vec3 lateSun(vec3 c,vec3 d){return c;}
#else
vec3 lateSun(vec3 c,vec3 d){float cl=smoothstep(.58,.98,c.r/max(c.b,1e-4)),l=dot(c,vec3(.2126,.7152,.0722));vec2 h=normalize(d.xz+vec2(1e-5,0)),su=normalize(uSunDir.xz);float t=.5+.5*dot(h,su),hz=exp(-abs(d.y)*5.);
  vec3 gold=mix(vec3(1.10,.965,.84),vec3(1.20,.945,.73),t),rose=vec3(1.07,.945,.985);c*=mix(vec3(.90,.955,.93),mix(rose,gold,smoothstep(.25,.95,l)),cl);return c*mix(vec3(1),gold,hz*.62*(1.-.5*cl));}
#endif
vec2 octUV(vec3 d){d/=abs(d.x)+abs(d.y)+abs(d.z);vec2 p=d.y>=0.?d.xz:(1.-abs(d.zx))*vec2(d.x>=0.?1.:-1.,d.z>=0.?1.:-1.);return p*.5+.5;}
vec3 envLevel(vec2 u,float l){u=(clamp(u*128.,.5,127.5))/128.;return texture(uEnv,vec2(u.x,(l+u.y)/7.)).rgb;}
/* in space there is only the planet below and its thin bright edge; all the rest is black */
vec3 orbEnv(vec3 d,float r){float dip=-sqrt(uOrb.x*(12742.+uOrb.x))/(6371.+uOrb.x),w=.03+r*.7,b=smoothstep(dip+w,dip-w,d.y),s=dot(normalize(d.xz+1e-4),normalize(uSunDir.xz))*.5+.5;return mix(vec3(.0015),mix(vec3(.10,.16,.26),vec3(.62,.62,.58),s*s),b)+vec3(.35,.62,1.)*exp(-sq((d.y-dip)/(.02+r*.5)))*.35*(.3+s)/(1.+r*14.);}
vec3 envSample(vec3 d,float r){if(uOrb.y>.995)return orbEnv(d,r);
  float l=r<.12?r/.12:r<.25?1.+(r-.12)/.13:r<.4?2.+(r-.25)/.15:r<.55?3.+(r-.4)/.15:r<.75?4.+(r-.55)/.2:5.+(r-.75)/.25;
  l=clamp(l,0.,6.);vec2 u=octUV(d);float a=floor(l);vec3 c=lateSun(mix(envLevel(u,a),envLevel(u,min(a+1.,6.)),l-a),d);return uOrb.y>0.?mix(c,orbEnv(d,r),uOrb.y):c;}
vec3 irradiance(vec3 n){vec3 e=max(vec3(0),uSH[0]*.282095+uSH[1]*.488603*n.y+uSH[2]*.488603*n.z+uSH[3]*.488603*n.x+uSH[4]*1.092548*n.x*n.y+uSH[5]*1.092548*n.y*n.z+uSH[6]*.315392*(3.*n.y*n.y-1.)+uSH[7]*1.092548*n.x*n.z+uSH[8]*.546274*(n.x*n.x-n.z*n.z));return uOrb.y>0.?mix(e,vec3(.42,.52,.66)*(.10+.62*(.5-.5*n.y))*3.3+.06,uOrb.y):e;}
vec3 horizonColor(vec3 d){float a=atan(d.z,d.x)/(2.*PI)+.5;return lateSun(decodeHDR(textureLod(uHorizon,vec2(a,.5),0.).rgb),vec3(d.x,0.,d.z));}
// ---- under the sea. What light is left at a depth, the net of bright lines the waves focus, and the blue the water itself gives back along a ray
vec3 sub(vec3 P){return P.y<SEA0?exp(P.y*vec3(.034,.0135,.0048))*mix(vec3(1.),vec3(.86,.94,1.16),sat(-P.y*.05)):vec3(1);}
float caustic(vec3 P){vec2 q=(P.xz-uSunW.xz/max(uSunW.y,.2)*P.y)*.115;q+=(vec2(vnoise(q*.7+uTime*.11),vnoise(q*.7+31.-uTime*.09))-.5)*1.5;float a=1.-abs(2.*vnoise(q*1.9+uTime*.22)-1.),b=1.-abs(2.*vnoise(mat2(.76,.65,-.65,.76)*q*2.3-uTime*.19)-1.),c=min(a,b);return c*c*c*c*3.2;}
vec3 seaGlow(vec3 d){float dep=max(-uCam.y,0.),up=sat(d.y*.5+.5);vec3 c=mix(vec3(.0006,.0042,.0150),vec3(.006,.074,.142),pow(up,2.6));c+=vec3(.022,.165,.205)*pow(sat(d.y*1.05),1.25);c+=vec3(.004,.050,.050)*exp(-dep*.09)*(.45+.55*up);/* near the surface the sea is green rather than blue */float m=sat(dot(d,uSunW));c+=vec3(.05,.17,.205)*(.40*pow(m,4.)+.9*pow(m,18.));return c*exp(-dep*vec3(.016,.0042,.0026));}
/** water full of air, just after something went through the surface: one sees a few metres, then further and further as the bubbles rise and thin out. uFroth: per metre */
/* uCav: a craft at speed runs in a pocket it tears open itself, and trails it as far as the eye: along that line one looks through little foam, and past the craft at the pocket's dark inside */
vec3 milk(vec3 c,vec3 d,float D){if(uFroth<.0004)return c;vec2 q=octUV(d)*21.;float n=vnoise(q+uTime*vec2(1.7,-2.3))*.62+vnoise(q*2.9-uTime*vec2(3.1,1.9))*.38,pk=0.,L=length(uCav.xyz-uCam);if(uCav.w>.01){vec3 s=uCav.xyz-uCam;float r=length(d*dot(s,d)-s);pk=smoothstep(6.4,1.5,r+(n-.5)*2.6)*uCav.w*step(0.,dot(s,d));}float De=mix(D,D*.10+max(D-L-5.,0.)*.55,pk),F=1.-exp(-De*De/(De+9.)*uFroth*(.25+1.6*n*n+.35*n)),up=sat(d.y*.5+.62),m=sat(dot(d,uSunW));
  vec3 w=mix(vec3(.020,.125,.160),vec3(.40,.70,.74),up*up);w=mix(w,vec3(dot(w,vec3(.2,.5,.3)))*vec3(1.02,1.06,1.10)*1.25,smoothstep(.02,.34,uFroth)*.50);w*=1.-.45*pk;c+=vec3(.010,.050,.062)*pk*smoothstep(1.,5.,D-L);/* the first moment is all air, and air is white; the green of the sea comes through as it thins */return mix(c,(w+vec3(.55,.60,.52)*pow(m,3.))*(.76+.48*n)*exp(uCam.y*.014),F);}
vec3 waterFog(vec3 col,vec3 P,float L){vec3 T=exp(-L*vec3(.0330,.0112,.0074)),d=P-uCam;float D=max(length(d),.01);d/=D;return milk(col*T+seaGlow(d)*(1.-T),d,D);}
/** metres of the way from the eye to P that lie in the water; the eye sits in the dry inside the tube */
float wetPath(vec3 P){vec3 d=P-uCam;float L=length(d),f=uCam.y>0.?sat(-P.y/max(uCam.y-P.y,1e-3)):1.;return max(0.,L*f-14.);}
// Aerial perspective: exponential-height haze that converges on the real horizon colour of the sky photo.
#ifdef DRY
/* fine dust, thickest over the floor of the rift, paler towards the sun; near the storm more of it, and browner */
vec4 fogAt(vec3 P){vec3 d=P-uCam;float L=length(d);d/=max(L,1e-3);float m=sat(dot(d,uSunDir)),b=uFog.y,k=clamp(d.y*L*b,-40.,40.),f=abs(k)<1e-3?1.:(1.-exp(-k))/k,od=uFog.x*exp(-max(uCam.y,0.)*b)*f*L*uFog.z,du=uDust.w*L;vec3 c=horizonColor(d)*mix(vec3(.80,.74,.74),vec3(1.),smoothstep(-.2,.9,m))+uSunE*(.030*pow(m,5.)+.070*pow(m,40.));return vec4(mix(c,uDust.rgb*(1.+1.4*pow(m,6.))*(uDust.w>1e-5?.58+.84*vnoise(vec2(d.x*2.1+d.y*3.+uTime*.55,d.z*2.1+d.y*4.-uTime*.35)):1.),du/max(du+od,1e-5)),od+du);}
#else
vec4 fogAt(vec3 P){vec3 d=P-uCam;float L=length(d);d/=max(L,1e-3);float hi=0.;if(uOrb.w>0.){/* high up: haze by the kilometre, by how much air lies on the way */float h0=uOrb.x,h1=max(h0+d.y*L*.001,0.),dh=max(abs(h0-h1),.02);hi=L*.001*(.0135*8.*abs(exp(-h1/8.)-exp(-h0/8.))+.022*1.4*abs(exp(-h1/1.4)-exp(-h0/1.4)))/dh*uFog.z;}float m=sat(dot(d,uSunDir));vec3 hc=uHaze*(1.+1.6*pow(m,5.));if(uOrb.w>.999)return vec4(hc,hi);float b=uFog.y,y0=max(uCam.y,0.),k=clamp(d.y*L*b,-40.,40.);float f=abs(k)<1e-3?1.:(1.-exp(-k))/k;float od=uFog.x*exp(-y0*b)*f*L;if(uRefl>.5)od=uFog.x*exp(-max(P.y,0.)*b*.5)*L*sat(P.y/max(P.y-uCam.y,.01));
  vec3 c=horizonColor(d)*vec3(.84,.945,1.10);c+=uSunE*(.023*pow(m,6.)+.065*pow(m,64.));od*=uFog.z;if(uOrb.w>0.){od*=1.-uOrb.w;hi*=uOrb.w;c=mix(c,hc,hi/max(od+hi,1e-6));od+=hi;}return vec4(c,od);}
#endif
