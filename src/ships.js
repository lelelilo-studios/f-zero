// Four craft, one physics model. Ratings steer real numbers in sim.js.
/** the hulls are modelled large and raced at this scale: about a tenth of the road's width */
export const SCALE = .64;
export const SHIPS = [
  { id: 'kestrel', half: 2.17, canopy: [0, 1.02, -.62], noz: [[0, .56, 3.84, .31], [1.68, .56, 3.78, .20], [-1.68, .56, 3.78, .20]], tips: [2.12, 1.52, 3.55], intake: [1.56, .455, -2.6], numT: [0, -2.62, .46, .62], numS: [2.55, .56, .62, .40], name: 'Kestrel', maker: 'Halden Aero', number: 7, hull: 100, top: 1.000, accel: 1.00, grip: 1.00, turn: 1.00, surge: 1.00, mass: 1.00,
    blurb: 'Balanced and honest. Forgives a late airbrake.' },
  { id: 'mantis', half: 2.62, canopy: [0, 1.08, -.80], noz: [[0, .56, 2.98, .28], [1.53, .58, 3.33, .215], [-1.53, .58, 3.33, .215]], tips: [2.62, .98, .2], intake: [1.2, .33, -4.2], numT: [0, 1.62, .40, .52], numS: [1.75, .60, .60, .38], name: 'Mantis', maker: 'Orrery Works', number: 23, hull: 78, top: 0.992, accel: 1.16, grip: 1.12, turn: 1.10, surge: 1.10, mass: 0.82,
    blurb: 'Light, twitchy, fastest out of the hairpin. Hates walls.' },
  { id: 'ironwood', half: 2.46, canopy: [0, 1.16, -.22], noz: [[.38, .60, 3.70, .275], [-.38, .60, 3.70, .275], [1.86, .62, 3.98, .26], [-1.86, .62, 3.98, .26]], tips: [2.18, 1.6, 3.7], intake: [1.86, .56, -2.2], numT: [0, -2.35, .78, 1.02], numS: [2.65, .66, .72, .46], name: 'Ironwood', maker: 'Brandt & Sons', number: 41, hull: 136, top: 1.012, accel: 0.86, grip: 0.90, turn: 0.93, surge: 0.90, mass: 1.38,
    blurb: 'A freight train. Wins every argument at the door.' },
  { id: 'sable', half: 2.52, canopy: [0, .98, -.62], noz: [[0, .56, 3.29, .30], [.98, .64, 3.70, .19], [-.98, .64, 3.70, .19]], tips: [2.54, 1.02, 3.2], intake: [.98, .74, -1.0], numT: [0, -2.70, .34, .52], numS: [2.0, .70, .56, .30], name: 'Sable', maker: 'Nocturne', number: 88, hull: 88, top: 1.022, accel: 0.94, grip: 0.86, turn: 1.02, surge: 1.16, mass: 0.95,
    blurb: 'Slides everywhere. Built around the slip-kick.' },
];
export const RIVALS = ['I. Vasquez', 'T. Okonjo', 'M. Lindqvist', 'R. Achterberg', 'S. Nakagawa', 'P. Delacroix-Hume', 'J. Mbeki', 'A. Farrow', 'K. Solheim', 'D. Castellan', 'Y. Brightwater'];
