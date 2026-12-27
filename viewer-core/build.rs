use std::path::{Path, PathBuf};
use std::{env, fs};

/// Copies `native\*.dll` next to the binaries (profile dir), where the libheif and libjxl loaders look for them.
/// Test executables are elsewhere: tests copy their own (`tests/support`).
fn main() {
    let native = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("..").join("native");
    println!("cargo:rerun-if-changed={}", native.display());
    // Cargo names no variable for the profile dir: it holds the `build` folder that OUT_DIR is somewhere inside.
    // That layout is internal to Cargo: `app/tests/native_dlls.rs` fails when this stops matching.
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile = out.ancestors().find(|p| p.ends_with("build")).and_then(Path::parent).expect("OUT_DIR layout");
    for entry in fs::read_dir(&native).expect("read native dir") {
        let src = entry.unwrap().path();
        if src.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll")) {
            fs::copy(&src, profile.join(src.file_name().unwrap())).unwrap_or_else(|e| panic!("copy {}: {e}", src.display()));
        }
    }
}
