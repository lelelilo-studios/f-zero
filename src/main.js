// Boot. ?dev loads the bare harness used by the render tools.
const Q = new URLSearchParams(location.search);
if (Q.has('dev')) await import('./dev.js');
else {
  const { UI } = await import('./ui.js'), ui = new UI(document.getElementById('ui')); try {
    const [{ loadWorld }, { Game, loadSettings }, { Audio }] = await Promise.all([import('./world.js'), import('./game.js'), import('./audio.js')]); const settings = loadSettings(), auto = Q.get('q') || guess(), tier = settings.quality === 'auto' ? auto : settings.quality;
    const audio = new Audio(); const W = await loadWorld(document.getElementById('c'), tier, p => ui.boot(p * .8)); const game = window.__game = new Game(W, ui, audio, { settings, auto });
    // draw a few very different views behind the loading screen so the driver compiles everything now, not mid-race
    game.title(); const c = game.race.player, tr = W.track; let i = 0; for (const s of Q.has('nopace') ? [200] : [200, 1500, 2300, 2900, 3900, 6900, 7400, 8350]) { await new Promise(r => requestAnimationFrame(r)); c.reset(s, 0); game.settle(); game.state = 'race'; game.frame(1 / 60); ui.boot(.8 + ++i / 30); } game.state = 'boot'; game.title(); ui.boot(1); ui.bootDone();
    let last = performance.now(); const ev = even(), loop = n => { const d = n - last; last = n; if (!window.__manual) { game.frame(Math.min(.05, Math.max(.001, ev(d) / 1000))); if (!Q.has('nopace') && d < 200) game.pace(d); } requestAnimationFrame(loop); }; requestAnimationFrame(loop); window.__ready = true;
  } catch (e) { console.error(e); window.__err = String(e.stack || e); const b = document.querySelector('#boot p span'); b.textContent = /webgl/i.test(String(e)) ? 'This browser could not start WebGL 2. Try a current Chrome, Edge, Firefox or Safari with hardware acceleration on.' : 'Something failed to load. Reload the page to try again.'; }
}
function guess() { let r = ''; try { const g = document.createElement('canvas').getContext('webgl2'), x = g.getExtension('WEBGL_debug_renderer_info'); r = g.getParameter(x ? x.UNMASKED_RENDERER_WEBGL : g.RENDERER); g.getExtension('WEBGL_lose_context')?.loseContext(); } catch { } if (/swiftshader|llvmpipe|software|basic render/i.test(r)) return 'low'; if (/RTX|RX [5-9]\d{3}|Apple M[1-9]|Apple GPU|Radeon Pro|Arc/i.test(r) && !matchMedia('(pointer:coarse)').matches) return 'high'; if (/Mali|Adreno|PowerVR/i.test(r) || matchMedia('(pointer:coarse)').matches) return 'low'; if (/Intel/i.test(r)) return 'low'; return 'medium'; }
/** a screen refreshes evenly but the clock that times it jitters: step the game by whole refreshes, and bleed off the difference slowly */
function even() { const H = []; let err = 0; return ms => { H.push(ms); if (H.length > 41) H.shift(); const P = [...H].sort((a, b) => a - b)[H.length >> 2]; if (H.length < 20 || P < 3) return ms; const n = Math.max(1, Math.round(ms / P)); if (Math.abs(ms - n * P) > .18 * P) return ms; err += ms - n * P; const c = err * .08; err -= c; return n * P + c; }; }
