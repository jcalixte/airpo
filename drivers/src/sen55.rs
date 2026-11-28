//! Sensirion SEN55 particulate, VOC, NOx, temperature and humidity sensor,
//! I²C address 0x69.
//!
//! Learning slice, yours to write, test first with `testing::StubI2c`:
//!
//! 1. Decode a `read_measured_values` response: 8 words with their CRCs, in
//!    order PM1, PM2.5, PM4, PM10 (unsigned, ÷10), humidity (signed, ÷100),
//!    temperature (signed, ÷200), VOC Index and NOx Index (signed, ÷10).
//!    0xFFFF (unsigned) and 0x7FFF (signed) mean "not available" → `None`.
//! 2. First call: `start_measurement` (0x0021), then wait 50 ms.
//! 3. Each call: `read_data_ready_flag` (0x0202), then
//!    `read_measured_values` (0x03C4), 20 ms between write and read.

use embedded_hal::delay::DelayNs;
use embedded_hal::i2c::I2c;
use hal::Fault;
use hal::air::{AirQuality, AirQualitySensor};

pub const ADDRESS: u8 = 0x69;

pub struct Sen55<I2C, D> {
    _i2c: I2C,
    _delay: D,
}

impl<I2C: I2c, D: DelayNs> Sen55<I2C, D> {
    pub fn new(i2c: I2C, delay: D) -> Self {
        Self {
            _i2c: i2c,
            _delay: delay,
        }
    }
}

impl<I2C: I2c, D: DelayNs> AirQualitySensor for Sen55<I2C, D> {
    fn air_quality(&mut self) -> Result<Option<AirQuality>, Fault> {
        Err(Fault::new(
            "SEN55 driver not written yet (drivers/src/sen55.rs)",
        ))
    }
}
