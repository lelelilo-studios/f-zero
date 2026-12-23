// The twelve who race: cushions from the Lelelilo workshop, each cut from its own cloth. They change nothing in the handling; pick whoever you like.
export const PILOTS = [
  { id: 'lumina', name: 'Lumina', cloth: 'Glowing gold felt', line: 'Lit from the inside. Leads by example, brakes by accident.', ship: 'kestrel', tint: '#ffb52e' },
  { id: 'nori', name: 'Nori', cloth: 'Grey felt, quilted jacket', line: 'Hears a rival coming two corners away.', tint: '#9fb6d6' },
  { id: 'pip', name: 'Pip', cloth: 'Cream chunky knit', line: 'Wears the hard hat because of last season.', tint: '#f3c77a' },
  { id: 'tansy', name: 'Tansy', cloth: 'Mustard knit, hi-vis vest', line: 'Has tested every guard rail on the Strait. Twice.', tint: '#d6e83a' },
  { id: 'mochi', name: 'Mochi', cloth: 'Rose velvet', line: 'Half asleep until the lights go out.', tint: '#f3a3b8' },
  { id: 'wren', name: 'Wren', cloth: 'Brushed flannel check', line: 'Shy on the grid. Not shy at the apex.', tint: '#4fae86' },
  { id: 'biscuit', name: 'Biscuit', cloth: 'Patched burlap', line: 'Runs on crumbs and stubbornness.', tint: '#f08a24' },
  { id: 'juno', name: 'Juno', cloth: 'Sand felt, green leather', line: 'Never seen without the shades, even in the tunnel.', ship: 'mantis', tint: '#39b39c' },
  { id: 'quill', name: 'Quill', cloth: 'Sky-blue felt', line: 'Worked the racing line out on paper first.', tint: '#8fc0ee' },
  { id: 'sorrel', name: 'Sorrel', cloth: 'Sage burlap, straw hat', line: 'Stops for flowers. Only for flowers.', tint: '#9ccb86' },
  { id: 'moss', name: 'Moss', cloth: 'Fern corduroy', line: 'Flew mail over these islands before there was a track.', ship: 'ironwood', tint: '#7fae72' },
  { id: 'marlow', name: 'Marlow', cloth: 'Old racing sail', line: 'Sewn on this very quay from a sail that never lost.', ship: 'sable', tint: '#ff7a3a' },
];
export const pilotFor = shipId => Math.max(0, PILOTS.findIndex(p => p.ship === shipId));
