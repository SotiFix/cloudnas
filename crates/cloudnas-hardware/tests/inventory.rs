use cloudnas_hardware::{collect, parse_cpuinfo, parse_meminfo, ProbeError, Reading, Source};
use cloudnas_protocol::DeviceRole;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Default)]
struct Fixture {
    files: BTreeMap<String, String>,
    directories: BTreeMap<String, Vec<String>>,
}

impl Fixture {
    fn file(&mut self, path: &str, value: &str) {
        self.files.insert(path.to_owned(), value.to_owned());
    }

    fn dir(&mut self, path: &str, values: &[&str]) {
        self.directories.insert(
            path.to_owned(),
            values.iter().map(|value| (*value).to_owned()).collect(),
        );
    }
}

impl Source for Fixture {
    fn text(&self, path: &Path) -> Reading<String> {
        self.files
            .get(path.to_str().ok_or(ProbeError::InvalidData)?)
            .cloned()
            .ok_or(ProbeError::Missing)
    }

    fn entries(&self, path: &Path) -> Reading<Vec<String>> {
        self.directories
            .get(path.to_str().ok_or(ProbeError::InvalidData)?)
            .cloned()
            .ok_or(ProbeError::Missing)
    }
}

#[test]
fn cpu_count_and_model() -> Result<(), ProbeError> {
    let cpu = parse_cpuinfo("processor : 0\nmodel name : Test CPU\n\nprocessor : 1\n")?;
    assert_eq!(cpu.logical_processors, 2);
    assert_eq!(cpu.model.as_deref(), Some("Test CPU"));
    assert_eq!(
        parse_cpuinfo("model name : CPU"),
        Err(ProbeError::InvalidData)
    );
    Ok(())
}

#[test]
fn memory_units_and_missing_available() -> Result<(), ProbeError> {
    let memory = parse_meminfo("MemTotal: 4096 kB\nMemAvailable: 1024 kB\n")?;
    assert_eq!(memory.total_bytes, 4 * 1024 * 1024);
    assert_eq!(memory.available_bytes, Ok(1024 * 1024));
    let partial = parse_meminfo("MemTotal: 4096 kB\n")?;
    assert_eq!(partial.available_bytes, Err(ProbeError::Missing));
    Ok(())
}

#[test]
fn invalid_and_overflow_memory() -> Result<(), ProbeError> {
    assert_eq!(
        parse_meminfo("MemTotal: 18446744073709551615 kB"),
        Err(ProbeError::LimitExceeded)
    );
    assert_eq!(
        parse_meminfo("MemTotal: 12 MB"),
        Err(ProbeError::InvalidData)
    );
    let memory = parse_meminfo("MemTotal: 100 kB\nMemAvailable: 101 kB")?;
    assert_eq!(memory.available_bytes, Err(ProbeError::InvalidData));
    Ok(())
}

#[test]
fn collects_partial_read_only_inventory() -> Result<(), ProbeError> {
    let mut fixture = Fixture::default();
    fixture.file("/proc/sys/kernel/hostname", "nas-test\n");
    fixture.file("/proc/cpuinfo", "processor: 0\nmodel name: Test CPU");
    fixture.file("/proc/meminfo", "MemTotal: 8192 kB");
    fixture.dir("/sys/class/net", &["eth0"]);
    fixture.file("/sys/class/net/eth0/operstate", "up");
    fixture.file("/sys/class/net/eth0/mtu", "1500");
    fixture.dir("/sys/class/block", &["sdb", "sda1", "sda"]);
    fixture.file("/sys/class/block/sda/size", "2048");
    fixture.file("/sys/class/block/sda/queue/logical_block_size", "4096");
    fixture.file("/sys/class/block/sda/ro", "0");
    fixture.file("/sys/class/block/sda1/partition", "1");
    fixture.file("/sys/class/block/sdb/size", "18446744073709551615");
    let inventory = collect(&fixture);
    assert_eq!(inventory.hostname.as_deref(), Ok("nas-test"));
    assert_eq!(inventory.kernel_release, Err(ProbeError::Missing));
    let nic = inventory.interfaces?;
    assert_eq!(nic[0].mtu, Ok(1500));
    assert_eq!(nic[0].mac, Err(ProbeError::Missing));
    let disks = inventory.block_devices?;
    assert_eq!(disks[0].name, "sda");
    assert_eq!(disks[0].size_bytes, Ok(1024 * 1024));
    assert_eq!(disks[0].logical_sector_bytes, Ok(4096));
    assert_eq!(disks[0].partition, Err(ProbeError::Missing));
    assert_eq!(disks[1].partition, Ok(true));
    assert_eq!(disks[2].size_bytes, Err(ProbeError::LimitExceeded));
    assert!(disks.iter().all(|disk| disk.role == DeviceRole::Unknown));
    Ok(())
}

