//! Per-Monitor settings baked in by build.rs from `monitors/<name>.env`.

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BUILD_GIT: &str = env!("BUILD_GIT");

pub const MONITOR_NAME: &str = env!("AIRPO_MONITOR_NAME");
pub const WIFI_SSID: &str = env!("AIRPO_WIFI_SSID");
pub const WIFI_PASS: &str = env!("AIRPO_WIFI_PASS");
pub const MQTT_URL: &str = env!("AIRPO_MQTT_URL");
pub const MQTT_USER: &str = env!("AIRPO_MQTT_USER");
pub const MQTT_PASS: &str = env!("AIRPO_MQTT_PASS");

pub fn check() -> anyhow::Result<()> {
    for (name, value) in [
        ("AIRPO_MONITOR_NAME", MONITOR_NAME),
        ("AIRPO_WIFI_SSID", WIFI_SSID),
        ("AIRPO_MQTT_URL", MQTT_URL),
    ] {
        if value.is_empty() {
            anyhow::bail!("{name} was not baked in: build with `just fw::build <monitor>`");
        }
    }
    Ok(())
}
