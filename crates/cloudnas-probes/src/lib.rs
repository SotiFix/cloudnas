//! Optional read-only Linux utilities, isolated from the procfs/sysfs collector.
use cloudnas_hardware::{ProbeError, Reading};

mod addresses;
pub mod command;
mod smart;

pub use addresses::{addresses, InterfaceAddresses, IpPrefix};
pub use smart::{smart_health, SmartHealth, SmartTarget};
