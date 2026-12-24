import { THREE } from './lib.js';
const geo = new THREE.BufferGeometry(); geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
const cam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1), scene = new THREE.Scene(), mesh = new THREE.Mesh(geo); mesh.frustumCulled = false; scene.add(mesh);
export const pass = (fs, uniforms = {}, extra = {}) => new THREE.RawShaderMaterial({ glslVersion: THREE.GLSL3, uniforms, depthTest: false, depthWrite: false,
  vertexShader: 'precision highp float;in vec3 position;out vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0,1);}',
  fragmentShader: 'precision highp float;precision highp int;precision highp sampler2D;in vec2 vUv;' + (extra.outs || 'layout(location=0) out vec4 o;') + fs, ...(delete extra.outs, extra) });
/** a throwaway scene that holds one full-screen triangle for each of these materials, for the shader compiler to look at */
export const warmer = mats => { const s = new THREE.Scene(); for (const m of mats) s.add(new THREE.Mesh(geo, m)); return s; };
/** Drawings made once and kept: noise, tables of light, the depth of the sea far out. Each has a shader of its own, and drawn on the spot each would have to be waited for in turn. So they are only noted here; world.js has all their shaders built side by side and then calls bakes.run() */
const notes = []; export const later = (mat, go) => { notes.push([mat, go]); };
export const bakes = { get mats() { return notes.map(n => n[0]).filter(Boolean); }, run() { for (const [m, go] of notes.splice(0)) { go(m); m?.dispose(); } } };
export function draw(gl, mat, target, layer = 0) { mesh.material = mat; gl.setRenderTarget(target, layer); gl.render(scene, cam); }
