//! program slip_thread scene
//! state cull=none transparent blend=one,one,zero,one depth_write=0
//! vs
in vec4 iR;uniform vec4 uRush;uniform float uRun,uAir;uniform mat4 uM;uniform sampler2D tPath;out vec2 vQ;out vec3 vA;
      vec3 path(float q){float x=clamp(q,0.,1.)*33.,i=min(floor(x),32.);int r=gl_InstanceID%128;return mix(texelFetch(tPath,ivec2(int(i),r),0).xyz,texelFetch(tPath,ivec2(int(i)+1,r),0).xyz,x-i);}
      void main(){float n=uRush.w,len=(.26+.26*iR.w)*(1.+.35*n),q=fract(iR.x+uRun*(.052+.030*iR.w)*(1.+.25*iR.y))*(1.+len+.05)-len*.5,z=q+(position.y-.5)*len;vec3 p=path(z),p2=path(clamp(z,0.,1.)+.012),o=path(clamp(z,0.,1.)-.012);
        // where the hull is shaking the air it frays: a slow curl that grows towards the tail
        float zz=clamp(z,0.,1.);p.xy+=vec2(sin(zz*17.+iR.z*40.+uRun*.5),cos(zz*15.+iR.w*50.+uRun*.4))*zz*zz*.20*(.3+1.2*iR.y);
        vec3 P=(uM*vec4(p,1.)).xyz,d=normalize((uM*vec4(p2-o,0.)).xyz+1e-6),V=uCam-P;float D=length(V);V/=D;float w0=(.0030+.026*pow(iR.z,7.))*(1.+1.6*zz)*(1.+.3*n),w=max(w0,PX(D)*1.1);P+=normalize(cross(d,V)+1e-6)*position.x*w;vQ=vec2(position.x,position.y*2.-1.);
        float on=smoothstep(iR.y*2.3,iR.y*2.3+.3,n*.95+uAir*.50)*(.25+1.15*iR.x*iR.x),live=step(0.,z)*step(z,1.);vA=vec3(live*on*mix(.44,1.,min(1.,smoothstep(.24,.50,zz)+.7*smoothstep(.10,.0,zz)))*smoothstep(1.,.50,zz)*smoothstep(2.2,5.,D)*mix(.32,1.,w0/w),zz,iR.w);gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);}
//! fs
in vec2 vQ;in vec3 vA;uniform vec4 uRush;uniform float uAir;void main(){float head=clamp(vQ.y*.5+.5,0.,1.),e=exp(-vQ.x*vQ.x*3.)*(1.-(2.*head-1.)*(2.*head-1.))*(.55+.45*head)*vA.x;if(e<.002)discard;vec3 air=irradiance(vec3(0,1,0))*.36+uSunE*.045,c=air*uAir*(.45+.4*vA.z)+mix(mix(vec3(1.),uRush.rgb,smoothstep(-.12,.26,vA.y+(1.-head)*.12)),uRush.rgb*uRush.rgb*vec3(.8,.6,1.),smoothstep(.45,1.,vA.y))*1.9*uRush.w;oCol=vec4(c*e,0.);}

//! program slip_cone scene
//! state cull=none transparent blend=one,one,one,one depth_write=0
//! vs
uniform mat4 uM;uniform sampler2D tProf;uniform vec4 uRush;uniform float uRun,uAir;uniform vec2 uZs,uPop;out vec4 vA;out vec3 vC;uniform vec3 uCC;
      float rad(float z,float a){float j=clamp((z-uZs.x)/(uZs.y-uZs.x),0.,.999)*39.,i=clamp(a,0.,.999)*55.;ivec2 q=ivec2(int(i),int(j));vec2 f=vec2(i,j)-vec2(q);return mix(mix(texelFetch(tProf,q,0).r,texelFetch(tProf,q+ivec2(1,0),0).r,f.x),mix(texelFetch(tProf,q+ivec2(0,1),0).r,texelFetch(tProf,q+ivec2(1,1),0).r,f.x),f.y);}
      vec3 ring(float a,float z,float gap){float an=a*3.8416-.35,s=max(0.,z-uZs.y),r=(rad(z,a)+gap)*(1.+.055*s+.010*s*s);float w=1.-exp(-s*.5);r=mix(r,mix(r,uZs.y*.62*(1.+.06*s),.14),w);return vec3(cos(an)*r,.25+sin(an)*r*(1.-.12*w),z);}
      void main(){bool pop=gl_InstanceID==6;float k=float(gl_InstanceID),n=uRush.w,t=pop?uPop.x*2.1:fract(k/6.+uRun*.040),L=uZs.y-uZs.x,a=position.x,z=uZs.x-.15+t*(L+(pop?9.:7.));float past=max(0.,z-uZs.y);
        float gap=.05+(pop?.05+.55*t:.02*vnoise(vec2(a*9.,k+uRun*.3)));vec3 p=ring(a,z,gap),p2=ring(min(a+.012,1.),z,gap),o=ring(max(a-.012,0.),z,gap);vec3 P=(uM*vec4(p,1.)).xyz,d=normalize((uM*vec4(p2-o,0.)).xyz+1e-6),V=uCam-P;float D=length(V);V/=D;
        float w0=(pop?.05+.10*t:.015+.020*t+.020*past)*mix(.55,1.45,vnoise(vec2(a*6.+k*3.,uRun*.2))),w=max(w0,PX(D)*1.2);P+=normalize(cross(d,V)+1e-6)*position.y*w;
        float en=smoothstep(0.,.10,a)*smoothstep(1.,.90,a),al=pop?uPop.y*pow(1.-min(t,1.),1.6)*step(t,1.)*smoothstep(0.,1.6,uZs.y-z)*.7:n*smoothstep(.12,.55,n)*smoothstep(0.,.10,t)*pow(1.-t,1.5)*.62*exp(-past*1.15);/* once off the tail an outline would only look like a box drawn round the craft: there it tears and is gone */vA=vec4(position.y,al*en*smoothstep(2.4,5.5,D)*(w0/w),a*40.+k*7.,past);vC=mix(vec3(1.),pop?uCC:uRush.rgb,pop?.55:smoothstep(.05,.5,t));gl_Position=projectionMatrix*viewMatrix*vec4(P,1.);}
//! fs
in vec4 vA;in vec3 vC;uniform float uRun;void main(){float e=exp(-vA.x*vA.x*4.5)-.011,f=vnoise(vec2(vA.z,vA.w*1.5-uRun*.2))*.65+vnoise(vec2(vA.z*3.1,vA.w*3.))*.35;e*=vA.y*mix(.08+1.35*smoothstep(.36,.72,f),smoothstep(.50,.74,f)*1.7,min(1.,vA.w*1.6))/* behind the tail only shreds of it are left, never a closed loop */;if(e<.002)discard;oCol=vec4(vC*(1.3+2.6*exp(-vA.x*vA.x*30.))*e,min(.9,e*7.));}
