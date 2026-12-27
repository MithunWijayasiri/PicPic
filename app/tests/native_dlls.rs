use std::path::Path;

/// `viewer-core/build.rs` finds this folder through Cargo's internal layout: fails when a Cargo update moves it.
#[test]
fn native_dlls_are_next_to_the_exe() {
    let exe = Path::new(env!("CARGO_BIN_EXE_ImageViewer"));
    for entry in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("native")).expect("read native dir") {
        let src = entry.expect("native dir entry").path();
        if src.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll")) {
            let copy = exe.with_file_name(src.file_name().expect("file name"));
            // Contents too: a copy left over from an earlier build must not pass for this one.
            assert!(std::fs::read(&copy).ok() == Some(std::fs::read(&src).expect("read DLL")), "missing or stale: {}", copy.display());
        }
    }
}
