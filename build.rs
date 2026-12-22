//! Puts the application icon into the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=assets/icons/bineka.ico");
    // `cfg!(windows)` would describe the machine that builds, not the target.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icons/bineka.ico")
            .compile()
            .expect("failed to embed the Windows icon");
    }
}
