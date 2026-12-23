// How a craft bends the air it goes through: a small volume drawn once by tools/build_wake.mjs. x: sideways from the craft (the other side is its mirror
// image), y: up from it, z: how far behind it. clouds.js looks the cloud up through this map, so whatever the cloud looks like, it is torn, pulled along and
// wound up by the craft instead of being moved out of its way.
export const WAKE = { nx: 56, ny: 56, nz: 64, x1: 18, y0: -1.1, y1: 16.9, lead: 6, k: 3.78, tip: 1.5, road: -.85, d: 22, c: 60 };
/** distance behind the middle of the craft <-> 0..1 along the volume; the first metres get most of the room */
export const wakeW = z => Math.log((z + WAKE.lead) / 6 + 1) / WAKE.k, wakeZ = w => 6 * (Math.exp(w * WAKE.k) - 1) - WAKE.lead;
/** and the middle of each slice gets more of it than the edge */
const cu = u => u * (.3 + .7 * u); export const gridX = u => cu(u) * WAKE.x1, gridY = v => WAKE.y0 + cu(v) * (WAKE.y1 - WAKE.y0);
/** the same, for shaders: tWk is the volume, wake(offset, behind) gives (where from: x, y, metres carried along, fog left) */
export const WAKE_GLSL = `uniform sampler3D tWk;float wkU(float x){return (-.3+sqrt(.09+2.8*max(x,0.)))*.7142857;}
vec4 wake(vec2 q,float z){vec4 m=textureLod(tWk,vec3(wkU(abs(q.x)/${WAKE.x1}.),wkU((q.y+${-WAKE.y0})/${(WAKE.y1 - WAKE.y0).toFixed(1)}),log((z+${WAKE.lead}.)/6.+1.)/${WAKE.k}),0.);m=vec4((m.xy-.50196)*${WAKE.d}.,m.z*m.z*${WAKE.c}.,m.w*2.5);m.x*=q.x<0.?-1.:1.;return m;}`;
/** the picture, tile by tile, as bytes for a 3-D texture */
export function wakeVolume(img) { const { nx, ny, nz } = WAKE, W = nx * nz, H = ny * 4, c = document.createElement('canvas'); c.width = W; c.height = H; const x = c.getContext('2d', { willReadFrequently: true }); x.drawImage(img, 0, 0); const p = x.getImageData(0, 0, W, H).data, o = new Uint8Array(nx * ny * nz * 4); for (let q = 0; q < 4; q++) for (let k = 0; k < nz; k++) for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) o[((k * ny + j) * nx + i) * 4 + q] = p[((q * ny + j) * W + k * nx + i) * 4]; return o; }
