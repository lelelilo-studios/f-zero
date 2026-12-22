// The game around the race: states, loop, cameras, records, coaching.
import { THREE } from './gfx/lib.js';
import { Race, DT, KMH } from './sim.js';
import { SHIPS } from './ships.js';
import { ChaseCam, CineCam } from './camera.js';
import { Stage } from './stage.js';
import { Input } from './input.js';
import { fmt } from './ui.js';
import { Ghost } from './gfx/craft.js';
const GSTEP = .1;
const store = { get(k, d) { try { return JSON.parse(localStorage.getItem('overtide.' + k)) ?? d; } catch { return d; } }, set(k, v) { try { localStorage.setItem('overtide.' + k, JSON.stringify(v)); } catch { } } };
const smooth = x => { x = Math.min(1, Math.max(0, x)); return x * x * (3 - 2 * x); }, V = (...a) => new THREE.Vector3(...a);
const LEVELS = ['Club', 'Pro', 'Ace'], TIERS = ['low', 'medium', 'high', 'ultra'];
const KM = (7265.18 * KMH / 3600).toFixed(1);       // lap length on the same display scale as the speedometer
export const defaults = { ship: 0, level: 0, laps: 3, quality: 'auto', music: 7, sfx: 8, assist: 1, shake: 2, blur: 2, seen: {} };
export const loadSettings = () => ({ ...defaults, ...store.get('settings', {}) });

