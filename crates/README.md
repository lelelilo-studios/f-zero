# OVERTIDE in Rust and WebGPU

| crate | what it is |
| --- | --- |
| `m3` | vectors, matrices, quaternions, cameras, chance (`seed`, `rnd`, `Mulberry`), half floats; `m3::js` has the browser's own rounding of `sin`, `exp` … for the race |
| `sim` | the race: track, craft, rivals, camera moves, pilots, JSON, mesh unpacking. No graphics, no browser |
| `shaderc` | build tool: `shaders/*.glsl` → WGSL → `pkg/<world>.shaders`, and the shared block as a Rust struct (`crates/game/src/frame.rs`) |
| `game` | everything on the screen and in the ears; becomes `pkg/overtide_bg.wasm` |

`tools/build-rs.sh` builds all of it into `pkg/` (`tools/build-rs.sh fast` while working). `pkg/` is committed: the site is served as it lies in the repository.

## The renderer (`game/src/gpu.rs`, `gfx.rs`, `pipeline.rs`)

**Shaders** are GLSL ES 3 in `shaders/`, one file per module. `//! program name kind` starts a program, `//! state …` sets blending and depth, `//! variant A B` adds one with those `#define`s, called `"name A B"`. The kinds: `lit` (a surface: `Surf s` is filled in by section `surf`), `scene` (own vertex and fragment code, with the shared block and its helpers), `pass` and `raw` (cover a whole picture). `shaders/inc/` has the frames they are put into, `shaders/frame.glsl` the shared block.

**Values go by name.** `g.put(owner, "uName", &[..])`, `g.put1`, `g.put3`, `g.putm`, `g.pic(owner, "tName", tex)`. The owner is a node, a material, a set (`g.set()`, given to materials with `g.uses(m, set)`), or `SH`, which all materials can see. When something is drawn each name is looked for in that order: node, material, its sets, `SH`. What several modules share (JS: `TU`, `WU`, `SU`, `U` …) lives in `SH`. Arrays are flat lists. What nobody has given is reported once in the console: `rock: no value for uFall`.

The shared block is a typed struct, `g.u` (`frame::U`): sun, haze, time, lamps, shadows, camera.

**Scene.** `g.node(parent)`, `g.mesh(parent, geo, mat)` give a `Node`. `g.n(node)` changes its place (`pos`, `q`, `scale`, or `local` as a matrix) and marks it moved; `g.style(node)` changes everything else (`order`, `layers`, `cull`, `visible`, `name`, `depth`, `geo`) without that; `g.at(node)` reads. `g.show(node, on)`. `g.world(node)` is its matrix now.
`layers`: MAIN; STATIC throws a shadow into the big sun map (drawn once), DYNAMIC and NEARCAST into the two that are drawn every frame; REFLECT is seen in the sea; LOW is near sea level and drawn first when the eye is high up. A caster also needs a depth material: `pipe.caster(g, node, None | Some(mat), instanced)`.
Order: opaque things by `order`, then material, near to far; then transparent ones by `order`, far to near.

**Shapes.** `Shape::new().f("position", 3, &v).f("aUV", 2, &v).raw("color", 4, Kind::U8N, &bytes).inst("iP", 4, &v).index(idx)` → `g.geo(shape)`. `.live(..)`/`.live_inst(..)` for what is rewritten while the game runs: `g.rewrite(geo, "iP", first, &v)`. `g.g(geo).instances`, `.range` say how much of it is drawn. `g.geo_with(base, shape)` shares the base's buffers. Names are the shader's `in` names; a name the shape lacks reads as zero. `mods::kit::Kit` builds beams, tubes, turned bodies and panels.

**Pictures.** `g.gpu.texture(TexDesc::new(w, h, Fmt::Rgba8, Samp::REPEAT).mips(), Some(&bytes))`; `TexDesc::target(..)` can be drawn into. `loader.tex(g, "tex/x.jpg", Pic::new(samp).srgb())` gives a texture at once and fills it when the file is there. `g.full(mat, &Target::to(tex))` runs a whole-picture pass now; `g.bake(mat, target)` and `g.bake_with(|g| ..)` once, before the first frame.

**Direction.** Pictures the game draws for itself have row 0 at the bottom, as in WebGL, so shaders read them with the same numbers; only the last pass, to the screen, turns it over. Nothing in a module needs to care.

**When it cannot be done.** No WebGPU: the page goes to `classic/` before it loads anything. A shader the browser refuses: `Gpu::bad` is set and the game goes there from the title or the garage, never out of a race. A lost device: the page offers to start again, and the older version from the third time on.

## House rules

- A module is a struct with `new`/`load` and `update`; it owns its nodes and materials. One file per module, named as in the JS version (`src/gfx/x.js` → `game/src/mods/x.rs`).
- No allocation per frame where a reused `Vec` will do; no `unwrap` on anything that comes from outside.
- Numbers are `f64` until they go to the card.
- `m3::rnd()` for chance in what one sees. Never in the race, which has its own.
