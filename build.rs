fn main() {
    // Register custom cfg flags to avoid warnings
    println!("cargo:rustc-check-cfg=cfg(logs_enabled)");
    println!("cargo:rustc-check-cfg=cfg(traces_enabled)");

    // Check for the logs features and set a combined cfg flag
    let logs_json_enabled = std::env::var("CARGO_FEATURE_LOGS_JSON").is_ok();
    let logs_messagepack_enabled = std::env::var("CARGO_FEATURE_LOGS_MESSAGEPACK").is_ok();
    if logs_json_enabled || logs_messagepack_enabled {
        println!("cargo:rustc-cfg=logs_enabled");
    }

    // Check for the traces feature and set a separate cfg flag
    if std::env::var("CARGO_FEATURE_TRACES").is_ok() {
        println!("cargo:rustc-cfg=traces_enabled");
    }
}
