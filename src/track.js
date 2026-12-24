// The circuit as a queryable surface. Everything (physics, AI, meshes, camera)
// asks this module where the road is, so nothing can disagree about it.
//
// Track space: s = metres along the lap, u = metres to the right of centre
// (measured along the surface), h = metres above the surface.

const NO = -1e9, none = [NO, NO], nosky = { a: 1e12, turn0: 1e12, turn1: 1e12, crest0: 1e12, top: 1e12, over0: 1e12, over1: 1e12, pull: 1e12, b: 1e12 };          // a piece of road this circuit does not have
export class Track {
  /** gaps: [from, to, metres a second it takes to clear it]. tube: where the road closes round into a full circle; pipe says that one rides on the outside of it, not in it. floor: below this height one has fallen off */
  constructor(d) {
    Object.assign(this, { name: d.name, world: d.world || 'saltglass', length: d.length, n: d.n, start: d.start, gap: d.gap, gaps: d.gaps ?? [[...d.gap, 186]], tunnel: d.tunnel ?? none, corkscrew: d.corkscrew ?? none, sections: d.sections, pads: d.pads, charge: d.charge, loop: d.loop ?? none, tube: d.tube ?? d.pipe ?? [NO, NO, NO, NO], outside: !!d.pipe, sea: d.sea ?? none, sea2: d.sea2 ?? none, sky: d.sky ?? nosky, floor: d.floor ?? 1.5, marks: d.marks ?? {} });
    this.step = d.length / d.n;
    this.P = Float64Array.from(d.pos); this.T = Float64Array.from(d.tan); this.U = Float64Array.from(d.up);
    this.HW = Float64Array.from(d.hw); this.CUP = Float64Array.from(d.cup); this.K = Float64Array.from(d.k);
    this._f = this.newFrame(); this._a = this.newFrame(); this._b = this.newFrame();
  }
  newFrame() { return { p: [0, 0, 0], t: [0, 0, 1], u: [0, 1, 0], r: [1, 0, 0], n0: [0, 1, 0], hw: 16, cup: 0, k: 0, m: 1, kn: 0 }; }
  wrap(s) { const L = this.length; s %= L; return s < 0 ? s + L : s; }
  /** signed shortest distance a-b around the lap */
  delta(a, b) { const L = this.length; let d = (a - b) % L; if (d > L / 2) d -= L; if (d < -L / 2) d += L; return d; }
  inGap(s) { for (const g of this.gaps) if (s > g[0] && s < g[1]) return true; return false; }
  /** the gap whose lip is nearest to s, looking both ways */
  gapBy(s) { let b = this.gaps[0]; for (const g of this.gaps) if (Math.abs(this.delta(g[0], s)) < Math.abs(this.delta(b[0], s))) b = g; return b; }
  /** the glass tube: past here the road has closed into a full circle, there are no rails, and u wraps round */
  closed(s) { return s > this.tube[1] && s < this.tube[2]; }
  /** how far the road has curled up into the tube, 0 flat .. 1 closed, and the half-width of the asphalt laid along its floor */
  curl(s) { const q = this.tube; if (s <= q[0] || s >= q[3]) return 0; const x = s / this.step, i = Math.floor(x) % this.n, t = x - i, j = (i + 1) % this.n; return Math.min(1, (this.HW[i] * (1 - t) + this.HW[j] * t) * Math.abs(this.CUP[i] * (1 - t) + this.CUP[j] * t) / Math.PI); }
  paved(s) { const q = this.tube, hw = this.frameHW(s); if (s <= q[0] || s >= q[3]) return hw; if (this.outside) return Math.min(hw, 16); return Math.min(hw, 15 + 2 * Math.max(0, Math.min(1, (s - q[1]) / (q[2] - q[1])))); }
  frameHW(s) { const x = this.wrap(s) / this.step, i = Math.floor(x) % this.n, t = x - Math.floor(x); return this.HW[i] * (1 - t) + this.HW[(i + 1) % this.n] * t; }
  /** how steeply the road falls (+) or climbs (-) where that is steep enough to matter: 0 on every ordinary slope, 1 straight down */
  steep(t) { const g = -t[1], x = Math.min(1, Math.max(0, (Math.abs(g) - .42) / .5)); return Math.sign(g) * x * x * (3 - 2 * x); }
  /** below the waterline: in the glass of the Undertow, or in the open sea at the foot of the Fall */
  under(s) { return s > this.sea[0] - 90 && s < this.sea[1] + 90 || this.plunge(s); }
  plunge(s) { return s > this.sea2[0] - 90 && s < this.sea2[1] + 90; }
  /** the Skyway: the launch rail pulls from the foot of the ramp to the top of the great turn, then lets go. 0..1 */
  rail(s) { const q = this.sky, e = x => { x = Math.min(1, Math.max(0, x)); return x * x * (3 - 2 * x); }; return e((s - q.a - 40) / 420) * (1 - e((s - q.turn1 - 150) / 620)); }
  /** over the top there is no air to push against. 0..1 */
  thin(s) { const q = this.sky, e = x => { x = Math.min(1, Math.max(0, x)); return x * x * (3 - 2 * x); }; return e((s - q.turn1 - 150) / 620) * (1 - e((s - q.over0 - 300) / 600)); }
  aloft(s) { return s > this.sky.a && s < this.sky.b; }
  /** signed way across the road from b to a: in the tube, the short way round */
  across(a, b, s) { let d = a - b; if (this.closed(s)) { const w = this.HW[Math.floor(this.wrap(s) / this.step) % this.n] * 2; d -= Math.round(d / w) * w; } return d; }
  inTunnel(s) { return s > this.tunnel[0] && s < this.tunnel[1]; }
  sectionAt(s) { let r = this.sections[0][0]; for (const [n, a] of this.sections) if (s >= a) r = n; return r; }

