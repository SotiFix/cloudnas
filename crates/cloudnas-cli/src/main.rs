use cloudnas_core::{PRODUCT_NAME, PRODUCT_VERSION};
use cloudnas_protocol::PROTOCOL_VERSION;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    if args.next().is_some() {
        eprintln!("Usage: cloudnas [--version|--help]");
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
    println!("Usage: cloudnas [--version|--help]");
    println!("Development foundation only; no system management commands yet.");
}
