const float RP=6371.,RA=6481.;const vec3 BR=vec3(.005802,.013558,.0331),BO=vec3(.00065,.001881,.000085);const float BM=.0105,BME=.0118;const vec3 ES=vec3(6.1,5.85,5.5);
vec3 ext(float h,out vec3 r,out float m){h=max(h,0.);r=BR*exp(-h/8.);m=BM*exp(-h/1.15);return r+BME*exp(-h/1.15)+BO*max(0.,1.-abs(h-25.)/15.);}
float outer(float r,float mu){return max(0.,-r*mu+sqrt(max(0.,r*r*(mu*mu-1.)+RA*RA)));}
vec2 trUV(float r,float mu){float H=sqrt(RA*RA-RP*RP),p=sqrt(max(0.,(r-RP)*(r+RP))),d=outer(r,mu),a=RA-r,b=p+H;return vec2((d-a)/(b-a),p/H);}
