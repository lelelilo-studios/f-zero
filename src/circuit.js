// The circuits, and which of them this page is flying. That is settled once, before anything is fetched: each world has its own rock, sky and light, and only one is ever loaded.
// ?track=<id> wins, then whichever the player last chose. In Node (the tests) it is the first.
export const CIRCUITS = [
  { id: 'saltglass', name: 'Saltglass Strait', dir: 'assets/', planet: 'Tidewater', line: 'Under the sea in glass, out over the clouds, and back down in one long fall', km: 40.5, sights: ['The Undertow', 'The Halo', 'Zenith', 'The Fall'], over: 'Saltglass Strait Grand Circuit', records: 'records3', ghost: 'ghost4' },
  { id: 'redwake', name: 'Redwake Rift', dir: 'assets/ochra/', planet: 'Ochra', line: 'Down a dry sea’s canyons, through a storm, and round the outside of a pipe', km: 24.4, sights: ['The Throat', 'Leviathan', 'Redwall', 'Old Main'], over: 'Redwake Rift Grand Circuit', records: 'records3.redwake', ghost: 'ghost4.redwake', dry: true },
];
const pick = () => {
  let id = null; try { id = new URLSearchParams(globalThis.location?.search ?? '').get('track') ?? JSON.parse(globalThis.localStorage?.getItem('overtide.circuit') ?? 'null'); } catch { /* no storage: the first */ }
  return CIRCUITS.find(c => c.id === id) ?? CIRCUITS[0];
};
export const HERE = pick();
/** no sea, no clouds to fly through, no space: a world of rock and dust */
export const DRY = !!HERE.dry;
/** remember c and load the page anew with it */
export const flyTo = c => { try { localStorage.setItem('overtide.circuit', JSON.stringify(c.id)); } catch { /* the address still says it */ } const u = new URL(location.href); u.searchParams.delete('track'); let kept = null; try { kept = JSON.parse(localStorage.getItem('overtide.circuit')); } catch { /* */ } if (kept !== c.id) u.searchParams.set('track', c.id); u.href === location.href ? location.reload() : location.assign(u.href); };
