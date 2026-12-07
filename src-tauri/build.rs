fn main() {
    // The Windows exe icon is compiled in by tauri_build; make sure a changed
    // icon (or config) always re-runs it, even with a cached build directory.
    println!("cargo:rerun-if-changed=icons");
    println!("cargo:rerun-if-changed=tauri.conf.json");
    tauri_build::build()
}
