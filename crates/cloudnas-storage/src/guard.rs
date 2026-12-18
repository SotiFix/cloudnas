//! System-device guard. Every destructive path must pass through this module.
//! Protection wins over explicit eligibility, and unknown input fails closed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::graph::{Device, DeviceKind, Inventory, InventoryError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protection {
    /// Device named explicitly as a system device (root, boot, ESP, OSDATA, installer source).
    SystemRoot,
    /// Physical disk carrying a system device. The whole disk is reserved, whatever its free space.
    SystemDisk,
    /// Any other device layered on or sharing a system disk.
    SystemDependent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardError {
    /// No system device was supplied. The guard refuses to protect nothing.
    NoSystemRoots,
    Inventory(InventoryError),
}

impl fmt::Display for GuardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSystemRoots => f.write_str("no system devices supplied; refusing to evaluate"),
            Self::Inventory(error) => write!(f, "system device cannot be resolved: {error}"),
        }
    }
}

impl std::error::Error for GuardError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ineligible {
    Protected(Protection),
    ProbeIncomplete,
    Ambiguous,
    NoStableId,
    NotDisk,
    Mounted,
    HasDependents,
    HasSignature,
    Empty,
    NotExplicitlyEligible,
}

impl fmt::Display for Ineligible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Protected(protection) => write!(f, "protected system device ({protection:?})"),
            Self::ProbeIncomplete => f.write_str("device probe is incomplete"),
            Self::Ambiguous => f.write_str("stable identifier is ambiguous"),
            Self::NoStableId => f.write_str("device has no stable identifier"),
            Self::NotDisk => f.write_str("only whole disks can be selected"),
            Self::Mounted => f.write_str("device is mounted"),
            Self::HasDependents => f.write_str("device has partitions or dependent devices"),
            Self::HasSignature => f.write_str("device carries a filesystem or RAID signature"),
            Self::Empty => f.write_str("device reports zero capacity"),
            Self::NotExplicitlyEligible => f.write_str("device is not explicitly eligible"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Denied {
    Resolve(InventoryError),
    Ineligible(Ineligible),
}

impl fmt::Display for Denied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Resolve(error) => write!(f, "target denied: {error}"),
            Self::Ineligible(reason) => write!(f, "target denied: {reason}"),
        }
    }
}

impl std::error::Error for Denied {}

/// Protection state computed from the supplied system devices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardReport {
    protected: BTreeMap<String, Protection>,
}

impl GuardReport {
    /// Protects each system device, its ancestors and descendants, and every
    /// physical disk that carries any of them, with all partitions on those disks.
    pub fn evaluate(inventory: &Inventory, system_roots: &[&str]) -> Result<Self, GuardError> {
        if system_roots.is_empty() {
            return Err(GuardError::NoSystemRoots);
        }
        let mut roots: Vec<String> = Vec::with_capacity(system_roots.len());
        for path in system_roots {
            let device = inventory.resolve(path).map_err(GuardError::Inventory)?;
            roots.push(device.name.clone());
        }

        let mut system: BTreeSet<String> = BTreeSet::new();
        for root in &roots {
            system.insert(root.clone());
            system.extend(inventory.ancestors(root));
            system.extend(inventory.descendants(root));
        }

        let disks: BTreeSet<String> = system
            .iter()
            .filter(|name| inventory.is_disk(name))
            .cloned()
            .collect();
        for disk in &disks {
            system.extend(inventory.descendants(disk));
        }

        let protected = system
            .into_iter()
            .map(|name| {
                let protection = if roots.contains(&name) {
                    Protection::SystemRoot
                } else if disks.contains(&name) {
                    Protection::SystemDisk
                } else {
                    Protection::SystemDependent
                };
                (name, protection)
            })
            .collect();
        Ok(Self { protected })
    }

    pub fn protection(&self, name: &str) -> Option<Protection> {
        self.protected.get(name).copied()
    }
}

/// Eligibility for data use. Protection is checked first and always wins.
pub fn check_eligible(
    inventory: &Inventory,
    report: &GuardReport,
    device: &Device,
) -> Result<(), Ineligible> {
    if let Some(protection) = report.protection(&device.name) {
        return Err(Ineligible::Protected(protection));
    }
    if !device.probe_complete {
        return Err(Ineligible::ProbeIncomplete);
    }
    if inventory.is_ambiguous(device) {
        return Err(Ineligible::Ambiguous);
    }
    if device.stable_id.is_none() {
        return Err(Ineligible::NoStableId);
    }
    if device.kind != DeviceKind::Disk {
        return Err(Ineligible::NotDisk);
    }
    if device.mounted {
        return Err(Ineligible::Mounted);
    }
    if inventory.has_dependents(&device.name) {
        return Err(Ineligible::HasDependents);
    }
    if device.has_signature {
        return Err(Ineligible::HasSignature);
    }
    if device.size_bytes == 0 {
        return Err(Ineligible::Empty);
    }
    if !device.explicitly_eligible {
        return Err(Ineligible::NotExplicitlyEligible);
    }
    Ok(())
}

/// Single authorization point for destructive targets (format, wipe, RAID, LVM,
/// partition, cache, spare, encryption). Ambiguity and unknown state are denied.
pub fn authorize_destructive<'a>(
    inventory: &'a Inventory,
    report: &GuardReport,
    target: &str,
) -> Result<&'a Device, Denied> {
    let device = inventory.resolve(target).map_err(Denied::Resolve)?;
    if let Some(protection) = report.protection(&device.name) {
        return Err(Denied::Ineligible(Ineligible::Protected(protection)));
    }
    if !device.probe_complete {
        return Err(Denied::Ineligible(Ineligible::ProbeIncomplete));
    }
    if inventory.is_ambiguous(device) {
        return Err(Denied::Ineligible(Ineligible::Ambiguous));
    }
    if device.mounted {
        return Err(Denied::Ineligible(Ineligible::Mounted));
    }
    Ok(device)
}
