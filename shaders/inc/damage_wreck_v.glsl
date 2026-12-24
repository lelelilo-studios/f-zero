in vec4 aCk;flat out vec2 vCk;uniform vec4 uCc[24],uCq[24],uCp[24];uniform float uCuts[8];
#include "damage_rip"
vec3 qrot(vec4 q,vec3 v){return v+2.*cross(q.xyz,cross(q.xyz,v)+q.w*v);}
