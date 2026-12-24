// Redwake Rift, on Ochra: loads its assets and assembles the scene. Counterpart of ../world.js, and answers to the same names.
import { THREE, U, decodeToHalf } from '../gfx/lib.js';
import { get, json, picture, loadTex, listen, breath } from '../load.js';
import { Pipeline, LAYER } from '../gfx/pipeline.js';
import { bakes } from '../gfx/fullscreen.js';
import { billowNoise } from '../gfx/clouds.js';
import { ringSky } from '../gfx/ringsky.js';
import { buildTrack, trackTexture, TU } from '../gfx/trackmesh.js';
import { buildLand, STONE, CAVE, buildPool } from '../gfx/rift.js';
import { buildBalloons } from '../gfx/balloons.js';
import { buildWorks, buildStones, buildCrystals } from '../gfx/riftworks.js';
import { Storm, buildSandfalls, buildShafts, buildGrit, buildBeacons, buildBeams, buildDevils } from '../gfx/storm.js';
import { Track } from '../track.js';
import { racingLine } from '../sim.js';
import { loadShips } from '../gfx/craft.js';
import { loadPilots, clothArray } from '../gfx/pilot.js';
import { PILOTS } from '../pilots.js';
const A = 'assets/', O = 'assets/ochra/';
const ss = (a, b, x) => { x = Math.min(1, Math.max(0, (x - a) / (b - a))); return x * x * (3 - 2 * x); };
/** how much sand lies on the road, by place: [from metre, amount] */
const sandy = m => [[0, .30], [m.throat, .42], [m.lantern, .55], [m.window, .5], [m.swell, 1], [m.ribs, .9], [m.storm, 1], [m.pipe0 - 60, .85], [m.pipe, .6], [m.well, .5], [m.geode, .16], [m.terrace, .45], [m.leap, .35], [m.chim, .3], [m.top, .4]];

/** where the sun reaches into the canyon there is something for it to shine on */
const shaftsAt = (m, d) => { const o = []; for (const [a, b] of [[m.throat + 60, m.window + 20], [m.chim + 60, m.top]]) for (let s = a; s < b; s += d) o.push(s); return o; };

