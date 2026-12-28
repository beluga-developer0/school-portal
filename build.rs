fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-lib=advapi32");
        if std::path::Path::new("icon.ico").exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon("icon.ico");
            res.set("ProductName", "Школа Онлайн");
            res.set("FileDescription", "Школа Онлайн — учебный портал");
            res.compile().expect("Failed to compile Windows resources");
        }
    }
}
