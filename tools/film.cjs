// Renders film shots frame by frame from the live game code. node tools/film.cjs outdir w h q every shot [shot...]   (every = write each n-th frame, for quick previews)
const { open } = require('./shot.cjs'), fs = require('fs');
const chase = (setup, n) => ({ setup, n });
const SHOTS = {
  a_bay: { n: 84, setup: '__dev.newRace({ship:0,seed:4});__dev.ff(24)', cam: `(u,cam)=>{const e=u*u*(3-2*u);cam.position.set(640-52*e,66-10*e,372-74*e);cam.up.set(0,1,0);cam.lookAt(120+20*e,40,-360);cam.fov=58-4*e;cam.updateProjectionMatrix();}` },
  b_grid: { n: 78, setup: '__dev.newRace({ship:0,seed:4});__dev.ff(-.35)', cam: `(u,cam,cine,vis,p)=>{const T=__dev.track,g=T.surface(T.start+34,-11.5);cam.position.set(g.p[0],g.p[1]+1.5,g.p[2]);cam.up.set(0,1,0);const q=__fp||(window.__fp=vis.pos.clone());q.lerp(vis.pos,.22);cam.lookAt(q.x,q.y+1,q.z);cam.fov=44;cam.updateProjectionMatrix();}` },
  c_needles: chase('__dev.newRace({ship:0,seed:4});__dev.ff(8.2)', 126),
  d_tunnel: chase('__dev.newRace({ship:2,seed:5});__dev.ff(14.4)', 108),
  e_leap: { n: 75, setup: '__dev.newRace({ship:3,seed:9});__dev.ff(17.9)', cam: `(u,cam,cine,vis)=>{cine.orbit(cam,vis,2.42-u*.75,11.5+2*Math.sin(u*3),2.2+1.6*u,54,2,.8);cam.updateProjectionMatrix();}` },
  f_cormorant: chase('__dev.newRace({ship:1,seed:6});__dev.ff(28.4)', 96),
  g_corkscrew: chase('__dev.newRace({ship:0,seed:12});__dev.ff(36.6)', 120),
  h_line: { n: 66, setup: '__dev.newRace({ship:3,seed:8});__dev.ff(42.6)', cam: `(u,cam,cine,vis)=>{cine.orbit(cam,vis,.62+u*.55,9.6-u*.6,1.5+u*.5,46,1,.5);cam.updateProjectionMatrix();}` },
  i_end: { n: 84, setup: '__dev.newRace({ship:0,seed:3});__dev.ff(33.2)', cam: `(u,cam,cine,vis)=>{cine.orbit(cam,vis,2.75-u*.25,12+u*5,2.6+u*2.4,52,2,1);cam.updateProjectionMatrix();}` },
};
(async () => {
  const [, , out, w, h, q, every, ...names] = process.argv, ev = +every;
  for (const k of names.length ? names : Object.keys(SHOTS)) {
    const sh = SHOTS[k], dir = out + '/' + k; fs.mkdirSync(dir, { recursive: true }); const file = i => `${dir}/${String(i).padStart(4, '0')}.jpg`; let miss = 0; for (let i = 0; i < sh.n; i += ev) if (!fs.existsSync(file(i))) miss++; if (!miss) { console.log(k, 'complete'); continue; }
    const s = await open({ w: +w, h: +h, q, args: 'nodyn' }), t0 = Date.now(); await s.p.evaluate(sh.setup + `;window.__fp=null;window.__cam=${sh.cam || 'null'};__dev.W.pipe.dyn=false;`);
    for (let i = 0; i < sh.n; i++) {
      const want = i % ev === 0 && !fs.existsSync(file(i));
      const d = await s.p.evaluate(([u, want]) => { const P = __dev.W.pipe, r = P.render, f = __cam && ((...a) => __cam(u, ...a)); if (!want) { P.render = () => { }; __dev.frame(1 / 30, f); P.render = r; P.first = true; return null; } if (P.first) { __dev.frame(1e-4, f); __dev.frame(1e-4, f); } __dev.frame(1 / 30, f); return document.getElementById('c').toDataURL('image/jpeg', .96); }, [i / (sh.n - 1), want]);
      if (d) { fs.writeFileSync(file(i) + '.part', Buffer.from(d.split(',')[1], 'base64')); fs.renameSync(file(i) + '.part', file(i)); }
    }
    console.log(k, sh.n, 'frames', ((Date.now() - t0) / 1000).toFixed(0) + ' s'); await s.close();
  }
  process.exit(0);
})().catch(e => { console.error(String(e).slice(0, 900)); process.exit(1); });