export async function loadWorld(canvas, quality, progress = () => { }, who = 0) {
  let down = 0, made = 0; const jobs = [], tell = () => progress(.76 * down + .24 * made), step = k => { made = k; tell(); return breath(); }, J = p => { jobs.push(p); p.catch(() => { }); return p; }; listen(k => { down = k; tell(); });
  const pTrack = J(json(O + 'track.json')), pSky = J(json(O + 'sky.json')), pLand = J(json(O + 'land.json')), pBuf = J(get(O + 'mesh/land.bin')), pEnv = J(picture(O + 'env.webp')), pHor = J(picture(O + 'horizon.png')), pProps = J(json(O + 'props.json')), pBones = J(get(O + 'mesh/bones.bin')), pRocks = J(get(O + 'mesh/rocks.bin'));
  const pShips = J(loadShips(json(A + 'ships.json'), get(A + 'mesh/ships.bin'), json(A + 'parts.json'))), pPilots = J(loadPilots(json(A + 'pilots.json'), get(A + 'mesh/pilots.bin'), clothArray(A + 'cloth.webp'), PILOTS[who].id, A + 'mesh/'));
  const pipe = new Pipeline(canvas, quality), gl = pipe.gl, an = pipe.q.aniso, tx = (n, o = {}) => { const t = loadTex(n, { aniso: an, gl, ...o }); if (!o.late) J(t.ready); return t; }, edge = THREE.ClampToEdgeWrapping, tex = { cliff: tx(O + 'tex/cliff.jpg', { aniso: Math.min(an, 6) }), smooth: tx(O + 'tex/smooth.jpg', { aniso: Math.min(an, 6) }), sand: tx(O + 'tex/sand.jpg', { aniso: Math.min(an, 6) }), beds: tx(O + 'tex/beds.png', { srgb: true, wrap: edge, aniso: 1 }) };
  TU.tAsph.value = tx(A + 'tex/asphalt_d.jpg', { srgb: true }); TU.tAsphN.value = tx(A + 'tex/asphalt_n.jpg'); TU.tAsphR.value = tx(A + 'tex/asphalt_r.jpg'); TU.tBanner.value = tx(A + 'tex/banner.jpg', { srgb: true, wrap: edge }); U.uSkyTex.value = tx(O + 'sky.jpg', { wrapT: edge, aniso: 4 });
  const sky = await pSky; U.uSunDir.value.fromArray(sky.sunDir); U.uSunW.value.copy(U.uSunDir.value); U.uSunE.value.fromArray(sky.sunE); U.uSH.value = sky.sh.map(v => new THREE.Vector3(...v)); U.uEnc.value.set(sky.A, sky.M); U.uFog.value.set(.000115, 1 / 330, 1, 0);
  U.uEnv.value = decodeToHalf(await pEnv, sky.A, sky.M); const ht = new THREE.Texture(await pHor); ht.wrapS = THREE.RepeatWrapping; ht.minFilter = ht.magFilter = THREE.LinearFilter; ht.generateMipmaps = false; ht.needsUpdate = true; U.uHorizon.value = ht;
  const track = new Track(await pTrack), line = racingLine(track), land = await pLand, R = land.road, n = R.sun.length, L = track.length, M = track.marks;
  // ---- the light along the road
  const lerpAt = (a, s) => { const x = track.wrap(s) / L * n, i = Math.floor(x) % n, j = (i + 1) % n, t = x - Math.floor(x); return Array.isArray(a[0]) ? a[i].map((v, k) => v * (1 - t) + a[j][k] * t) : a[i] * (1 - t) + a[j] * t; }, vis = R.sky, skyVis = s => lerpAt(vis, s), S = sandy(M), sand = s => { let k = S[S.length - 1][1]; for (let i = 0; i < S.length; i++) { const a = S[i][0], b = S[(i + 1) % S.length][0] + (i + 1 < S.length ? 0 : L); if (s >= a && s < b) { const p = S[(i + S.length - 1) % S.length][1]; k = p + (S[i][1] - p) * ss(a - 1, a + 160, s); } } return k; };
  { const W = 2048, d = new Uint16Array(W * 4 * 4), h = THREE.DataUtils.toHalfFloat; for (let i = 0; i < W; i++) { const s = (i + .5) / W * L, lift = 1 + .7 * (1 - ss(.05, .5, skyVis(s))), r = [lerpAt(R.up, s), lerpAt(R.r, s), lerpAt(R.l, s), [lerpAt(R.sun, s), skyVis(s), sand(s)]]; r.forEach((v, y) => { const o = (y * W + i) * 4; for (let k = 0; k < 3; k++) d[o + k] = h(v[k] * (y < 3 ? lift : 1)); d[o + 3] = 15360; }); } const t = new THREE.DataTexture(d, W, 4, THREE.RGBAFormat, THREE.HalfFloatType); t.wrapS = THREE.RepeatWrapping; t.minFilter = t.magFilter = THREE.LinearFilter; t.needsUpdate = true; TU.tAmb.value = t; }
  await step(.1);
  TU.uLen.value = L; TU.uStart.value = track.start; TU.uGap.value.set(...track.gap); track.gaps.forEach((g, i) => TU.uGaps.value[i]?.set(g[0], g[1])); for (const k of ['uTunnel', 'uSea', 'uSea2', 'uLoop', 'uCork']) TU[k].value.set(-1e6, -1e6); TU.uTube.value.set(...track.tube); TU.uPadT.value = track.pads.map(() => -1e3); TU.tTrack.value = trackTexture(track, line, skyVis);
  const mesh = buildTrack(track); pipe.scene.add(mesh); mesh.traverse(m => { if (m.isMesh) { m.layers.enable(LAYER.STATIC); if (m.name === 'shell') m.layers.enable(LAYER.NEARCAST); pipe.addCaster(m); } });
  await step(.3); pipe.sky = ringSky(tx(O + 'cirrus.jpg', { wrapT: edge, aniso: 2 })); pipe.scene.add(pipe.sky); const n3 = billowNoise(gl); pipe.warm(bakes.mats, pipe, pipe.scene); await step(.45);
  const ter = await buildLand(land, await pBuf, tex); pipe.scene.add(ter.group); ter.group.traverse(m => { if (m.isMesh) { m.layers.enable(LAYER.STATIC); pipe.addCaster(m); } }); pipe.warm(ter.group); await step(.7); tex.stone = STONE; await document.fonts?.load('700 90px "Saira X"').catch(() => { });
  const props = await pProps, works = await buildWorks({ track, pipe }, props, await pBones, tex), stones = await buildStones({ track, pipe }, props, await pRocks, tex, ter.mat), crystals = buildCrystals({ track, pipe }, props); const pool = buildPool(), balloons = buildBalloons(); pipe.scene.add(balloons.mesh); pipe.warm(balloons.mesh); pipe.scene.add(works.group, stones.group, crystals.group, pool); pipe.warm(pool); pipe.warm(works.group); pipe.warm(stones.group); pipe.warm(crystals.group); await step(.85);
  // ---- everything that is in the air
  const storm = pipe.clouds = new Storm(gl, n3, track), nearest = (x, z) => { let b = 0, m = 1e18; const P = track.P; for (let i = 0; i < track.n; i += 4) { const d = (P[i * 3] - x) ** 2 + (P[i * 3 + 2] - z) ** 2; if (d < m) { m = d; b = i; } } return b * track.step; }, falls = buildSandfalls(props.falls, props.threads, (x, y, z, big) => { const a = lerpAt(R.up, nearest(x, z)); return a.map((q, k) => Math.max(q * (big ? .8 : 1), [.16, .10, .07][k])); }), grit = buildGrit(pipe.q.lite ? 380 : 900), shafts = pipe.q.lite ? null : buildShafts(track, shaftsAt(M, pipe.qname === 'ultra' ? 9 : 13)); pipe.scene.add(storm.bm, falls, grit.m); if (shafts) pipe.scene.add(shafts); pipe.warm([storm.march, storm.pack], storm.bm, falls, grit.m, ...(shafts ? [shafts] : []));
  // ---- the sun's own map: a window that is moved along with the race. In light space it is wide and low
  const box = pipe.sunBox = { x: 0, y: 0, z: 0, w: 1150, h: 575, d: 3200 }, at = new THREE.Vector3(1e9, 0, 0), sunR = new THREE.Vector3(0, 1, 0).cross(U.uSunDir.value).normalize(), sunU = U.uSunDir.value.clone().cross(sunR), v = new THREE.Vector3(), fr = track.newFrame(), thin = mesh.children.filter(m => m.userData.lod), amb = U.uAmb.value, low = pipe.q.lite ? .72 : 1;
  const focus = (cam, s) => { if (s > -1e8) { track.frame(s + 330, fr); v.set(...fr.p); } else { cam.getWorldDirection(v).multiplyScalar(420).add(cam.position); } v.y = Math.min(v.y, 560); const dx = v.clone().sub(at); if (Math.abs(dx.dot(sunR)) > 330 || Math.abs(dx.dot(sunU)) > 170) { at.copy(v); box.x = v.x; box.y = v.y; box.z = v.z; pipe.staticDirty = true; } };
  pipe.cull = cam => { if (cam) ter.pick(cam.position.x, cam.position.y, cam.position.z, low); else ter.pick(box.x, box.y, box.z, 2.2); };
  /** called with the camera and its place on the road just before drawing */
  let t0 = 0; const cv = new THREE.Vector3(), c0 = new THREE.Vector3(1e9, 0, 0);
  pipe.world = (cam, s) => {
    works.update(cam); stones.update(cam, low); balloons.update(); if (s > -1e8) { const t = U.uTime.value, dt = Math.min(.1, Math.max(0, t - t0)); t0 = t; storm.update(dt, cam); const D = U.uDust.value, k = storm.inside; D.w = .0013 * k; cv.subVectors(cam.position, c0).divideScalar(Math.max(dt, 1e-3)); if (dt === 0 || cv.length() > 600) cv.set(0, 0, 0); c0.copy(cam.position); grit.u.uV.value.lerp(cv, .3); grit.u.uAmt.value = Math.max(k, .10 * sand(track.wrap(s)) * ss(.45, .8, skyVis(s))); grit.m.visible = grit.u.uAmt.value > .01; }
    for (const m of thin) { const b = m.geometry.boundingSphere, d = b.center.distanceTo(cam.position) - b.radius; m.geometry.setDrawRange(...m.userData.lod[d > 2000 ? 2 : d > 420 ? 1 : 0]); }
    if (s > -1e8) { const a = lerpAt(R.up, s), r = lerpAt(R.r, s), l = lerpAt(R.l, s), f = track.frame(s, fr), up = f.u; amb[0].set(...a); amb[1].set(...r); amb[2].set(...l); amb[3].set(...a.map((x, k) => (x * .45 + (r[k] + l[k]) * .14) * [.95, .80, .72][k])); U.uAmbF.value.set(f.r[0], up[0], f.t[0], f.r[1], up[1], f.t[1], f.r[2], up[2], f.t[2]); }
  };
  { const F = track.newFrame(), a = M.geode + 105, b = M.geode1 + 20; CAVE.uCave.value.forEach((v, i) => { v.set(...track.frame(a + (b - a) * i / 5, F).p); v.y += 14; }); TU.uCaveS.value.set(M.geode + 30, M.geode1 + 120); props.beams.slice(0, 13).forEach((q, i) => { TU.uBeamA.value[i].set(q[0], q[1], q[2], q[6] * .8); TU.uBeamB.value[i].set(q[3], q[4], q[5], q[7]); }); }
  { const F = track.newFrame(), L = [], add = (...o) => { pipe.scene.add(...o); pipe.warm(...o); }; for (let s = M.storm - 90, i = 0; s < M.pipe0 - 40; s += 56, i++) for (const e of [-1, 1]) { track.frame(s, F); const u = e * (F.hw + 2.6); L.push([0, 1, 2].map(k => F.p[k] + F.r[k] * u + F.u[k] * 7.4).concat(s)); } // the posts are in riftworks.js
    { const [x, y, z, yaw] = props.hulls[0]; storm.wreck = new THREE.Vector3(x, y + 20, z); for (const [a, h, k] of [[-88, 37, 1], [-14, 24, 2], [96, 30, 3]]) L.push([x + Math.cos(yaw) * a, y + h, z + Math.sin(yaw) * a, -k]); } // and three that still work on the wreck in the storm
    add(buildBeacons(L), buildBeams(props.rays), buildDevils([[-1500, 236, -3300, 150, .1], [-250, 238, -2550, 190, .45], [350, 238, -3000, 120, .72], [-900, 236, -4300, 170, .9]])); props.rays.slice(0, 20).forEach((q, i) => TU.uPool.value[i].set(q[3], q[4], q[5], q[6] * 1.35)); TU.uPoolS.value.set(M.lantern - 190, M.window); }
  // what one flies through makes a sound as it goes by: gates, the bones, the rings that hold the pipe
  track.hoops = [...props.ribs, ...props.trestles].map(q => q[0]).concat([M.throat - 60, M.ribs - 95, M.storm - 70, M.pipe0 - 24, M.well0 + 62, M.terrace + 40, M.leap - 40]).sort((a, b) => a - b); const fps = track.newFrame(), inside = s => Math.max(.62 * ss(M.throat - 10, M.throat + 60, s) * (1 - ss(M.window - 10, M.window + 40, s)), ss(M.geode - 10, M.geode + 90, s) * (1 - ss(M.geode1 + 60, M.geode1 + 170, s)), .7 * ss(M.chim, M.chim + 60, s) * (1 - ss(M.top - 60, M.top, s)));
  /** what the title looks at while it waits. T: seconds into the shot, at(s): where on the lap the light is taken from, chase: a camera on whoever leads */
  const from = (cam, s, u, h, s1, u1, h1, fov) => { const a = track.surface(track.wrap(s), 0, fps), p = [0, 1, 2].map(k => a.p[k] + a.r[k] * u + (k === 1 ? h : 0)), b = track.surface(track.wrap(s1), 0, fps); cam.position.set(...p); cam.up.set(0, 1, 0); cam.lookAt(b.p[0] + b.r[0] * u1, b.p[1] + h1, b.p[2] + b.r[2] * u1); cam.fov = fov; }, along = (cam, s, u, h, ahead, fov) => { const a = track.surface(track.wrap(s), u, fps); cam.position.set(...a.p.map((x, k) => x + a.u[k] * h)); cam.up.set(...a.u); const b = track.surface(track.wrap(s + ahead), u * .5, fps); cam.lookAt(...b.p.map((x, k) => x + b.u[k] * (h * .8))); cam.fov = fov; };
  const sights = (T, cam, at, chase) => [
    [9, () => { at(-1e9); cam.position.set(1050 + T * 7, 505 - T * 4, -2210 + T * 9); cam.up.set(0, 1, 0); cam.lookAt(2150, 330, -2620); cam.fov = 52; }],
    [8, () => { const s = M.throat + 90 + T * 52; at(s); along(cam, s, -3, 7.5, 66, 68); }],
    [7, () => chase(.55 + T * .10, 8.6 - T * .15, 1.5 + T * .08, 46)],
    [8, () => { at(-1e9); from(cam, M.ribs - 60 + T * 9, -74 + T * 2, 9 + T * 1.2, M.ribs + 260, -6, 22, 58); }],
    [8, () => { const s = M.geode + 130 + T * 34; at(s); along(cam, s, 6, 9, 80, 70); }],
    [8, () => { at(-1e9); from(cam, M.swell + 640, 210, 46 + T * 2, M.storm + 200, -60, 90, 56); }],
    [7, () => chase(2.75 - T * .05, 11.5, 2.6, 58)]];
  const world0 = pipe.render; pipe.render = function (dt, t, foc, s = -1e9) { focus(this.cam, s); return world0.call(this, dt, t, foc, s); };
  pipe.warm(pipe.scene); await step(1); await Promise.all(jobs); while (!pipe.ready(bakes.mats)) await breath(); bakes.run(); const pilots = await pPilots;
  const late = async () => { const seen = async g => { await breath(); pipe.touch(g); }, near = get(O + 'mesh/land-near.bin', true); near.catch(() => { }); for (const p of pilots.list) if (p.full) { await seen(await p.full()); p.full = null; } await ter.full(await near, seen); };
  return { late, sights, structs: { lights: works.uni.uLights }, storm, sand, n3, pipe, track, line, trackMesh: mesh, env: sky, sky: skyVis, inside, light: { sun: R.sun, sky: vis }, pilots, ships: await pShips, land: ter };
}
