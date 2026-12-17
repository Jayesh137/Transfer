//! Network self-check: turns OS facts into fix-it problems for the UI.

use serde::Serialize;
use std::net::Ipv4Addr;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FirewallState {
    /// Not Windows, or couldn't tell.
    Unknown,
    Missing,
    PrivateOnly,
    AllProfiles,
}

#[derive(Clone, Debug)]
pub struct DiagInputs {
    pub lan_ip: Option<Ipv4Addr>,
    pub port_bound: bool,
    pub firewall: FirewallState,
    /// Windows network category; None when unknown or not Windows.
    pub network_public: Option<bool>,
    pub mdns_ok: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    NoNetwork,
    PortInUse,
    FirewallRuleMissing,
    PublicNetwork,
    MdnsFailed,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Diagnosis {
    pub ok: bool,
    pub problems: Vec<Problem>,
}

pub fn diagnose(inputs: &DiagInputs) -> Diagnosis {
    let mut problems = Vec::new();
    if inputs.lan_ip.is_none() {
        problems.push(Problem::NoNetwork);
    }
    if !inputs.port_bound {
        problems.push(Problem::PortInUse);
    }
    match inputs.firewall {
        FirewallState::Missing => problems.push(Problem::FirewallRuleMissing),
        FirewallState::PrivateOnly if inputs.network_public == Some(true) => {
            problems.push(Problem::PublicNetwork)
        }
        _ => {}
    }
    // Without a network, an mDNS failure is a symptom, not a separate problem.
    if !inputs.mdns_ok && inputs.lan_ip.is_some() {
        problems.push(Problem::MdnsFailed);
    }
    Diagnosis { ok: problems.is_empty(), problems }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> DiagInputs {
        DiagInputs {
            lan_ip: Some(Ipv4Addr::new(192, 168, 1, 2)),
            port_bound: true,
            firewall: FirewallState::AllProfiles,
            network_public: Some(true),
            mdns_ok: true,
        }
    }

    #[test]
    fn all_good() {
        assert_eq!(diagnose(&good()), Diagnosis { ok: true, problems: vec![] });
    }

    #[test]
    fn unknown_firewall_is_not_a_problem() {
        let i = DiagInputs { firewall: FirewallState::Unknown, network_public: None, ..good() };
        assert!(diagnose(&i).ok);
    }

    #[test]
    fn each_problem_from_its_input() {
        let cases = [
            (DiagInputs { lan_ip: None, ..good() }, Problem::NoNetwork),
            (DiagInputs { port_bound: false, ..good() }, Problem::PortInUse),
            (DiagInputs { firewall: FirewallState::Missing, ..good() }, Problem::FirewallRuleMissing),
            (DiagInputs { firewall: FirewallState::PrivateOnly, network_public: Some(true), ..good() }, Problem::PublicNetwork),
            (DiagInputs { mdns_ok: false, ..good() }, Problem::MdnsFailed),
        ];
        for (input, expected) in cases {
            let d = diagnose(&input);
            assert!(!d.ok);
            assert_eq!(d.problems, vec![expected]);
        }
    }

    #[test]
    fn private_only_rule_on_private_network_is_fine() {
        let i = DiagInputs { firewall: FirewallState::PrivateOnly, network_public: Some(false), ..good() };
        assert!(diagnose(&i).ok);
    }

    #[test]
    fn no_network_hides_mdns_noise() {
        let i = DiagInputs { lan_ip: None, mdns_ok: false, ..good() };
        assert_eq!(diagnose(&i).problems, vec![Problem::NoNetwork]);
    }
}
