use crate::Fault;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Colour {
    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }
}

/// A single RGB light on the Monitor.
pub trait IndicatorLight {
    fn show(&mut self, colour: Colour) -> Result<(), Fault>;
}
