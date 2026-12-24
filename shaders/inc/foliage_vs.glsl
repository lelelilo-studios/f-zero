in vec4 iP;in vec3 iQ;uniform vec2 uCell[8];uniform float uSize[8];uniform float uDens;out vec2 vA,vB,vC2;out vec4 vK;out vec3 vR,vU,vF,vW;flat out float vAo,vHt;flat out vec3 vTint,vTone;uniform vec3 uTone[8];
void main(){int t=int(iQ.x+.5);float h=uSize[t]*iP.w,S=h*uCell[t].x/uCell[t].y;vec3 c=iP.xyz+vec3(0,h*.5,0);
#ifdef SHADOW
vec3 F=uSunDir;
#else
vec3 F=normalize(uCam-c);
#endif
vec3 Fh=normalize(vec3(F.x,0,F.z));vec3 R=vec3(Fh.z,0,-Fh.x);float el=clamp(F.y,-.1,.92);vec3 Fv=normalize(Fh*sqrt(1.-el*el)+vec3(0,el,0));vec3 Uv=cross(Fv,R);
float az=atan(-Fh.z,Fh.x)-iQ.y*6.2831853;float k=mod(az/.785398+64.,8.),i0=floor(k),f=k-i0;float i1=mod(i0+1.,8.);float ev=smoothstep(.10,.50,el);
vec2 q=position.xy;vec2 uv=vec2(q.x+.5,.5-q.y);float row=float(t);vec2 g=vec2(1./16.,1./8.);uv=clamp(uv,.004,.996);
float e=ev>.5?8.:0.;vA=(uv+vec2(i0+e,row))*g;vB=(uv+vec2(i1+e,row))*g;vC2=(uv+vec2((f>.5?i1:i0)+8.-e,row))*g;vK=vec4(smoothstep(.2,.8,f),0,0,0);
float sway=(q.y+.5)*(q.y+.5)*.035*h*sin(uTime*1.7+iP.x*.31+iP.z*.17);vec3 w=c+R*(q.x*S+sway)+Uv*(q.y*S);float keep=step(fract(iP.x*7.13+iP.z*3.71),uDens);
#ifndef SHADOW
float d=length(uCam-c);keep*=step(4.5,d);
#endif
w=mix(iP.xyz,w,keep);vR=R;vU=Uv;vF=Fv;vW=w;vAo=iQ.z;vHt=h;vTone=uTone[t];vTint=vec3(.82+.36*fract(iP.x*1.37),.85+.30*fract(iP.z*2.11),.80+.4*fract(iP.w*91.7));gl_Position=projectionMatrix*viewMatrix*vec4(w,1);}
