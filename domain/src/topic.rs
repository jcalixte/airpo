//! MQTT topics: part of the contract in ADR 0002.

pub fn snapshot(monitor_name: &str) -> String {
    format!("airpo/{monitor_name}/snapshot")
}

/// Carries `online` / `offline`; `offline` is the Last Will.
pub fn availability(monitor_name: &str) -> String {
    format!("airpo/{monitor_name}/availability")
}

/// Subscription filter for every Command sent to this Monitor.
pub fn commands(monitor_name: &str) -> String {
    format!("airpo/{monitor_name}/command/#")
}

#[cfg(test)]
mod tests {
    #[test]
    fn topics_follow_the_contract() {
        assert_eq!(super::snapshot("salon"), "airpo/salon/snapshot");
        assert_eq!(super::availability("salon"), "airpo/salon/availability");
        assert_eq!(super::commands("salon"), "airpo/salon/command/#");
    }
}
