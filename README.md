# tinytri

A tiny zero-dependency 2D / 3D software renderer in Rust for Win32 and the web, with two apps: `freetri`, a 2D platformer, and `tinyblend`, a blender-lite 3D modeling and animation tool. Both run at 1280x720 natively and both run in the browser as WebAssembly on the `/webplay` page.

No external crates. No build scripts. Native rendering goes straight to a 32-bit framebuffer through GDI or OpenGL 1.1; the web build exports frame functions and one small JS shim drives a canvas.

Live site: <https://07ryzx.github.io/tinytri/> · Webplay: <https://07ryzx.github.io/tinytri/webplay/> · Docs: [`docs/index.html`](docs/index.html)

## Highlights

- **2D**: rectangles, alpha blending, anti-aliased circles, blended ellipses, Bresenham and thick lines, triangles, sprites, custom bitmap fonts, built-in 5x7 text.
- **3D**: row-major matrices, look-at + perspective camera, near-plane clipping, backface culling, z-buffered rasterizer with fixed-point edge stepping, textured and shader-driven materials.
- **Assets**: `Sprite` from RGBA bytes or PPM (P6/P3), `Texture` from pixel buffers, `Font` from packed bitmaps or the TINYFONT text format, `Material` with texture tint, unlit mode and per-fragment `Shader` closures.
- **Window**: windowed (locked or resizable), maximized, borderless, fullscreen, always-on-top, letterboxed presentation, DPI aware, OpenGL with GDI fallback, fixed 60 Hz paced loop.
- **freetri**: finite 2D platformer at 1280x720. Fixed-step 120 Hz physics with render interpolation, acceleration and friction, coyote time, jump buffer, variable jump height. No goals, no score.
- **tinyblend**: blender-lite 3D tool. Add primitives, move/rotate/scale, pick and drag vertices, extrude faces, subdivide, sculpt with inflate and grab brushes, cycle colors, textures and shading (solid/unlit/wire), build a 2-bone rig, pose and animate with keyframes on a timeline, import and export OBJ.
- **webplay**: `/webplay/` page with a 2D/3D switch, canvas, OBJ import button and OBJ export download.
- **web.exe**: native host on `http://127.0.0.1:6787/` that serves the homepage, webplay, shim, wasm and docs from memory and opens the browser.
- **All on-screen demo text is lowercase.**

## Quick start

```powershell
cargo build --release

cargo run --release --bin freetri
cargo run --release --bin tinyblend
cargo run --release --bin web

cargo test --release
```

Headless smoke run: set `TINYTRI_FRAMES=n` to exit after `n` presented frames.

```powershell
$env:TINYTRI_FRAMES="30"
.\target\release\freetri.exe
.\target\release\tinyblend.exe
Remove-Item Env:TINYTRI_FRAMES
```

## freetri

Paper sky, ink blocks, one small player at 1280x720.

| Input | Action |
| --- | --- |
| `A` / `D` or `←` / `→` | Run left / right |
| `Space`, `W` or `↑` | Jump; hold for height, release to cut the arc |
| `R` | Reset to the start |
| `F11` | Toggle fullscreen |
| `F10` | Toggle borderless |
| `F9` | Maximize |
| `F8` | Toggle always-on-top |
| `Esc` | Quit |

Physics: run cap 330 px/s, ground accel 3000 px/s², air accel 2300 px/s², friction 3600 px/s² (stops in one or two 120 Hz ticks), gravity 2200 px/s² (terminal 1400 px/s), jump velocity -780 px/s, coyote time 0.10 s, jump buffer 0.12 s, fixed sub-step 1/120 s with up to 12 sub-steps per frame and render interpolation between previous and current position.

Level: 3200 px wide, ground at y = 560 in three segments (0–1010, 1180–1900, 2090–3200), seven floating slabs. Player is 26x38 px. Falling below y = 940 resets. Camera follows with exponential smoothing clamped to world edges.

## tinyblend

1280x720 3D editor built on `Renderer3D`.

