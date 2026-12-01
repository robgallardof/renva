fn main() {
    println!("cargo:rerun-if-env-changed=RENVA_INSTALLER_PAYLOAD");
    tauri_build::build()
}
