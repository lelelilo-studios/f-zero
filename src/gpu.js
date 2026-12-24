// The page's one graphics context, opened once: the loading screen names the card from it, main.js picks the quality by it, and the renderer then draws with it.
let one = null;
export function gpu(canvas) {
  if (one) return one; const ctx = canvas.getContext('webgl2', { alpha: true, depth: false, stencil: false, antialias: false, premultipliedAlpha: true, preserveDrawingBuffer: true, powerPreference: 'high-performance', failIfMajorPerformanceCaveat: false }); if (!ctx) throw new Error('no WebGL 2');
  const x = ctx.getExtension('WEBGL_debug_renderer_info'); return one = { ctx, name: String(ctx.getParameter(x ? x.UNMASKED_RENDERER_WEBGL : ctx.RENDERER)) };
}
/** short enough for a card: the family and the number */
export const cardName = s => { let g = (s.match(/(GeForce[^,/(]*|RTX[^,/(]*|Radeon[^,/(]*|Apple [MA]\d+[^,/(]*|Apple GPU|Adreno[^,/]*|Mali[^,/]*|Intel[^,/]*|Arc[^,/(]*|llvmpipe|SwiftShader)/i) || [, 'Graphics card'])[1].replace(/\((?:TM|R)\)|Graphics|Direct3D.*|D3D.*/gi, '').trim(); return /llvm|swift/i.test(g) ? 'None. Drawing on the processor, slowly' : g; };
