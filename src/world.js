// Loads assets and assembles the scene. Rendering only; the sim never looks in here.
import { THREE, U, loadTex, loadImage, decodeToHalf, litMaterial } from './gfx/lib.js';
import { Pipeline, LAYER } from './gfx/pipeline.js';
import { Ocean } from './gfx/ocean.js';
import { makeSky } from './gfx/sky.js';
import { buildTrack, trackTexture, TU } from './gfx/trackmesh.js';
import { buildTerrain } from './gfx/terrain.js';
import { buildFoliage } from './gfx/foliage.js';
import { readBed, buildShoals, farShallows } from './gfx/shoals.js';
import { buildFalls } from './gfx/falls.js';
import { Track } from './track.js';
import { racingLine } from './sim.js';
import { loadShips } from './gfx/craft.js';
import { buildStructures } from './gfx/structs.js';
import { buildBeacons } from './gfx/beacons.js';
import { buildUndersea, PIT } from './gfx/undersea.js';
import { Clouds } from './gfx/clouds.js';
import { Cumulus } from './gfx/cumulus.js';
import { setAltitude, altitude, Air, OU } from './gfx/orbit.js';
import { unpack } from './meshpack.js';
const A = 'assets/';
export const json = u => fetch(u).then(r => { if (!r.ok) throw new Error(u + ' ' + r.status); return r.json(); });

