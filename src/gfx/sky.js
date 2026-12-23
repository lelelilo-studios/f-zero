import { THREE, U, material } from './lib.js';
import { ORBIT_GLSL, OU, RAY_VS } from './orbit.js';
/** the photographed sky near the sea; from a few hundred metres up it gives way to air worked out for the height the eye is at */
export function makeSky() {
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  const m = material({ uniforms: { uDisc: { value: 1 }, ...OU }, depthWrite: false, depthFunc: THREE.LessEqualDepth, vs: RAY_VS,
    fs: ORBIT_GLSL + `in vec3 vD;uniform sampler2D uSkyTex;uniform float uDisc;void main(){vec3 d=normalize(vD);if((uDive>.5||uPit>.5)&&(uCam.y<0.?d.y<.02:d.y<-.03)){oCol=vec4(milk(seaGlow(d),d,900.),0.);return;}
      float hi=uOrb.z>.5?smoothstep(.40,1.05,uOrb.x):0.,m=dot(d,uSunDir),s=acos(clamp(m,-1.,1.)),oc=1.;vec3 c=vec3(0);
      if(hi<1.){float el=asin(clamp(abs(d.y),0.,1.)),a=atan(d.z,d.x)/(2.*PI)+.5;vec2 uv=vec2(a,clamp(1.-el/(PI*.5),.0003,.9997));float lod=log2(max(1.,max(length(dFdx(d)),length(dFdy(d)))*1303.8));c=lateSun(decodeHDR(textureLod(uSkyTex,uv,lod).rgb),d);float h=exp(-max(d.y,0.)*26.);c=mix(c,horizonColor(d),h*.55);}
      if(hi>0.){vec3 th,o=airSky(d,th);if(uOrb.y>.66){float k=smoothstep(.66,1.,uOrb.y);vec3 st=stars(d)*k,mo=moon(d,st);o+=(st+mo*k)*th;}c=mix(c,o,hi);oc=mix(1.,dot(th,vec3(.333)),uOrb.y);}
      c+=uSunE*uDisc*oc*(260.*smoothstep(.0072,.0056,s)+mix(.55,.9,uOrb.y)*exp(-s*46.)+mix(.10,.012,uOrb.y)*exp(-s*11.));oCol=vec4(min(veil(c,1e6),vec3(420.)),0.);}` });
  const mesh = new THREE.Mesh(g, m); mesh.frustumCulled = false; mesh.renderOrder = 10; mesh.name = 'sky'; return mesh;
}
