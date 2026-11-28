use std::fmt::Write as _;

use crate::{Kind, Measurement, Status};

/// Which Measurements are still in Warm-up, from seconds since boot.
#[derive(Debug, Clone, Copy)]
pub struct WarmUp {
    pub uptime_secs: u64,
}

impl WarmUp {
    pub fn is_warm(self, m: Measurement) -> bool {
        self.uptime_secs >= m.warm_up_secs()
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Accumulator {
    sum: f64,
    count: u32,
    latest: f32,
}

/// Collects sensor samples between two Snapshots (DESIGN.md §4, F2): each
/// Concentration is averaged over the window, each Index keeps its latest value.
#[derive(Debug, Default)]
pub struct SnapshotWindow {
    acc: [Accumulator; Measurement::ALL.len()],
}

fn slot(m: Measurement) -> usize {
    Measurement::ALL
        .iter()
        .position(|x| *x == m)
        .expect("ALL lists every Measurement")
}

impl SnapshotWindow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, m: Measurement, value: f32) {
        if !value.is_finite() {
            return;
        }
        if let Some(a) = self.acc.get_mut(slot(m)) {
            a.sum += f64::from(value);
            a.count += 1;
            a.latest = value;
        }
    }

    /// Ends the window: returns the Snapshot and starts an empty window.
    /// Measurements with no sample, or still in Warm-up, are left out.
    pub fn close(&mut self, unix_secs: u64, warm_up: WarmUp, status: Status) -> Snapshot {
        let mut readings = Vec::new();
        for (m, a) in Measurement::ALL.iter().zip(self.acc.iter()) {
            if a.count == 0 || !warm_up.is_warm(*m) {
                continue;
            }
            let value = match m.kind() {
                Kind::Concentration => (a.sum / f64::from(a.count)) as f32,
                Kind::Index => a.latest,
            };
            readings.push((*m, value));
        }
        *self = Self::new();
        Snapshot {
            unix_secs,
            readings,
            status,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub unix_secs: u64,
    pub readings: Vec<(Measurement, f32)>,
    pub status: Status,
}

impl Snapshot {
    pub fn reading(&self, m: Measurement) -> Option<f32> {
        self.readings.iter().find(|(k, _)| *k == m).map(|(_, v)| *v)
    }

    /// The payload published on `airpo/<monitor name>/snapshot` (ADR 0002).
    pub fn to_json(&self) -> String {
        let mut out = format!("{{\"ts\":\"{}\"", iso8601(self.unix_secs));
        for (m, v) in &self.readings {
            let _ = write!(out, ",\"{}\":{:.*}", m.key(), m.decimals(), v);
        }
        let _ = write!(out, ",\"status\":\"{}\"}}", self.status.key());
        out
    }
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` (Howard Hinnant's days-to-civil algorithm).
fn iso8601(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let rem = unix_secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const WARM: WarmUp = WarmUp {
        uptime_secs: 10_000,
    };

    #[test]
    fn concentrations_are_averaged_indices_keep_latest() {
        let mut w = SnapshotWindow::new();
        for v in [4.0, 6.0, 8.0] {
            w.add(Measurement::Pm2_5, v);
        }
        for v in [100.0, 120.0, 110.0] {
            w.add(Measurement::VocIndex, v);
        }
        let s = w.close(0, WARM, Status::Good);
        assert_eq!(s.reading(Measurement::Pm2_5), Some(6.0));
        assert_eq!(s.reading(Measurement::VocIndex), Some(110.0));
    }

    #[test]
    fn warm_up_leaves_measurements_out() {
        let mut w = SnapshotWindow::new();
        w.add(Measurement::Co2, 600.0);
        w.add(Measurement::Pm2_5, 5.0);
        w.add(Measurement::VocIndex, 100.0);
        let s = w.close(0, WarmUp { uptime_secs: 120 }, Status::Good);
        assert_eq!(s.reading(Measurement::Co2), Some(600.0));
        assert_eq!(s.reading(Measurement::Pm2_5), Some(5.0));
        assert_eq!(s.reading(Measurement::VocIndex), None);
    }

    #[test]
    fn close_starts_an_empty_window() {
        let mut w = SnapshotWindow::new();
        w.add(Measurement::Co2, 600.0);
        w.close(0, WARM, Status::Good);
        assert!(w.close(60, WARM, Status::Good).readings.is_empty());
    }

    #[test]
    fn non_finite_samples_are_dropped() {
        let mut w = SnapshotWindow::new();
        w.add(Measurement::Co2, f32::NAN);
        w.add(Measurement::Co2, 700.0);
        assert_eq!(
            w.close(0, WARM, Status::Good).reading(Measurement::Co2),
            Some(700.0)
        );
    }

    #[test]
    fn json_matches_the_contract() {
        let s = Snapshot {
            unix_secs: 1_795_860_900,
            readings: vec![
                (Measurement::Co2, 812.4),
                (Measurement::Pm2_5, 5.44),
                (Measurement::VocIndex, 104.0),
            ],
            status: Status::Moderate,
        };
        assert_eq!(
            s.to_json(),
            r#"{"ts":"2026-11-28T10:15:00Z","co2":812,"pm2_5":5.4,"voc_index":104,"status":"moderate"}"#
        );
    }

    #[test]
    fn iso8601_handles_epoch_and_leap_day() {
        assert_eq!(iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso8601(951_782_400), "2000-02-29T00:00:00Z");
    }
}
