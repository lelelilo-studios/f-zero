import { THREE, U, material } from './lib.js';
export function makeSky() {
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  const m = material({ uniforms: { uInvVP: { value: new THREE.Matrix4() }, uDisc: { value: 1 } }, depthWrite: false, depthFunc: THREE.LessEqualDepth,
    vs: 'uniform mat4 uInvVP;out vec3 vD;void main(){vec4 p=vec4(position.xy,.9999999,1);gl_Position=p;vec4 a=uInvVP*vec4(position.xy,1,1);vD=a.xyz/a.w-uCam;}',
    fs: `in vec3 vD;uniform sampler2D uSkyTex;uniform float uDisc;void main(){vec3 d=normalize(vD);if(uDive>.5&&(uCam.y<0.?d.y<.02:d.y<-.03)){oCol=vec4(seaGlow(d),0.);return;}float el=asin(clamp(abs(d.y),0.,1.));float a=atan(d.z,d.x)/(2.*PI)+.5;
      vec2 uv=vec2(a,clamp(1.-el/(PI*.5),.0003,.9997));float lod=log2(max(1.,max(length(dFdx(d)),length(dFdy(d)))*1303.8));vec3 c=lateSun(decodeHDR(textureLod(uSkyTex,uv,lod).rgb),d);
      float h=exp(-max(d.y,0.)*26.);c=mix(c,horizonColor(d),h*.55);
      float m=dot(d,uSunDir),s=acos(clamp(m,-1.,1.));c+=uSunE*uDisc*(260.*smoothstep(.0072,.0056,s)+.55*exp(-s*46.)+.10*exp(-s*11.));oCol=vec4(min(c,vec3(420.)),0.);}` });
  const mesh = new THREE.Mesh(g, m); mesh.frustumCulled = false; mesh.renderOrder = 10; mesh.name = 'sky'; return mesh;
}
