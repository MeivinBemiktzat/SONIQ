fn main() {
    println!("cargo:rerun-if-changed=../app/dist/index.html"); println!("cargo:rerun-if-changed=icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new(); r.set_icon("icon.ico").set("ProductName", "SONIQ").set("FileDescription", "SONIQ - אולפן אודיו").set("LegalCopyright", "SONIQ");
        r.compile().expect("windows resources");
    }
}
