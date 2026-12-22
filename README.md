# Overtide

An anti-gravity racer that runs in the browser. One circuit, Saltglass Strait: 11.3 km of suspended road through a karst archipelago at golden hour. Twelve craft, three laps, a little over two minutes.

```
npm start        # serves the folder on http://localhost:8080
npm test         # simulation, asset and difficulty checks
```

There is no build step. It needs a browser with WebGL2 and a real graphics card.

## Flying

| Keys | Gamepad | |
|---|---|---|
| Left/Right or A/D | Left stick | Steer |
| Up or W | A or RT | Thrust |
| Down or S | B or LT | Brake. In the air, lift the nose |
| Q, E | LB, RB | Airbrakes |
| Space or Shift | X | Surge |
| Z, C, or tap a direction twice | Left, right stick click | Shunt sideways |
| V, B | Y (view only) | Change view, look back |
| Esc | Start | Pause |

- **Slide, then release.** An airbrake held through a corner slides the craft and fills a bar. Letting go fires a kick of speed.
- **Surge spends hull.** It is the fastest thing you have, and it leaves you fragile. Green strips repair you.
- **Chain.** A surge straight after a pad, a slide kick or a clean landing costs about half and pushes harder.
- **Shunt and tuck in.** Drafting is faster and mends the hull; a shunt clears the craft in front.

## How it is put together

| Path | What it does |
|---|---|
| `src/sim.js` | The race itself: fixed 120 Hz steps, deterministic, no rendering. Runs in Node. |
| `src/track.js` | Track space: distance along, distance across, height |
| `src/game.js`, `src/ui.js`, `src/stage.js` | States, menus and HUD, and the link between simulation and picture |
| `src/audio.js` | Engines, wind, impacts and rivals synthesised live; two recorded music loops |
| `src/gfx/` | Renderer: ocean, sky, rock, plants, track, craft, structures, effects, post |
| `tools/` | Everything that made the assets, plus test drivers |

`tools/keybot.mjs` flies with on/off keys, reaction delay and a wobbly line to judge difficulty. `tools/play.cjs` drives the real page with real key events. `?dev` in the address loads a harness for stills.

See [CREDITS.md](CREDITS.md) for third-party material.
