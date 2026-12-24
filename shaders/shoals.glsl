//! program sand lit
//! world wet
//! decl
uniform sampler2D tN2,tG;
#include "shoals_swash"
//! surf
vec3 P=vW;float d=length(uCam-P),n1=fbm(P.xz*.11),n2=vnoise(P.xz*.9),n3=vnoise(P.xz*3.7),y=P.y+(n1-.5)*.25;
    vec3 dry=mix(vec3(.70,.615,.475),vec3(.86,.785,.655),n1*.7+n2*.3)*(.94+.12*n3);
    // above the reach of the tide: vines, fallen fronds and thin grass, thicker towards the middle
    float gr=smoothstep(1.15,2.3,y+(n1-.5)*1.7+(n2-.5)*.7),lit=dot(texture(tG,P.xz*.16).rgb,vec3(.33));vec3 veg=mix(vec3(.13,.115,.052),vec3(.075,.105,.030),smoothstep(.3,.7,vnoise(P.xz*.33+7.)))*(.45+4.5*lit);dry=mix(dry,veg,gr*smoothstep(.02,.12,lit+gr*.10-.02)*.92);
    float wr=exp(-sq((y-.88-.10*n2)/.045))*smoothstep(.45,.7,vnoise(P.xz*vec2(.7,.8)+3.));dry*=1.-.62*wr;
    // where the last waves have been it stays dark, then shines; the film itself ends in a line of foam
    float run=swash(P.xz),wet=smoothstep(.46,.20,y),film=smoothstep(.05,-.03,P.y-run);s.albedo=dry*mix(vec3(1.),vec3(.60,.575,.54),wet);s.rough=mix(.94,mix(.42,.10,film),wet);s.spec=vec3(mix(.03,.045,wet));
    vec2 e=vec2(.35,0.);vec2 g=(vec2(vnoise((P.xz+e.xy)*.9)-n2,vnoise((P.xz+e.yx)*.9)-n2)*.34+(texture(tN2,P.xz*.07).xy-.5)*.40*smoothstep(260.,40.,d))*(1.-.92*wet);s.N=normalize(s.N+vec3(-g.x,0.,-g.y)*.55);
    float lace=smoothstep(.45,.75,vnoise(P.xz*2.3+uTime*.05)*.6+vnoise(P.xz*6.1)*.4),fo=exp(-sq((P.y-run)/.030))*(.35+.65*lace)+film*lace*.35*smoothstep(-.35,0.,P.y-run);s.albedo=mix(s.albedo,vec3(.78),sat(fo)*.85);s.rough=mix(s.rough,.75,sat(fo));
    s.shadow=1.;s.extra=uSunE*vec3(1.,.9,.72)*.012;

//! program palm scene
//! world wet
//! state cull=none blend=one,zero,zero,zero a2c
//! variant CUT=.06
//! variant CUT=.45
//! vs
#include "shoals_palm_v"
//! fs
in vec3 vW,vN;in vec4 vT;in float vS;void main(){if(vW.y<uClipY)discard;float al=1.;vec3 V=normalize(uCam-vW),N=normalize(vN);if(dot(N,V)<0.)N=-N;Surf s=newSurf(N);
    if(vT.x<.5){float r=vT.y*34.+vnoise(vec2(vT.z*6.,vT.y*30.))*.5,k=abs(fract(r)-.5)*2.;float lod=smoothstep(.4,1.2,fwidth(r));s.albedo=mix(vec3(.19,.165,.135),vec3(.105,.088,.070),mix(smoothstep(.55,1.,k),.4,lod))*(.75+.5*vnoise(vec2(vT.z*8.,vT.y*50.)));s.rough=.85;s.ao=mix(.55,1.,smoothstep(1.,.86,vT.y));}
    else{float l=vT.y,x=abs(vT.z),q=l*42.-x*2.1+vS*9.,fw=fwidth(q),wd=.86-.44*x*x-.25*smoothstep(.75,1.,l),e=wd*.5-abs(fract(q)-.5);al=mix(sat(e/max(fw,.02)+.5),wd*.92,smoothstep(.35,1.,fw));al*=smoothstep(1.02,.93,x+.10*fract(floor(q)*.618));if(x<.035)al=1.;if(al<CUT)discard;
      float old=mix(fract(vT.w*7.7+vS*3.),vT.w,.75),br=smoothstep(.90,1.,old+.12*(fract(vS*17.)-.5));vec3 g=mix(vec3(.080,.112,.032),vec3(.046,.076,.026),old)*(.80+.45*fract(vS*31.+vT.w*5.));g=mix(g,vec3(.15,.12,.045),.35*x*x+.25*smoothstep(.7,1.,l));g=mix(g,vec3(.17,.115,.055),br);if(x<.05)g=mix(g,vec3(.17,.16,.06),.7);s.albedo=g;s.rough=.42;s.spec=vec3(.045);s.trans=.55*(1.-br*.6);s.ao=mix(.42,1.,smoothstep(0.,.45,l))*mix(1.,.75,old);}
    s.Ng=N;vec3 c=shade(s,vW);oCol=vec4(min(applyFog(c,vW),vec3(40.)),uRefl>.5?1.:al);}

//! program palm_depth scene
//! world wet
//! state cull=none color_write=0
//! define SHADOW
//! vs
#include "shoals_palm_v"
//! fs
void main(){oCol=vec4(1.);}

//! program shoal_height scene
//! world wet
//! state cull=none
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

//! program shoal_blur pass
//! world wet
//! fs
uniform sampler2D t;uniform vec2 d;uniform float uCut;void main(){vec2 s=vec2(0),w=vec2(0);for(int i=-24;i<=24;i++){float x=float(i);vec2 k=vec2(exp(-x*x/22.),exp(-x*x/150.));s+=k*textureLod(t,vUv+d*x,0.).rg;w+=k;}s/=w;/* the port, the old waterfront and the harbour are dredged */if(uCut>.5){vec2 p=(vUv-.5)*26000.0;p.x=-p.x;s*=1.-.92*max(smoothstep(1180.,1020.,abs(p.x+330.))*smoothstep(-2360.,-2200.,p.y)*smoothstep(-1700.,-1900.,p.y),smoothstep(620.,430.,length((p-vec2(-120.,-2800.))*vec2(1.,.9))));}o=vec4(s,0,1);}
