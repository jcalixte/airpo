use esp_idf_svc::ota::{EspOta, SlotState};

/// Cancels the pending rollback of a freshly installed OTA image. Call once
/// the Monitor has proven it can publish (Wi-Fi + broker up).
pub fn mark_running_firmware_valid() {
    let mut ota = match EspOta::new() {
        Ok(ota) => ota,
        Err(e) => {
            log::warn!("OTA: cannot open the OTA subsystem ({e})");
            return;
        }
    };
    match ota.get_running_slot().map(|slot| slot.state) {
        Ok(SlotState::Unverified) => match ota.mark_running_slot_valid() {
            Ok(()) => log::info!("OTA: running slot confirmed, rollback cancelled"),
            Err(e) => log::warn!("OTA: could not confirm running slot ({e}); it may roll back"),
        },
        Ok(_) => {}
        Err(e) => log::warn!("OTA: cannot read running slot state ({e})"),
    }
}
