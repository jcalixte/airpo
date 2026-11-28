//! The I²C framing shared by the SCD41 and the SEN55 (both datasheets,
//! "I²C communication"):
//!
//! - A command is a 16-bit word, sent most significant byte first.
//! - Data comes in 16-bit words, each followed by one CRC byte.
//! - CRC-8: polynomial 0x31, initial value 0xFF, no reflection, no final XOR.
//!
//! Learning slice, yours to write. Rung 1: make `crc8` pass its test (remove
//! the `#[ignore]`). Then add what both drivers need: decoding a response of
//! N words that rejects a bad CRC with a `Fault`, and encoding a command with
//! a word argument.

/// CRC of one 16-bit word as it goes on the wire.
pub fn crc8(_word: [u8; 2]) -> u8 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "rung 1: write sensirion::crc8"]
    fn crc_matches_the_datasheet_example() {
        assert_eq!(crc8([0xBE, 0xEF]), 0x92);
    }
}
