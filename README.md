# tinytri

A tiny zero-dependency 2D / 3D software renderer in Rust for Win32 and the web, with two demos: `freetri`, a 2D platformer, and `tinycube`, a rotating 3D cube. Both run at 1280x720 natively and both run in the browser as WebAssembly on the `/webplay/` page.

No external crates. No build scripts. Native rendering goes straight to a 32-bit framebuffer through GDI or OpenGL 1.1; the web build exports frame functions and one small JS shim drives a canvas.

Live site: <https://07ryzx.github.io/tinytri/> · Webplay: <https://07ryzx.github.io/tinytri/webplay/> · Docs: [`docs/index.html`](docs/index.html)

## Highlights

- **2D**: rectangles, alpha blending, anti-aliased circles, blended ellipses, Bresenham and thick lines, triangles, sprites, custom bitmap fonts, built-in 5x7 text.
- **3D**: row-major matrices, look-at + perspective camera, near-plane clipping, backface culling, z-buffered rasterizer with fixed-point edge stepping, textured and shader-driven materials.
- **Assets**: `Sprite` from RGBA bytes or PPM (P6/P3), `Texture` from pixel buffers, `Font` from packed bitmaps or the TINYFONT text format, `Material` with texture tint, unlit mode and per-fragment `Shader` closures.
- **Window**: windowed (locked or resizable), maximized, borderless, fullscreen, always-on-top, letterboxed presentation, DPI aware, OpenGL with GDI fallback, fixed 60 Hz paced loop.
- **freetri**: 2D platformer at 1280x720. Fixed-step 120 Hz physics with render interpolation, acceleration, instant ground stop with mild air drag, coyote time, jump buffer, variable jump height. No goals, no score.
- **tinycube**: rotating lambert-shaded cube through `Renderer3D` with z-buffer, gradient sky, smoothed fps counter.
- **webplay**: `/webplay/` page with a 2D/3D switch and one shared canvas.
- **web.exe**: native host on `http://127.0.0.1:6787/` that serves the homepage, webplay, shim, wasm and docs from memory and opens the browser.
- **All on-screen demo text is lowercase.**

## Quick start

```powershell
cargo build --release

cargo run --release --bin freetri
cargo run --release --bin tinycube
cargo run --release --bin web

cargo test --release
```

Headless smoke run: set `TINYTRI_FRAMES=n` to exit after `n` presented frames.

```powershell
$env:TINYTRI_FRAMES="30"
.\target\release\freetri.exe
.\target\release\tinycube.exe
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

Physics: run cap 330 px/s, ground accel 3000 px/s², air accel 2300 px/s², ground stop instant, air drag 1400 px/s², gravity 2200 px/s² (terminal 1400 px/s), jump velocity -780 px/s, coyote time 0.10 s, jump buffer 0.12 s, fixed sub-step 1/120 s with up to 12 sub-steps per frame and render interpolation between previous and current position.

Level: 3200 px wide, ground at y = 560 in three segments (0–1010, 1180–1900, 2090–3200), seven floating slabs. Player is 26x38 px. Falling below y = 940 resets. Camera follows with exponential smoothing clamped to world edges.

## tinycube

1280x720 3D demo on `Renderer3D`: a lit cube rotating on two axes, gradient sky, smoothed fps counter, `esc` to quit. No input beyond quitting; the web build runs it in the same canvas via the `tinycube · 3d` tab.

## Demos and site

| Artifact | What it is |
| --- | --- |
| `index.html` | Homepage: project intro, demo cards, run commands |
| `webplay/index.html` | Browser play page: 2D freetri and 3D tinycube on one canvas |
| `docs/index.html` | Tabbed documentation |
| `freetri` | 1280x720 finite 2D platformer |
| `tinycube` | 1280x720 rotating lit cube |
| `web` | wasm build containing both apps; native `web.exe` serves the site on port 6787 |

## Web build

```powershell
powershell -ExecutionPolicy Bypass -File web\build.ps1
.\target\release\web.exe
```

`web.exe` listens on `127.0.0.1:6787`, opens `http://127.0.0.1:6787/` and serves from embedded bytes: `/` homepage, `/webplay/`, `/web/tinytri.js`, `/web/tinytri_web.wasm`, `/docs/`. Any static server works too: `python -m http.server 8080` from the repo root, then open `http://localhost:8080/`.

