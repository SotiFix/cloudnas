//! Device graph: canonical names, aliases, stable identities and parent links.
//! Pure data, validated on construction.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Identity that survives re-enumeration (WWN, serial or GUID). Never a kernel name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StableId(String);

impl StableId {
    /// Accepts 1..=128 printable ASCII bytes without whitespace.
    pub fn new(value: &str) -> Result<Self, InventoryError> {
        let valid = !value.is_empty()
            && value.len() <= 128
            && value.bytes().all(|byte| byte.is_ascii_graphic());
        if valid {
            Ok(Self(value.to_owned()))
        } else {
            Err(InventoryError::InvalidStableId)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for StableId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    /// Whole physical disk.
    Disk,
    /// Partition of a disk.
    Partition,
    /// MD, device-mapper or LVM device built on other devices.
    Virtual,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// Canonical kernel-style name, for example `sda2`.
    pub name: String,
    pub kind: DeviceKind,
    pub stable_id: Option<StableId>,
    pub size_bytes: u64,
    /// Devices this device is built on: a partition's disk, RAID or LVM members.
    pub parents: Vec<String>,
    pub mounted: bool,
    pub has_signature: bool,
    /// Explicit eligibility for data use. Absence means not eligible.
    pub explicitly_eligible: bool,
    /// False when a probe timed out or was partial. The state is then unknown.
    pub probe_complete: bool,
}

impl Device {
    pub fn new(name: &str, kind: DeviceKind, size_bytes: u64) -> Self {
        Self {
            name: name.to_owned(),
            kind,
            stable_id: None,
            size_bytes,
            parents: Vec::new(),
            mounted: false,
            has_signature: false,
            explicitly_eligible: false,
            probe_complete: true,
        }
    }

    pub fn with_stable_id(mut self, id: StableId) -> Self {
        self.stable_id = Some(id);
        self
    }

    pub fn with_parent(mut self, parent: &str) -> Self {
        self.parents.push(parent.to_owned());
        self
    }

    pub fn mounted(mut self) -> Self {
        self.mounted = true;
        self
    }

    pub fn with_signature(mut self) -> Self {
        self.has_signature = true;
        self
    }

    pub fn explicitly_eligible(mut self) -> Self {
        self.explicitly_eligible = true;
        self
    }

    pub fn probe_incomplete(mut self) -> Self {
        self.probe_complete = false;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InventoryError {
    EmptyName,
    InvalidStableId,
    DuplicateName(String),
    UnknownParent { device: String, parent: String },
    UnknownAliasTarget { alias: String, target: String },
    AliasConflict(String),
    AliasShadowsDevice(String),
    Cycle(String),
    NotFound(String),
    Ambiguous(StableId),
}

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => f.write_str("device name is empty"),
            Self::InvalidStableId => f.write_str("stable identifier is invalid"),
            Self::DuplicateName(name) => write!(f, "duplicate device name {name}"),
            Self::UnknownParent { device, parent } => {
                write!(f, "device {device} depends on unknown device {parent}")
            }
            Self::UnknownAliasTarget { alias, target } => {
                write!(f, "alias {alias} points to unknown device {target}")
            }
            Self::AliasConflict(alias) => write!(f, "alias {alias} points to two devices"),
            Self::AliasShadowsDevice(alias) => write!(f, "alias {alias} shadows a device name"),
            Self::Cycle(name) => write!(f, "device graph has a cycle through {name}"),
            Self::NotFound(path) => write!(f, "no device matches {path}"),
            Self::Ambiguous(id) => write!(f, "stable identifier {id} matches more than one device"),
        }
    }
}

impl std::error::Error for InventoryError {}

/// Validated device graph with alias resolution.
#[derive(Debug, Clone)]
pub struct Inventory {
    devices: BTreeMap<String, Device>,
    aliases: BTreeMap<String, String>,
    by_id: BTreeMap<StableId, Vec<String>>,
}

impl Inventory {
    pub fn new(
        devices: Vec<Device>,
        aliases: Vec<(String, String)>,
    ) -> Result<Self, InventoryError> {
        let mut map = BTreeMap::new();
        for device in devices {
            if device.name.is_empty() {
                return Err(InventoryError::EmptyName);
            }
            let name = device.name.clone();
            if map.insert(name.clone(), device).is_some() {
                return Err(InventoryError::DuplicateName(name));
            }
        }
        for device in map.values() {
            for parent in &device.parents {
                if !map.contains_key(parent) {
                    return Err(InventoryError::UnknownParent {
                        device: device.name.clone(),
                        parent: parent.clone(),
                    });
                }
            }
        }

        let mut graph = Self {
            devices: map,
            aliases: BTreeMap::new(),
            by_id: BTreeMap::new(),
        };

        let names: Vec<String> = graph.devices.keys().cloned().collect();
        for name in &names {
            if graph.ancestors(name).contains(name.as_str()) {
                return Err(InventoryError::Cycle(name.clone()));
            }
        }

        for (alias, target) in aliases {
            if !graph.devices.contains_key(&target) {
                return Err(InventoryError::UnknownAliasTarget { alias, target });
            }
            if alias == target {
                continue;
            }
            if graph.devices.contains_key(&alias) {
                return Err(InventoryError::AliasShadowsDevice(alias));
            }
            let existing = graph.aliases.get(&alias).cloned();
            match existing {
                Some(current) if current != target => {
                    return Err(InventoryError::AliasConflict(alias))
                }
                Some(_) => {}
                None => {
                    graph.aliases.insert(alias, target);
                }
            }
        }

        for device in graph.devices.values() {
            if let Some(id) = &device.stable_id {
                graph
                    .by_id
                    .entry(id.clone())
                    .or_default()
                    .push(device.name.clone());
            }
        }
        Ok(graph)
    }

