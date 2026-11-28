//! Test doubles for the drivers' tests.

use std::collections::{HashMap, VecDeque};

use embedded_hal::delay::DelayNs;
use embedded_hal::i2c::{
    ErrorKind, ErrorType, I2c, NoAcknowledgeSource, Operation, SevenBitAddress,
};

/// An I²C bus with answers set in advance. It records every write, and
/// answers each read with the next queued response for that address. An
/// address with no queued response does not acknowledge, like an absent chip.
#[derive(Default)]
pub struct StubI2c {
    writes: Vec<(u8, Vec<u8>)>,
    responses: HashMap<u8, VecDeque<Vec<u8>>>,
    present: Vec<u8>,
}

impl StubI2c {
    pub fn new() -> Self {
        Self::default()
    }

    /// The chip at `address` acknowledges writes even with nothing queued.
    pub fn with_device(mut self, address: u8) -> Self {
        self.present.push(address);
        self
    }

    /// Queues the bytes the next read from `address` returns.
    pub fn respond(&mut self, address: u8, bytes: &[u8]) {
        self.present.push(address);
        self.responses
            .entry(address)
            .or_default()
            .push_back(bytes.to_vec());
    }

    pub fn writes(&self) -> &[(u8, Vec<u8>)] {
        &self.writes
    }
}

impl ErrorType for StubI2c {
    type Error = ErrorKind;
}

impl I2c for StubI2c {
    fn transaction(
        &mut self,
        address: SevenBitAddress,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
        if !self.present.contains(&address) {
            return Err(ErrorKind::NoAcknowledge(NoAcknowledgeSource::Address));
        }
        for operation in operations {
            match operation {
                Operation::Write(bytes) => self.writes.push((address, bytes.to_vec())),
                Operation::Read(buffer) => {
                    let response = self
                        .responses
                        .get_mut(&address)
                        .and_then(VecDeque::pop_front)
                        .ok_or(ErrorKind::NoAcknowledge(NoAcknowledgeSource::Data))?;
                    if response.len() != buffer.len() {
                        return Err(ErrorKind::Other);
                    }
                    buffer.copy_from_slice(&response);
                }
            }
        }
        Ok(())
    }
}

/// A delay that returns at once: the tests don't wait for the chips.
pub struct NoDelay;

impl DelayNs for NoDelay {
    fn delay_ns(&mut self, _ns: u32) {}
}