  /** centreline frame at s. Cubic for position so the ride is free of 2 m facets. */
  frame(s, o = this.newFrame()) {
    const x = this.wrap(s) / this.step, n = this.n;
    let i = Math.floor(x) % n; const t = x - Math.floor(x), j = (i + 1) % n;
    const { P, T, U } = this, h = this.step, t2 = t * t, t3 = t2 * t;
    const a = 2 * t3 - 3 * t2 + 1, b = (t3 - 2 * t2 + t) * h, c = -2 * t3 + 3 * t2, d = (t3 - t2) * h, w = 1 - t;
    let tl = 0, d1 = 0;
    for (let q = 0; q < 3; q++) {
      const A = i * 3 + q, B = j * 3 + q;
      o.p[q] = a * P[A] + b * T[A] + c * P[B] + d * T[B];
      o.t[q] = T[A] * w + T[B] * t; tl += o.t[q] * o.t[q];
      o.u[q] = U[A] * w + U[B] * t;
    }
    tl = 1 / Math.sqrt(tl); for (let q = 0; q < 3; q++) { o.t[q] *= tl; d1 += o.t[q] * o.u[q]; }
    let ul = 0; for (let q = 0; q < 3; q++) { o.u[q] -= d1 * o.t[q]; ul += o.u[q] * o.u[q]; }
    ul = 1 / Math.sqrt(ul); for (let q = 0; q < 3; q++) o.u[q] *= ul;
    o.r[0] = o.t[1] * o.u[2] - o.t[2] * o.u[1]; o.r[1] = o.t[2] * o.u[0] - o.t[0] * o.u[2]; o.r[2] = o.t[0] * o.u[1] - o.t[1] * o.u[0];
    o.hw = this.HW[i] * w + this.HW[j] * t; o.cup = this.CUP[i] * w + this.CUP[j] * t; o.k = this.K[i] * w + this.K[j] * t;
    return o;
  }
  /** surface frame at (s,u): cross-section is an arc of curvature cup */
  surface(s, u, o = this.newFrame()) {
    this.frame(s, o); const c = o.cup;
    if (Math.abs(c) < 1e-5) { for (let q = 0; q < 3; q++) o.p[q] += o.r[q] * u; return o; }
    const a = u * c, sn = Math.sin(a), cs = Math.cos(a);
    for (let q = 0; q < 3; q++) {
      const r = o.r[q], v = o.u[q];
      o.p[q] += r * sn / c + v * (1 - cs) / c;
      o.r[q] = r * cs + v * sn; o.u[q] = v * cs - r * sn;
    }
    return o;
  }
  /** The road as a craft rides it at (s,u). Where the road twists, the lane beside the centreline climbs or dives while the centreline does not, so
      here t and u are the lane's own direction and normal. n0: normal across the road (project() measures h along it), m: metres of lane per metre
      of s, kn: how sharply the lane curves up (+) or falls away (-). */
  ride(s, u, o = this.newFrame()) {
    const A = this._a, B = this._b; let da = 4, db = 4;
    for (const g of this.gaps) { if (s <= g[0] && s + db > g[0]) db = Math.max(.5, g[0] - s); if (s >= g[1] && s - da < g[1]) da = Math.max(.5, s - g[1]); }          // never feel across the lip of the leap
    this.surface(s - da, u, A); this.surface(s + db, u, B); this.surface(s, u, o); let m = 0, d = 0, l = 0, kn = 0; const { t, u: n, r, n0, p } = o;
    for (let q = 0; q < 3; q++) { n0[q] = n[q]; kn += 2 * ((B.p[q] - p[q]) / db - (p[q] - A.p[q]) / da) / (da + db) * n[q]; t[q] = (B.p[q] - A.p[q]) / (da + db); m += t[q] * t[q]; }
    m = Math.sqrt(m); for (let q = 0; q < 3; q++) { t[q] /= m; d += t[q] * n[q]; } for (let q = 0; q < 3; q++) { n[q] -= d * t[q]; l += n[q] * n[q]; } l = Math.sqrt(l); for (let q = 0; q < 3; q++) n[q] /= l;
    r[0] = t[1] * n[2] - t[2] * n[1]; r[1] = t[2] * n[0] - t[0] * n[2]; r[2] = t[0] * n[1] - t[1] * n[0]; o.m = m; o.kn = kn / (m * m); return o;
  }
  /** plan curvature of the centreline, + turns left */
  curv(s) { const x = this.wrap(s) / this.step, i = Math.floor(x) % this.n, t = x - Math.floor(x); return this.K[i] * (1 - t) + this.K[(i + 1) % this.n] * t; }
  /** project a world point; sHint keeps it local. Returns {s,u,h} */
  project(x, y, z, sHint, out = {}) {
    let s = sHint; const f = this._f;
    for (let it = 0; it < 4; it++) {
      this.frame(s, f);
      const dx = x - f.p[0], dy = y - f.p[1], dz = z - f.p[2];
      const along = dx * f.t[0] + dy * f.t[1] + dz * f.t[2], lat = dx * f.r[0] + dy * f.r[1] + dz * f.r[2];
      const ds = along / Math.max(0.35, 1 + f.k * lat);          // +k turns left, so the right side is the long way round
      s += ds; if (Math.abs(ds) < 0.002) break;
    }
    this.frame(s, f);
    const dx = x - f.p[0], dy = y - f.p[1], dz = z - f.p[2];
    const a = dx * f.r[0] + dy * f.r[1] + dz * f.r[2], b = dx * f.u[0] + dy * f.u[1] + dz * f.u[2], c = f.cup;
    out.s = this.wrap(s);
    if (Math.abs(c) < 1e-5) { out.u = a; out.h = b; }
    else if (c < 0) { const R = -1 / c, q = R + b; out.u = Math.atan2(a, q) * R; out.h = Math.hypot(a, q) - R; }          // on the outside of a pipe the middle of the circle is below
    else { const R = 1 / c, q = R - b; out.u = Math.atan2(a, q) * R; out.h = R - Math.hypot(a, q); }
    return out;
  }
}
