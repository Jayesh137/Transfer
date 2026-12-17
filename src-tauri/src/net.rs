//! Picks the laptop's real LAN IPv4 address, skipping virtual adapters.

use std::net::{IpAddr, Ipv4Addr};

const VIRTUAL_HINTS: &[&str] = &[
    "vethernet", "virtualbox", "vmware", "wsl", "hyper-v", "utun", "docker", "br-", "tailscale",
    "zerotier", "vboxnet", "vmnet", "loopback",
];

fn is_virtual(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    VIRTUAL_HINTS.iter().any(|h| n.contains(h))
}

/// Lower is better: 192.168/16, then 10/8, then 172.16/12, then anything else routable.
fn range_rank(ip: Ipv4Addr) -> u8 {
    match ip.octets() {
        [192, 168, ..] => 0,
        [10, ..] => 1,
        [172, b, ..] if (16..=31).contains(&b) => 2,
        _ => 3,
    }
}

/// Chooses the address the phone should use: physical before virtual, then by private range.
pub fn pick_lan_ip(candidates: &[(String, IpAddr)]) -> Option<Ipv4Addr> {
    candidates
        .iter()
        .filter_map(|(name, ip)| match ip {
            IpAddr::V4(v4)
                if !v4.is_loopback() && !v4.is_link_local() && !v4.is_unspecified() =>
            {
                Some((is_virtual(name), range_rank(*v4), *v4))
            }
            _ => None,
        })
        .min_by_key(|(virt, rank, _)| (*virt, *rank))
        .map(|(_, _, ip)| ip)
}

pub fn lan_ipv4() -> Option<Ipv4Addr> {
    let ifaces = if_addrs::get_if_addrs().ok()?;
    let candidates: Vec<(String, IpAddr)> = ifaces.into_iter().map(|i| (i.name.clone(), i.ip())).collect();
    pick_lan_ip(&candidates)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(name: &str, ip: &str) -> (String, IpAddr) {
        (name.to_string(), ip.parse().unwrap())
    }

    #[test]
    fn pick_prefers_private_physical() {
        let cands = [
            c("vEthernet (WSL)", "172.25.0.1"),
            c("Wi-Fi", "192.168.1.23"),
            c("Loopback Pseudo-Interface 1", "127.0.0.1"),
        ];
        assert_eq!(pick_lan_ip(&cands), Some(Ipv4Addr::new(192, 168, 1, 23)));
    }

    #[test]
    fn pick_skips_virtual_names() {
        for virt in [
            "vEthernet (Default Switch)", "VirtualBox Host-Only", "VMware Network Adapter VMnet8",
            "WSL", "Hyper-V Virtual", "utun3", "docker0", "br-1a2b", "Tailscale",
        ] {
            let cands = [c(virt, "192.168.56.1"), c("Ethernet", "10.0.0.5")];
            assert_eq!(pick_lan_ip(&cands), Some(Ipv4Addr::new(10, 0, 0, 5)), "{virt}");
        }
    }

    #[test]
    fn pick_falls_back_to_virtual_if_only_option() {
        let cands = [c("vEthernet (WSL)", "172.25.0.1")];
        assert_eq!(pick_lan_ip(&cands), Some(Ipv4Addr::new(172, 25, 0, 1)));
    }

    #[test]
    fn pick_skips_link_local_loopback_and_ipv6() {
        let cands = [c("Wi-Fi", "169.254.10.10"), c("lo", "127.0.0.1"), c("Wi-Fi", "fe80::1")];
        assert_eq!(pick_lan_ip(&cands), None);
    }

    #[test]
    fn pick_order_192_then_10_then_172() {
        let cands = [c("en1", "172.16.0.9"), c("en2", "10.1.1.1"), c("en0", "192.168.0.4")];
        assert_eq!(pick_lan_ip(&cands), Some(Ipv4Addr::new(192, 168, 0, 4)));
        let cands = [c("en1", "172.16.0.9"), c("en2", "10.1.1.1")];
        assert_eq!(pick_lan_ip(&cands), Some(Ipv4Addr::new(10, 1, 1, 1)));
    }

    #[test]
    fn pick_accepts_cgnat_hotspot_range_last() {
        // Some hotspots hand out non-RFC1918 addresses; still better than nothing.
        let cands = [c("Wi-Fi", "100.64.3.2")];
        assert_eq!(pick_lan_ip(&cands), Some(Ipv4Addr::new(100, 64, 3, 2)));
    }
}
