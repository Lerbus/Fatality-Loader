fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/Icon.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/Icon.ico")
        .compile()
        .expect("failed to embed assets/Icon.ico");

    println!("cargo:rustc-link-arg-bin=loader=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bin=loader=/MANIFESTUAC:level='requireAdministrator' uiAccess='false'");
}
