// node tools/shot.cjs out.png "js returning after render" [w h q] : loads the dev build once and runs a list of shots
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path');
const root = path.resolve(__dirname, '..'), mt = { '.js': 'text/javascript', '.html': 'text/html', '.css': 'text/css', '.json': 'application/json', '.jpg': 'image/jpeg', '.png': 'image/png', '.webp': 'image/webp', '.woff2': 'font/woff2', '.mp3': 'audio/mpeg' };
exports.open = async ({ w = 1280, h = 720, q = 'low', args = '', page = 'classic/index.html', dsf = 1, dev = true } = {}) => {
  const srv = http.createServer((r, s) => { const f = path.join(root, decodeURIComponent(r.url.split('?')[0])); fs.readFile(f, (e, b) => { if (e) { s.writeHead(404); return s.end(); } s.writeHead(200, { 'content-type': mt[path.extname(f)] || 'application/octet-stream' }); s.end(b); }); }).listen(0); const port = srv.address().port;
  const b = await chromium.launch({ args: ['--ignore-gpu-blocklist', '--use-angle=gl-egl', '--disable-gpu-watchdog'] }); const p = await b.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: dsf }); const logs = [];
  p.on('console', m => { const t = m.text(); if (/error|warn|fail|invalid/i.test(t + m.type())) { logs.push(t.slice(0, 1500)); console.log('[page]', t.slice(0, 1500)); } }); p.on('requestfailed', r => console.log('[reqfail]', r.url().slice(0, 160), r.failure()?.errorText)); let dead; const died = new Promise((_, no) => dead = no); died.catch(() => { }); p.on('pageerror', e => { setTimeout(() => dead(new Error('page error before ready')), 1500); }); p.on('pageerror', e => console.log('[pageerror]', String(e.stack || e).slice(0, 900)));
  await p.goto(`http://127.0.0.1:${port}/${page}?${dev ? 'dev' : 'game'}&q=${q}&${args}`); await Promise.race([p.waitForFunction(() => (document.title === 'ready') || window.__ready || window.__err, null, { timeout: 90000 }), died]);
  const er = await p.evaluate(() => window.__err); if (er) throw new Error(er);
  return { p, b, logs, close: async () => { await b.close(); srv.close(); } };
};
if (require.main === module) (async () => {
  const [out, w = 1280, h = 720, q = 'low', ...js] = process.argv.slice(2); const t0 = Date.now(), s = await exports.open({ w: +w, h: +h, q }); console.log('load', Date.now() - t0, 'ms');
  for (let i = 0; i < js.length; i++) { const t = Date.now(); await s.p.evaluate(js[i]); await s.p.screenshot({ timeout: 70000, path: js.length > 1 ? out.replace(/\.(\w+)$/, `_${i}.$1`) : out }); console.log('shot', i, Date.now() - t, 'ms'); } await s.close(); process.exit(0);
})().catch(e => { console.error(String(e).slice(0, 800)); process.exit(1); });
