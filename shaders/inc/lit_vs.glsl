// Standard opaque surface: a program supplies surf(). vW world position, vN normal, vUv, vC colour
#include "attributes"
#include "common"
out vec4 vWS;centroid out vec3 vN;out vec2 vUv;
#ifdef USE_C
in vec4 color;out vec4 vC;
#endif
#include "@vdecl"
void main(){mat4 M=modelMatrix;
#ifdef USE_INSTANCING
M=M*instanceMatrix;
#endif
vec3 pos=position,nor=normal;vUv=uv;
#ifdef USE_C
vC=color;
#endif
vec4 w=M*vec4(pos,1);vN=normalize(mat3(M)*nor);
#include "@vmain"
#ifndef STAY
float y0=w.y;w.xyz=sink(w.xyz);vWS=vec4(w.x,y0,w.z,w.y-y0);
#else
vWS=vec4(w.xyz,0.);
#endif
gl_Position=projectionMatrix*viewMatrix*w;}
