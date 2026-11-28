use crate::Measurement;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Good,
    Moderate,
    Poor,
}

impl Status {
    pub fn key(self) -> &'static str {
        match self {
            Status::Good => "good",
            Status::Moderate => "moderate",
            Status::Poor => "poor",
        }
    }
}

/// Lower bound of Moderate and of Poor. Only these Measurements set the
/// Status (CONTEXT.md). Values: DESIGN.md §4.
fn thresholds(m: Measurement) -> Option<(f32, f32)> {
    match m {
        Measurement::Co2 => Some((800.0, 1400.0)),
        Measurement::Pm2_5 => Some((15.0, 35.0)),
        Measurement::VocIndex => Some((150.0, 250.0)),
        Measurement::NoxIndex => Some((20.0, 150.0)),
        _ => None,
    }
}

/// A value must fall this fraction below a threshold before the level drops,
/// so a CO₂ hovering at 800 ppm doesn't flicker the LED.
const HYSTERESIS: f32 = 0.05;

fn level(m: Measurement, value: f32, previous: Status) -> Status {
    let Some((moderate, poor)) = thresholds(m) else {
        return Status::Good;
    };
    let down = 1.0 - HYSTERESIS;
    if value >= poor || (previous == Status::Poor && value >= poor * down) {
        Status::Poor
    } else if value >= moderate || (previous >= Status::Moderate && value >= moderate * down) {
        Status::Moderate
    } else {
        Status::Good
    }
}

/// Keeps one level per Measurement so hysteresis applies to each on its own;
/// the Status is the worst of them.
#[derive(Debug, Default)]
pub struct StatusTracker {
    levels: Vec<(Measurement, Status)>,
}

impl StatusTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, m: Measurement, value: f32) {
        if thresholds(m).is_none() {
            return;
        }
        match self.levels.iter_mut().find(|(k, _)| *k == m) {
            Some((_, s)) => *s = level(m, value, *s),
            None => self.levels.push((m, level(m, value, Status::Good))),
        }
    }

    pub fn status(&self) -> Status {
        self.levels
            .iter()
            .map(|(_, s)| *s)
            .max()
            .unwrap_or(Status::Good)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worst_measurement_wins() {
        let mut t = StatusTracker::new();
        t.update(Measurement::Co2, 600.0);
        t.update(Measurement::Pm2_5, 40.0);
        assert_eq!(t.status(), Status::Poor);
    }

    #[test]
    fn non_status_measurements_are_ignored() {
        let mut t = StatusTracker::new();
        t.update(Measurement::Temperature, 45.0);
        t.update(Measurement::Pm10, 500.0);
        assert_eq!(t.status(), Status::Good);
    }

    #[test]
    fn rises_at_threshold() {
        let mut t = StatusTracker::new();
        t.update(Measurement::Co2, 799.0);
        assert_eq!(t.status(), Status::Good);
        t.update(Measurement::Co2, 800.0);
        assert_eq!(t.status(), Status::Moderate);
    }

    #[test]
    fn hysteresis_holds_until_five_percent_below() {
        let mut t = StatusTracker::new();
        t.update(Measurement::Co2, 820.0);
        t.update(Measurement::Co2, 770.0);
        assert_eq!(t.status(), Status::Moderate);
        t.update(Measurement::Co2, 759.0);
        assert_eq!(t.status(), Status::Good);
    }

    #[test]
    fn poor_drops_to_moderate_not_good() {
        let mut t = StatusTracker::new();
        t.update(Measurement::Co2, 1500.0);
        t.update(Measurement::Co2, 1000.0);
        assert_eq!(t.status(), Status::Moderate);
    }

    #[test]
    fn empty_tracker_is_good() {
        assert_eq!(StatusTracker::new().status(), Status::Good);
    }
}