    /// Resolves an alias or canonical name. Unknown paths fail closed.
    pub fn resolve(&self, path: &str) -> Result<&Device, InventoryError> {
        let name = self.aliases.get(path).map_or(path, String::as_str);
        self.devices
            .get(name)
            .ok_or_else(|| InventoryError::NotFound(path.to_owned()))
    }

    /// Resolves a stable identifier. Two or more matches are ambiguous and never chosen.
    pub fn by_stable_id(&self, id: &StableId) -> Result<&Device, InventoryError> {
        match self.by_id.get(id).map(Vec::as_slice) {
            Some([only]) => self
                .devices
                .get(only)
                .ok_or_else(|| InventoryError::NotFound(id.to_string())),
            Some(_) => Err(InventoryError::Ambiguous(id.clone())),
            None => Err(InventoryError::NotFound(id.to_string())),
        }
    }

    pub fn device(&self, name: &str) -> Option<&Device> {
        self.devices.get(name)
    }

    pub fn devices(&self) -> impl Iterator<Item = &Device> {
        self.devices.values()
    }

    pub fn is_disk(&self, name: &str) -> bool {
        self.device(name)
            .is_some_and(|device| device.kind == DeviceKind::Disk)
    }

    /// True when the device's stable identifier is shared with another device.
    pub fn is_ambiguous(&self, device: &Device) -> bool {
        device
            .stable_id
            .as_ref()
            .and_then(|id| self.by_id.get(id))
            .is_some_and(|names| names.len() > 1)
    }

    /// True when another device is built on this one (partition, member, LV).
    pub fn has_dependents(&self, name: &str) -> bool {
        self.devices
            .values()
            .any(|device| device.parents.iter().any(|parent| parent == name))
    }

    /// Transitive parents of a device, excluding the device itself.
    pub fn ancestors(&self, name: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut stack: Vec<&str> = self
            .devices
            .get(name)
            .map(|device| device.parents.iter().map(String::as_str).collect())
            .unwrap_or_default();
        while let Some(current) = stack.pop() {
            if !seen.insert(current.to_owned()) {
                continue;
            }
            if let Some(device) = self.devices.get(current) {
                stack.extend(device.parents.iter().map(String::as_str));
            }
        }
        seen
    }

    /// Transitive children of a device, excluding the device itself.
    pub fn descendants(&self, name: &str) -> BTreeSet<String> {
        self.devices
            .keys()
            .filter(|candidate| {
                candidate.as_str() != name && self.ancestors(candidate).contains(name)
            })
            .cloned()
            .collect()
    }
}
