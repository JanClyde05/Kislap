//! Builds the icon and the name of the creator into the executable on Windows, so that the
//! file itself shows the mark in a folder and on the taskbar, and says who made it in its
//! properties. The icon is drawn by `tools/make_logo.py`.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/logo/kislap.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("../../assets/logo/kislap.ico");
    resource.set("ProductName", "Kislap");
    resource.set("FileDescription", "Kislap, a live circuit lab");
    // Its creator, from the `authors` of the package: shown under Details in the file's
    // properties.
    let creator = std::env::var("CARGO_PKG_AUTHORS").unwrap_or_default();
    if !creator.is_empty() {
        resource.set("CompanyName", &creator);
        resource.set("LegalCopyright", &format!("Created by {creator}, 2026"));
    }
    if let Err(error) = resource.compile() {
        // Without the resource compiler of the Windows SDK the program is still built, only
        // without its icon.
        println!("cargo:warning=the icon was not built into the executable: {error}");
    }
}
