use std::sync::{Arc, Mutex};

use embedded_hal::i2c::{ErrorType, I2c, Operation, SevenBitAddress};

/// One I²C bus shared by several drivers: each clone is a handle to the same
/// bus, and a transaction holds the lock from its first byte to its last, so
/// no other driver can come between a write and its read.
pub struct SharedI2c<B>(Arc<Mutex<B>>);

impl<B> SharedI2c<B> {
    pub fn new(bus: B) -> Self {
        Self(Arc::new(Mutex::new(bus)))
    }
}

impl<B> Clone for SharedI2c<B> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<B: ErrorType> ErrorType for SharedI2c<B> {
    type Error = B::Error;
}

impl<B: I2c> I2c for SharedI2c<B> {
    fn transaction(
        &mut self,
        address: SevenBitAddress,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
        // A driver that panicked mid-transaction left the bus usable: the
        // next transaction starts with a fresh START condition.
        let mut bus = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        bus.transaction(address, operations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::StubI2c;

    #[test]
    fn clones_share_one_bus() {
        let bus = SharedI2c::new(StubI2c::new().with_device(0x62).with_device(0x69));
        let mut scd41 = bus.clone();
        let mut sen55 = bus.clone();
        scd41.write(0x62, &[0x21, 0xB1]).unwrap();
        sen55.write(0x69, &[0x00, 0x21]).unwrap();
        let inner = bus.0.lock().unwrap();
        assert_eq!(
            inner.writes(),
            [(0x62, vec![0x21, 0xB1]), (0x69, vec![0x00, 0x21])]
        );
    }
}
