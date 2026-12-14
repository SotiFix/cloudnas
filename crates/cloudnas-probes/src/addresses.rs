use crate::command::{ProbeCommand, Runner};
use crate::{ProbeError, Reading};
use serde::Deserialize;
use std::collections::HashSet;
use std::net::IpAddr;

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct InterfaceAddresses {
    pub ifindex: u32,
    #[serde(rename = "ifname")]
    pub name: String,
    #[serde(rename = "addr_info")]
    pub addresses: Vec<IpPrefix>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct IpPrefix {
    family: String,
    #[serde(rename = "local")]
    pub address: IpAddr,
    #[serde(rename = "prefixlen")]
    pub prefix: u8,
}

/// A point-in-time list from the caller's network namespace, including loopback
/// and tentative addresses. This does not establish management reachability.
pub fn addresses(runner: &impl Runner) -> Reading<Vec<InterfaceAddresses>> {
    let output = runner.run(ProbeCommand::Addresses)?;
    if output.status != 0 {
        return Err(ProbeError::CommandFailed);
    }
    let interfaces: Vec<InterfaceAddresses> =
        serde_json::from_slice(&output.stdout).map_err(|_| ProbeError::InvalidData)?;
    // Even an isolated Linux network namespace has a loopback interface.
    // A real link with no configured addresses still has an empty addr_info.
    if interfaces.is_empty() {
        return Err(ProbeError::Missing);
    }
    let mut indices = HashSet::new();
    let mut names = HashSet::new();
    for interface in &interfaces {
        let name = &interface.name;
        if interface.ifindex == 0
            || !indices.insert(interface.ifindex)
            || !names.insert(name)
            || name.is_empty()
            || name.len() > 15
            || matches!(name.as_str(), "." | "..")
            || name.contains(['/', ':'])
            || !name.bytes().all(|b| b.is_ascii_graphic())
        {
            return Err(ProbeError::InvalidData);
        }
        for addr in &interface.addresses {
            let valid = match addr.address {
                IpAddr::V4(_) => addr.family == "inet" && addr.prefix <= 32,
                IpAddr::V6(_) => addr.family == "inet6" && addr.prefix <= 128,
            };
            if !valid {
                return Err(ProbeError::InvalidData);
            }
        }
    }
    Ok(interfaces)
}
