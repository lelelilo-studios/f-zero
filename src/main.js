import { THREE, U } from './gfx/lib.js';
import { loadWorld } from './world.js';
import { Race, DT, KMH } from './sim.js';
import { ChaseCam, CineCam } from './camera.js';
const Q = new URLSearchParams(location.search), canvas = document.getElementById('c');
const W = await loadWorld(canvas, Q.get('q') || 'high'); const { pipe, track } = W;
const size = () => pipe.size(innerWidth, innerHeight); size(); addEventListener('resize', size);
let race = new Race(track, {}); race.autopilot(true); const chase = new ChaseCam(track), cine = new CineCam(track); let time = 0, acc = 0;
const ph = race.craft.map(() => { const m = new THREE.Mesh(new THREE.ConeGeometry(2, 8, 4).rotateX(Math.PI / 2), pipe.scene.children[0].material); return m; });
const vis = c => ({ pos: new THREE.Vector3(...c.pos), fwd: new THREE.Vector3(...c.fwd), up: new THREE.Vector3(...c.up) });
function frame(dt, camFn) { for (let i = 0; i < Math.round(dt / DT); i++) race.step(DT); time += dt; const p = race.player, v = vis(p); if (camFn) camFn(pipe.cam, cine, v, p); else chase.update(pipe.cam, p, v, dt); pipe.render(dt, time, v.pos); }
window.__dev = { W, THREE, U, get race() { return race; }, frame, chase, cine, track, ff(s) { while (race.time < s) race.step(DT); chase.reset = true; pipe.first = true; },
  warp(s, v = 165) { const c = race.player; c.reset(s, W.line.at(s)); for (let i = 0; i < 3; i++) c.vel[i] = c.fwd[i] * v; race.time = 10; race.state = 'race'; chase.reset = true; pipe.first = true; } };
document.title = 'ready'; if (!Q.has('dev')) { let l = performance.now(); (function loop(n) { const d = Math.min(.05, (n - l) / 1000); l = n; frame(Math.max(DT, Math.round(d / DT) * DT)); requestAnimationFrame(loop); })(l); }
