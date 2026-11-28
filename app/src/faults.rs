use std::collections::HashMap;
use std::fmt::Display;

/// Logs a fault when it appears, changes or clears, not on every tick: a
/// missing sensor would otherwise fill the log every 5 s.
#[derive(Default)]
pub(crate) struct FaultLog {
    last: HashMap<&'static str, String>,
}

impl FaultLog {
    pub(crate) fn record<T, E: Display>(
        &mut self,
        source: &'static str,
        result: Result<T, E>,
    ) -> Option<T> {
        match result {
            Ok(value) => {
                if self.last.remove(source).is_some() {
                    log::info!("{source}: recovered");
                }
                Some(value)
            }
            Err(e) => {
                let reason = e.to_string();
                if self.last.get(source) != Some(&reason) {
                    log::warn!("{source}: {reason}");
                    self.last.insert(source, reason);
                }
                None
            }
        }
    }
}
