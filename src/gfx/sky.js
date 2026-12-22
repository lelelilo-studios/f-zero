import { THREE, U, material } from './lib.js';
export function makeSky() {
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  const m = material({ uniforms: { uInvVP: { value: new THREE.Matrix4() }, uDisc: { value: 1 } }, depthWrite: false, depthFunc: THREE.LessEqualDepth,
    vs: 'uniform mat4 uInvVP;out vec3 vD;void main(){vec4 p=vec4(position.xy,.9999999,1);gl_Position=p;vec4 a=uInvVP*vec4(position.xy,1,1);vD=a.xyz/a.w-uCam;}',
    fs: `in vec3 vD;uniform sampler2D uSkyTex;uniform float uDisc;void main(){vec3 d=normalize(vD);float el=asin(clamp(abs(d.y),0.,1.));float a=atan(d.z,d.x)/(2.*PI)+.5;
      vec2 uv=vec2(a,min(el/(PI*.5),.9995));vec2 dx=dFdx(uv),dy=dFdy(uv);if(abs(dx.x)>.5)dx.x=0.;if(abs(dy.x)>.5)dy.x=0.;vec3 c=decodeHDR(textureGrad(uSkyTex,uv,dx,dy).rgb);
      float h=exp(-max(d.y,0.)*26.);c=mix(c,horizonColor(d),h*.55);
      float m=dot(d,uSunDir),s=acos(clamp(m,-1.,1.));c+=uSunE*uDisc*(260.*smoothstep(.0072,.0056,s)+.55*exp(-s*46.)+.10*exp(-s*11.));oCol=vec4(min(c,vec3(420.)),0.);}` });
  const mesh = new THREE.Mesh(g, m); mesh.frustumCulled = false; mesh.renderOrder = 10; mesh.name = 'sky'; return mesh;
}
