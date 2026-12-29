fn main() {
    // Runtime initialization and isolated tests apply the embedded migrations.
    println!("cargo:rerun-if-changed=migrations");
    tauri_build::build()
}
