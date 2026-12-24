in vec4 aPart;flat out vec4 vPart;uniform vec4 uHit[8],uHitN[8],uHitS[8];uniform int uHitC;
  float n3(vec3 p){return vnoise(p.xz+p.y*vec2(1.7,2.3))*.5+vnoise(p.zy*1.3+p.x*vec2(2.1,1.1)+9.)*.5;}
  /* metal gives way inwards, and buckles as it goes */
  void dent(inout vec3 pos,vec3 nor){for(int i=0;i<uHitC;i++){vec3 q=pos-uHit[i].xyz;q.z/=1.+uHitS[i].z;float d=dot(q,q)/(uHit[i].w*uHit[i].w);if(d<1.){float k=(1.-d)*(1.-d)*uHitS[i].x;pos+=uHitN[i].xyz*k*uHit[i].w*.30+nor*(n3(pos*7.)-.55)*k*.30;}}}
