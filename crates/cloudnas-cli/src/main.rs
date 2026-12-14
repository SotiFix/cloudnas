use cloudnas_core::{PRODUCT_NAME, PRODUCT_VERSION};
use cloudnas_hardware::{collect, LinuxSource, Reading};
use cloudnas_probes::{addresses, command::LinuxRunner};
use cloudnas_protocol::PROTOCOL_VERSION;
use std::process::ExitCode;

const USAGE: &str = "Usage: cloudnas [--version|--help|--hardware|--addresses]";

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    if args.next().is_some() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    if first.is_none() {
        print_help();
        return ExitCode::SUCCESS;
    }
    match first.as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--version" | "-V") => {
            println!("{PRODUCT_NAME} {PRODUCT_VERSION} (protocol {PROTOCOL_VERSION})");
            ExitCode::SUCCESS
        }
        Some("--hardware") => show_hardware(),
        Some("--addresses") => show_addresses(),
        Some("--help" | "-h") => {
            print_help();
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Unknown argument. Use --help.");
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!("{USAGE}");
    println!("Development foundation only; hardware inventory is read-only.");
    println!("--addresses shows local IP addresses and prefixes (Linux, iproute2).");
}

fn show_addresses() -> ExitCode {
    match addresses(&LinuxRunner) {
        Ok(interfaces) => {
            for interface in interfaces {
                print!("{}:", interface.name);
                if interface.addresses.is_empty() {
                    print!(" (no addresses)");
                }
                for addr in interface.addresses {
                    print!(" {}/{}", addr.address, addr.prefix);
                }
                println!();
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("IP address inventory unavailable (iproute2): {error}");
            ExitCode::FAILURE
        }
    }
}

fn display<T: std::fmt::Display>(reading: &Reading<T>) -> String {
    match reading {
        Ok(value) => value.to_string(),
        Err(error) => format!("Unknown ({error})"),
    }
}

fn show_hardware() -> ExitCode {
    if !cfg!(target_os = "linux") {
        eprintln!("Hardware inventory currently requires Linux.");
        return ExitCode::FAILURE;
    }
    let inventory = collect(&LinuxSource);
    println!("CloudNAS hardware inventory (read-only)");
    println!("Hostname: {}", display(&inventory.hostname));
    println!("Kernel: {}", display(&inventory.kernel_release));
    println!("System vendor: {}", display(&inventory.system_vendor));
    println!("System model: {}", display(&inventory.product_model));
    match &inventory.cpu {
        Ok(cpu) => {
            println!("CPU: {}", cpu.model.as_deref().unwrap_or("Unknown"));
            println!("Logical processors: {}", cpu.logical_processors);
        }
        Err(error) => println!("CPU: Unknown ({error})"),
    }
    match &inventory.memory {
        Ok(memory) => {
            println!("Memory total (bytes): {}", memory.total_bytes);
            println!(
                "Memory available (bytes): {}",
                display(&memory.available_bytes)
            );
        }
        Err(error) => println!("Memory: Unknown ({error})"),
    }
    println!("Network interfaces:");
    match &inventory.interfaces {
        Ok(interfaces) => {
            for interface in interfaces {
                println!(
                    "  {}: state={}, MTU={}",
                    interface.name,
                    display(&interface.state),
                    display(&interface.mtu)
                );
            }
        }
        Err(error) => println!("  Unknown ({error})"),
    }
    println!("Block devices (unclassified, never eligible for storage):");
    match &inventory.block_devices {
        Ok(disks) => {
            for disk in disks {
                println!(
                    "  {}: size_bytes={}, read_only={}, removable={}, role=Unknown",
                    disk.name,
                    display(&disk.size_bytes),
                    display(&disk.read_only),
                    display(&disk.removable)
                );
            }
        }
        Err(error) => println!("  Unknown ({error})"),
    }
    if inventory.cpu.is_err()
        || inventory.memory.is_err()
        || inventory.interfaces.is_err()
        || inventory.block_devices.is_err()
    {
        eprintln!("Inventory incomplete: one or more required sections are unavailable.");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
