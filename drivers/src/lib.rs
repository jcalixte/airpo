//! Drivers for the Monitor's sensor chips, implementing the `hal` contracts.
//!
//! Written here rather than taken from `scd4x` / `sen5x-rs` so that every byte
//! of the protocol is tested on the host (DESIGN.md §9, T10). Each driver is
//! generic over `embedded_hal`'s `I2c` and `DelayNs`: the firmware passes the
//! ESP-IDF ones, the tests pass `testing::StubI2c` and `testing::NoDelay`.

pub mod bmp280;
mod i2c_fault;
pub mod scd41;
pub mod sen55;
pub mod sensirion;
mod shared_i2c;
#[cfg(test)]
pub(crate) mod testing;

pub use shared_i2c::SharedI2c;
