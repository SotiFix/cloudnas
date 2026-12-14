use crate::command::{ProbeCommand, Runner};
use crate::{ProbeError, Reading};
use serde::Deserialize;

/// A restricted Linux device basename for a read-only health request.
/// This checks syntax only. It does not establish identity or authorize writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmartTarget(String);

impl SmartTarget {
    pub fn new(name: &str) -> Reading<Self> {
        let scsi = name.strip_prefix("sd").is_some_and(|suffix| {
            (1..=4).contains(&suffix.len()) && suffix.bytes().all(|b| b.is_ascii_lowercase())
        });
        let nvme = name
            .strip_prefix("nvme")
            .and_then(|rest| rest.split_once('n'))
            .is_some_and(|(controller, namespace)| {
                canonical_number(controller) && canonical_number(namespace) && namespace != "0"
            });
        if scsi || nvme {
            Ok(Self(name.to_owned()))
        } else {
            Err(ProbeError::InvalidData)
        }
    }

    pub fn name(&self) -> &str {
        &self.0
    }
}

fn canonical_number(value: &str) -> bool {
    value.parse::<u32>().is_ok_and(|n| n.to_string() == value)
}

#[derive(Debug, PartialEq, Eq)]
pub enum SmartHealth {
    Passed,
    Failed,
    /// SMART overall status passed but other health/history bits are set.
    Warning(u8),
}

#[derive(Deserialize)]
struct Report {
    smartctl: ToolStatus,
    smart_status: Health,
}

#[derive(Deserialize)]
struct ToolStatus {
    exit_status: u8,
}

#[derive(Deserialize)]
struct Health {
    passed: bool,
}

/// Explicit single-device probe. Never called by default inventory or CI smoke.
/// Device autodetection may wake sleeping media despite the ATA standby check.
pub fn smart_health(runner: &impl Runner, target: SmartTarget) -> Reading<SmartHealth> {
    let output = runner.run(ProbeCommand::SmartHealth(target))?;
    // smartctl(8) EXIT STATUS: bits 0..2 are invocation, open or command errors.
    // Never turn a partial/failed read into a healthy result.
    if output.status & 0b111 != 0 {
        return Err(ProbeError::CommandFailed);
    }
    let report: Report =
        serde_json::from_slice(&output.stdout).map_err(|_| ProbeError::InvalidData)?;
    let failing = output.status & 0b1000 != 0;
    if report.smartctl.exit_status != output.status || report.smart_status.passed == failing {
        return Err(ProbeError::InvalidData);
    }
    Ok(if failing {
        SmartHealth::Failed
    } else if output.status != 0 {
        SmartHealth::Warning(output.status)
    } else {
        SmartHealth::Passed
    })
}
