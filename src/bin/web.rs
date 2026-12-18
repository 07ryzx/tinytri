
#[cfg(target_arch = "wasm32")]
fn main() {
    let keep: extern "C" fn(f32) -> i32 = tinytri::apps::playground::web::tt_frame;
    std::hint::black_box(keep);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("web is a wasm32 target: cargo build --release --target wasm32-unknown-unknown --bin web");
}
