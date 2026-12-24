flat in vec4 vPart;uniform vec4 uHit[8],uHitN[8],uHitS[8];uniform int uHitC,uGone;uniform float uCuts[8];
#include "damage_rip"
  float n3(vec3 p){return vnoise(p.xz+p.y*vec2(1.7,2.3))*.5+vnoise(p.zy*1.3+p.x*vec2(2.1,1.1)+9.)*.5;}
  vec3 h33(vec3 p){return vec3(hash12(p.xy+p.z*7.1),hash12(p.yz+p.x*5.3+17.),hash12(p.zx+p.y*3.7+31.))-.5;}
  /* sheet metal that has been crushed: flat facets with hard creases between them */
  vec3 crush(vec3 p,out float crease){vec3 i=floor(p),f=p-i;float a=9.,b=9.;vec3 id=vec3(0);for(int z=-1;z<2;z++)for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec3 g=vec3(x,y,z),h=h33(i+g),r=g+h+.5-f;float d=dot(r,r);if(d<a){b=a;a=d;id=h33(i+g+91.);}else if(d<b)b=d;}crease=sqrt(b)-sqrt(a);return id;}
  /* bare inner structure: skin with stringers along it and frames across, seen where the outer skin is gone */
  vec3 ribs(vec3 p,out float h){vec2 q=vec2(p.z*5.4,(p.x+p.y)*7.4),a=abs(fract(q)-.5);float f=smoothstep(.415,.44,a.x),g=smoothstep(.435,.46,a.y),sh=smoothstep(.43,.26,a.x)*smoothstep(.45,.30,a.y);h=max(f,g);float o=f*smoothstep(.20,.16,a.y);/* frames lightened with holes */return mix(vec3(.075,.072,.064)*(.35+.65*sh),vec3(.23,.225,.205),h*(1.-.85*o))*(.55+.8*n3(p*6.));}
