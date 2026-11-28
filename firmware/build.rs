use std::process::Command;

/// Per-Monitor settings, baked in at build time from `monitors/<name>.env`
/// (loaded by `just fw::build <name>`).
const MONITOR_VARS: [&str; 6] = [
    "AIRPO_MONITOR_NAME",
    "AIRPO_WIFI_SSID",
    "AIRPO_WIFI_PASS",
    "AIRPO_MQTT_URL",
    "AIRPO_MQTT_USER",
    "AIRPO_MQTT_PASS",
];

fn main() {
    embuild::espidf::sysenv::output();

    let git = Command::new("git")
        .args(["describe", "--always", "--dirty"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=BUILD_GIT={git}");

    let mut missing = Vec::new();
    for var in MONITOR_VARS {
        let val = std::env::var(var).unwrap_or_default();
        if val.is_empty() {
            missing.push(var);
        }
        println!("cargo:rustc-env={var}={val}");
        println!("cargo:rerun-if-env-changed={var}");
    }
    if !missing.is_empty() {
        println!(
            "cargo:warning=unset: {} — build through `just fw::build <monitor>` to bake monitors/<monitor>.env",
            missing.join(", ")
        );
    }
}
