<p align="center">
  <img src="assets/icon.png" width="112" height="112" alt="tinytri icon" />
</p>

<h1 align="center">tinytri</h1>

---

<p align="center">
  <strong>A tiny, zero-dependency GPU-rasterized 2D / 3D renderer in Rust.</strong><br />
  Built from scratch with raw Vulkan SPIR-V shaders, no external crates, no build scripts, and crisp nearest-neighbor scaling.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-v0.1.0-111111?style=flat-square&labelColor=333333" alt="version" />
  <a href="https://07ryzx.github.io/tinytri/"><img src="https://img.shields.io/badge/website-07ryzx.github.io%2Ftinytri-222222?style=flat-square&labelColor=444444" alt="website" /></a>
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20WebAssembly-111111?style=flat-square&labelColor=333333" alt="platforms" />
  <img src="https://img.shields.io/badge/gpu-Vulkan%20SPIR--V-111111?style=flat-square&labelColor=333333" alt="gpu backend" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-222222?style=flat-square&labelColor=444444" alt="license" /></a>
</p>

<p align="center">
  <a href="https://07ryzx.github.io/tinytri/">Website</a> ·
  <a href="docs/index.html">Docs</a> ·
  <a href="https://07ryzx.github.io/tinytri/webplay/">Webplay</a> ·
  <a href="#comparison">Comparison</a> ·
  <a href="https://github.com/07ryzx/tinytri/releases">Releases</a>
</p>

---

## Highlights

- **GPU Rasterization (No Exceptions on Vulkan):** Native 3D triangles rasterize directly on the GPU via raw hand-assembled SPIR-V 1.0 vertex & fragment shaders (`VERT_SPV` / `FRAG_SPV`) with hardware `D32_SFLOAT` depth testing. All shading modes in `tinycube` (`flat`, `dynamic`, `realistic`, `toon`, `unlit`) submit directly to the GPU pipeline.
- **Zero External Dependencies:** No crates, no `build.rs`, no Vulkan SDK required. Dynamically loads `vulkan-1.dll` at runtime with minimal Win32 bindings.
- **Razor-Sharp Scaling:** Swapchain blit uses `VK_FILTER_NEAREST` (matching OpenGL `GL_NEAREST` and GDI `COLORONCOLOR`) so maximize and fullscreen stay crisp with zero blur.
- **2D Primitives & Text:** Rectangles, alpha blending, anti-aliased circles, ellipses, lines, triangles, sprites, PPM textures, and a built-in 5×7 bitmap font with full distinct lowercase and uppercase glyphs.
- **Windowing:** Windowed (locked or resizable), maximized, borderless, fullscreen, always-on-top, letterboxed presentation, DPI aware, optional vsync, and configurable FPS cap.
- **Built-in Demos:**
  - `freetri` — minimalist 2D platformer at `1280×720` with fixed-step 120 Hz physics, coyote time, jump buffering, and variable jump height.
  - `tinycube` — GPU-rasterized rotating 3D cube with per-face color customization and 5 shading modes (`flat`, `dynamic`, `realistic`, `toon`, `unlit`).
  - `web` — WebAssembly build (`/webplay/`) plus a native host (`web.exe`) serving the site on `http://127.0.0.1:6787/`.

## Quick start

```powershell
cargo build --release

cargo run --release --bin freetri
cargo run --release --bin tinycube
cargo run --release --bin web

cargo test --release
```

Headless smoke run (`TINYTRI_FRAMES=n` exits cleanly after `n` presented frames):

```powershell
$env:TINYTRI_FRAMES="30"
.\target\release\freetri.exe
.\target\release\tinycube.exe
Remove-Item Env:TINYTRI_FRAMES
```

## Comparison

| Feature | tinytri | OpenGL | DirectX (11 / 12) | Vulkan |
| --- | --- | --- | --- | --- |
| **Rasterization** | GPU hardware (raw Vulkan SPIR-V) | GPU hardware | GPU hardware | GPU hardware |
| **Presentation** | Raw Vulkan swapchain blit | `SwapBuffers` | `DXGI Present` | `vkQueuePresentKHR` |
| **External dependencies** | None (zero crates, no SDK) | Driver + loader | Windows SDK / COM | Vulkan SDK / loader |
| **Binary size** | Very small (~200–350 KB) | Small | Medium–large | Small–medium |
| **Setup complexity** | Minimal | Low | Medium (DX11) / High (DX12) | High |
| **CPU driver overhead** | Very low | Moderate | Low (DX11) / Very low (DX12) | Very low |
| **Scaling filter** | Crisp nearest-neighbor (`VK_FILTER_NEAREST`) | Configurable | Configurable | Configurable |
| **Platforms (current)** | Windows + WebAssembly | Windows / Linux / macOS | Windows / Xbox | Windows / Linux / Android (MoltenVK on Apple) |
| **Best suited for** | Tiny zero-dep 2D/3D engines & demos | Cross-platform desktop 3D | Windows / Xbox games | Maximum-control GPU engines |

## Controls

### tinycube

| Input | Action |
| --- | --- |
| `1`–`5` / `Tab` / `S` | Switch shading (`flat`, `dynamic`, `realistic`, `toon`, `unlit`) |
| `Up` / `Down` or `W` | Select cube face |
| `Left` / `Right` or `A` / `D` | Cycle selected face color |
| `R` | Reset colors and shading |
| `F11` / `F9` | Toggle fullscreen / maximize |
| `Esc` | Quit |

### freetri

| Input | Action |
| --- | --- |
| `A` / `D` or `←` / `→` | Run left / right |
| `Space`, `W`, or `↑` | Jump (hold for height) |
| `R` | Reset to start |
| `F11` / `F10` / `F9` | Fullscreen / borderless / maximize |
| `Esc` | Quit |

## Repository layout

```
assets/icon.png            black & white tinytri icon (512×512)
assets/icon.svg            vector source icon
src/win32/vulkan.rs        raw zero-dep Vulkan presenter & swapchain
src/win32/vulkan3d.rs      hand-assembled SPIR-V GPU 3D triangle rasterizer
src/win32/present.rs       presenter dispatch (Vulkan required on GPU mode)
src/win32/mod.rs           Win32 window, input & GPU mesh submission
src/fb.rs                  2D framebuffer, primitives, sprites, text
src/font.rs                5×7 glyph table (distinct lowercase & uppercase)
src/math.rs                Vec3, Vec4, Mat4
src/mesh3d.rs              Mesh, Camera, Material, Shader
src/apps/tinycube.rs       GPU-rasterized 3D cube demo
src/apps/freetri.rs        2D platformer demo
web/                       wasm shim, build script, compiled wasm
docs/index.html            tabbed documentation
```

## License

MIT. See [LICENSE](LICENSE).
