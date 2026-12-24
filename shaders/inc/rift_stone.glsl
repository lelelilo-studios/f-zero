uniform sampler2D tBeds,tCliff,tSmooth,tSand;uniform float uTop;
#include "rift_beds"
vec3 lean(sampler2D t,vec3 p,vec3 w,out vec3 g){vec3 dx=dFdx(p),dy=dFdy(p);vec3 c=vec3(0);g=vec3(0);if(w.x>0.){vec3 a=textureGrad(t,p.zy,dx.zy,dy.zy).rgb;g+=vec3(0,a.y-.5,a.x-.5)*w.x;c+=a*w.x;}if(w.y>0.){vec3 a=textureGrad(t,p.xz,dx.xz,dy.xz).rgb;g+=vec3(a.x-.5,0,a.y-.5)*w.y;c+=a*w.y;}if(w.z>0.){vec3 a=textureGrad(t,p.xy,dx.xy,dy.xy).rgb;g+=vec3(a.x-.5,a.y-.5,0)*w.z;c+=a*w.z;}return c;}
float n3(vec3 p,vec3 w){float c=0.;if(w.x>0.)c+=vnoise(p.zy)*w.x;if(w.y>0.)c+=vnoise(p.xz)*w.y;if(w.z>0.)c+=vnoise(p.xy)*w.z;return c;}
float line1(float x,float s){return vnoise(vec2(x,s));}
/* one set of leaves: thin beds, light and dark, seen from as far as they are still wider than a pixel */
float leaves(float x,float s,float f){return (line1(x*f,s)-.5)*smoothstep(.9,.25,fwidth(x)*f);}
/* stones lying close, each with its own size, tone and tilt. xy: which way its skin leans here, z: tone, w: 0 in the gaps between them */
vec4 scree(vec2 p){p+=(vec2(vnoise(p*3.1),vnoise(p*3.1+19.))-.5)*.34;vec2 n=floor(p),f=p-n;float m=9.;vec4 o=vec4(0);for(int j=-1;j<2;j++)for(int i=-1;i<2;i++){vec2 g=vec2(i,j),c=n+g;float h=hash12(c+3.),h2=hash12(c+71.);vec2 r=g+vec2(hash12(c),hash12(c+57.))*.8+.1-f;float an=h2*6.283;vec2 q=vec2(r.x*cos(an)+r.y*sin(an),r.y*cos(an)-r.x*sin(an))*vec2(1.,1.35);float R=.34+.42*h*h,d=max(abs(q.x)*.86+abs(q.y)*.5,max(abs(q.y),abs(q.x)*.92))/R;if(d<m){m=d;o=vec4(-r/R*(.35+.65*smoothstep(.35,1.,d))+(vec2(h,h2)-.5)*.7,h2,smoothstep(1.16,.74,d));}}return o;}
/* sand: broad soft tone, ripples that run across the wind and wander, a few larger waves under them. N0 the lie of the land */
void sandy(vec3 P,vec3 N0,float d,out vec3 alb,out vec3 N,out float rough){
  float big=fbm(P.xz*.011),mid=vnoise(P.xz*.09+3.);alb=mix(vec3(.545,.275,.140),vec3(.690,.415,.250),smoothstep(.25,.75,big))*(.90+.20*mid);
  float lee=smoothstep(.80,.93,N0.y);vec2 wd=normalize(vec2(-.86,.5)),q=P.xz;q+=vec2(vnoise(P.xz*.07),vnoise(P.xz*.07+31.))*9.;float a=dot(q,wd)+1.6*vnoise(q*.23+7.)+.35*vnoise(q*1.1);
  N=N0;float px=max(fwidth(a),1e-4);
  {float f=.62,ph=a*f+.8*vnoise(P.xz*.05),k=smoothstep(.7,.2,px*f)*lee;float s=sin(ph*6.2832),c=cos(ph*6.2832);N.xz-=wd*c*.085*k;alb*=1.+.085*s*k;}
  if(d<150.){/* a ripple is a small dune: a long back, a short lee, and no corner anywhere, so the light goes over it in tones and not in stripes. Here they stand high, there they are nearly blown flat */float f=3.7,ph=(a*f+.9*vnoise(q*.6)+.25*vnoise(q*2.3))*6.2832,k=smoothstep(.38,.09,px*f)*lee*smoothstep(.2,.55,vnoise(P.xz*.035+11.)+.25)*mix(.45,1.,vnoise(q*vec2(.55,.8)+23.)),y=ph-.5*sin(ph);N.xz-=wd*cos(y)*(1.-.5*cos(ph))*.135*k;alb*=1.+.05*sin(y)*k;
    vec3 g=texture(tSand,P.xz*.41).rgb;float kn=smoothstep(150.,25.,d);N.xz+=(g.rg-.5)*.55*kn;alb*=mix(1.,.45+1.1*g.b,.5*kn);}
  // where the wind has carried off the sand it leaves what it could not lift: a pavement of gravel and small stones, darker than the sand between
  float open=smoothstep(-2620.,-2380.,P.z)+smoothstep(700.,1250.,P.x),gv=smoothstep(.50,.70,fbm(P.xz*.017+5.)+.16*(mid-.5))*lee*(.25+.75*sat(open));if(gv>.01){vec2 q2=P.xz*1.05;float pq=fwidth(q2.x)+fwidth(q2.y),k2=smoothstep(1.1,.3,pq),k1=smoothstep(1.1,.3,pq*.27);vec4 c2=k2>0.?scree(q2):vec4(0,0,.5,.6),c1=k1>0.?scree(q2*.27+3.):vec4(0,0,.5,.6);float st=step(.38,fract(c2.z*5.3))*c2.w*k2,b1=step(.70,fract(c1.z*7.7))*c1.w*k1;vec3 g=mix(vec3(.30,.175,.13),vec3(.42,.29,.23),fract(c2.z*3.1));alb=mix(alb,mix(vec3(.40,.245,.165),g,st)*(1.-.35*k2*(1.-st)*c2.w),gv*.8);alb=mix(alb,vec3(.34,.185,.13)*(.6+.8*fract(c1.z*3.3)),b1*gv);N.xz+=(c2.xy*.5*st+c1.xy*.9*b1)*gv;}
  N=normalize(N);rough=.93;}
