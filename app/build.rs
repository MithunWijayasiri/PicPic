fn main() {
    let mut config = slint_build::CompilerConfiguration::new();
    if std::env::var_os("CARGO_FEATURE_E2E").is_some() {
        // The tests find elements through it.
        config = config.with_debug_info(true);
    }
    slint_build::compile_with_config("ui/main.slint", config).expect("Slint compilation failed");

    // FileVersion and ProductVersion (string and numeric) default to CARGO_PKG_VERSION.
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/PicPic.ico")
        .set_manifest_file("app.manifest")
        .set("ProductName", "PicPic")
        .set("CompanyName", "Mithun Wijayasiri")
        .set("FileDescription", "PicPic");
    res.compile().expect("Windows resource compilation failed");
}