export class Game {
  constructor(W, ui, audio, opt = {}) {
    Object.assign(this, { W, ui, audio, pipe: W.pipe, track: W.track }); this.set = opt.settings || loadSettings(); this.rec = store.get('records', { lap: null, cum: null, race: {} });
    this.input = new Input(); this.stage = new Stage(W); this.chase = new ChaseCam(W.track); this.cine = new CineCam(W.track); this.state = 'boot'; this.t = 0; this.edges = { surge: false, shunt: 0 }; this.shot = 0; this.shotT = 0; this.veil = 1; this.veilTo = 0; this.ev = []; this.auto = opt.auto || 'high'; this.ft = []; this.hold = 0;
    ui.setMap(W.track); ui.act = a => this[a]?.(); ui.sound = s => audio.ui(s); ui.onback = () => this.back(); this.stage.onEvent = (e, c, f) => this.event(e, c, f); this.applySettings(); this.bindTouch();
    addEventListener('visibilitychange', () => { if (document.hidden && this.state === 'race') this.pause(); }); addEventListener('resize', () => this.resize()); this.resize();
  }
  save() { store.set('settings', this.set); }
  resize() { this.pipe.size(innerWidth, innerHeight); }
  applySettings() { const s = this.set, q = s.quality === 'auto' ? this.auto : s.quality; if (this.pipe.qname !== q) this.pipe.setQuality(q); this.pipe.blurScale = [0, .55, 1][s.blur]; this.chase.shakeScale = [0, .5, 1][s.shake]; this.audio.volume(s.music / 10, s.sfx / 10); if (this.race) this.race.assist = [0, .55, .92][s.assist]; }
  // ---- states
  attract() { const r = new Race(this.track, { level: 2, seed: 3 + (Math.random() * 1e4 | 0), ship: this.set.ship, laps: 99 }); r.autopilot(true); this.race = r; this.stage.setRace(r); while (r.time < 9) r.step(DT); this.settle(); this.shot = 0; this.shotT = 0; }
  settle() { this.race.craft.forEach((c, i) => { this.stage.snap(c, this.stage.prev[i]); c.ev.length = 0; }); this.stage.fx.reset(); this.stage.acc = 0; this.chase.reset = true; this.pipe.first = true; }
  title(sel) { if (this.state !== 'help' && this.state !== 'settings' || !this.race?.auto) this.attract(); this.state = 'title'; this.audio.scene('title'); this.ui.title([{ label: 'Race', act: () => this.garage('race') }, { label: 'Time trial', act: () => this.garage('trial') }, { label: 'How to fly', act: () => this.help() }, { label: 'Settings', act: () => this.settings() }]); if (sel) this.ui.focus(sel, true); }
  garage(mode) { this.mode = mode; this.cut(() => { this.state = 'garage'; this.park(); this.garageUI(0); }); }
  park() { const r = new Race(this.track, { ship: this.set.ship, solo: true }); const c = r.player; c.reset(this.track.wrap(this.track.start - 34), -2); this.race = r; this.stage.setRace(r); this.settle(); this.t = 0; }
  garageUI(sel) {
    const s = this.set, O = [{ label: 'Craft', val: SHIPS[s.ship].name, lr: d => { s.ship = (s.ship + d + SHIPS.length) % SHIPS.length; this.save(); this.park(); this.garageUI(0); } }];
    if (this.mode === 'race') O.push({ label: 'Rivals', val: LEVELS[s.level], lr: d => { s.level = (s.level + d + 3) % 3; this.save(); this.garageUI(1); } }); O.push({ label: 'Laps', val: String(s.laps), lr: d => { const L = [2, 3, 5, 8]; s.laps = L[(L.indexOf(s.laps) + d + 4) % 4]; this.save(); this.garageUI(this.mode === 'race' ? 2 : 1); } }); O.push({ label: this.mode === 'race' ? 'Race' : 'Time trial', val: 'Start', go: true, act: () => this.start() }); for (const o of O) o.act ??= () => this.start();
    this.ui.garage(SHIPS[s.ship], O, sel);
  }
  start() { this.cut(() => { const s = this.set, solo = this.mode === 'trial'; this.race = new Race(this.track, { ship: s.ship, laps: s.laps, level: s.level, solo, seed: 1 + (Math.random() * 1e5 | 0), assist: [0, .55, .92][s.assist] }); this.stage.setRace(this.race); this.settle(); this.state = 'intro'; this.t = 0; this.race.time = -3.6; this.cum = []; this.lastSec = ''; this.ui.card(solo ? ['Time trial', KM + ' km lap'] : [s.laps + (s.laps > 1 ? ' laps' : ' lap'), KM + ' km each', this.race.craft.length + ' craft']); this.ui.delta(null); this.ui.tip(''); this.ui.say(''); this.audio.scene('race'); this.lit = -1; this.slides = 0; this.hinted = {}; this.doneT = 0; this.ghostRec = []; this.setupGhost(); }); }
  beginGrid() { this.state = 'race'; this.t = 0; this.race.time = -3.6; this.chase.reset = true; this.ui.show('hud'); this.ui.scr.touch.classList.toggle('on', this.input.touch.on); this.audio.music('race'); }
  pause() { if (this.state !== 'race') return; this.state = 'pause'; this.audio.duck(true); this.ui.pause([{ label: 'Resume', act: () => this.resume() }, { label: 'Restart', act: () => { this.audio.duck(false); this.start(); } }, { label: 'Settings', act: () => this.settings() }, { label: 'How to fly', act: () => this.help() }, { label: 'Quit to title', act: () => { this.audio.duck(false); this.cut(() => this.title()); } }]); }
  resume() { this.state = 'race'; this.audio.duck(false); this.ui.show('hud'); this.input.k.clear(); this.stage.acc = 0; }
  help() { this.from = this.state; this.state = 'help'; this.ui.help(); }
  settings() { if (this.state !== 'settings') { this.from = this.state; this.ui.sel = 0; } this.state = 'settings'; const s = this.set, cyc = (k, n) => d => { s[k] = (s[k] + d + n) % n; done(); }, lin = k => d => { s[k] = Math.max(0, Math.min(10, s[k] + d)); done(); }, done = () => { this.applySettings(); this.save(); this.settings(); };
    const Q = ['auto', ...TIERS]; this.ui.settings([{ label: 'Picture quality', val: () => s.quality === 'auto' ? `Auto (${this.auto})` : s.quality[0].toUpperCase() + s.quality.slice(1), note: 'Resolution adapts to hold the frame rate', lr: d => { s.quality = Q[(Q.indexOf(s.quality) + d + Q.length) % Q.length]; this.pipe.dyn = 1; done(); } }, { label: 'Motion blur', val: () => ['Off', 'Light', 'Full'][s.blur], lr: cyc('blur', 3) }, { label: 'Camera shake', val: () => ['Off', 'Light', 'Full'][s.shake], lr: cyc('shake', 3) }, { label: 'Steering assist', val: () => ['Off', 'Light', 'Strong'][s.assist], note: 'Follows the bend for you; you still have to race it', lr: cyc('assist', 3) }, { label: 'Music', val: () => s.music + ' / 10', lr: lin('music') }, { label: 'Effects', val: () => s.sfx + ' / 10', lr: lin('sfx') }]); }
  back() { const f = this.from; if (this.state === 'help' || this.state === 'settings') { this.audio.ui('back'); const it = this.state === 'help' ? 2 : 3; if (f === 'pause') { this.state = 'race'; this.pause(); } else this.title(it); } else if (this.state === 'garage') { this.audio.ui('back'); this.cut(() => this.title()); } else if (this.state === 'pause') this.resume(); }
  /** dip to black, swap, come back */
  cut(fn) { if (this.pend) return; this.pend = fn; this.veilTo = 1; }
  // ---- race events: messages, coaching, sound
  event([t, v], c, f) {
    const mine = c === this.race.player && (!this.race.auto || c.finished), ui = this.ui, live = this.state === 'race'; this.audio.event(t, v, c, mine, f); if (!mine || !live) return; if (t === 'finish') return this.finish(); if (c.finished) return; const I = this.input;
    if (t === 'launch') v > 0 ? ui.say('Perfect launch') : v < 0 && ui.say('Flooded', 'Open the throttle later'); else if (t === 'slipkick') ui.say(v >= 1 ? 'Full slide kick' : 'Slide kick'); else if (t === 'surge' && v) ui.say('Chained surge'); else if (t === 'clean') ui.say('Clean landing'); else if (t === 'slam') ui.say('Slammed ' + v); else if (t === 'slammed') ui.say('', v + ' slammed you'); else if (t === 'wreck') ui.say('Wrecked', 'Back in a moment', '#ff7a66'); else if (t === 'fall') ui.say('Overboard', 'Back in a moment', '#ff7a66'); else if (t === 'deny') ui.say('', 'Not enough hull to surge');
    if (t === 'wall') I.rumble(Math.min(1, v / 30), .4, 160); else if (t === 'surge') I.rumble(.5, .8, 260); else if (t === 'land') I.rumble(v, .3, 180); else if (t === 'bump') I.rumble(.3, .3, 90);
    if (t === 'lap' && !c.finished) { const L = c.laps[c.laps.length - 1], pb = !this.rec.lap || L < this.rec.lap; if (pb) { this.rec.lap = L; this.rec.cum = this.cum; this.rec.ship = c.spec.id; store.set('records', this.rec); this.keepGhost(); } const n = v; ui.say(n === this.race.laps ? 'Final lap' : 'Lap ' + n, pb ? fmt(L) + '  best lap' : fmt(L)); this.cum = []; this.ghostRec = []; }
  }
  finish() { const r = this.race, P = r.player, L = P.laps[P.laps.length - 1]; if (!this.rec.lap || L < this.rec.lap) { this.rec.lap = L; this.rec.cum = this.cum; store.set('records', this.rec); this.keepGhost(); } const key = (this.mode === 'trial' ? 't' : 'r' + this.set.level) + r.laps, old = this.rec.race[key]; this.newRec = !old || P.finishTime < old; if (this.newRec) { this.rec.race[key] = P.finishTime; store.set('records', this.rec); } this.oldRec = old; this.doneT = .001; this.ui.show(); this.finPlace = P.place; this.audio.event('finishline', P.place, P, true); this.pipe.fade = 0; this.flash = 1; }
  results() {
    this.state = 'results'; const r = this.race, P = r.player, T = c => c.finished ? c.finishTime : r.time + Math.max(.05, (r.laps * this.track.length - c.prog)) / 150, nth = ['', 'First', 'Second', 'Third', 'Fourth', 'Fifth', 'Sixth', 'Seventh', 'Eighth', 'Ninth', 'Tenth', 'Eleventh', 'Twelfth'], items = [{ label: 'Race again', act: () => this.start() }, { label: 'Change craft', act: () => this.garage(this.mode) }, { label: 'Title', act: () => this.cut(() => this.title()) }], best = Math.min(...P.laps);
    if (this.mode === 'trial') this.ui.results({ solo: true, big: '', head: fmt(P.finishTime), sub: this.newRec ? 'New record for ' + r.laps + ' laps' : 'Record ' + fmt(this.oldRec), rows: P.laps.map((x, i) => ({ me: x === best, a: 'Lap ' + (i + 1), t: fmt(x), g: x === best ? '' : '+' + (x - best).toFixed(3) })), items });
    else { const all = [...r.craft].sort((a, b) => T(a) - T(b)), t0 = T(all[0]); this.ui.results({ big: '', head: nth[this.finPlace] || 'Finished', sub: fmt(P.finishTime) + (this.newRec ? ', a new record' : '') + '. Best lap ' + fmt(best), rows: all.map((c, i) => ({ me: c === P, p: i + 1, n: c.name, c: c.spec.name, b: c.laps.length ? fmt(Math.min(...c.laps)) : '–', t: i ? '+' + (T(c) - t0).toFixed(2) : fmt(t0) })), items }); }
  }
  // ---- ghost of the best lap, time trial only
  setupGhost() {
    if (this.ghostV) { this.pipe.scene.remove(this.ghostV.mesh); this.ghostV.mat.dispose(); this.ghostV = null; } const g = this.mode === 'trial' ? store.get('ghost2', null) : null; this.ghost = null; this.nextGhost = null;
    if (g && this.W.ships[g.ship] && g.d?.length > 60) { this.ghost = g; this.ghostV = new Ghost(this.W.ships, g.ship); this.pipe.scene.add(this.ghostV.mesh); }
  }
  showGhost(cam) { const r = this.race, P = r.player; if (this.nextGhost && P.lap > 0 && r.time - P.lapStart < 1) { this.setupGhost(); } this.ghostV?.update(this.ghost.d, GSTEP, P.lap > 0 && !P.finished ? r.time - P.lapStart : -1, this.track, cam, this.stage.time); }
  keepGhost() { if (this.mode === 'trial' && this.ghostRec.length > 20) { store.set('ghost2', { ship: this.race.player.spec.id, d: this.ghostRec.map(x => +x.toFixed(2)) }); this.nextGhost = 1; } }
  // ---- input
  bindTouch() { const T = this.ui.scr.touch, I = this.input.touch, on = e => { if (this.state === 'intro') this.skip = true; if (e.pointerType !== 'touch' || I.on) return; I.on = true; document.body.classList.add('touch'); if (this.state === 'race') T.classList.add('on'); }; addEventListener('pointerdown', on); const st = T.querySelector('.st'), k = st.firstChild, mv = e => { const b = st.getBoundingClientRect(), x = Math.max(-1, Math.min(1, ((e.clientX - b.left) / b.width - .5) * 2.5)); I.steer = Math.sign(x) * Math.pow(Math.abs(x), 1.3); const y = Math.max(0, Math.min(1, ((e.clientY - b.top) / b.height - .72) * 4)); I.brake = y; st.classList.toggle('dn', y > .2); k.style.left = 37 + x * 35 + '%'; k.style.top = 8 + y * 22 + '%'; }; st.addEventListener('pointerdown', e => { st.setPointerCapture(e.pointerId); mv(e); }); st.addEventListener('pointermove', e => st.hasPointerCapture(e.pointerId) && mv(e)); const end = () => { I.steer = I.brake = 0; st.classList.remove('dn'); k.style.left = '37%'; k.style.top = '8%'; }; st.addEventListener('pointerup', end); st.addEventListener('pointercancel', end);
    const hold = (s, a, b) => { const e = T.querySelector(s); e.addEventListener('pointerdown', x => { e.setPointerCapture(x.pointerId); a(); }); for (const n of ['pointerup', 'pointercancel']) e.addEventListener(n, () => b?.()); }; let tap = [0, 0]; const twice = d => { const n = performance.now(); if (tap[0] === d && n - tap[1] < 280) { this.edges.shunt = d; tap = [0, 0]; } else tap = [d, n]; }; hold('.al', () => { I.abL = 1; twice(-1); }, () => I.abL = 0); hold('.ar', () => { I.abR = 1; twice(1); }, () => I.abR = 0); hold('.su', () => { if (this.race.time < 0) I.rev = 1; else this.edges.surge = true; }, () => I.rev = 0); hold('.pa', () => this.pause()); }
  controls() {
    const I = this.input, i = I.poll(), P = this.race?.player; if (I.touch.on && this.race?.time < 0) i.thrust = I.touch.rev ? 1 : i.keyThrust; if (this.state === 'race' && !this.race.auto) { if (i.surge) this.edges.surge = true; if (i.shunt) this.edges.shunt = i.shunt; if (I.pressed('view')) this.chase.mode = (this.chase.mode + 1) % 3; if (I.pressed('pause')) this.pause(); this.lookBack = i.back; I.capture = true; }
    else { I.capture = false; const p = I.pad, h = c => I.hit.has(c); if (this.state === 'intro' || this.state === 'race') { if (I.hit.size || p._ok) this.skip = true; } else if (!this.pend) { if (h('ArrowUp') || h('KeyW') || p._up) this.ui.key('up'); if (h('ArrowDown') || h('KeyS') || p._dn) this.ui.key('dn'); if (h('ArrowLeft') || h('KeyA') || p._lf) this.ui.key('lf'); if (h('ArrowRight') || h('KeyD') || p._rt) this.ui.key('rt'); if (h('Enter') || h('Space') || h('NumpadEnter') || p._ok) this.ui.key('ok'); if (h('Escape') || h('Backspace') || p._esc) this.back(); } }
    this.ctl = i; I.end();
  }
  drive(dt, first) { const P = this.race.player, i = this.ctl; if (!P || this.race.auto) return; const q = P.in; if (this.input.last === 'keys' && !this.input.touch.on) { const r = i.steer === 0 || Math.sign(i.steer) !== Math.sign(q.steer || i.steer) ? 9 : 4.2; q.steer += Math.max(-r * dt, Math.min(r * dt, i.steer - q.steer)); } else q.steer = i.steer; q.thrust = i.thrust; q.brake = i.brake; q.abL = i.abL; q.abR = i.abR; q.pitch = i.pitch; if (P.airTime > .1) q.brake = 0; q.surge = this.edges.surge; q.shunt = this.edges.shunt; this.edges.surge = false; this.edges.shunt = 0; }
  // ---- coaching: each hint appears until the player has done the thing
  coach() {
    const r = this.race, P = r.player, k = this.set.seen, ui = this.ui, K = this.input.last === 'pad' ? { th: 'A', ab: 'LB / RB', su: 'X', dn: 'stick back' } : this.input.touch.on ? { th: 'Surge', ab: '◄ or ►', su: 'Surge', dn: 'Pad down' } : { th: '↑', ab: 'Q / E', su: 'Space', dn: '↓' }; let h = ''; const s = P.s, cd = r.time;
    if (cd < -.2 && !k.launch) h = K.th ? `Hold <b>${K.th}</b> when light 4 comes on` : ''; else if (cd > 0) {
      if (P.airTime > .3 && !k.land) h = `<b>${K.dn}</b> lifts the nose. Let it fall before you touch down`; else if (!k.slide && r.track.sectionAt(s) !== 'Lantern Quay' && Math.abs(r.track.frame(s + 60).k) > .004) h = `Hold <b>${K.ab}</b> on the inside of the bend, then let go`; else if (!k.surge && P.lap >= 1 && P.speed > 120 && Math.abs(r.track.frame(s + 80).k) < .002 && P.prog > 1200) h = `<b>${K.su}</b> surges. It costs hull`; else if (!k.repair && P.hull < P.spec.hull * .5) h = 'Green strips repair the hull'; }
    if (P.kick > .9 && P.kickPow > 0 && !k.slide) { k.slide = 1; this.save(); } if (P.surgeT > 1 && !k.surge) { k.surge = 1; this.save(); } if (P.charging > .5 && !k.repair) { k.repair = 1; this.save(); } if (cd > .1 && P.launchOK) k.launch = 1; if (cd > .1 && cd < .3 && P.kick > .5 && !k.launch) { k.launch = 1; this.save(); } if (P.landQ > .5 && P.kick > .5 && !k.land) { k.land = 1; this.save(); } ui.tip(this.state === 'race' && !P.finished ? h : '');
  }
  // ---- cameras for menus
  shots(dt, cam) {
    const r = this.race, tr = this.track, S = this.stage, L = r.order[0], li = r.craft.indexOf(L), lf = S.fleet[li], T = this.shotT += dt; const list = [
      [9, () => { const s = 3350 + T * 4, f = tr.surface(s, 0); cam.position.set(610 - T * 5, 150 - T * 1.5, 330 - T * 9); cam.up.set(0, 1, 0); cam.lookAt(120, 40, -360); cam.fov = 50; }],
      [7, () => { this.cine.orbit(cam, { pos: lf.pos, fwd: lf.vis.fwd, up: lf.vis.up }, .55 + T * .10, 8.6 - T * .15, 1.5 + T * .08, 46, .8, .4); }],
      [8, () => { cam.position.set(60 + T * 8, 34 + T * 1.2, -1030 + T * 2); cam.up.set(0, 1, 0); cam.lookAt(260, 30, -1240); cam.fov = 46; }],
      [7, () => { this.cine.orbit(cam, { pos: lf.pos, fwd: lf.vis.fwd, up: lf.vis.up }, 2.75 - T * .05, 11.5, 2.6, 58, 2, 1); }]];
    if (T > list[this.shot % list.length][0]) { this.shot++; this.shotT = 0; this.pipe.first = true; return this.shots(0, cam); } list[this.shot % list.length][1]();
  }
  introCam(cam, t) {
    const tr = this.track, sh = [[3.0, u => { const f = tr.surface(tr.start - 128 + u * 34, -5); cam.position.set(f.p[0], f.p[1] + 21 - u * 6, f.p[2]); cam.up.set(0, 1, 0); const q = tr.surface(tr.start + 90, 2).p; cam.lookAt(q[0], q[1] + 9, q[2]); cam.fov = 46; }], [2.6, u => { const f = tr.surface(tr.start - 6 - u * 46, 11 - u * 2); cam.position.set(f.p[0] + 5, f.p[1] + 1.5 + u * .7, f.p[2]); cam.up.set(0, 1, 0); const q = tr.surface(tr.start - 52 - u * 46, 0).p; cam.lookAt(q[0], q[1] + 1.4, q[2]); cam.fov = 40; }]];
    let a = 0; for (let i = 0; i < sh.length; i++) { if (t < a + sh[i][0]) { if (this.ishot !== i) { this.ishot = i; this.pipe.first = true; } sh[i][1]((t - a) / sh[i][0]); return true; } a += sh[i][0]; } return false;
  }
  frame(dt) {
    this.controls(); const { pipe, stage, ui } = this, cam = pipe.cam; if (this.pend && this.veil >= .999) { const f = this.pend; this.pend = null; f(); this.veilTo = 0; } this.veil += Math.sign(this.veilTo - this.veil) * Math.min(Math.abs(this.veilTo - this.veil), dt * 4.2); ui.fade(smooth(this.veil));
    const st = this.state, frozen = st === 'pause' || ((st === 'help' || st === 'settings') && this.from === 'pause'), r = this.race; if (!r) return; this.t += dt; const sdt = frozen ? 0 : dt; const parked = st === 'garage' || st === 'intro';
    if (!frozen && !parked) stage.tick(dt, (d, f) => this.drive(d, f)); if (st === 'garage') { r.time = -9; r.step(DT); r.player.thrustVis = .12; }
    const P = r.player, pi = r.craft.indexOf(P), f = stage.fleet[pi], a = Math.min(1, stage.acc < 1e-6 ? 1 : stage.acc / DT); f.update(P, stage.prev[pi], a, 0, stage.time, cam); const vis = { pos: f.pos, fwd: f.vis.fwd, up: f.vis.up };
    if (st === 'garage') { const s = .55 + Math.sin(this.t * .22) * .55; cam.setViewOffset(1000, 1000 * innerHeight / innerWidth, -120, 0, 1000, 1000 * innerHeight / innerWidth); this.cine.orbit(cam, vis, .42 + s * .62, 12.4, 1.55 + .5 * Math.sin(this.t * .17), 36, 0, .35); } else if (cam.view) { cam.clearViewOffset(); }
    if (st === 'intro') { if (!this.introCam(cam, this.t) || (this.skip && this.t > .3)) { if (this.t > .1) { this.skip = false; this.ishot = -1; this.beginGrid(); } } }
    if (this.state === 'race' || frozen) { if (!frozen || !this.camHeld) { this.chase.update(cam, P, vis, sdt || 1e-4, this.lookBack); if (r.time < -1.0 && !P.finished) { const k = smooth((r.time + 3.6) / 2.5), p = cam.position.clone(), q = cam.quaternion.clone(), fv = cam.fov; this.cine.orbit(cam, vis, 2.35 + k * .7, 7.2, 1.3 + k * 1.4, 46, 1.5, .6); cam.position.lerp(p, k); cam.quaternion.slerp(q, k); cam.fov += (fv - cam.fov) * k; } } this.camHeld = frozen; }
    else if (st === 'title' || ((st === 'help' || st === 'settings') && this.from === 'title')) this.shots(dt, cam);
    if (this.doneT) { this.doneT += dt; const w = this.doneT; cam.setViewOffset(1000, 1000 * innerHeight / innerWidth, -245 * smooth((w - 1.6) / 1.8), 0, 1000, 1000 * innerHeight / innerWidth); this.cine.orbit(cam, vis, .75 + w * .16, 10 + Math.min(4, w * .5), 2.4, 48, 0, .6); if (w > 2.6 && this.state === 'race') this.results(); }
    { const T = ({ title: [3.0, .74, 0, 1], garage: [3.3, .60, 2.4, .40], intro: [0, 1, 2.9, .60] })[st] || (this.doneT && this.ui.scr.results.classList.contains('on') ? [2.0, .80, 0, 1] : (st === 'help' || st === 'settings') && this.from === 'title' ? [3.0, .74, 0, 1] : [0, 1, 0, 1]), q = pipe.lens.scrim, k = 1 - Math.exp(-dt * 6); for (const i of [0, 2]) { if (T[i]) q[i + 1] = T[i + 1]; q[i] += (T[i] - q[i]) * k; if (q[i] < .01) q[i] = 0; } }
    stage.nearFade = this.state === 'race' && !r.auto && !this.doneT; stage.update(frozen ? 0 : dt, cam); pipe.lens.ca = st === 'race' ? 1 + Math.max(0, P.speed / 168 - 1) * 2.2 + P.hit * 4 : .6;
    if (this.state === 'race' && !P.finished && !r.auto) this.raceHud(dt, P, cam); const hurt = st === 'race' ? Math.max(P.hit * .8, P.hull < P.spec.hull * .22 && !P.dead ? .28 + .16 * Math.sin(this.t * 9) : 0, P.dead > 0 ? .5 : 0) : 0; ui.hurt(hurt);
    this.W.structs.lights.value.set(r.time < 0 ? Math.max(0, Math.floor((r.time + 3.0) / .6) + 1) : 5, r.time >= 0 && r.time < 4 ? 1 : 0); if (r.time > 6) this.W.structs.lights.value.set(0, 0);
    if (this.ghostV && this.race.auto) this.ghostV.mesh.visible = false; this.W.structs.excite.value = this.doneT || r.time < 6 ? .95 : .55; pipe.render(Math.max(dt, 1e-3), stage.time, f.pos); this.audio.update(dt, { state: this.state, race: r, P, cam, fleet: stage.fleet, inside: this.W.inside(P.s), frozen });
  }
  raceHud(dt, P, cam) {
    if (this.mode === 'trial') this.showGhost(cam);
    const r = this.race, ui = this.ui; ui.hud(r, P, cam, this.rec.lap, dt, this.mode === 'trial'); const n = ui.lights(r.time); if (r.time < 1.1 && n !== undefined) { const k = r.time >= 0 ? 9 : n; if (k !== this.lit) { if (k > 0) this.audio.event(k === 9 ? 'green' : 'light', k, P, true); this.lit = k; } }
    const sec = this.track.sectionAt(P.s); if (r.time > 1 && sec !== this.lastSec) { if (this.lastSec) { ui.section(sec); this.splits(P); } this.lastSec = sec; } if (r.time < 0) return this.coach();
    const b = Math.floor((P.prog - (P.lap - 1) * this.track.length) / this.track.length * 64); if (P.lap > 0 && b >= 0 && b < 64 && this.cum[b] === undefined) { this.cum[b] = r.time - P.lapStart; } if (this.mode === 'trial' && P.lap > 0) { while (this.ghostRec.length / 3 * GSTEP <= r.time - P.lapStart && this.ghostRec.length < 9000) this.ghostRec.push(P.s, P.u, P.h); } this.coach();
  }
  splits(P) { const c = this.rec.cum, b = this.cum.length - 1; if (c && c[b] != null && b > 3) this.ui.delta(this.cum[b] - c[b]); }
  /** hold the frame rate by trading resolution, slowly and without hunting */
  pace(ms) { if (this.state !== 'race' && this.state !== 'title') return; const F = this.ft; F.push(ms); if (F.length < 75) return; const s = [...F].sort((a, b) => a - b), m = s[37]; F.length = 0; const p = this.pipe, goal = 17.6; if (this.hold > 0) this.hold--; if (m > goal * 1.12 && p.dyn > .5) { p.dyn = Math.max(.5, p.dyn * Math.max(.78, Math.sqrt(goal / m) * .98)); this.hold = this.raised ? 40 : 6; this.raised = false; } else if (m < goal && p.dyn < 1 && this.hold === 0) { p.dyn = Math.min(1, p.dyn * 1.08); this.raised = true; this.hold = 5; } else if (p.dyn <= .52 && m > goal * 1.5 && this.set.quality === 'auto' && this.auto !== 'low') { this.auto = TIERS[TIERS.indexOf(this.auto) - 1]; p.dyn = .8; this.applySettings(); } }
}
