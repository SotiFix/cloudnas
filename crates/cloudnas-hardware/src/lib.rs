//! Read-only Linux inventory. No hardware authorization or mutation.
use cloudnas_protocol::DeviceRole;
use std::io;
use std::path::Path;

const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;
const MAX_ENTRIES: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeError {
    Missing,
    PermissionDenied,
    InvalidData,
    LimitExceeded,
    Timeout,
    CommandFailed,
    Io,
}

impl From<io::Error> for ProbeError {
    fn from(value: io::Error) -> Self {
        match value.kind() {
            io::ErrorKind::NotFound => Self::Missing,
            io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            io::ErrorKind::InvalidData => Self::InvalidData,
            _ => Self::Io,
        }
    }
}

impl std::fmt::Display for ProbeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Missing => "unavailable",
            Self::PermissionDenied => "permission denied",
            Self::InvalidData => "invalid data",
            Self::LimitExceeded => "probe limit exceeded",
            Self::Timeout => "probe timed out",
            Self::CommandFailed => "probe command failed",
            Self::Io => "I/O error",
        })
    }
}

impl std::error::Error for ProbeError {}

pub type Reading<T> = Result<T, ProbeError>;

/// Read-only boundary. Production callers use LinuxSource; tests use fixtures.
pub trait Source {
    fn text(&self, path: &Path) -> Reading<String>;
    fn entries(&self, path: &Path) -> Reading<Vec<String>>;
}

pub struct LinuxSource;

