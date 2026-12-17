//! mDNS: advertises `<slug>-transfer.local` while receiving.

use std::net::Ipv4Addr;

pub const SERVICE_TYPE: &str = "_transfer._tcp.local.";

pub fn host_label(slug: &str) -> String {
    format!("{slug}-transfer")
}

use mdns_sd::{ServiceDaemon, ServiceInfo};
use std::collections::HashMap;
use std::net::IpAddr;

/// Unregisters and shuts down the daemon when dropped.
pub struct Advertiser {
    daemon: ServiceDaemon,
    fullname: String,
}

impl Drop for Advertiser {
    fn drop(&mut self) {
        if let Ok(rx) = self.daemon.unregister(&self.fullname) {
            let _ = rx.recv_timeout(std::time::Duration::from_millis(500));
        }
        let _ = self.daemon.shutdown();
    }
}

pub fn advertise(slug: &str, ip: Ipv4Addr, port: u16) -> Result<Advertiser, String> {
    let label = host_label(slug);
    let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;
    let info = ServiceInfo::new(
        SERVICE_TYPE,
        &label,
        &format!("{label}.local."),
        IpAddr::V4(ip),
        port,
        None::<HashMap<String, String>>,
    )
    .map_err(|e| e.to_string())?;
    let fullname = info.get_fullname().to_string();
    daemon.register(info).map_err(|e| e.to_string())?;
    Ok(Advertiser { daemon, fullname })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_label_format() {
        assert_eq!(host_label("thinkpad"), "thinkpad-transfer");
    }

    #[test]
    #[ignore = "needs real multicast networking"]
    fn advertise_registers_and_unregisters() {
        let ip = crate::net::lan_ipv4().expect("no LAN ip");
        let adv = advertise("cargotest", ip, 8765).unwrap();
        let browser = mdns_sd::ServiceDaemon::new().unwrap();
        let rx = browser.browse(SERVICE_TYPE).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut found = false;
        while std::time::Instant::now() < deadline {
            if let Ok(mdns_sd::ServiceEvent::ServiceResolved(info)) =
                rx.recv_timeout(std::time::Duration::from_millis(500))
            {
                if info.get_hostname() == "cargotest-transfer.local." {
                    found = true;
                    break;
                }
            }
        }
        drop(adv);
        let _ = browser.shutdown();
        assert!(found);
    }
}
