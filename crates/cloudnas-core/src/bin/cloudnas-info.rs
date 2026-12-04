//! Read-only inventory for the CloudNAS live console.
use std::{fs, io, path::Path};

fn field<'a>(contents: &'a str, key: &str) -> Option<&'a str> {
    contents
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find_map(|(name, value)| (name.trim() == key).then_some(value.trim()))
}

fn inventory(class: &str) -> io::Result<Vec<String>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(Path::new("/sys/class").join(class))? {
        let item = item?;
        let name = item.file_name().to_string_lossy().into_owned();
        let property = if class == "block" {
            "size"
        } else {
            "operstate"
        };
        let value = fs::read_to_string(item.path().join(property))?;
        entries.push(format!("{name}={}", value.trim()));
    }
    entries.sort();
    Ok(entries)
}

fn main() -> io::Result<()> {
    let cpu = fs::read_to_string("/proc/cpuinfo")?;
    let mem = fs::read_to_string("/proc/meminfo")?;
    let mounts = fs::read_to_string("/proc/mounts")?;
    let overlay = mounts
        .lines()
        .any(|line| line.split_whitespace().skip(1).take(2).eq(["/", "overlay"]));
    let squashfs = mounts
        .lines()
        .any(|line| line.split_whitespace().nth(2) == Some("squashfs"));
    println!("CloudNAS {}", cloudnas_core::VERSION);
    println!(
        "Kernel: {}",
        fs::read_to_string("/proc/sys/kernel/osrelease")?.trim()
    );
    println!("Architecture: {}", std::env::consts::ARCH);
    println!("CPU: {}", field(&cpu, "model name").unwrap_or("unreported"));
    println!("RAM: {}", field(&mem, "MemTotal").unwrap_or("unreported"));
    println!(
        "Uptime seconds: {}",
        fs::read_to_string("/proc/uptime")?
            .split_whitespace()
            .next()
            .unwrap_or("unreported")
    );
    println!(
        "Block devices (512-byte sectors): {}",
        inventory("block")?.join(" ")
    );
    println!("Network interfaces: {}", inventory("net")?.join(" "));
    println!("Live root: overlay={overlay} squashfs={squashfs}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_proc_field() {
        let input = "MemTotalExtra: 0\nMemTotal:  4096 kB\n";
        assert_eq!(field(input, "MemTotal"), Some("4096 kB"));
        assert_eq!(field(input, "MemFree"), None);
    }
}
