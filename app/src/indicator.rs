use domain::Status;
use hal::light::Colour;

/// About 10 % of full power: the onboard WS2812 is blinding at full power.
pub fn status_colour(status: Status) -> Colour {
    match status {
        Status::Good => Colour::rgb(0, 24, 0),
        Status::Moderate => Colour::rgb(24, 10, 0),
        Status::Poor => Colour::rgb(24, 0, 0),
    }
}
