#[cfg(not(target_os = "android"))]
fn main() {
    ilyan_ide::run_desktop();
}

#[cfg(target_os = "android")]
fn main() {
    // Android uses the native `android_main` entry point in lib.rs.
}