#[test]
fn rejects_unsafe_directory_entries() {
    let mut fixture = Fixture::default();
    fixture.dir("/sys/class/block", &["../sda"]);
    assert_eq!(
        collect(&fixture).block_devices,
        Err(ProbeError::InvalidData)
    );
}

#[test]
fn rejects_control_characters_in_display_data() {
    let mut fixture = Fixture::default();
    fixture.file("/proc/sys/kernel/hostname", "bad\x1b[31m");
    assert_eq!(collect(&fixture).hostname, Err(ProbeError::InvalidData));
}

#[test]
fn missing_sections_are_not_empty_success() {
    let inventory = collect(&Fixture::default());
    assert_eq!(inventory.cpu, Err(ProbeError::Missing));
    assert_eq!(inventory.memory, Err(ProbeError::Missing));
    assert_eq!(inventory.interfaces, Err(ProbeError::Missing));
    assert_eq!(inventory.block_devices, Err(ProbeError::Missing));
}

#[test]
fn identity_hints_are_optional_and_never_grant_storage_access() -> Result<(), ProbeError> {
    let mut fixture = Fixture::default();
    fixture.dir("/sys/class/block", &["nvme0n1", "sda", "sdb"]);
    fixture.file("/sys/class/block/nvme0n1/wwid", "eui.0011223344556677\n");
    fixture.file("/sys/class/block/nvme0n1/device/wwid", "controller");
    fixture.file("/sys/class/block/nvme0n1/device/serial", "  NVME 123  \n");
    for disk in ["sda", "sdb"] {
        fixture.file(&format!("/sys/class/block/{disk}/device/wwid"), "naa.1234");
    }

    let disks = collect(&fixture).block_devices?;
    assert_eq!(disks[0].wwid.as_deref(), Ok("eui.0011223344556677"));
    assert_eq!(disks[0].serial.as_deref(), Ok("NVME 123"));
    assert_eq!(disks[1].wwid.as_deref(), Ok("naa.1234"));
    assert_eq!(disks[1].wwid, disks[2].wwid);
    assert_eq!(disks[1].serial, Err(ProbeError::Missing));
    assert!(disks.iter().all(|disk| disk.role == DeviceRole::Unknown));
    Ok(())
}

#[test]
fn invalid_namespace_id_does_not_fall_back_to_controller() -> Result<(), ProbeError> {
    let mut fixture = Fixture::default();
    fixture.dir("/sys/class/block", &["nvme0n1"]);
    fixture.file("/sys/class/block/nvme0n1/wwid", "bad\nwwid");
    fixture.file("/sys/class/block/nvme0n1/device/wwid", "other");
    fixture.file("/sys/class/block/nvme0n1/device/serial", &"x".repeat(257));
    let disks = collect(&fixture).block_devices?;
    assert_eq!(disks[0].wwid, Err(ProbeError::InvalidData));
    assert_eq!(disks[0].serial, Err(ProbeError::LimitExceeded));
    Ok(())
}

#[test]
fn cpu_model_skips_invalid_values_and_keeps_first_valid_model() -> Result<(), ProbeError> {
    let cpu = parse_cpuinfo(
        "processor: 0\nmodel name: \nmodel name: bad\x1b[0m\nmodel name: first\nmodel name: second",
    )?;
    assert_eq!(cpu.model.as_deref(), Some("first"));
    Ok(())
}
