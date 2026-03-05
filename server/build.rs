use std::path::PathBuf;

fn main() {
    // Ensure the dist/ directory exists so rust-embed can compile even when the
    // frontend hasn't been built yet. When the frontend IS built (via `bun run
    // build`), its output populates this directory and the assets are embedded
    // into the binary at compile time.
    let dist_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist");
    if !dist_dir.exists() {
        std::fs::create_dir_all(&dist_dir)
            .expect("Failed to create dist/ directory for frontend assets");
    }

    // Re-run this script only when the dist directory itself changes
    println!("cargo:rerun-if-changed=../dist");
}
