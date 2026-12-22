// 60 fps clips of the player's own view, flown with on/off keys like a person would. node tools/film60.cjs outdir w h q clip [clip...]  (resumable; FROM=n skips drawing the first n)
const { open } = require('./shot.cjs'), fs = require('fs');
const CLIPS = {
  start: { n: 330, ship: 0, seed: 4, at: null, lane: '(s,L)=>L*.7' },
  hairpin: { n: 330, ship: 3, seed: 5, at: 4560, v: 165, pack: 1, lane: '(s,L)=>L*.8' },
  leap: { n: 270, ship: 1, seed: 6, at: 2820, v: 176, pack: 1, surge: 1, lane: '(s,L)=>L*.4' },
  spiral: { n: 480, ship: 0, seed: 12, at: 5560, v: 165, pack: 1, lane: '(s,L)=>s<5900?9.5:s<6130?-10:s<6420?9:L*.7' },
};
(async () => {
  const [, , out, w, h, q, ...names] = process.argv;
  for (const k of names.length ? names : Object.keys(CLIPS)) {
    const c = CLIPS[k], dir = out + '/' + k, file = i => `${dir}/${String(i).padStart(4, '0')}.jpg`; fs.mkdirSync(dir, { recursive: true }); let from = 0; while (fs.existsSync(file(from))) from++; if (from >= c.n) { console.log(k, 'complete'); continue; }
    const s = await open({ w: +w, h: +h, q, args: 'nodyn' }), t0 = Date.now(); await s.p.evaluate(c => {
      const D = __dev, T = D.track; D.newRace({ ship: c.ship, seed: c.seed, level: 1 }); const R = D.race, P = R.player; R.autopilot(false); R.assist = .55; D.W.pipe.dyn = 1; const lane = eval(c.lane); let w = 0, n = 0;
      if (c.at !== null) { R.time = 10; R.state = 'race'; let k = 0; R.craft.forEach(o => { const me = o === P, s = me ? c.at : c.at + [-14, 13, 27, 46, 70, 95, 125, -30, 160, 200, 240][k], u = me ? lane(c.at, R.line.at(c.at)) : [4, -5, 7, -2, 5, -7, 1, -4, 6, -3, 2][k]; if (!me) k++; o.reset(s, u); for (let i = 0; i < 3; i++) o.vel[i] = o.fwd[i] * c.v * (me ? 1 : .96); o.lap = 1; o.prog = T.delta(o.s, T.start) + (T.delta(o.s, T.start) < 0 ? T.length : 0); }); } else while (R.time < -1.6) R.step(1 / 120);
      R.craft.forEach((o, i) => { D.stage.snap(o, D.stage.prev[i]); o.ev.length = 0; }); D.stage.fx.reset(); D.stage.acc = 0; D.chase.reset = true; D.W.pipe.first = true; D.stage.nearFade = true; D.stage.time = 40;
      window.__drive = () => { const v = Math.max(30, P.speed), la = 14 + v * .42, [x, z] = P.aim(P.s + la, lane(P.s + la * .5, R.line.at(P.s + la))); w = w * .7 + P.yawRate * .3; const e = Math.atan2(x, z) - w * .15 - Math.sin(P.slip) * .28, k = T.curv(P.s + v * .5), hard = Math.abs(k) * v > .74 && e * -Math.sign(k) > -.03, I = P.in; I.steer = e > .035 ? 1 : e < -.035 ? -1 : 0; I.abR = hard && k < 0 ? 1 : 0; I.abL = hard && k > 0 ? 1 : 0; I.thrust = R.time < -1.1 ? 0 : 1; I.pitch = P.airTime > .08 && P.airTime < .45 ? .7 : P.airTime > .45 ? -.6 : 0; if (c.surge && n === 40) I.surge = true; n++; };
    }, c);
    for (let i = 0; i < c.n; i++) { const d = await s.p.evaluate(draw => { const D = __dev, p = D.W.pipe, r = p.render; __drive(); if (!draw) { p.render = () => { }; D.frame(1 / 60); p.render = r; p.first = true; return null; } D.frame(1 / 60); return document.getElementById('c').toDataURL('image/jpeg', .95); }, i >= +(process.env.FROM || 0) && !fs.existsSync(file(i))); if (d) { fs.writeFileSync(file(i) + '.part', Buffer.from(d.split(',')[1], 'base64')); fs.renameSync(file(i) + '.part', file(i)); } }
    console.log(k, c.n, 'frames', ((Date.now() - t0) / 1000).toFixed(0) + ' s', s.logs.length ? s.logs.slice(0, 3) : ''); await s.close();
  }
  process.exit(0);
})().catch(e => { console.error(String(e).slice(0, 900)); process.exit(1); });
