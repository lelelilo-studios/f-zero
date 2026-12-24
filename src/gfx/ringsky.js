// The sky of Ochra: a photograph's cloud on worked-out air (tools/build_ochra_sky.py), and in front of the stars what a picture could not hold: the planet's ring, seen from its southern half, and two moons.
import { THREE, U, material } from './lib.js';
import { RAY_VS, OU } from './orbit.js';
export function ringSky(cirrus) {
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  const m = material({ uniforms: { uDisc: { value: 1 }, tCirrus: { value: cirrus }, ...OU }, depthWrite: false, depthFunc: THREE.LessEqualDepth, vs: RAY_VS,
    fs: `in vec3 vD;uniform sampler2D uSkyTex,tCirrus;uniform float uDisc;
    const vec3 RN=normalize(vec3(-.270,.469,.841));
    /* how much ice lies r planet radii out: a few broad bands, each of thousands of ringlets, and gaps swept clean by the moons */
    float ice(float r,float w){float a=smoothstep(1.42,1.47,r)*smoothstep(2.72,2.68,r);float s=0.,k=1.;for(int i=0;i<6;i++){float f=9.*k;s+=(vnoise(vec2(r*f,float(i)*7.3))-.5)*smoothstep(1.2,.3,w*f)*(i<2?.62:.42);k*=2.35;}
      float b=mix(.34,.95,smoothstep(1.58,1.66,r))*mix(1.,.55,smoothstep(2.20,2.26,r))*mix(1.,.62,smoothstep(1.98,1.93,r)*smoothstep(1.80,1.86,r));float gap=1.-smoothstep(.030,.022,abs(r-2.135))*.94-smoothstep(.009+w,.005,abs(r-2.50))*.8-smoothstep(.007+w,.003,abs(r-1.655))*.6;return a*max(gap,0.)*clamp(b+s,0.,1.15);}
    vec4 moon(vec3 d,vec3 c,float r,vec3 tint,float sd){float a=acos(clamp(dot(d,c),-1.,1.)),f=fwidth(a);if(a>r+f)return vec4(0);vec3 x=normalize(cross(c,vec3(.13,1.,.2))),y=cross(x,c);vec2 q=vec2(dot(d,x),dot(d,y))/r;float z=sqrt(max(0.,1.-dot(q,q)));vec3 n=normalize(x*q.x+y*q.y-c*z);float l=smoothstep(-.04,.30,dot(n,uSunDir));
      vec2 u=q*2.3+sd;float m=fbm(u*1.3)*.6+fbm(u*4.1+3.)*.4;float cr=0.;for(int i=0;i<2;i++){vec2 v=u*(i==0?2.1:5.3),b=floor(v),e=v-b-.5;vec2 o=(hash22(b+sd)-.5)*.5;float R=.12+.26*hash12(b+sd+3.),k=length(e-o)/R;cr+=(smoothstep(1.15,.95,k)*smoothstep(.6,1.,k)-.55*smoothstep(.95,.5,k))*step(.35,hash12(b+sd+9.))*(i==0?.35:.25);}
      return vec4(tint*l*(.45+.75*m+cr*.8)*(.75+.25*z),smoothstep(r+f,r-f,a));}
    void main(){vec3 d=normalize(vD);float el=asin(clamp(d.y,0.,1.)),a=atan(d.z,d.x)/(2.*PI)+.5;vec2 uv=vec2(a,clamp(1.-el/(PI*.5),.0003,.9997));float lod=log2(max(1.,max(length(dFdx(d)),length(dFdy(d)))*1303.8));vec3 c=decodeHDR(textureLod(uSkyTex,uv,lod).rgb);
      float cl=textureLod(tCirrus,uv,lod-1.).r,air=1.-exp(-max(d.y,0.)*5.2);/* how much cloud, how little haze stands before what is far out */
      float up=RN.y,dn=dot(RN,d);if(dn<-.01&&d.y>-.01){float t=-up/dn;vec3 X=vec3(0,1,0)+d*t;float r=length(X);if(r<2.8&&r>1.4){float w=max(fwidth(r),1e-5);float D=ice(r,w);float sx=dot(X,uSunDir),sh=sx>0.?1.:smoothstep(.975,1.03,length(X-uSunDir*sx));
        /* lit from this side; seen edge on there is more of it in the way. The planet's own shadow lies across the east */
        vec3 rc=mix(vec3(.96,.80,.70),vec3(.80,.78,.88),smoothstep(1.6,2.5,r)+(vnoise(vec2(r*23.,1.))-.5)*.5)*(.62+.25*pow(sat(dot(d,uSunDir)*.5+.5),2.));float o=(1.-exp(-D*1.5))*air*(1.-.80*cl)*smoothstep(1.4,1.5,r);c=mix(c,c*.72+rc*sh*.92,o*mix(.42,1.,sh));}}
      {vec4 m1=moon(d,normalize(vec3(.62,.60,-.50)),.030,vec3(1.02,.90,.80),2.),m2=moon(d,normalize(vec3(-.20,.80,-.58)),.0105,vec3(.86,.88,.98),9.);float k=(1.-.8*cl)*air;c+=m1.rgb*m1.a*.85*k+m2.rgb*m2.a*.85*k;}
      float h=exp(-max(d.y,0.)*26.),m=dot(d,uSunDir),s=acos(clamp(m,-1.,1.));c=mix(c,horizonColor(d),h*.55);
      /* the rest of the storm: the front the road runs into is only its nearest shoulder, behind it the dust stands along the whole southern horizon */
      if(d.z<-.12){float t=(-8300.-uCam.z)/d.z,X=uCam.x+d.x*t,Y=uCam.y+d.y*t-230.,sd=smoothstep(11500.,3000.,abs(X-1200.));if(Y<2100.&&sd>0.&&t>0.){float b0=fbm(vec2(X*.00042+3.,Y*.0009-uTime*.004)),b1=fbm(vec2(X*.0017-uTime*.006,Y*.0026+7.)),tp=(880.+760.*b0+210.*(b1-.5))*(.30+.70*sd),k=smoothstep(tp+120.,tp-420.,Y)*smoothstep(0.,.3,sd),sh=fbm(vec2(X*.0017-uTime*.006-.10,Y*.0026+7.10));
        vec3 hz=horizonColor(d),lit=uSunE*vec3(.80,.53,.36)*.115,dc=mix(lit*(.62+1.9*(b1-sh)+.35*sat(Y/900.)),hz,.30);c=mix(c,dc,k*.93*exp(-max(t-9000.,0.)*.00005));}}
      c+=uSunE*uDisc*(300.*smoothstep(.0060,.0047,s)+.60*exp(-s*52.))+vec3(.55,.80,1.25)*uDisc*.42*exp(-s*13.);oCol=vec4(min(veil(c,1e6),vec3(420.)),0.);}` });
  const mesh = new THREE.Mesh(g, m); mesh.frustumCulled = false; mesh.renderOrder = 10; mesh.name = 'sky'; return mesh;
}
