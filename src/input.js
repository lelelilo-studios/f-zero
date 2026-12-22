// Keyboard, gamepad and touch, folded into one analogue state.
const MAP = { steerL: ['ArrowLeft', 'KeyA'], steerR: ['ArrowRight', 'KeyD'], thrust: ['ArrowUp', 'KeyW'], brake: ['ArrowDown', 'KeyS'], abL: ['KeyQ'], abR: ['KeyE'], surge: ['Space', 'ShiftLeft', 'ShiftRight'], shuntL: ['KeyZ'], shuntR: ['KeyC'], attack: ['KeyF', 'Enter'], spin: ['KeyX'], view: ['KeyV'], back: ['KeyB'], pause: ['Escape', 'KeyP'], reset: ['KeyR'] };
export class Input {
  constructor(el) {
    this.k = new Set(); this.hit = new Set(); this.pad = {}; this.touch = { on: false, steer: 0, abL: 0, abR: 0 }; this.last = 'keys'; this.enabled = true;
    addEventListener('keydown', e => { if (e.repeat) { if (this.capture) e.preventDefault(); return; } this.k.add(e.code); this.hit.add(e.code); this.last = 'keys'; if (this.capture && !e.ctrlKey && !e.metaKey && (Object.values(MAP).flat().includes(e.code))) e.preventDefault(); });
    addEventListener('keyup', e => this.k.delete(e.code)); addEventListener('blur', () => this.k.clear());
  }
  down(a) { return MAP[a].some(c => this.k.has(c)); }
  pressed(a) { const h = MAP[a].some(c => this.hit.has(c)) || this.pad['_' + a]; return h; }
  end() { this.hit.clear(); for (const k in this.pad) if (k[0] === '_') this.pad[k] = false; }
  poll() {
    const g = (navigator.getGamepads?.() || []).find(x => x && x.connected && x.buttons.length > 7), o = { steer: 0, thrust: 0, brake: 0, abL: 0, abR: 0, pitch: 0, back: false };
    o.steer = (this.down('steerR') ? 1 : 0) - (this.down('steerL') ? 1 : 0); o.thrust = this.down('thrust') ? 1 : 0; o.brake = this.down('brake') ? 1 : 0; o.abL = this.down('abL') ? 1 : 0; o.abR = this.down('abR') ? 1 : 0; o.back = this.down('back');
    o.pitch = (this.down('brake') ? 1 : 0) - (this.down('thrust') && this.k.has('ArrowUp') && false ? 1 : 0);
    if (g) {
      const b = i => g.buttons[i]?.value || 0, dz = x => { const a = Math.abs(x); return a < .12 ? 0 : Math.sign(x) * Math.pow((a - .12) / .88, 1.35); }, x = dz(g.axes[0] || 0) || (b(15) - b(14)), y = dz(g.axes[1] || 0), was = this.pb || [];
      if (Math.abs(x) > .1 || g.buttons.some(q => q.pressed)) this.last = 'pad'; if (x) o.steer = x; o.thrust = Math.max(o.thrust, b(0), b(7)); o.brake = Math.max(o.brake, b(6)); o.abL = Math.max(o.abL, b(4)); o.abR = Math.max(o.abR, b(5)); if (y) o.pitch = y;
      const edge = (i, n) => { if (b(i) > .5 && !(was[i] > .5)) this.pad['_' + n] = true; }; edge(2, 'surge'); edge(1, 'attack'); edge(3, 'spin'); edge(9, 'pause'); edge(0, 'ok'); edge(8, 'view'); edge(12, 'up'); edge(13, 'dn'); edge(14, 'lf'); edge(15, 'rt'); edge(1, 'esc'); edge(10, 'shuntL'); edge(11, 'shuntR'); this.pb = g.buttons.map(q => q.value); this.dev = g;
    }
    const t = this.touch; o.keyThrust = o.thrust; if (t.on) { o.steer = o.steer || t.steer; o.thrust = t.brake > .3 ? 0 : 1; o.pitch = o.pitch || t.brake || 0; o.abL = Math.max(o.abL, t.abL); o.abR = Math.max(o.abR, t.abR); o.brake = Math.max(o.brake, t.brake || 0); }
    o.surge = this.pressed('surge'); o.attack = this.pressed('attack'); o.spin = this.pressed('spin'); o.shunt = (this.pressed('shuntR') ? 1 : 0) - (this.pressed('shuntL') ? 1 : 0);
    // double-tap steer also rams, if the race says someone is there to be rammed: quick corrections look just the same
    o.tap = 0;
    const now = performance.now(); for (const [a, d] of [['steerL', -1], ['steerR', 1]]) if (MAP[a].some(c => this.hit.has(c))) { if (this.tap && this.tap[0] === d && now - this.tap[1] < 210) { o.tap = d; this.tap = null; } else this.tap = [d, now]; }
    return o;
  }
  rumble(s, w, ms) { try { this.last === 'pad' && this.dev?.vibrationActuator?.playEffect?.('dual-rumble', { duration: ms, strongMagnitude: s, weakMagnitude: w }); } catch { } }
}