- **Object mode**: `1` cube, `2` sphere, `3` cylinder, `4` cone, `5` plane; left-drag moves in the view plane; `A`/`D` rotate, `Q`/`E` move up/down, `[`/`]` scale; `C` duplicate, `X` delete, `F` frame selection; `V` color, `T` texture (solid/checker/stripes/dots), `Z` shading (solid/unlit/wire); `B` add a 2-bone rig with automatic vertex binding; `I` insert keyframe.
- **Edit mode**: click and drag a vertex; `E` extrude the face under the cursor; `S` subdivide; `X` delete selected vertex.
- **Sculpt mode**: left-drag sculpts; `Z` switches inflate/grab; `[`/`]` brush size.
- **Pose mode**: click a bone and drag to rotate; `A`/`D` rotate selected bone; `X` reset pose.
- **Camera**: right-drag orbit, middle-drag pan, wheel zoom.
- **Timeline**: 120 frames, `Space` play/pause, left/right arrows scrub, `I` insert keyframe (smoothstep interpolation), `F` frame selection.
- **IO**: `O` exports `tinyblend.obj` (browser download on web, working directory on native); native import via `tinyblend file.obj`, web import via the `import obj` button on `/webplay`.
- **Help overlay**: `H`; grid toggle `G`; `Tab` cycles modes.

Properties panel shows vertex/triangle counts, position, rotation, scale, color swatch, texture, shading, rig and key counts; clicking the object list selects, clicking color/texture/shade rows cycles them.

## Demos and site

| Artifact | What it is |
| --- | --- |
| `index.html` | Homepage: project intro, demo cards, run commands |
| `webplay/index.html` | Browser play page: 2D freetri and 3D tinyblend on one canvas |
| `docs/index.html` | Tabbed documentation |
| `freetri` | 1280x720 finite 2D platformer |
| `tinyblend` | 1280x720 3D modeling, sculpting, rigging and animation tool |
| `web` | wasm build containing both apps; native `web.exe` serves the site on port 6787 |

## Web build

```powershell
powershell -ExecutionPolicy Bypass -File web\build.ps1
.\target\release\web.exe
```

`web.exe` listens on `127.0.0.1:6787`, opens `http://127.0.0.1:6787/` and serves from embedded bytes: `/` homepage, `/webplay/`, `/web/tinytri.js`, `/web/tinytri_web.wasm`, `/docs/`. Any static server works too: `python -m http.server 8080` from the repo root, then open `http://localhost:8080/`.

The single wasm module exports `tt_freetri_frame(dt_ms)`, `tt_tinyblend_frame(dt_ms)`, `tt_import(ptr, len)`, `tt_alloc(len)` and `memory`. The shim imports `tt_present`, key/mouse/wheel state, canvas size, and `tt_save` for OBJ export downloads; it maps `KeyboardEvent.code` to Win32 virtual keys and swaps BGRA to RGBA for `ImageData`. Frames are paced by `requestAnimationFrame` with dt clamped to 50 ms.

The build script runs `cargo build --release --target wasm32-unknown-unknown --bin web`, copies `target/wasm32-unknown-unknown/release/web.wasm` to `web/tinytri_web.wasm`, then rebuilds `web.exe` so the embedded copy is current.

## Documentation

Full documentation with tabs lives in [`docs/index.html`](docs/index.html): overview, quick start, freetri, tinyblend, 2D API, 3D API, window/input/presenters, asset formats, web build and testing notes.

## Repository layout

```
Cargo.toml
LICENSE                    MIT
README.md
index.html                 minimal homepage
webplay/index.html         browser play page (2d + 3d)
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
src/apps/freetri.rs        platformer logic, wasm export, unit tests
src/apps/tinyblend/        tinyblend app, scene/rig/animation, obj io
src/bin/freetri.rs         native platformer entry
src/bin/tinyblend.rs       native tinyblend entry
src/bin/web.rs             wasm entry and native host on port 6787
tests/engine.rs            renderer integration tests
web/                       tinytri.js, tinytri_web.wasm, build.ps1
```

## Testing

`cargo test --release` runs 17 tests: 9 headless renderer tests in `tests/engine.rs`, 4 freetri physics tests and 4 tinyblend tests (obj roundtrip, rig deformation, extrude, keyframe interpolation). Native builds compile clean under the release profile (opt-level 3, LTO, single codegen unit, panic abort, strip).

## Limits

- Presenters are GDI and OpenGL 1.1; no Vulkan or Direct3D backend, and 3D rasterization is CPU-side.
- Bitmap fonts only; PPM images only.
- `freetri` has a fixed level, no moving platforms, no enemies, no objectives.
- `tinyblend` is a compact tool: single 2-bone auto rig, 120-frame timeline, OBJ geometry only (no UVs/materials in export), textures are procedural patterns, primitive meshes are coarse.
- All demos and the web build render at 1280x720.
- Interactive browser input is checked with Node stub imports and headless native runs; live browser play remains a manual step.

## License

MIT. See [LICENSE](LICENSE).
