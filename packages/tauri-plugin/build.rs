const COMMANDS: &[&str] = &["ping"];

fn main() {
    // The plugin is pure Rust on every platform. Declaring `android_path`/`ios_path`
    // without shipping those native projects makes mobile app builds fail.
    tauri_plugin::Builder::new(COMMANDS).build();
}
