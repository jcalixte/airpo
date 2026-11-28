//! Contracts with the hardware, in the product's units. The `drivers` crate
//! implements the sensor contracts, `firmware` the light; `app` uses them.
//! No ESP-IDF type, no register value.

pub mod air;
mod fault;
pub mod light;

pub use fault::Fault;
