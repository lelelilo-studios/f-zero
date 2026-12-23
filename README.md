# Overtide

An anti-gravity racer that runs in the browser. One circuit, Saltglass Strait: 26 km of suspended road through a karst archipelago at golden hour: down a glass tube along the sea floor, through a mountain, down a stretched corkscrew, over a loop as tall as a tower, then half a minute's climb through a thundercloud to the edge of space and one long fall back into the open sea. Twelve craft, three laps of a little under two minutes each.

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
| Down or S | LT | Brake. In the air, lift the nose |
| Q, E | LB, RB | Airbrakes |
| Space or Shift | X | Surge |
| F or Enter | B | Attack: ram the craft beside you, or the side you are steering to; spin if there is one on each side, or none |
| Z, C, or tap a direction twice next to a rival | Left, right stick click | Ram left, ram right |
| X | Y | Spin attack |
| V, B | Back (view only) | Change view, look back |
| Esc | Start | Pause |

- **Slide, then release.** An airbrake held through a corner slides the craft and fills a bar. Letting go fires a kick of speed.
- **Surge spends hull.** It is the fastest thing you have, and it leaves you fragile. Green strips repair you, and the craft lights up while they do.
- **Chain.** A surge straight after a pad, a slide kick or a clean landing costs about half and pushes harder.
- **Hit them.** A ram takes hull and shoves the other craft off line; into a rail it hurts more. A spin hits both sides and turns a ram back on whoever threw it. Empty a rival's hull and it is out of the race, and a third of yours comes back.
- **Read the hull.** The bar beside the speed is what is left of it. Blows leave dents, bare metal and holes where they fell, and pieces come off. Repairs put them back.
- **They hit back.** A rival's flank glows red just before it rams, and that edge of the screen with it. Lift, dodge or spin.
- **Use the whole tube.** The road under the sea goes all the way round: two pads and a charging strip are up on the walls, and another pad is on the ceiling.
- **Tuck in.** Drafting is faster and mends the hull.
- **Mind the one behind.** The field races as a pack around you. The arrow at the bottom of the screen shows who is closing in, on which side and by how much. Win easily and the results screen offers a harder field.

## The pilots

Twelve pillows race, each cut from its own cloth: felt, chunky knit, velvet, corduroy, burlap, an old sail. Choose yours in the garage; they change nothing in the handling. They lean into corners, glance at whoever draws alongside, cheer, wince, and leave a ruined ship under a parachute (or in a glass bubble, under water and in space). Their voices have a level of their own in Settings.

## How it is put together

| Path | What it does |
|---|---|
| `src/sim.js` | The race itself: fixed 120 Hz steps, deterministic, no rendering. Runs in Node. |
| `src/track.js` | Track space: distance along, distance across, height |
| `src/game.js`, `src/ui.js`, `src/stage.js` | States, menus and HUD, and the link between simulation and picture |
| `src/audio.js` | The mix: drive, wind, water and rivals as loops that follow the race, blows and signals from one sound bank, the score in two stems, the pilots' voices |
| `src/pilots.js`, `src/gfx/pilot.js` | The twelve pillows who race: who they are, their cloth, how they lean, look round, cheer and bail out |
| `src/sew.js` | Icons, keycaps, faces and the stitched line of the lap for menus and loading screen |
| `src/gfx/` | Renderer: ocean, sea floor and sandbanks, waterfalls, sky, the big cloud, fair-weather cloud, the air and the planet from any height, rock, plants, villages and boats, track, craft, damage and wrecks, effects, post |
| `tools/` | Everything that made the assets, plus test drivers |

`tools/keybot.mjs` flies with on/off keys, reaction delay and a wobbly line to judge difficulty. `tools/play.cjs` drives the real page with real key events. `tools/clear.cjs` tests every solid object against the space the craft fly through and fails if anything stands in the road. `tools/build_city.py` draws the city plan (streets, roofs, hills) the town is raised from. `?dev` in the address loads a harness for stills.

`tools/bl_pilots.py` sews the pilots in Blender and photographs their portraits, `tools/build_cloth.py` weaves the cloth. `tools/make_sfx.py` builds every sound effect and `tools/make_music.py` the score, both from nothing; `tools/audiocheck.cjs` renders the sound of any stretch of the race to a file.

See [CREDITS.md](CREDITS.md) for third-party material.
