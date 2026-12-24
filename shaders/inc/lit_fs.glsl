#include "common"
#include "shadow"
#include "brdf"
in vec4 vWS;
#define vW vWS.xyz
centroid in vec3 vN;in vec2 vUv;
#ifdef USE_C
in vec4 vC;
#endif
#include "@decl"
#include "@hook"
#include "shade"
layout(location=0) out vec4 oCol;
void surf(inout Surf s){
#include "@surf"
}
void main(){if(vW.y<uClipY)discard;gSk=vWS.w;vec3 N=normalize(vN);if(!gl_FrontFacing)N=-N;Surf s=newSurf(N);surf(s);s.rough=specAA(s.N,s.rough);
vec3 em=s.emissive;s.emissive=vec3(0);vec3 c=min(shade(s,vW),vec3(uMaxL))+em;
#ifdef SEA
c=waterFog(c,vW,wetPath(vW));
#else
c=applyFog(c,vW);
#endif
if(!(dot(c,c)<1e9))c=vec3(0);oCol=vec4(min(c,vec3(60.)),uRefl>.5?1.:s.mask);}
