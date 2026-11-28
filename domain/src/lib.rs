//! The Airpo domain, free of any ESP-IDF type so it builds and tests on the
//! host. Vocabulary follows `CONTEXT.md`.

pub mod measurement;
pub mod snapshot;
pub mod status;
pub mod topic;

pub use measurement::{Kind, Measurement};
pub use snapshot::{Snapshot, SnapshotWindow, WarmUp};
pub use status::{Status, StatusTracker};
