//! The Monitor's behaviour on any hardware that implements the `hal`
//! contracts: read the sensors, keep the Status light current, publish a
//! Snapshot every minute. `firmware` calls [`Monitor::tick`] every
//! [`TICK_SECS`]; the tests call it with stubs and a made-up clock.

mod faults;
mod indicator;
mod monitor;

pub use indicator::status_colour;
pub use monitor::{Moment, Monitor, SNAPSHOT_INTERVAL_SECS, Sensors, TICK_SECS};