The single wasm module exports `tt_freetri_frame(dt_ms)`, `tt_tinycube_frame(dt_ms)` and `memory`. The shim imports `tt_present`, key/mouse/wheel state and canvas size; it maps `KeyboardEvent.code` to Win32 virtual keys and swaps BGRA to RGBA for `ImageData`. Frames are paced by `requestAnimationFrame` with dt clamped to 50 ms.

The build script runs `cargo build --release --target wasm32-unknown-unknown --bin web`, copies `target/wasm32-unknown-unknown/release/web.wasm` to `web/tinytri_web.wasm`, then rebuilds `web.exe` so the embedded copy is current. The webplay page loads the script and wasm with a `?v=` cache-busting tag; bump it in both `webplay/index.html` and `web/tinytri.js` when the wasm changes so browsers do not run a cached old build.

## Documentation

Full documentation with tabs lives in [`docs/index.html`](docs/index.html): overview, quick start, freetri, tinycube, 2D API, 3D API, window/input/presenters, asset formats, web build and testing notes.

## Repository layout

```
Cargo.toml
LICENSE                    MIT
README.md
index.html                 homepage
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
src/apps/tinycube.rs       rotating cube app, wasm export
src/bin/freetri.rs         native platformer entry
src/bin/tinycube.rs        native cube entry
src/bin/web.rs             wasm entry and native host on port 6787
tests/engine.rs            renderer integration tests
web/                       tinytri.js, tinytri_web.wasm, build.ps1
```

## Testing

`cargo test --release` runs 13 tests: 9 headless renderer tests in `tests/engine.rs` and 4 freetri physics tests. Native builds compile clean under the release profile (opt-level 3, LTO, single codegen unit, panic abort, strip).

## Comparison: tinytri vs OpenGL vs DirectX vs Vulkan

| Feature | tinytri | OpenGL | DirectX (11 / 12) | Vulkan |
| --- | --- | --- | --- | --- |
| **Rasterization** | CPU software framebuffer | GPU hardware | GPU hardware | GPU hardware |
| **Presentation** | Raw Vulkan blit (OpenGL / GDI fallback) | `SwapBuffers` | `DXGI Present` | `vkQueuePresentKHR` |
| **External dependencies** | None (zero crates, no SDK) | Driver + loader | Windows SDK / COM | Vulkan SDK / loader |
| **Binary size** | Very small (~100–250 KB) | Small | Medium–large | Small–medium |
| **Setup complexity** | Minimal | Low | Medium (DX11) / High (DX12) | High |
| **CPU driver overhead** | Minimal (1 upload + blit) | Moderate | Low (DX11) / Very low (DX12) | Very low |
| **Heavy 3D throughput** | CPU-bound (slower) | High (GPU) | Very high (GPU) | Very high (GPU) |
| **Platforms (current)** | Windows + WebAssembly | Windows / Linux / macOS | Windows / Xbox | Windows / Linux / Android (MoltenVK on Apple) |
| **Best suited for** | Tiny 2D/3D demos, learning, zero-dep apps | Cross-platform desktop 3D | Windows / Xbox games | Maximum-control cross-platform GPU engines |

## Limits

- Presentation uses raw Vulkan (with OpenGL 1.1 and GDI fallbacks), while 3D triangle rasterization is currently CPU-side.
- Platforms currently supported: Windows (`win32`) and WebAssembly (`wasm32`). Linux, macOS, Android, and iOS backends are not yet implemented.
- Bitmap fonts only (5×7 built-in with full distinct lowercase and uppercase glyphs); PPM images only.
- All demos and the web build render at 1280x720.

## License

MIT. See [LICENSE](LICENSE).