impl Source for LinuxSource {
    fn text(&self, path: &Path) -> Reading<String> {
        use std::io::Read;
        let file = std::fs::File::open(path)?;
        let mut bytes = Vec::new();
        file.take((MAX_TEXT_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_TEXT_BYTES {
            return Err(ProbeError::LimitExceeded);
        }
        String::from_utf8(bytes).map_err(|_| ProbeError::InvalidData)
    }

    fn entries(&self, path: &Path) -> Reading<Vec<String>> {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(path)? {
            if names.len() >= MAX_ENTRIES {
                return Err(ProbeError::LimitExceeded);
            }
            let name = entry?
                .file_name()
                .into_string()
                .map_err(|_| ProbeError::InvalidData)?;
            if !valid_name(&name) {
                return Err(ProbeError::InvalidData);
            }
            names.push(name);
        }
        names.sort_unstable();
        Ok(names)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct CpuInfo {
    pub model: Option<String>,
    pub logical_processors: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub available_bytes: Reading<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct NetworkInterface {
    pub name: String,
    pub state: Reading<String>,
    pub mtu: Reading<u32>,
    pub mac: Reading<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BlockDevice {
    /// Kernel name is display-only, not a stable disk identity.
    pub name: String,
    pub size_bytes: Reading<u64>,
    pub logical_sector_bytes: Reading<u32>,
    pub read_only: Reading<bool>,
    pub removable: Reading<bool>,
    pub model: Reading<String>,
    /// Identification hints only. Bridges can omit or duplicate both fields.
    pub wwid: Reading<String>,
    pub serial: Reading<String>,
    pub partition: Reading<bool>,
    /// Never Available at this stage. SAFE-01 owns authorization.
    pub role: DeviceRole,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Inventory {
    pub hostname: Reading<String>,
    pub kernel_release: Reading<String>,
    pub cpu: Reading<CpuInfo>,
    pub memory: Reading<MemoryInfo>,
    pub system_vendor: Reading<String>,
    pub product_model: Reading<String>,
    pub interfaces: Reading<Vec<NetworkInterface>>,
    pub block_devices: Reading<Vec<BlockDevice>>,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name.len() <= 255
        && !name.contains('/')
        && !name.chars().any(char::is_control)
}

fn text(source: &impl Source, path: &Path) -> Reading<String> {
    let value = source.text(path)?;
    let value = value.trim();
    if value.is_empty() || value.chars().any(char::is_control) {
        return Err(ProbeError::InvalidData);
    }
    Ok(value.to_owned())
}

fn identifier(source: &impl Source, path: &Path) -> Reading<String> {
    let value = text(source, path)?;
    if value.len() > 256 {
        return Err(ProbeError::LimitExceeded);
    }
    Ok(value)
}

fn number<T: std::str::FromStr>(source: &impl Source, path: &Path) -> Reading<T> {
    text(source, path)?
        .parse()
        .map_err(|_| ProbeError::InvalidData)
}

fn boolean(source: &impl Source, path: &Path) -> Reading<bool> {
    match number::<u8>(source, path)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(ProbeError::InvalidData),
    }
}

fn names(source: &impl Source, path: &Path) -> Reading<Vec<String>> {
    let mut entries = source.entries(path)?;
    if entries.len() > MAX_ENTRIES {
        return Err(ProbeError::LimitExceeded);
    }
    if !entries.iter().all(|name| valid_name(name)) {
        return Err(ProbeError::InvalidData);
    }
    entries.sort_unstable();
    entries.dedup();
    Ok(entries)
}

pub fn parse_cpuinfo(input: &str) -> Reading<CpuInfo> {
    let mut processors = 0u32;
    let mut model = None;
    for (key, value) in input.lines().filter_map(|line| line.split_once(':')) {
        let value = value.trim();
        match key.trim() {
            "processor" => {
                value.parse::<u32>().map_err(|_| ProbeError::InvalidData)?;
                processors = processors.checked_add(1).ok_or(ProbeError::LimitExceeded)?;
            }
            "model name"
                if model.is_none() && !value.is_empty() && !value.chars().any(char::is_control) =>
            {
                model = Some(value.to_owned());
            }
            _ => {}
        }
    }
    if processors == 0 {
        return Err(ProbeError::InvalidData);
    }
    Ok(CpuInfo {
        model,
        logical_processors: processors,
    })
}

fn kib_field(input: &str, name: &str) -> Reading<u64> {
    let line = input
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| *key == name)
        .ok_or(ProbeError::Missing)?;
    let mut fields = line.1.split_whitespace();
    let value: u64 = fields
        .next()
        .ok_or(ProbeError::InvalidData)?
        .parse()
        .map_err(|_| ProbeError::InvalidData)?;
    if fields.next() != Some("kB") || fields.next().is_some() {
        return Err(ProbeError::InvalidData);
    }
    value.checked_mul(1024).ok_or(ProbeError::LimitExceeded)
}

pub fn parse_meminfo(input: &str) -> Reading<MemoryInfo> {
    let total_bytes = kib_field(input, "MemTotal")?;
    if total_bytes == 0 {
        return Err(ProbeError::InvalidData);
    }
    let available_bytes = kib_field(input, "MemAvailable").and_then(|available| {
        if available <= total_bytes {
            Ok(available)
        } else {
            Err(ProbeError::InvalidData)
        }
    });
    Ok(MemoryInfo {
        total_bytes,
        available_bytes,
    })
}

fn interfaces(source: &impl Source) -> Reading<Vec<NetworkInterface>> {
    let root = Path::new("/sys/class/net");
    Ok(names(source, root)?
        .into_iter()
        .map(|name| {
            let path = root.join(&name);
            NetworkInterface {
                name,
                state: text(source, &path.join("operstate")),
                mtu: number(source, &path.join("mtu")),
                mac: text(source, &path.join("address")),
            }
        })
        .collect())
}

fn block_devices(source: &impl Source) -> Reading<Vec<BlockDevice>> {
    let root = Path::new("/sys/class/block");
    Ok(names(source, root)?
        .into_iter()
        .map(|name| {
            let path = root.join(&name);
            // Linux sysfs reports size in 512-byte sectors, even on 4Kn disks.
            let size_bytes = number::<u64>(source, &path.join("size"))
                .and_then(|size| size.checked_mul(512).ok_or(ProbeError::LimitExceeded));
            let partition = match number::<u32>(source, &path.join("partition")) {
                Ok(value) if value > 0 => Ok(true),
                Ok(_) => Err(ProbeError::InvalidData),
                // Missing attribute means nonpartition OR device disappeared.
                // Keep unknown rather than using this as proof of a whole disk.
                Err(error) => Err(error),
            };
            BlockDevice {
                name,
                size_bytes,
                logical_sector_bytes: number(source, &path.join("queue/logical_block_size")),
                read_only: boolean(source, &path.join("ro")),
                removable: boolean(source, &path.join("removable")),
                model: text(source, &path.join("device/model")),
                // NVMe exposes namespace WWIDs directly, SCSI on the device.
                wwid: match identifier(source, &path.join("wwid")) {
                    Err(ProbeError::Missing) => identifier(source, &path.join("device/wwid")),
                    result => result,
                },
                serial: identifier(source, &path.join("device/serial")),
                partition,
                role: DeviceRole::Unknown,
            }
        })
        .collect())
}

/// Section failures remain explicit; no fabricated defaults or role inference.
pub fn collect(source: &impl Source) -> Inventory {
    Inventory {
        hostname: text(source, Path::new("/proc/sys/kernel/hostname")),
        kernel_release: text(source, Path::new("/proc/sys/kernel/osrelease")),
        cpu: source
            .text(Path::new("/proc/cpuinfo"))
            .and_then(|value| parse_cpuinfo(&value)),
        memory: source
            .text(Path::new("/proc/meminfo"))
            .and_then(|value| parse_meminfo(&value)),
        system_vendor: text(source, Path::new("/sys/class/dmi/id/sys_vendor")),
        product_model: text(source, Path::new("/sys/class/dmi/id/product_name")),
        interfaces: interfaces(source),
        block_devices: block_devices(source),
    }
}
