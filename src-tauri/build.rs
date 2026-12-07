fn main() {
    // Read by feedback.rs with option_env!: a change rebuilds it.
    println!("cargo:rerun-if-env-changed=DROVER_FEEDBACK_URL");
    println!("cargo:rerun-if-env-changed=DROVER_FEEDBACK_KEY");
    tauri_build::build()
}
