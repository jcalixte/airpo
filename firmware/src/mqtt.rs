//! Publishing Snapshots to the broker (ADR 0002).
//!
//! Learning slice, yours to write. For now `publish` only logs the Snapshot
//! JSON to the serial console. Rungs, one at a time:
//!
//! 1. `EspMqttClient::new` with `config::MQTT_URL`, user and password, and
//!    the TLS certificate bundle (`crt_bundle_attach`) so `mqtts://` works.
//!    Keep-alive at 30 s: Traefik, which terminates TLS in front of the
//!    broker, may drop a TCP connection that stays silent too long.
//! 2. Publish `snapshot.to_json()` on `domain::topic::snapshot(name)`, QoS 1.
//! 3. Last Will: `offline` on `domain::topic::availability(name)`, retained;
//!    publish `online` (retained) once connected.
//! 4. Reconnection: watch the connection events and check `just sub` keeps
//!    receiving Snapshots after the broker restarts (F8: ≤ 2 min).
//! 5. Commands: subscribe to `domain::topic::commands(name)`.

use anyhow::Result;
use domain::{PublishError, Snapshot, SnapshotPublisher};

pub struct MqttPublisher {
    monitor_name: &'static str,
}

impl MqttPublisher {
    pub fn connect(monitor_name: &'static str) -> Result<Self> {
        log::warn!("mqtt: not wired yet (firmware/src/mqtt.rs), Snapshots go to the log");
        Ok(Self { monitor_name })
    }
}

impl SnapshotPublisher for MqttPublisher {
    fn publish(&mut self, snapshot: &Snapshot) -> Result<(), PublishError> {
        log::info!(
            "{} {}",
            domain::topic::snapshot(self.monitor_name),
            snapshot.to_json()
        );
        Ok(())
    }
}
