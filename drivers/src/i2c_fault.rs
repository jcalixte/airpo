use embedded_hal::i2c::Error;
use hal::Fault;

/// `context` says what the driver was doing, e.g. "SCD41 read_measurement".
#[allow(dead_code)]
pub(crate) fn i2c_fault(context: &str, error: impl Error) -> Fault {
    Fault::new(format!("{context}: I2C {:?}", error.kind()))
}
