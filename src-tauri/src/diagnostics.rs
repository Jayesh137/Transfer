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

/// Name of the inbound firewall rule the installer creates.
pub const FIREWALL_RULE: &str = "Transfer";

/// Parses `netsh advfirewall firewall show rule name=...` output.
pub fn parse_firewall(netsh_output: &str) -> FirewallState {
    let profiles: Vec<String> = netsh_output
        .lines()
        .filter_map(|l| l.trim().strip_prefix("Profiles:"))
        .map(|p| p.trim().to_ascii_lowercase())
        .collect();
    if profiles.is_empty() {
        return FirewallState::Missing;
    }
    let covers_public = profiles.iter().any(|p| p.contains("public") || p == "any");
    let covers_private = profiles.iter().any(|p| p.contains("private") || p == "any");
    match (covers_private, covers_public) {
        (_, true) => FirewallState::AllProfiles,
        (true, false) => FirewallState::PrivateOnly,
        _ => FirewallState::Missing,
    }
}

#[cfg(windows)]
fn run_hidden(program: &str, args: &[&str]) -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Reads the OS facts that `diagnose` needs. Slow-ish on Windows (spawns netsh/powershell).
pub fn collect(port_bound: bool, mdns_ok: bool) -> DiagInputs {
    let lan_ip = crate::net::lan_ipv4();
    #[cfg(windows)]
    let (firewall, network_public) = {
        let rule = format!("name={FIREWALL_RULE}");
        let fw = run_hidden("netsh", &["advfirewall", "firewall", "show", "rule", &rule])
            .map(|o| parse_firewall(&o))
            .unwrap_or(FirewallState::Unknown);
        let public = run_hidden(
            "powershell",
            &["-NoProfile", "-Command", "(Get-NetConnectionProfile | Select-Object -First 1).NetworkCategory"],
        )
        .map(|o| o.trim().eq_ignore_ascii_case("public"));
        (fw, public)
    };
    #[cfg(not(windows))]
    let (firewall, network_public) = (FirewallState::Unknown, None);
    DiagInputs { lan_ip, port_bound, firewall, network_public, mdns_ok }
}

/// Opens an elevated prompt that adds the firewall rule for this executable
/// (Private + Public profiles, local subnet only). Windows only.
pub fn fix_firewall() -> Result<(), String> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let args = format!(
            "advfirewall firewall add rule name=\"{FIREWALL_RULE}\" dir=in action=allow program=\"{}\" enable=yes profile=private,public remoteip=localsubnet",
            exe.display()
        );
        let script = format!(
            "Start-Process netsh -Verb RunAs -WindowStyle Hidden -Wait -ArgumentList '{}'",
            args.replace('\'', "''")
        );
        run_hidden("powershell", &["-NoProfile", "-Command", &script]).ok_or("couldn't start netsh")?;
        Ok(())
    }
    #[cfg(not(windows))]
    Err("Only needed on Windows".into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn parse_firewall_states() {
        assert_eq!(super::parse_firewall("No rules match the specified criteria."), FirewallState::Missing);
        assert_eq!(super::parse_firewall("Rule Name: Transfer\nProfiles:   Private\n"), FirewallState::PrivateOnly);
        assert_eq!(super::parse_firewall("Profiles:   Private,Public\n"), FirewallState::AllProfiles);
        assert_eq!(super::parse_firewall("Profiles:   Domain\n"), FirewallState::Missing);
    }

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
