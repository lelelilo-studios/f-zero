import { THREE, U } from './gfx/lib.js';
import { DRY } from './circuit.js';
const { loadWorld } = await import(DRY ? './worlds/ochra.js' : './world.js');
import { Race, DT, KMH } from './sim.js';
import { ChaseCam, CineCam } from './camera.js';
import { Stage } from './stage.js';
const Q = new URLSearchParams(location.search), canvas = document.getElementById('c');
const W = await loadWorld(canvas, Q.get('q') || 'high'); await W.late(); const { pipe, track } = W;
const size = () => pipe.size(innerWidth, innerHeight); size(); addEventListener('resize', size);
const stage = new Stage(W); let race; const newRace = o => { race = new Race(track, o); race.autopilot(true); stage.setRace(race); }; newRace({ ship: +(Q.get('ship') || 0) });
const chase = new ChaseCam(track), cine = new CineCam(track);
function frame(dt, camFn) { stage.tick(dt); chase.jolt = Math.max(chase.jolt, stage.quake); stage.quake = 0; const i = race.craft.indexOf(race.player), p = race.player, f = stage.fleet[i]; const step = () => stage.update(dt, pipe.cam); f.update(p, stage.prev[i], stage.alpha, 0, stage.time, pipe.cam); if (camFn) camFn(pipe.cam, cine, f.vis, p, stage); else { chase.wreck = stage.grave; chase.update(pipe.cam, p, f.vis, dt); } step(); pipe.render(dt, stage.time, f.pos, f.vis.s); }
window.__dev = { W, THREE, U, stage, newRace, get race() { return race; }, frame, chase, cine, track, ff(s) { while (race.time < s) race.step(DT); race.craft.forEach((c, i) => { stage.snap(c, stage.prev[i]); c.ev.length = 0; }); stage.fx.reset(); chase.reset = true; pipe.first = true; },
  warp(s, v = 165) { const c = race.player; c.reset(s, W.line.at(s)); for (let i = 0; i < 3; i++) c.vel[i] = c.fwd[i] * v; race.time = 10; race.state = 'race'; c.lap = 1; stage.snap(c, stage.prev[race.craft.indexOf(c)]); stage.fx.reset(); chase.reset = true; pipe.first = true; } };
document.title = 'ready'; if (!Q.has('dev')) { let l = performance.now(); (function loop(n) { const d = Math.min(.05, (n - l) / 1000); l = n; frame(d); requestAnimationFrame(loop); })(l); }
