in vec4 aT,iP,iR;out vec3 vW,vN;out vec4 vT;out float vS;
void main(){float h=iP.w,sd=iR.z,ca=cos(iR.x),sa=sin(iR.x);float gust=sin(uTime*.9+iP.x*.021+iP.z*.017)*.5+sin(uTime*2.1+sd*40.)*.22;
  // the stem starts out leaning and bends back towards the light
  vec2 ld=vec2(ca,sa);float bend=iR.y+gust*.012;
  #define STEM(t) (iP.xyz+vec3(ld.x,0.,ld.y)*h*bend*(1.55*(t)-.62*(t)*(t))+vec3(0.,h*(t)*(1.-.35*bend*bend*(t)),0.))
  vec3 p,n;if(aT.x<.5){float t=aT.y;vec3 c=STEM(t);float r=mix(.135,.085,t)*(1.+1.1*exp(-t*11.))*(h/12.);p=c+vec3(position.x,0.,position.z)*r;n=vec3(position.x,.1,position.z);}
  else{float l=aT.y,x=aT.z,f=aT.w,az=f*6.2832*34.09+sd*9./* a golden-angle spiral for 13 fronds and for 21 alike */,old=fract(f*7.7+sd*3.);old=mix(old,f,.75);
    // young fronds stand up in the middle of the crown, old ones hang below it
    float el=mix(1.25,-.62,pow(old,.85)),L=mix(3.1,5.1,smoothstep(0.,.35,old))*mix(1.,.86,smoothstep(.8,1.,old))*iR.w;vec3 o=vec3(cos(az),0.,sin(az)),d=o*cos(el)+vec3(0.,sin(el),0.);
    float drop=mix(1.0,2.4,old)*(1.+.10*gust);vec3 c=STEM(1.)+d*L*l-vec3(0.,drop*l*l*(.5+.5*l),0.)+o*gust*.10*l*l;vec3 tn=normalize(d*L-vec3(0.,drop*(l+1.5*l*l),0.)),sdw=normalize(cross(tn,vec3(0.,1.,.001))),upw=cross(sdw,tn);
    float tw=.35*sin(f*91.+sd*13.)+gust*.10;sdw=sdw*cos(tw)+upw*sin(tw);upw=cross(sdw,tn);float w=(.12+.88*pow(sin(3.1416*clamp(.14+.80*l,0.,1.)),.6))*.80*iR.w;
    #ifdef SHADOW
    w*=.62;
    #endif
    p=c+(sdw*x-upw*abs(x)*(.42+.5*old))*w+tn*abs(x)*w*.35;n=normalize(upw+sdw*x*.55);}
  vT=aT;vS=sd;vW=p;vN=n;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}
