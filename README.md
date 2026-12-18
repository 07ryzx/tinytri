# tinytri

A tiny zero-dependency 2D / 3D software renderer in Rust for Win32 and the web, with two demos: `freetri`, a plain 2D platformer, and `cubetri`, a spinning 3D cube. Both run at 1280x720 natively and `freetri` also runs in the browser as WebAssembly.

No external crates. No build scripts. Native rendering goes straight to a 32-bit framebuffer through GDI or OpenGL 1.1; the web build exports one frame function to a small canvas shim.

Live demo: <https://07ryzx.github.io/tinytri/> · Documentation: [`docs/index.html`](docs/index.html)

## Highlights

- **2D**: rectangles, alpha blending, anti-aliased circles, blended ellipses, Bresenham and thick lines, triangles, sprites, custom bitmap fonts, built-in 5x7 text.
- **3D**: row-major matrices, look-at + perspective camera, near-plane clipping, backface culling, z-buffered rasterizer with fixed-point edge stepping, textured and shader-driven materials.
- **Assets**: `Sprite` from RGBA bytes or PPM (P6/P3), `Texture` from pixel buffers, `Font` from packed bitmaps or the TINYFONT text format, `Material` with texture tint, unlit mode and per-fragment `Shader` closures.
- **Window**: windowed (locked or resizable), maximized, borderless, fullscreen, always-on-top, letterboxed presentation, DPI aware, OpenGL with GDI fallback, 1 ms paced 60 Hz loop.
- **freetri**: plain finite platformer. Flat blocks, 3200 px level, run/jump physics with coyote time and jump buffering, reset on fall. No goals, no score.
- **cubetri**: rotating lambert-shaded cube with a gradient sky, HUD and FPS counter.
- **web.exe**: native host on `http://127.0.0.1:6787/` that serves the page, shim, wasm and docs from memory and opens the browser.

## Quick start

```powershell
cargo build --release

cargo run --release --bin freetri
cargo run --release --bin cubetri
cargo run --release --bin web

cargo test --release
```

Headless smoke run: set `TINYTRI_FRAMES=n` to exit after `n` presented frames.

```powershell
$env:TINYTRI_FRAMES="30"
.\target\release\freetri.exe
.\target\release\cubetri.exe
Remove-Item Env:TINYTRI_FRAMES
```

## freetri

Minimal monotone platformer rendered at 1280x720: paper sky, ink blocks, one small player.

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

Physics: run cap 340 px/s, ground accel 2600 px/s², air accel 1800 px/s², friction 2400 px/s², gravity 2100 px/s² (terminal 1400 px/s), jump velocity -760 px/s, coyote time 0.10 s, jump buffer 0.12 s, fixed sub-step 1/120 s with up to 4 sub-steps per frame.

Level: 3200 px wide, ground at y = 560 in three segments (0–1010, 1180–1900, 2090–3200), seven floating slabs. Player is 26x38 px. Falling below y = 940 resets. Camera follows with exponential smoothing clamped to world edges.

## cubetri

1280x720 rotating cube drawn through the software 3D rasterizer with a per-scanline sky, lambert lighting, z-buffer, HUD and smoothed FPS counter.

## Demos

| Binary | Size | What it shows |
| --- | --- | --- |
| `freetri` | 1280x720 | Finite 2D platformer, flat visuals, no objectives |
| `cubetri` | 1280x720 | Rotating lambert-shaded cube with sky gradient, HUD and FPS |
| `web` | wasm / host | `freetri` as wasm; native `web.exe` serves the site on port 6787 |

## Web build

```powershell
powershell -ExecutionPolicy Bypass -File web\build.ps1
.\target\release\web.exe
```

`web.exe` listens on `127.0.0.1:6787`, opens `http://127.0.0.1:6787/` and serves `/`, `/web/tinytri.js`, `/web/tinytri_web.wasm` and `/docs/index.html` from embedded bytes. Any static server works too: `python -m http.server 8080` from the repo root, then open `http://localhost:8080/`.

The shim maps browser keyboard codes to Win32 virtual keys, scales pointer input into the 1280x720 logical canvas, and converts the BGRA framebuffer into canvas `ImageData` each frame. The exported wasm entry is `tt_frame(dt_ms) -> i32`; memory is exported as `memory`.

The build script runs `cargo build --release --target wasm32-unknown-unknown --bin web`, copies `target/wasm32-unknown-unknown/release/web.wasm` to `web/tinytri_web.wasm`, then rebuilds `web.exe` so the embedded copy is current.

## Documentation

Full documentation with tabs lives in [`docs/index.html`](docs/index.html): overview, quick start, freetri physics, 2D API, 3D API, window/input/presenters, asset formats, web build and host, testing notes.

## Repository layout

```
Cargo.toml
LICENSE                    MIT
README.md
index.html                 web page for the wasm build
docs/index.html            tabbed documentation and deployed docs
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
src/bin/freetri.rs         native platformer entry
src/bin/cubetri.rs         spinning cube
src/bin/web.rs             wasm entry and native host on port 6787
tests/engine.rs            renderer integration tests
web/                       tinytri.js, tinytri_web.wasm, build.ps1
```

## Testing

`cargo test --release` runs 11 tests: 9 headless renderer tests in `tests/engine.rs` and 2 freetri physics tests in `src/apps/freetri.rs`. Native builds compile clean under the release profile (opt-level 3, LTO, single codegen unit, panic abort, strip).

## Limits

- Presenters are GDI and OpenGL 1.1; no Vulkan or Direct3D backend, and 3D rasterization is CPU-side.
- Bitmap fonts only; PPM images only.
- `freetri` has a fixed level, no moving platforms, no enemies, no objectives.
- All demos and the web build run at 1280x720.
- Interactive browser input was not part of automated verification; the wasm module was exercised in Node with stub imports and the host routes were checked with HTTP requests.

## License

MIT. See [LICENSE](LICENSE).
