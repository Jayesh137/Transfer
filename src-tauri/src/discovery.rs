//! mDNS: while receiving, advertises `<slug>-transfer.local` (this laptop) and the
//! shared `transfer.local`, so one iPhone Shortcut reaches whichever laptop is open.
//! If two laptops are open, mDNS conflict resolution renames the later one's alias.

use std::net::Ipv4Addr;

pub const SERVICE_TYPE: &str = "_transfer._tcp.local.";

/// The name every open Transfer laptop answers to: `transfer.local`.
pub const SHARED_HOST: &str = "transfer";

pub fn host_label(slug: &str) -> String {
    format!("{slug}-transfer")
}

/// The address the iPhone Shortcut uses: any open Transfer laptop.
pub fn shared_url(port: u16) -> String {
    format!("http://{SHARED_HOST}.local:{port}")
}

use mdns_sd::{ServiceDaemon, ServiceInfo};
use std::collections::HashMap;
use std::net::IpAddr;

/// Unregisters and shuts down the daemon when dropped.
pub struct Advertiser {
    daemon: ServiceDaemon,
    fullnames: Vec<String>,
    /// Set when another open laptop already owned `transfer.local` and mDNS renamed ours.
    alias_lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Advertiser {
    /// True if we gave up `transfer.local` to another laptop. Re-advertising later
    /// reclaims it once that laptop has closed (or gives it up again if it hasn't).
    pub fn alias_lost(&self) -> bool {
        self.alias_lost.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Drop for Advertiser {
    fn drop(&mut self) {
        for name in &self.fullnames {
            if let Ok(rx) = self.daemon.unregister(name) {
                let _ = rx.recv_timeout(std::time::Duration::from_millis(500));
            }
        }
        let _ = self.daemon.shutdown();
    }
}

pub fn advertise(slug: &str, ip: Ipv4Addr, port: u16) -> Result<Advertiser, String> {
    let label = host_label(slug);
    let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;
    let alias_lost = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if let Ok(events) = daemon.monitor() {
        let flag = alias_lost.clone();
        let shared = format!("{SHARED_HOST}.local.");
        std::thread::spawn(move || {
            // Ends when the daemon shuts down and the channel closes.
            while let Ok(ev) = events.recv() {
                if let mdns_sd::DaemonEvent::NameChange(change) = ev {
                    if change.original == shared {
                        flag.store(true, std::sync::atomic::Ordering::SeqCst);
                    }
                }
            }
        });
    }
    let mut fullnames = Vec::new();
    for (instance, host) in [(label.clone(), label.clone()), (format!("{label}-shared"), SHARED_HOST.to_string())] {
        let info = ServiceInfo::new(
            SERVICE_TYPE,
            &instance,
            &format!("{host}.local."),
            IpAddr::V4(ip),
            port,
            None::<HashMap<String, String>>,
        )
        .map_err(|e| e.to_string())?;
        fullnames.push(info.get_fullname().to_string());
        daemon.register(info).map_err(|e| e.to_string())?;
    }
    Ok(Advertiser { daemon, fullnames, alias_lost })
}

/// Other open Transfer laptops on the network: (address, port), excluding `own_ip`.
/// Blocks for up to `wait`.
pub fn find_peers(own_ip: Option<Ipv4Addr>, wait: std::time::Duration) -> Vec<(Ipv4Addr, u16)> {
    let Ok(daemon) = ServiceDaemon::new() else { return vec![] };
    let Ok(rx) = daemon.browse(SERVICE_TYPE) else { return vec![] };
    let deadline = std::time::Instant::now() + wait;
    let mut found: Vec<(Ipv4Addr, u16)> = Vec::new();
    while let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) {
        if let Ok(mdns_sd::ServiceEvent::ServiceResolved(info)) = rx.recv_timeout(left) {
            for addr in info.get_addresses_v4() {
                let peer = (*addr, info.get_port());
                if Some(*addr) != own_ip && !found.contains(&peer) {
                    found.push(peer);
                }
            }
        }
    }
    let _ = daemon.shutdown();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_label_format() {
        assert_eq!(host_label("thinkpad"), "thinkpad-transfer");
        assert_eq!(shared_url(8765), "http://transfer.local:8765");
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
