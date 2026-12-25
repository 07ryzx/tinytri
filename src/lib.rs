
pub mod apps;
pub mod fb;
pub mod font;
pub mod math;
pub mod mesh3d;
pub mod raster;
pub mod term;
pub mod window;

#[cfg(windows)]
mod win32;
#[cfg(target_arch = "wasm32")]
mod wasm;

#[cfg(windows)]
pub use win32::Window;
#[cfg(target_arch = "wasm32")]
pub use wasm::Window;

pub use fb::{blend, lerp_color, rgb, rgba, Framebuffer, Sprite};
pub use font::Font;
pub use math::{Mat4, Vec3, Vec4};
pub use mesh3d::{Camera, Frag, Material, Mesh, Renderer3D, Shader, Texture, Triangle};
pub use window::{vk, wait_frame, MouseButton, PresentMode, WindowMode, WindowOptions};
