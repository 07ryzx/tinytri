# tinytri

A tiny zero-dependency 2D / 3D software renderer in Rust for Win32 and the web, with a spinning-cube demo, a 2D platformer, and a 1280x720 physics playground that also runs in the browser as WebAssembly.

No external crates. No build scripts. Native rendering goes straight to a 32-bit framebuffer through GDI or OpenGL 1.1; the web build exports one frame function to a small canvas shim.

## Highlights

- **2D**: rectangles, alpha blending, anti-aliased circles, blended ellipses, Bresenham and thick lines, triangles, sprites, custom bitmap fonts, built-in 5x7 text.
- **3D**: row-major matrices, look-at + perspective camera, near-plane clipping, backface culling, z-buffered rasterizer with fixed-point edge stepping, textured and shader-driven materials.
- **Assets**: `Sprite` from RGBA bytes or PPM (P6/P3), `Texture` from pixel buffers, `Font` from packed bitmaps or the TINYFONT text format, `Material` with texture tint, unlit mode and per-fragment `Shader` closures.
- **Window**: windowed (locked or resizable), maximized, borderless, fullscreen, always-on-top, letterboxed presentation, DPI aware, OpenGL with GDI fallback, 1 ms paced 60 Hz loop.
- **Playground**: 1280x720 physics sandbox. People stand on their own, cower when hurt, and lie limp when dead. Crates and balls have colliders and hit people, each other, walls, floor and ceiling.
- **Web**: the playground compiles to a single WebAssembly module driven by `web/tinytri.js`; no npm, no bundler, no wasm-bindgen.

## Quick start

```powershell
cargo build --release

cargo run --release --bin playground
cargo run --release --bin cube
cargo run --release --bin platformer

cargo test --release
```

Headless smoke run: set `TINYTRI_FRAMES=n` to exit after `n` presented frames.

```powershell
$env:TINYTRI_FRAMES="30"
.\target\release\playground.exe
Remove-Item Env:TINYTRI_FRAMES
```

## Playground

Minimal sandbox rendered at 1280x720 with soft ground shadows, anti-aliased heads and joints, outlined limbs and flat-shaded props.

| Input | Action |
| --- | --- |
| `1` | Spawn a person |
| `2` | Spawn a crate |
| `3` | Spawn a ball |
| Left drag | Grab a body point or prop, release to throw |
| `Space` | Pause / resume |
| `R` | Clear the room |
| `F11` | Toggle fullscreen |
| `F10` | Toggle borderless |
| `F9` | Maximize |
| `F8` | Toggle always-on-top |
| `Esc` | Quit |

### Person states

| State | Trigger | Behavior |
| --- | --- | --- |
| Standing | Default; returns after 2.6 s of being hurt | Pose spring keeps feet on the floor, spine upright, with a small phase-offset idle sway |
| Hurt / cowering | Hit by a prop faster than 330 px/s; loses one hp | Crouches: pelvis drops, hands rise around the head, feet spread; tinted pale red |
| Dead | Hit again at zero hp (starts with 2 hp) | Pose spring off; verlet gravity and stick constraints collapse the ragdoll, stays limp, can still be dragged |

### Colliders

- Room: floor at y = 648, ceiling at 0, walls at x = 56 and x = 1224 (logical 1280x720 space).
- Person: seven circle colliders (head r 12, chest r 9, pelvis r 9, hands r 6 each, feet r 7 each) linked by sticks.
- Crate: 52x52 axis-aligned box collider.
- Ball: circle collider radius 18.
- Pairwise resolution: circle-circle (ball-ball), circle-box (ball-crate), box-box (crate-crate), box/point (crate-person), circle/point (ball-person), plus wall, floor and ceiling constraints for every body.

## Demos

| Binary | Size | What it shows |
| --- | --- | --- |
| `playground` | 1280x720 | 2D physics sandbox with standing/cowering/dead people, props, colliders, window mode hotkeys |
| `cube` | 1280x720 | Rotating lambert-shaded cube with 2D gradient background, HUD and FPS counter |
| `platformer` | 800x600 | Side-scroller with pits, floating platforms, 14 spinning coins, respawn, win overlay |

## Web build

```powershell
powershell -ExecutionPolicy Bypass -File web\build.ps1
python -m http.server 8080 --directory web
```

Open `http://localhost:8080/`. The shim maps browser keyboard codes to Win32 virtual keys, scales pointer input into the 1280x720 logical canvas, and converts the BGRA framebuffer into canvas `ImageData` each frame. The exported wasm entry is `tt_frame(dt_ms) -> i32`; memory is exported as `memory`.

## Documentation

Full documentation with tabs lives in [`docs/index.html`](docs/index.html): overview, quick start, playground states and colliders, 2D API, 3D API, window/input/presenters, asset formats, web build, and testing/release notes.

## Repository layout

```
Cargo.toml
LICENSE                    MIT
README.md
docs/index.html            tabbed documentation
src/lib.rs                 module wiring and re-exports
src/fb.rs                  Framebuffer, Sprite, 2D primitives, text
src/font.rs                5x7 glyph table and Font type
src/math.rs                Vec3, Vec4, Mat4
src/raster.rs              fixed-point triangle rasterizers
src/mesh3d.rs              Mesh, Texture, Material, Shader, Camera, Renderer3D
src/window.rs              WindowOptions, modes, vk codes, wait_frame
src/win32/ffi.rs           raw Win32 / GDI / OpenGL declarations
src/win32/present.rs       GDI DIB and OpenGL presenters
src/win32/mod.rs           Win32 window, input, mode switching
src/wasm.rs                browser Window implementation
src/apps/playground.rs     physics sandbox, wasm export, playground tests
src/bin/cube.rs            spinning cube
src/bin/platformer.rs      2D platformer
src/bin/playground.rs      native playground entry
src/bin/web.rs             wasm entry keeping tt_frame linked
tests/engine.rs            renderer integration tests
web/                       index.html, tinytri.js, tinytri_web.wasm, build.ps1
```

## Testing

`cargo test --release` runs 11 tests: 9 headless renderer tests in `tests/engine.rs` and 2 playground physics tests in `src/apps/playground.rs`. Native builds compile with no warnings under the release profile (opt-level 3, LTO, single codegen unit, panic abort, strip).

## Limits

- Presenters are GDI and OpenGL 1.1; no Vulkan or Direct3D backend, and 3D rasterization is CPU-side.
- Bitmap fonts only; PPM images only.
- Playground is 2D; crates do not rotate, and people do not collide with each other.
- The platformer demo stays at 800x600; cube, playground and the web build run at 1280x720.
- Interactive browser rendering and live input were not part of automated verification; wasm was exercised in Node with stub imports and native demos via headless frame caps.

## License

MIT. See [LICENSE](LICENSE).