export async function loadWorld(canvas, quality, progress = () => { }) {
  const pipe = new Pipeline(canvas, quality), gl = pipe.gl; let done = 0; const jobs = [], J = p => { jobs.push(p); p.then(() => progress(++done / jobs.length)); return p; };
  const an = pipe.q.aniso, tx = (n, o = {}) => J(loadTex(A + 'tex/' + n, { aniso: an, ...o }));
  const pTrack = J(json(A + 'track.json')), pSky = J(json(A + 'sky.json')), pEnv = J(loadImage(A + 'env.png')), pHor = J(loadImage(A + 'horizon.png'));
  const pSkyT = J(loadTex(A + 'sky.jpg', { wrap: THREE.ClampToEdgeWrapping, aniso: 4 }));
  const pT = [tx('asphalt_d.jpg', { srgb: true }), tx('asphalt_n.jpg'), tx('asphalt_r.jpg'), tx('banner.jpg', { srgb: true, wrap: THREE.ClampToEdgeWrapping })];
  const pBuf = J(json(A + 'cliffs.mesh.json').then(unpack)), pMeta = J(json(A + 'cliffs.json')), pVeg = J(json(A + 'veg.json')), names = ['rock_d', 'rock_n', 'rock2_d', 'rock2_n', 'scrub_d', 'scrub_n', 'conc_d', 'conc_n'], pRock = names.map(n => tx(n + '.jpg', { srgb: n.endsWith('_d'), aniso: Math.min(an, 4) }));
  const pOrbit = J(loadTex(A + 'orbit.webp', { aniso: an }));
  const pLeaf = [tx('veg_c.webp', { srgb: true, wrap: THREE.ClampToEdgeWrapping, aniso: 2 }), tx('veg_n.webp', { wrap: THREE.ClampToEdgeWrapping, aniso: 2 })], pLight = J(json(A + 'light.json')), pShips = J(loadShips(json(A + 'ships.json'), json(A + 'ships.mesh.json').then(unpack), json(A + 'parts.json'))), pShore = J(loadTex(A + 'shore.png', { wrap: THREE.ClampToEdgeWrapping, mips: false })), pBed = J(loadImage(A + 'bed.png'));
  const sky = await pSky; U.uSunDir.value.fromArray(sky.sunDir); { const d = U.uSunDir.value, k = 1 / 1.333; U.uSunW.value.set(d.x * k, Math.sqrt(1 - k * k * (1 - d.y * d.y)), d.z * k); } U.uSunE.value.fromArray(sky.sunE).multiply(new THREE.Vector3(1.03, .93, 1.0)); U.uSH.value = sky.sh.map(v => new THREE.Vector3(...v)); U.uEnc.value.set(sky.A, sky.M);
  U.uEnv.value = decodeToHalf(await pEnv, sky.A, sky.M); const ht = new THREE.Texture(await pHor); ht.wrapS = THREE.RepeatWrapping; ht.minFilter = ht.magFilter = THREE.LinearFilter; ht.generateMipmaps = false; ht.needsUpdate = true; U.uHorizon.value = ht;
  const skyT = await pSkyT; skyT.wrapS = THREE.RepeatWrapping; U.uSkyTex.value = skyT;
  const track = new Track(await pTrack), line = racingLine(track), light = await pLight; const [t0, t1] = track.tunnel, ss = (a, b, x) => { x = Math.min(1, Math.max(0, (x - a) / (b - a))); return x * x * (3 - 2 * x); };
  const inside = s => ss(t0 - 12, t0 + 46, s) * (1 - ss(t1 - 46, t1 + 12, s)), skyVis = s => { const x = s / track.length * light.sky.length, i = Math.floor(x) % light.sky.length, j = (i + 1) % light.sky.length, t = x - Math.floor(x), v = light.sky[i] * (1 - t) + light.sky[j] * t; return Math.min(1, .25 + .85 * v) * (1 - .93 * inside(s)); };
  const [ad, anm, ar, bn] = await Promise.all(pT); Object.assign(TU.tAsph, { value: ad }); TU.tAsphN.value = anm; TU.tAsphR.value = ar; TU.tBanner.value = bn;
  TU.uLen.value = track.length; TU.uStart.value = track.start; TU.uGap.value.set(...track.gap); TU.uTunnel.value.set(...track.tunnel); TU.uTube.value.set(...track.tube); TU.uSea.value.set(...track.sea); TU.uLoop.value.set(...track.loop); TU.uCork.value.set(...track.corkscrew); TU.uPadT.value = track.pads.map(() => -1e3);
  // where the glass goes through the surface, no sea is drawn: a cylinder a hand wider than the tube, at each end
  track.sea.forEach((s, i) => { const f = track.frame(s), R = f.hw / Math.PI; U.uHoleP.value[i].set(...f.p.map((x, q) => x + f.u[q] * R), R + .12); U.uHoleA.value[i].set(...f.t); }); TU.tTrack.value = trackTexture(track, line, skyVis);
  const mesh = buildTrack(track); pipe.scene.add(mesh); mesh.traverse(m => { if (m.isMesh && m.name !== 'glass') { m.layers.enable(LAYER.STATIC); m.layers.enable(LAYER.REFLECT); if (m.name === 'shell') m.layers.enable(LAYER.NEARCAST); pipe.addCaster(m); } });
  OU.tOrbit.value = await pOrbit; pipe.air = new Air(gl, track); pipe.scene.add(pipe.air.mesh); pipe.clouds = new Clouds(gl, track); OU.tN3.value = pipe.clouds.n3.texture; pipe.cumulus = new Cumulus(gl); pipe.scene.add(pipe.cumulus.mesh); pipe.cumulus.mesh.layers.set(LAYER.LOW); pipe.sky = makeSky(); pipe.scene.add(pipe.sky); pipe.ocean = new Ocean(gl); pipe.scene.add(pipe.ocean.mesh);
  const tex = Object.fromEntries((await Promise.all(pRock)).map((t, i) => [names[i], t])); [tex.veg_c, tex.veg_n] = await Promise.all(pLeaf);
  const buf = await pBuf, meta = await pMeta, ter = await buildTerrain(meta, buf, tex, pipe.q.lite); pipe.scene.add(ter.near, ter.far); pipe.cull = ter.far.cull; pipe.terrainMats = ter.mats; const cast = (o, st, re) => o.traverse(m => { if (m.isMesh) { if (st) m.layers.enable(LAYER.STATIC); if (re) m.layers.enable(LAYER.REFLECT); pipe.addCaster(m); } }); cast(ter.near, true, true); cast(ter.far, true, true);
  const falls = buildFalls(ter.near); pipe.scene.add(falls.group); falls.group.children.forEach(m => m.layers.enable(LAYER.REFLECT));
  const bed = readBed(await pBed, (await pShore).image, meta.shore), shoals = buildShoals(track, bed, tex, pipe.q); pipe.scene.add(shoals.group); for (const c of shoals.casters) pipe.addCaster(...c); pipe.cull = cam => { ter.far.cull(cam); shoals.cull(cam); };
  const fol = await buildFoliage(meta, buf, await pVeg, tex, pipe.q.foliage, shoals.scrub); pipe.scene.add(fol); pipe.foliageDens = fol.material.uniforms.uDens; fol.layers.enable(LAYER.STATIC); if (pipe.q.refl > .4) fol.layers.enable(LAYER.REFLECT); pipe.addCaster(fol, fol.userData.depth);
  const st = await buildStructures({ track, light, inside, bed, palms: shoals.palms }, tex); pipe.scene.add(st.group, st.tall); [...st.group.children, ...st.tall.children].forEach(m => { if (m.name.startsWith('struct') || m.name === 'cityland' || m.userData.wall) { m.layers.enable(LAYER.STATIC); m.layers.enable(LAYER.REFLECT); pipe.addCaster(m); } });
  { const g = new THREE.Group(), land = st.group.getObjectByName('cityland'); g.add(ter.near, ter.far); if (land) g.add(land); ter.far.cull(null); farShallows(gl, g); pipe.scene.add(ter.near, ter.far); if (land) st.group.add(land); }
  const bea = buildBeacons(track); pipe.scene.add(bea);
  // everything near sea level. From a few hundred metres up it is drawn on its own, first, from the height the road stands for: see pipeline.js
  const ground = [ter.near, ter.far, fol, st.group, shoals.group, falls.group, bea], low = pipe.low = [...ground, pipe.ocean.mesh, ...mesh.children.filter(m => { if (m.name === 'glass') return true; const [p, q] = m.userData.s; for (let s = p; s <= q; s += 6) if (track.frame(s).p[1] > 420) return false; return true; })]; for (const o of low) o.traverse(m => m.layers.enable(LAYER.LOW)); pipe.sky.layers.enable(LAYER.LOW); pipe.air.mesh.layers.set(LAYER.LOW);
  const sea = buildUndersea(track, meta, tex, ter.far, pipe.q); const pit = buildUndersea(track, meta, tex, ter.far, pipe.q, track.sea2, PIT, st.foam); sea.visible = pit.visible = false; pipe.scene.add(sea, pit); const wet = [track.sea, track.sea2]; let gone = false, wide = false;
  // from high up the road one has climbed is drawn far below where it stands, so the usual test of what is in view would cut pieces out of it
  const climb = [...mesh.children, ...st.tall.children].filter(m => !low.includes(m));
  /** called with the camera and its place on the road just before drawing: how high is it, is it near the water, and which half of the world can it see? */
  pipe.world = (cam, s) => {
    const y = cam.position.y, H = setAltitude(y); pipe.space = U.uOrb.value.y; { const e = (a, b) => { const x = Math.min(1, Math.max(0, (s - a) / (b - a))); return x * x * (3 - 2 * x); }; pipe.fall = e(track.sky.over1 - 300, track.sky.over1 + 900) * (1 - e(track.sea2[0] - 10, track.sea2[0] + 130)); } /* there the low sun stands square on the road: the eye is held to it */ if (U.uOrb.value.z > .5) pipe.air.update(H); const g = U.uOrb.value.z > .5 && pipe.air.full; if (g !== gone) { gone = g; for (const o of low) o.visible = !g; } { const h = y > 1900; if (h !== wide) { wide = h; for (const m of climb) m.frustumCulled = !h; } }
    const in1 = s > track.sea[0] - 330 && s < track.tube[3] + 60, in2 = s > track.sea2[0] - 330 && s < track.sea2[1] + 90 && y < 200, deep = y < -40 && wet.some(([a, b]) => s > a + 60 && s < b - 60); U.uDive.value = in1 || in2 ? 1 : 0; TU.uSea.value.set(...(in2 || s > track.sky.a && s < track.sky.b ? track.sea2 : track.sea)); if (g) return;
    sea.visible = in1; pit.visible = in2; for (const o of ground) if (o !== bea) o.visible = !deep; if (y < -.6) for (const o of ground) if (o !== bea && o !== ter.near) o.visible = false; /* from below the surface is a mirror: what stands above it shows only as a broken bright line where the mirror ends */ };
  Object.assign(pipe.ocean.uni.tShore, { value: stampFoam(await pShore, [...st.foam, ...falls.foam], meta.shore) }); pipe.ocean.uni.uShoreR.value.set(meta.shore[0], meta.shore[1], 1 / meta.shore[2], 1); pipe.bounds = [-1450, 1450, -1400, 2560, 0, 235];
  await Promise.all(jobs); return { pipe, track, line, trackMesh: mesh, env: sky, sky: skyVis, inside, light, ships: await pShips, structs: st, undersea: sea };
}
/** piles and hulls disturb the water too: draw them into the shore-distance map */
function stampFoam(t, list, [x0, z0, W]) {
  const c = document.createElement('canvas'), n = c.width = c.height = t.image.width, g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(t.image, 0, 0); const D = g.getImageData(0, 0, n, n), d = D.data, k = W / n;
  for (const [x, z, r, a = .8] of list) { const px = (x - x0) / k - .5, py = (z - z0) / k - .5, R = Math.ceil((r + 14) / k); for (let j = Math.floor(py - R); j <= py + R + 1; j++) for (let i = Math.floor(px - R); i <= px + R + 1; i++) { if (i < 0 || j < 0 || i >= n || j >= n) continue; const q = (j * n + i) * 4, e = Math.max(0, Math.hypot(i - px, j - py) * k - r), w = Math.max(0, 1 - e / 14); if (w <= 0) continue; d[q] = Math.min(d[q], Math.max(e, (1 - w * w) * 64) / 64 * 255); if (w * a * 255 > d[q + 1]) { d[q + 1] = w * a * 255; d[q + 2] = 255; } /* blue: foam without a reef under it */ } }
  g.putImageData(D, 0, 0); const o = new THREE.CanvasTexture(c); o.flipY = false; o.wrapS = o.wrapT = THREE.ClampToEdgeWrapping; o.generateMipmaps = false; o.minFilter = THREE.LinearFilter; return o;
}
