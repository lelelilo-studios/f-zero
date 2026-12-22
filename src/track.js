// The circuit as a queryable surface. Everything (physics, AI, meshes, camera)
// asks this module where the road is, so nothing can disagree about it.
//
// Track space: s = metres along the lap, u = metres to the right of centre
// (measured along the surface), h = metres above the surface.

export class Track {
  constructor(d) {
    Object.assign(this, { name: d.name, length: d.length, n: d.n, start: d.start, gap: d.gap, tunnel: d.tunnel, corkscrew: d.corkscrew, sections: d.sections, pads: d.pads, charge: d.charge });
    this.step = d.length / d.n;
    this.P = Float64Array.from(d.pos); this.T = Float64Array.from(d.tan); this.U = Float64Array.from(d.up);
    this.HW = Float64Array.from(d.hw); this.CUP = Float64Array.from(d.cup); this.K = Float64Array.from(d.k);
    this._f = this.newFrame(); this._g = this.newFrame();
  }
  newFrame() { return { p: [0, 0, 0], t: [0, 0, 1], u: [0, 1, 0], r: [1, 0, 0], hw: 16, cup: 0, k: 0 }; }
  wrap(s) { const L = this.length; s %= L; return s < 0 ? s + L : s; }
  /** signed shortest distance a-b around the lap */
  delta(a, b) { const L = this.length; let d = (a - b) % L; if (d > L / 2) d -= L; if (d < -L / 2) d += L; return d; }
  inGap(s) { return s > this.gap[0] && s < this.gap[1]; }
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
    else { const R = 1 / c, q = R - b; out.u = Math.atan2(a, q) * R; out.h = R - Math.hypot(a, q); }
    return out;
  }
}
