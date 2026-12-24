struct Surf{vec3 albedo;vec3 N;float rough;float metal;float ao;vec3 emissive;float coat;float coatRough;vec3 Ng;float sky;float trans;vec3 spec;float mask;vec3 extra;float shadow;};
Surf newSurf(vec3 N){return Surf(vec3(.5),N,.6,0.,1.,vec3(0),0.,.06,N,1.,0.,vec3(.04),0.,vec3(0),1.);}
float D_GGX(float nh,float a){float a2=a*a,d=(nh*a2-nh)*nh+1.;return a2/(PI*d*d+1e-7);}
float V_Sm(float nv,float nl,float a){float a2=a*a;return .5/(nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(nl*nl*(1.-a2)+a2)+1e-5);}
vec3 envBRDF(vec3 F0,float r,float nv){vec4 q=r*vec4(-1.,-.0275,-.572,.022)+vec4(1.,.0425,1.04,-.04);float a=min(q.x*q.x,exp2(-9.28*nv))*q.x+q.y;vec2 AB=vec2(-1.04,1.04)*a+q.zw;return F0*AB.x+AB.y*sat(50.*F0.g);}
float specAA(vec3 N,float r){vec3 dx=dFdx(N),dy=dFdy(N);float v=.25*(dot(dx,dx)+dot(dy,dy));return sqrt(sat(r*r+min(2.*v,.18)));}
