use std::fmt;

use crate::Snapshot;

/// Where a Monitor's Snapshots go. The MQTT client implements it on the device.
pub trait SnapshotPublisher {
    fn publish(&mut self, snapshot: &Snapshot) -> Result<(), PublishError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishError(pub String);

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PublishError {}
