use anyhow::{Context, Result, anyhow};
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi};

use crate::config;

pub type Wifi = BlockingWifi<EspWifi<'static>>;

pub fn connect(
    modem: Modem<'static>,
    sysloop: EspSystemEventLoop,
    nvs: EspDefaultNvsPartition,
) -> Result<Wifi> {
    let mut wifi = BlockingWifi::wrap(EspWifi::new(modem, sysloop.clone(), Some(nvs))?, sysloop)?;
    let auth_method = if config::WIFI_PASS.is_empty() {
        AuthMethod::None
    } else {
        AuthMethod::WPA2Personal
    };
    wifi.set_configuration(&Configuration::Client(ClientConfiguration {
        ssid: config::WIFI_SSID
            .try_into()
            .map_err(|_| anyhow!("Wi-Fi SSID longer than 32 bytes"))?,
        password: config::WIFI_PASS
            .try_into()
            .map_err(|_| anyhow!("Wi-Fi password longer than 64 bytes"))?,
        auth_method,
        ..Default::default()
    }))?;
    wifi.start()?;
    join(&mut wifi).context("joining Wi-Fi")?;
    Ok(wifi)
}

/// Rejoins after the access point dropped us (F8). Cheap when still connected.
pub fn ensure_connected(wifi: &mut Wifi) {
    if wifi.is_connected().unwrap_or(false) {
        return;
    }
    log::warn!("Wi-Fi lost, rejoining");
    if let Err(e) = join(wifi) {
        log::warn!("Wi-Fi rejoin failed: {e:#}");
    }
}

fn join(wifi: &mut Wifi) -> Result<()> {
    wifi.connect()?;
    wifi.wait_netif_up()?;
    let ip = wifi.wifi().sta_netif().get_ip_info()?;
    log::info!("Wi-Fi up, IP {}", ip.ip);
    Ok(())
}
