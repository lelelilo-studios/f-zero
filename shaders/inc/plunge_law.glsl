uniform vec3 uMe;/* the craft itself drives a hole through the water it throws, and one looks along that hole */float hole(vec3 P){vec3 d=uMe-uCam;float L=length(d);d/=L;vec3 q=P-uCam;float l=dot(q,d);return mix(1.,mix(.16,1.,smoothstep(.8,3.6,length(q-d*l))),smoothstep(L+2.,L-1.,l));}
uniform vec4 uP,uD;/* where and when; heading on the map, size, seed */
float h1(float n){return fract(sin(n*127.1+uD.w*3.17)*43758.5453);}
/** how high and how fast fluid leaves towards th in this layer: elevation, speed, brake */
vec3 throwAt(float th,float la){vec2 o=vec2(cos(th),sin(th));float a=vnoise(o*1.7+uD.w*5.+la*9.),b=vnoise(o*4.6+uD.w*11.+la*3.),c=vnoise(o*13.+uD.w*2.+la*5.),n=a*.45+b*.35+c*.20;return la<.5?vec3(mix(.92,1.22,a),mix(150.,350.,n*n*1.6),7.2):la<1.5?vec3(mix(.34,.66,b),mix(100.,250.,n),8.2):vec3(mix(1.30,1.50,b),mix(170.,520.,n*n*1.7),6.8);}
vec3 path(float th,float la,float tau,float age,float slow){vec3 q=throwAt(th,la);vec2 o=vec2(cos(th),sin(th)),f=uD.xy,sw=vec2(-f.y,f.x);float r0=(la<1.5?1.9+9.*(1.-exp(-tau*9.)):.7+3.*tau)*uD.z,v=q.y*slow*sqrt(uD.z),k=(1.-exp(-q.z*age))/q.z,H=v*k*sin(q.x),R=v*k*cos(q.x);
  vec2 p=(f*o.x+sw*o.y)*(r0+R)+f*(v*k*.20);return uP.xyz+vec3(p.x,H-4.9*age*age-.3,p.y);}
/** foam and water lit through and through: N the lie of the surface, th how much of it there is */
vec3 lit(vec3 P,vec3 N,vec3 V,float th){vec3 L=uSunDir;if(dot(N,V)<0.)N=-N;float bk=pow(sat(dot(-V,L)),2.5),wr=sq(sat(dot(N,L)*.62+.38)),up=smoothstep(-1.5,4.,P.y),sl=dot(uSunE,vec3(.33));vec3 W=mix(uSunE,vec3(sl),.40),sky=irradiance(N);sky=mix(sky,vec3(dot(sky,vec3(.3,.5,.2)))*vec3(.90,1.,1.10),.6);
  vec3 c=sky*mix(vec3(.25,.41,.47),vec3(1.36,1.40,1.43),th);c+=W*.13*wr*th*up;/* the light comes through where it is thin, sea-green, and lights the torn edges */c+=vec3(.55,.86,.88)*sl*up*(.10+.55*bk)*exp(-sq((th-.18)/.17))*.27;c+=vec3(.86,.98,1.)*sl*bk*up*.12*th;c+=W*up*bk*.55*exp(-th*7.);
  vec3 H=normalize(L+V);c+=W*pow(sat(dot(N,H)),70.)*.6*up;return c;}
