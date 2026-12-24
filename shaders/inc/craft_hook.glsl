uniform vec3 uDP,uDN,uDT,uDR,uDCol;uniform vec4 uDW;uniform vec2 uRing; // deck point, normal, tangent, right, colour; half width, lateral, sky, rail on
vec3 craftRefl(vec3 R,vec3 P,float r,vec3 c){vec3 q=P-uDP;float up=dot(R,uDN),h=max(dot(q,uDN),.02),lat=dot(R,uDR),u0=dot(q,uDR)+uDW.y,w=r*.75+.015;
  if(uDW.w>.5){float t=h/max(-up,.012);vec3 H=q+R*t;float hu=dot(H,uDR),ht=dot(H,uDT);float on=smoothstep(w,-w,up)*smoothstep(uDW.x+2.,uDW.x-.5,abs(hu+uDW.y));vec3 dc=uDCol*(1.-.85*exp(-hu*hu/1.4-ht*ht/4.9));dc=mix(dc,horizonColor(R)*.8,1.-exp(-t*.004));c=mix(c,dc,on);
  float sd=lat<0.?-1.:1.;t=(sd*uDW.x-u0)/(abs(lat)<1e-3?sd*1e-3:lat);if(t>0.&&t<120.){float y=h+t*up,e=r*r*t*.5+.03;float wl=smoothstep(1.15+e,1.15-e,y)*smoothstep(-.05-e,.05+e,y);c=mix(c,vec3(.16,.17,.18)*uDW.z+uDCol*.5,wl);vec3 L=sd<0.?LITE_L:LITE_R;float g=exp(-sq((y-.80)/(e+.05)))*.05/(e+.05);c+=L*g*8.*exp(-t*.02);}}
  // under rock the sky is gone: what the paint mirrors is a dim vault and the hoop lights sweeping past
  if(uRing.x>.002){float cl=max(dot(R,uDN),0.),t=(12.6-h)/max(cl,.10),x=uRing.y+dot(q,uDT)+t*dot(R,uDT),d=abs(fract(x/24.+.5)-.5)*24.,w=.20+t*(r*r*1.1+.012);float ring=exp(-d*d/(w*w))*.20/w;c+=uRing.x*(vec3(.115,.092,.070)*(.35+.65*smoothstep(-.4,.7,dot(R,uDN)))+vec3(1.,.82,.60)*15.*ring*smoothstep(.02,.22,cl));}
  return c;}
#define REFLECT_HOOK(R,P,r,c) craftRefl(R,P,r,c)
