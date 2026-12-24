// what the big cloud puts between the eye and something L metres away: four stored distances, and Beer's law in between
uniform sampler2D uClT;uniform vec4 uClD;uniform vec3 uClR;uniform vec2 uClE;uniform float uClF;
vec4 clQ(vec2 u,float i){return textureLod(uClT,(clamp(u,uClE,1.-uClE)+vec2(mod(i,2.),floor(i*.5)))*.5,0.);}
vec3 veil(vec3 c,float L){if(uClR.z<.5||L<=uClD.x)return c;vec2 u=gl_FragCoord.xy*uClR.xy;vec4 a=vec4(0,0,0,1),b;float f;if(L<uClD.y){b=clQ(u,0.);f=(L-uClD.x)/(uClD.y-uClD.x);}else if(L<uClD.z){a=clQ(u,0.);b=clQ(u,1.);f=(L-uClD.y)/(uClD.z-uClD.y);}else if(L<uClD.w){a=clQ(u,1.);b=clQ(u,2.);f=(L-uClD.z)/(uClD.w-uClD.z);}else{a=clQ(u,2.);b=clQ(u,3.);f=sat((L-uClD.w)/(uClF-uClD.w));}
  float T=exp(mix(log(max(a.a,1e-4)),log(max(b.a,1e-4)),f)),w=a.a-b.a>1e-4?(a.a-T)/(a.a-b.a):0.;return c*T+mix(a.rgb,b.rgb,w);}
/* how much of a lamp's own light gets here: the thicker the cloud, the more of it is spread out instead of arriving */
float veilT(float L){if(uClR.z<.5||L<=uClD.x)return 1.;vec2 u=gl_FragCoord.xy*uClR.xy;float a=clQ(u,0.).a,b=clQ(u,1.).a,c=clQ(u,2.).a;return L<uClD.y?mix(1.,a,(L-uClD.x)/(uClD.y-uClD.x)):L<uClD.z?mix(a,b,(L-uClD.y)/(uClD.z-uClD.y)):mix(b,c,sat((L-uClD.z)/(uClD.w-uClD.z)));}
vec3 applyFog(vec3 col,vec3 P){if(uPit>.5&&uCam.y>0.&&P.y<SEA0&&uRefl<.5){/* the open road, seen through the surface it runs down under */float W=length(P-uCam)*sat(-P.y/max(uCam.y-P.y,1e-3));return waterFog(col,P,W*1.9);}if(P.y<SEA0-2.5&&uRefl<.5)return waterFog(col,P,max(0.,length(P-uCam)-110.)*.8);/* road, craft and sparks down here stand in the same dry air as the eye, until the tube bends away */float L=length(P-uCam);/* how far it is from the height the eye stands for: that is what the cloud's distances were taken from */P.y+=gSk;vec4 f=fogAt(P);
#ifdef DRY
vec3 T=exp(-f.w*vec3(.92,1.,1.12));
#else
vec3 T=exp(-f.w*vec3(.86,1.,1.22));
#endif
return veil(col*T+f.rgb*(1.-T),L);}
uniform highp sampler2DShadow uShadowS,uShadow0,uShadow1;uniform mat4 uShadowMS,uShadowM0,uShadowM1;uniform vec4 uShadowTS,uShadowT0,uShadowT1; // T: 1/w,1/h, texel metres, bias
float pcf(highp sampler2DShadow t,vec3 p,vec2 px){ // 9-tap bilinear tent (Castano)
  vec2 uv=p.xy/px-.5,b=floor(uv),f=uv-b;vec2 w0=3.-2.*f,w1=1.+2.*f;vec2 o0=(2.-f)/w0-1.,o1=f/w1+1.;b=(b+.5)*px;o0*=px;o1*=px;
  return (w0.x*w0.y*texture(t,vec3(b+o0,p.z))+w1.x*w0.y*texture(t,vec3(b+vec2(o1.x,o0.y),p.z))+w0.x*w1.y*texture(t,vec3(b+vec2(o0.x,o1.y),p.z))+w1.x*w1.y*texture(t,vec3(b+o1,p.z)))/16.;}
#ifdef ROAD
/* what throws a shadow on the road from far off throws a soft one: five texels wide, so a low sun does not draw the map's own steps */
float pcf5(highp sampler2DShadow t,vec3 p,vec2 px){vec2 uv=p.xy/px-.5,b=floor(uv),f=uv-b,w[3]=vec2[3](4.-3.*f,vec2(7.),1.+3.*f),o[3];o[0]=(3.-2.*f)/w[0]-2.;o[1]=(3.+f)/7.;o[2]=f/w[2]+2.;b=(b+.5)*px;float s=0.;for(int i=0;i<3;i++)for(int j=0;j<3;j++)s+=w[i].x*w[j].y*texture(t,vec3(b+vec2(o[i].x,o[j].y)*px,p.z));return s/144.;}
#define PCFS pcf5
#endif
#ifndef PCFS
#define PCFS pcf
#endif
float inside(vec3 p){vec2 e=step(vec2(.002),p.xy)*step(p.xy,vec2(.998));return e.x*e.y*step(p.z,.9999);}
float sunShadow(vec3 P,vec3 N){if(uShadowOn<.5)return 1.;float nl=dot(N,uSunDir),s=1.;float o=sqrt(sat(1.-nl*nl));if(P.y<SEA0-2.5&&uRefl<.5){vec3 q=(uShadowM0*vec4(P+N*uShadowT0.z*(.6+1.8*o)+uSunDir*uShadowT0.w,1)).xyz;return inside(q)>.5?pcf(uShadow0,q,uShadowT0.xy):1.;}
  vec3 p=(uShadowMS*vec4(P+N*uShadowTS.z*(.6+1.6*o)+uSunDir*uShadowTS.w,1)).xyz;if(inside(p)>.5)s=PCFS(uShadowS,p,uShadowTS.xy);
  if(uRefl<.5){
  p=(uShadowM0*vec4(P+N*uShadowT0.z*(.6+1.8*o)+uSunDir*uShadowT0.w,1)).xyz;if(inside(p)>.5){s=min(s,pcf(uShadow0,p,uShadowT0.xy));}
  else{p=(uShadowM1*vec4(P+N*uShadowT1.z*(.6+1.6*o)+uSunDir*uShadowT1.w,1)).xyz;if(inside(p)>.5)s=min(s,pcf(uShadow1,p,uShadowT1.xy));}}
  return s;}
